//! The evidence ledger: an append-only JSON Lines record of every `sj test` run.

use std::collections::{BTreeMap, BTreeSet};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use sj_runners::cargo::Outcome;

use crate::git::Git;
use crate::run::TestRun;

/// Record format version. Lines with any other `v` are skipped on load.
pub const FORMAT: u32 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum LedgerResult {
    Passed,
    Failed,
    Ignored,
    BuildFailed,
}

impl LedgerResult {
    pub fn is_red(self) -> bool {
        matches!(self, LedgerResult::Failed | LedgerResult::BuildFailed)
    }

    pub fn as_str(self) -> &'static str {
        match self {
            LedgerResult::Passed => "passed",
            LedgerResult::Failed => "failed",
            LedgerResult::Ignored => "ignored",
            LedgerResult::BuildFailed => "build-failed",
        }
    }

    /// Higher is worse: a scenario's result in one run is the worst of its tests'.
    fn severity(self) -> u8 {
        match self {
            LedgerResult::Ignored => 0,
            LedgerResult::Passed => 1,
            LedgerResult::BuildFailed => 2,
            LedgerResult::Failed => 3,
        }
    }
}

impl From<Outcome> for LedgerResult {
    fn from(o: Outcome) -> Self {
        match o {
            Outcome::Passed => LedgerResult::Passed,
            Outcome::Failed => LedgerResult::Failed,
            Outcome::Ignored => LedgerResult::Ignored,
        }
    }
}

/// One test's result in one run.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Record {
    pub v: u32,
    pub run: String,
    /// Unix time in milliseconds.
    pub ts: u64,
    /// Git tree hash of the working tree when the run started.
    pub tree: String,
    pub test: String,
    pub ids: Vec<String>,
    pub result: LedgerResult,
    /// The input a failing property test printed; absent on older and example-test records.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub counterexample: Option<String>,
    /// The test's time in whole milliseconds, when the runner reported one (LEDGER-021).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ms: Option<u64>,
    /// The merge-base commit of the `sj gate` run that recorded this red-on-base result;
    /// absent on `sj test` records.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base: Option<String>,
    /// The scenarios the run ran whole (LEDGER-037): absent for all of them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub whole: Option<Vec<String>>,
}

/// `<root>/.specjutsu/ledger/runs.jsonl`.
pub fn path(root: &Path) -> PathBuf {
    root.join(".specjutsu").join("ledger").join("runs.jsonl")
}

/// Records for a finished run. A build failure is recorded only against the tests a scenario
/// scope selected, or the traced tests in a file that failed to load; a package or workspace
/// build failure is not evidence for any one scenario.
/// When only some suites failed to build, their selected tests are recorded alongside the rest.
pub fn records_for(run: &TestRun, run_id: &str, ts: u64, tree: &str) -> Vec<Record> {
    let make =
        |test: &str, ids: &[String], result, counterexample: Option<&String>, ms: Option<u64>| {
            Record {
                v: FORMAT,
                run: run_id.to_string(),
                ts,
                tree: tree.to_string(),
                test: test.to_string(),
                ids: ids.to_vec(),
                result,
                counterexample: counterexample.cloned(),
                ms,
                base: None,
                whole: run.whole.clone(),
            }
        };
    if run.build_failed {
        run.selected
            .iter()
            .map(|(name, ids)| make(name, ids, LedgerResult::BuildFailed, None, None))
            .collect()
    } else {
        // A test also held as a build failure, by a throwing hook, is recorded only as that.
        let unbuilt: BTreeSet<&str> = run
            .partial_build_failed
            .iter()
            .map(|(name, _)| name.as_str())
            .collect();
        run.tests
            .iter()
            .filter(|t| !unbuilt.contains(t.path.as_str()))
            .map(|t| {
                make(
                    &t.path,
                    &t.ids,
                    t.result.into(),
                    t.counterexample.as_ref(),
                    t.ms,
                )
            })
            .chain(
                run.partial_build_failed
                    .iter()
                    .map(|(name, ids)| make(name, ids, LedgerResult::BuildFailed, None, None)),
            )
            .chain(
                run.lost
                    .iter()
                    .map(|l| make(&l.name, &l.ids, LedgerResult::Failed, None, None)),
            )
            .collect()
    }
}

/// Append records with a single write, so concurrent runs interleave by whole runs.
pub fn append(root: &Path, records: &[Record]) -> Result<()> {
    if records.is_empty() {
        return Ok(());
    }
    let mut buf = String::new();
    for r in records {
        buf.push_str(&serde_json::to_string(r)?);
        buf.push('\n');
    }
    append_lines(&path(root), &buf)
}

/// Append `buf` (whole JSON lines) to the file at `p` with a single write, creating its folder.
/// Shared by the evidence ledger and the gain records.
pub(crate) fn append_lines(p: &Path, buf: &str) -> Result<()> {
    std::fs::create_dir_all(p.parent().unwrap())
        .with_context(|| format!("creating {}", p.parent().unwrap().display()))?;
    let mut f = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(p)
        .with_context(|| format!("opening {}", p.display()))?;
    f.write_all(buf.as_bytes())
        .with_context(|| format!("writing {}", p.display()))
}

/// Records in file order, plus the number of lines that could not be read.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Loaded {
    pub records: Vec<Record>,
    pub skipped: usize,
}

/// `sj ids rebase` renumbered `from` to `to` and moved `tests` with it (LEDGER-025): the
/// reader reads every earlier record of those tests under `from` as a record of `to`. Older
/// readers skip it as a line they cannot read.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Renumber {
    pub v: u32,
    /// Always `renumbered`.
    pub kind: String,
    /// Unix time in milliseconds.
    pub ts: u64,
    pub from: String,
    pub to: String,
    /// The moved tests' paths as earlier records carry them.
    pub tests: Vec<String>,
}

pub const RENUMBERED: &str = "renumbered";

#[derive(Deserialize)]
#[serde(untagged)]
enum Line {
    Record(Record),
    Renumber(Renumber),
}

/// The ledger's records in file order, each earlier record of a renumbered test read under its
/// new ID (LEDGER-025, LEDGER-026). The file itself is never rewritten.
pub fn load(root: &Path) -> Result<Loaded> {
    let keep = |l: &Line| match l {
        Line::Record(r) => r.v == FORMAT,
        Line::Renumber(n) => n.v == FORMAT && n.kind == RENUMBERED,
    };
    let (lines, skipped) = load_lines(&path(root), keep)?;
    let mut records = Vec::new();
    for line in lines {
        match line {
            Line::Record(r) => records.push(r),
            Line::Renumber(n) => {
                for r in records.iter_mut().filter(|r| n.tests.contains(&r.test)) {
                    let whole = r.whole.iter_mut().flatten();
                    for id in r.ids.iter_mut().chain(whole).filter(|id| **id == n.from) {
                        id.clone_from(&n.to);
                    }
                }
            }
        }
    }
    Ok(Loaded { records, skipped })
}

/// One renumber to record: (from, to, each moved test as (file relative to the root, name)).
pub type Renumbering<'a> = (&'a str, &'a str, &'a [(std::path::PathBuf, String)]);

/// Append one `renumbered` record per `(from, to, moved tests)`, naming each moved test, given
/// as (file relative to the root, name), by the `<file>::<name>` path the ledger records it
/// under, or by its bare name when only records under that name exist (LEDGER-027: a
/// same-named test in another file is not matched), plus each `<module path>::<name>` it was
/// recorded under, as cargo records it (LEDGER-028), when that module path is the moved file's
/// or one inside it (LEDGER-029, LEDGER-030). Nothing is written when there is no
/// ledger yet: no earlier record needs mapping.
pub fn record_renumbers(root: &Path, renumbers: &[Renumbering<'_>]) -> Result<()> {
    if renumbers.is_empty() || !path(root).is_file() {
        return Ok(());
    }
    let records = load(root)?.records;
    let ts = now_ms();
    let mut buf = String::new();
    for (from, to, moved) in renumbers {
        let mut tests: Vec<String> = Vec::new();
        for (file, name) in moved.iter() {
            let full = format!("{}::{name}", file.to_string_lossy().replace('\\', "/"));
            let bare_only = !records.iter().any(|r| r.test == full)
                && records
                    .iter()
                    .any(|r| r.test == *name && r.ids.iter().any(|id| id == from));
            let id = if bare_only { name.clone() } else { full };
            let module = module_path(file);
            let in_file = |prefix: &str| match module.as_deref() {
                None => true,
                Some(m) => {
                    prefix == m || prefix.strip_prefix(m).is_some_and(|r| r.starts_with("::"))
                }
            };
            let by_module = records.iter().filter(|r| {
                r.ids.iter().any(|id| id == from)
                    && r.test
                        .strip_suffix(name.as_str())
                        .and_then(|p| p.strip_suffix("::"))
                        .is_some_and(|p| is_module_path(p) && in_file(p))
            });
            for id in std::iter::once(id).chain(by_module.map(|r| r.test.clone())) {
                if !tests.contains(&id) {
                    tests.push(id);
                }
            }
        }
        let n = Renumber {
            v: FORMAT,
            kind: RENUMBERED.to_string(),
            ts,
            from: from.to_string(),
            to: to.to_string(),
            tests,
        };
        buf.push_str(&serde_json::to_string(&n)?);
        buf.push('\n');
    }
    append_lines(&path(root), &buf)
}

/// A cargo module path such as `mult` or `a::b`, not a test file: no `/` and no extension.
fn is_module_path(prefix: &str) -> bool {
    !prefix.is_empty() && !prefix.contains(['/', '\\', '.'])
}

/// The cargo module path of a test file: the path after the first `src` component, or after
/// `tests/<binary>/`, with `/` read as `::` and `.rs` dropped; `lib.rs`, `main.rs` and `mod.rs`
/// stand for their folder. A crate root, or a path under neither `src` nor `tests`, has none.
/// Pass a path relative to the repository root: the first `src` or `tests` component is read,
/// so an absolute path whose parent folders include one would be misread.
pub fn module_path(file: &Path) -> Option<String> {
    let text = file.to_str()?.replace('\\', "/");
    let parts: Vec<&str> = text
        .split('/')
        .filter(|p| !p.is_empty() && *p != ".")
        .collect();
    let at = parts.iter().position(|p| *p == "src" || *p == "tests")?;
    let rest = match parts[at] {
        "src" if parts.get(at + 1) == Some(&"bin") => return None,
        "src" => &parts[at + 1..],
        _ => parts.get(at + 2..).filter(|r| !r.is_empty())?,
    };
    let (last, dirs) = rest.split_last()?;
    let stem = last.strip_suffix(".rs")?;
    let mut segs = dirs.to_vec();
    if !matches!(stem, "lib" | "main" | "mod") {
        segs.push(stem);
    }
    (!segs.is_empty()).then(|| segs.join("::"))
}

/// Read a JSON Lines file: the records that parse and pass `keep`, in file order, and the
/// number of non-blank lines that don't. A missing file is empty.
pub(crate) fn load_lines<T: serde::de::DeserializeOwned>(
    p: &Path,
    keep: impl Fn(&T) -> bool,
) -> Result<(Vec<T>, usize)> {
    let text = match std::fs::read_to_string(p) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok((Vec::new(), 0)),
        Err(e) => return Err(e).with_context(|| format!("reading {}", p.display())),
    };
    let mut records = Vec::new();
    let mut skipped = 0;
    for line in text.lines().filter(|l| !l.trim().is_empty()) {
        match serde_json::from_str::<T>(line) {
            Ok(r) if keep(&r) => records.push(r),
            _ => skipped += 1,
        }
    }
    Ok((records, skipped))
}

/// What `record` did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Recorded {
    Records(usize),
    /// The root is not in a git repository, so there is no tree hash; nothing was written.
    NotGit,
}

pub fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

/// Hash the working tree and append the run's records. Hashing after the run records a file
/// edited during it as passing: callers that can should hash before the run and use
/// [`record_with_tree`].
pub fn record(root: &Path, run: &TestRun) -> Result<Recorded> {
    let git = Git::new(root);
    if !git.is_repo() {
        return Ok(Recorded::NotGit);
    }
    let tree = git.worktree_tree_hash()?;
    record_with_tree(root, run, &tree)
}

/// Append the run's records on `tree`, the working tree hashed when the run started.
pub fn record_with_tree(root: &Path, run: &TestRun, tree: &str) -> Result<Recorded> {
    let ts = now_ms();
    let recs = records_for(run, &format!("{ts}-{}", std::process::id()), ts, tree);
    append(root, &recs)?;
    Ok(Recorded::Records(recs.len()))
}

/// One scenario's records from one run on one tree, as one step of its history.
pub(crate) struct Step<'a> {
    pub tree: &'a str,
    /// The scenario's result after the step: the worst of its tests' current results.
    pub latest: LedgerResult,
    /// The step has a red record.
    pub red: bool,
    /// The step has a passed record and leaves the latest result passed (LEDGER-034).
    pub green: bool,
    /// The gate recorded a red result of this step on base.
    pub on_base: bool,
}

/// The history of scenario `id`, from its records in file order. A run's records are written
/// together; the tree splits `sj gate`'s base and head records, which share a run ID. A step
/// that ran the scenario whole replaces every earlier result, and any other step only those of
/// the tests it ran.
pub(crate) fn steps<'a>(id: &str, records: impl IntoIterator<Item = &'a Record>) -> Vec<Step<'a>> {
    let records: Vec<&Record> = records.into_iter().collect();
    let worst = |a: LedgerResult, b: LedgerResult| if b.severity() > a.severity() { b } else { a };
    let mut current: BTreeMap<&str, LedgerResult> = BTreeMap::new();
    records
        .chunk_by(|a, b| a.run == b.run && a.tree == b.tree)
        .map(|step| {
            let mut ran: BTreeMap<&str, LedgerResult> = BTreeMap::new();
            for r in step {
                let result = ran.entry(&r.test).or_insert(r.result);
                *result = worst(*result, r.result);
            }
            if step
                .iter()
                .any(|r| r.whole.as_ref().map_or(true, |w| w.iter().any(|i| i == id)))
            {
                current.clear();
            }
            // LEDGER-038: a build failure recorded by function name alone is replaced by any
            // later result of a test with that name.
            current.retain(|test, result| {
                *result != LedgerResult::BuildFailed
                    || !ran.keys().any(|t| t.rsplit("::").next() == Some(*test))
            });
            current.extend(&ran);
            let latest = current.values().copied().fold(LedgerResult::Ignored, worst);
            Step {
                tree: &step[0].tree,
                latest,
                red: step.iter().any(|r| r.result.is_red()),
                green: latest == LedgerResult::Passed
                    && step.iter().any(|r| r.result == LedgerResult::Passed),
                on_base: step.iter().any(|r| r.result.is_red() && r.base.is_some()),
            }
        })
        .collect()
}

/// Where one scenario stands in the ledger.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ScenarioStatus {
    pub id: String,
    pub latest: LedgerResult,
    /// A red record came before a passed record on a different tree.
    pub proven: bool,
    /// The counterexample of the scenario's latest red record, if it has one.
    /// It is always the latest red record's value, so a later red record without one clears it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub counterexample: Option<String>,
}

/// Per-scenario status, sorted by ID. History order is file order.
pub fn report(records: &[Record]) -> Vec<ScenarioStatus> {
    let mut by_id: BTreeMap<&str, Vec<&Record>> = BTreeMap::new();
    for r in records {
        for id in &r.ids {
            by_id.entry(id.as_str()).or_default().push(r);
        }
    }
    by_id
        .into_iter()
        .map(|(id, records)| {
            let counterexample = records
                .iter()
                .rev()
                .find(|r| r.result.is_red())
                .and_then(|r| r.counterexample.clone());
            let mut latest = LedgerResult::Ignored;
            let mut red_trees: BTreeSet<&str> = BTreeSet::new();
            let mut proven = false;
            for s in steps(id, records) {
                latest = s.latest;
                if s.red {
                    red_trees.insert(s.tree);
                } else if s.green {
                    proven |= red_trees.iter().any(|t| *t != s.tree);
                }
            }
            ScenarioStatus {
                id: id.to_string(),
                latest,
                proven,
                counterexample,
            }
        })
        .collect()
}
