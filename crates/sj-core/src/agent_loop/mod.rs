//! The agent's working loop: `sj status`, `sj next`, `sj task done` and `sj verify`.

pub mod brief;
pub mod instructions;
pub mod next;
pub mod status;
pub mod task;
pub mod verify;
pub mod view;
pub mod watch;

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use anyhow::Result;
use serde::Serialize;

use crate::authoring::{self, blocks, Change};
use crate::git::Git;
use crate::ledger::{self, LedgerResult, Record, ScenarioStatus};

/// Scenario IDs in the ADDED and MODIFIED sections of a change's delta files, in file order,
/// each once.
pub fn targets(change: &Change) -> Result<Vec<String>> {
    let mut out: Vec<String> = Vec::new();
    for file in authoring::spec_files(&change.dir.join("specs"))? {
        let text = authoring::read(&file)?;
        let lines: Vec<&str> = text.split('\n').collect();
        let mask = blocks::fence_mask(&lines);
        let d = blocks::parse_delta(&text);
        for b in d.added.iter().chain(&d.modified) {
            for s in blocks::scenarios_in(&lines, &mask, b.lines.clone()) {
                if let Some(id) = s.id {
                    if !out.contains(&id) {
                        out.push(id);
                    }
                }
            }
        }
    }
    Ok(out)
}

/// [`targets`], then the owned shared IDs the change's tasks name, which no delta of the change
/// need hold (LOOP-245).
pub fn targets_with_shared(change: &Change, shared: &BTreeSet<String>) -> Result<Vec<String>> {
    let mut out = targets(change)?;
    for task in authoring::tasks(&change.dir.join("tasks.md"))? {
        for id in blocks::task_ids(&task.text) {
            if shared.contains(&id) && !out.contains(&id) {
                out.push(id);
            }
        }
    }
    Ok(out)
}

/// Where a scenario stands in the ledger.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Evidence {
    /// Red before green on a different tree, latest passed.
    Proven,
    /// Latest passed, never proven.
    GreenUnproven,
    /// Latest failed or failed to build.
    Red,
    /// No record, or latest ignored.
    Untested,
}

impl Evidence {
    pub fn as_str(self) -> &'static str {
        match self {
            Evidence::Proven => "proven",
            Evidence::GreenUnproven => "green-unproven",
            Evidence::Red => "red",
            Evidence::Untested => "untested",
        }
    }
}

/// Why a scenario is not proven. Displays as the reason `sj verify` and `sj task done` print.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WhyUnproven {
    /// Its latest red run came after these source files had changed from the merge-base: the
    /// one reason that waits for the gate mid-change (LOOP-137, LOOP-139).
    SourceChanged(Vec<String>),
    Other(String),
}

impl std::fmt::Display for WhyUnproven {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            WhyUnproven::SourceChanged(files) => {
                write!(f, "red only after source changed: {}", files.join(", "))
            }
            WhyUnproven::Other(why) => f.write_str(why),
        }
    }
}

/// The ledger, read once, answering per-scenario questions.
pub struct Ledger {
    records: Vec<Record>,
    status: BTreeMap<String, ScenarioStatus>,
}

impl Ledger {
    pub fn load(root: &Path) -> Result<Ledger> {
        Ok(Ledger::from_records(ledger::load(root)?.records))
    }

    pub fn from_records(records: Vec<Record>) -> Ledger {
        let status = ledger::report(&records)
            .into_iter()
            .map(|s| (s.id.clone(), s))
            .collect();
        Ledger { records, status }
    }

    /// The latest result for `id` and whether red-before-green is proven, or `None` when no
    /// run names it.
    pub fn status(&self, id: &str) -> Option<&ScenarioStatus> {
        self.status.get(id)
    }

    pub fn evidence(&self, id: &str) -> Evidence {
        match self.status.get(id) {
            None => Evidence::Untested,
            Some(s) if s.latest == LedgerResult::Passed && s.proven => Evidence::Proven,
            Some(s) if s.latest == LedgerResult::Passed => Evidence::GreenUnproven,
            Some(s) if s.latest.is_red() => Evidence::Red,
            Some(_) => Evidence::Untested,
        }
    }

    /// Why `id` is not proven, or `None` when it is.
    pub fn why_unproven(&self, id: &str) -> Option<String> {
        let s = match self.status.get(id) {
            None => return Some("no runs recorded".to_string()),
            Some(s) => s,
        };
        if s.latest != LedgerResult::Passed {
            return Some(format!("latest {}", s.latest.as_str()));
        }
        if s.proven {
            return None;
        }
        let any_red = self
            .records
            .iter()
            .any(|r| r.result.is_red() && r.ids.iter().any(|i| i == id));
        Some(if any_red {
            "red only on the passing tree".to_string()
        } else {
            "no red run recorded".to_string()
        })
    }

    /// Why `id`, proven by the ledger alone, is not proven on base source: no red record that
    /// counts precedes a pass on a different tree. A red record counts when the gate recorded
    /// it on base, or when `source` finds its tree and no changed source file differing at it.
    /// The reason follows the latest red record. `None` when proven (LOOP-080, LOOP-085).
    pub fn why_unproven_on_base(
        &self,
        id: &str,
        source: &BaseSource,
    ) -> Result<Option<WhyUnproven>> {
        let steps = ledger::steps(
            id,
            self.records
                .iter()
                .filter(|r| r.ids.iter().any(|i| i == id)),
        );
        // One existence check for every red tree the gate didn't record.
        source.find_trees(steps.iter().filter(|s| s.red && !s.on_base).map(|s| s.tree))?;
        // Newest first: the latest red record gives the reason, and an older one is compared
        // only when a later pass has another tree, so the usual proof costs one diff.
        let mut later_passes: BTreeSet<&str> = BTreeSet::new();
        let mut latest_red: Option<Option<Vec<String>>> = None;
        for s in steps.into_iter().rev() {
            if s.green {
                later_passes.insert(s.tree);
                continue;
            }
            if !s.red {
                continue;
            }
            let proves = later_passes.iter().any(|t| *t != s.tree);
            if !proves && latest_red.is_some() {
                continue;
            }
            let differing = if s.on_base {
                Some(Vec::new())
            } else {
                source.differing_at(s.tree)?
            };
            if proves && differing.as_ref().is_some_and(Vec::is_empty) {
                return Ok(None);
            }
            latest_red.get_or_insert(differing);
        }
        Ok(Some(match latest_red {
            Some(None) => WhyUnproven::Other("red run's tree is gone".to_string()),
            Some(Some(files)) if !files.is_empty() => WhyUnproven::SourceChanged(files),
            _ => WhyUnproven::Other("red only on the passing tree".to_string()),
        }))
    }
}

/// The source files a branch changes and the merge-base they are judged against: an `sj test`
/// red record proves a scenario on base only when these files had their merge-base content at
/// its tree (LOOP-080).
pub struct BaseSource {
    git: Git,
    mb: String,
    files: BTreeSet<String>,
    /// [`BaseSource::differing_at`] by tree: one `sj test` run writes the same tree for many IDs.
    seen: std::cell::RefCell<BTreeMap<String, Option<Vec<String>>>>,
    /// [`Git::object_id_len`], asked once.
    id_len: std::cell::OnceCell<usize>,
    /// Whether each id asked about names a tree git has, by [`BaseSource::find_trees`].
    trees: std::cell::RefCell<BTreeMap<String, bool>>,
}

impl BaseSource {
    /// `changed` are the files differing between `mb` and the working tree; only those
    /// `is_source` accepts are compared.
    pub fn new(
        root: &Path,
        mb: &str,
        changed: &[String],
        is_source: impl Fn(&str) -> bool,
    ) -> BaseSource {
        BaseSource {
            git: Git::new(root),
            mb: mb.to_string(),
            files: changed.iter().filter(|f| is_source(f)).cloned().collect(),
            seen: Default::default(),
            id_len: Default::default(),
            trees: Default::default(),
        }
    }

    /// The gate's changed source files and merge-base in `prep`; judge red runs by it only when
    /// [`classification`] is `Some`. Shared by `sj verify` and `sj task done` (LOOP-086).
    pub fn of(root: &Path, prep: &crate::gate::Prepared) -> BaseSource {
        BaseSource::new(root, &prep.mb, &prep.changed_files, |f| {
            prep.classifier.is_impl(f)
        })
    }

    /// Learn which of `ids` name a tree git has, in one `git cat-file --batch-check` for those
    /// not yet asked about. An id that is not a full hex id of this repository's object format
    /// is no tree, and never read as an abbreviation of another object (LOOP-085).
    pub fn find_trees<'a>(&self, ids: impl IntoIterator<Item = &'a str>) -> Result<()> {
        let len = *self.id_len.get_or_init(|| self.git.object_id_len());
        let mut ask: Vec<&str> = Vec::new();
        {
            let mut trees = self.trees.borrow_mut();
            for id in ids {
                if trees.contains_key(id) || ask.contains(&id) {
                    continue;
                }
                if id.len() == len && id.bytes().all(|b| b.is_ascii_hexdigit()) {
                    ask.push(id);
                } else {
                    trees.insert(id.to_string(), false);
                }
            }
        }
        if ask.is_empty() {
            return Ok(());
        }
        let types = self.git.object_types(&ask)?;
        let mut trees = self.trees.borrow_mut();
        for (id, kind) in ask.into_iter().zip(types) {
            trees.insert(id.to_string(), kind.as_deref() == Some("tree"));
        }
        Ok(())
    }

    /// The changed source files whose content at `tree` differs from the merge-base's, in
    /// path order, or `None` when `tree` is not the full id of a tree git has (LOOP-085). A
    /// tree git cannot diff counts as all of them differing.
    pub fn differing_at(&self, tree: &str) -> Result<Option<Vec<String>>> {
        if let Some(hit) = self.seen.borrow().get(tree) {
            return Ok(hit.clone());
        }
        self.find_trees([tree])?;
        let differing = if !self.trees.borrow()[tree] {
            None
        } else if self.files.is_empty() {
            Some(Vec::new())
        } else {
            Some(match self.git.diff_names(&self.mb, tree) {
                Ok(names) => names
                    .into_iter()
                    .filter(|n| self.files.contains(n))
                    .collect(),
                Err(_) => self.files.iter().cloned().collect(),
            })
        };
        self.seen
            .borrow_mut()
            .insert(tree.to_string(), differing.clone());
        Ok(differing)
    }
}

/// The classification to judge red runs by, or `None` when the merge-base is HEAD itself: a
/// change committed on the default branch has nothing to compare against, so every scenario
/// needs a red run (LOOP-036).
pub fn classification<'a>(
    root: &Path,
    prep: &'a crate::gate::Prepared,
) -> Option<&'a BTreeMap<String, crate::gate::Change>> {
    let head = Git::new(root).resolve("HEAD").ok()?;
    (prep.mb != head).then_some(&prep.changes)
}

/// The classification and the gate's trace report, as [`classify_against_base`] returns them.
pub type Classified = (
    Option<BTreeMap<String, crate::gate::Change>>,
    Option<crate::trace::Report>,
);

/// What [`classify_with_source`] returns.
pub type Compared = (
    Classified,
    Option<BaseSource>,
    BTreeSet<String>,
    BTreeSet<String>,
);

/// Each scenario's change against the merge-base with the default branch (never `--base`), as
/// the gate sees it, except that every waiting scenario (GATE-246) is added or modified, taken on
/// or not; `None` without a merge-base or when it is HEAD (LOOP-036); and the
/// gate's trace report, `None` without a default branch. Shared by `sj task done` and the
/// pre-edit hook (ADAPT-048).
pub fn classify_against_base(root: &Path, spec_root: &Path) -> Result<Classified> {
    Ok(classify_with_source(root, spec_root)?.0)
}

/// [`classify_against_base`], with the [`BaseSource`] its classification judges red runs by
/// (LOOP-086). A test file that can't be read is an [`Unreadable`](crate::testscan::Unreadable)
/// error, also when there is no base to compare with (LOOP-237, ADAPT-132). The last two values
/// hold the waiting scenarios the branch hasn't taken on, and
/// [`unprovable_when_skipped`](crate::gate::unprovable_when_skipped).
pub fn classify_with_source(root: &Path, spec_root: &Path) -> Result<Compared> {
    let classified = compare_with_base(root, spec_root);
    // Only a comparison that got as far as a report has scanned the tests.
    if !matches!(&classified, Ok(((_, Some(_)), ..))) {
        if let Err(e) = crate::config::load(root)
            .and_then(|config| crate::testscan::scan_project(root, &config))
        {
            if e.is::<crate::testscan::Unreadable>() {
                return Err(e);
            }
        }
    }
    classified
}

fn compare_with_base(root: &Path, spec_root: &Path) -> Result<Compared> {
    let Some(base) = default_base(root, None) else {
        return Ok(((None, None), None, BTreeSet::new(), BTreeSet::new()));
    };
    let config = crate::config::load(root)?;
    let rel = spec_root.strip_prefix(root).unwrap_or(spec_root);
    let prep = crate::gate::prepare(root, rel, &config, &base)?;
    let mut changes = classification(root, &prep).cloned();
    if let Some(changes) = &mut changes {
        changes.extend(prep.waiting.clone());
    }
    let source = changes.as_ref().map(|_| BaseSource::of(root, &prep));
    let skipped = crate::gate::unprovable_when_skipped(&config, &prep);
    Ok(((changes, Some(prep.report)), source, prep.untaken, skipped))
}

/// `not-property` lines for `id` when it is a FOR ALL scenario whose tests are all example
/// tests and is in the gate's scope: added, modified or implemented in `changes`, or any
/// scenario without a classification (GATE-063). Shared by `sj verify` (LOOP-038) and
/// `sj task done` (LOOP-039).
pub(crate) fn not_property(
    report: &crate::trace::Report,
    changes: Option<&BTreeMap<String, crate::gate::Change>>,
    id: &str,
) -> Vec<String> {
    use crate::gate::Change as C;
    let in_scope = changes.map_or(true, |c| {
        matches!(c.get(id), Some(C::Added | C::Modified | C::Implemented))
    });
    if !in_scope || !report.not_property.iter().any(|p| p == id) {
        return Vec::new();
    }
    crate::gate::not_property_failures(id, report.tests_for(id))
}

/// Why `id` is not proven, judged by its classification against the merge-base: `changes` is
/// that classification, `None` without a merge-base. `sj verify` passes the gate's; `sj task done`
/// passes [`classify_against_base`]'s, where every waiting scenario is added or modified. Only
/// added and modified scenarios need red before green; an unchanged or implemented one needs only
/// a green latest run (LOOP-034, LOOP-035), and a `[keep]` one needs nothing (LOOP-020). Shared by
/// `sj verify` and `sj task done`. With `source`, an `sj test` red record counts only when the
/// branch's changed source files matched the merge-base at its tree (LOOP-080).
pub fn why_unproven_against_base(
    ledger: &Ledger,
    keep: &BTreeSet<String>,
    changes: Option<&BTreeMap<String, crate::gate::Change>>,
    source: Option<&BaseSource>,
    id: &str,
) -> Result<Option<WhyUnproven>> {
    use crate::gate::Change as Scenario;
    if keep.contains(id) {
        return Ok(None);
    }
    let needs_red = !matches!(
        changes.and_then(|c| c.get(id)),
        Some(Scenario::Unchanged | Scenario::Implemented)
    );
    let green = ledger
        .status(id)
        .is_some_and(|s| s.latest == LedgerResult::Passed);
    if !needs_red && green {
        return Ok(None);
    }
    // Proven by the ledger means green, so from here on it needs red: check it on base.
    match (ledger.why_unproven(id), source) {
        (Some(why), _) => Ok(Some(WhyUnproven::Other(why))),
        (None, Some(s)) => ledger.why_unproven_on_base(id, s),
        (None, None) => Ok(None),
    }
}

/// How to prove an unproven `id` judged against `base`: run the gate there, or mark it `[keep]`.
/// Only when its latest result is passed and `changes`, the merge-base classification, exists: without
/// a merge-base, or when it is HEAD, the gate has nothing to compare against (LOOP-061..063).
/// `untaken` marks a waiting scenario the branch hasn't taken on: the gate proves it only once a
/// test for it is new or edited (LOOP-263). `skipped` marks one the gate can't prove for a
/// skipped suite, which only `sj test` can (LOOP-270).
pub fn fix_hint(
    ledger: &Ledger,
    changes: Option<&BTreeMap<String, crate::gate::Change>>,
    base: &str,
    id: &str,
    untaken: bool,
    skipped: bool,
) -> Option<String> {
    let green = ledger
        .status(id)
        .is_some_and(|s| s.latest == LedgerResult::Passed);
    let first = if untaken {
        "add or change a test for it, then "
    } else {
        ""
    };
    (changes.is_some() && green).then(|| {
        let how = if skipped {
            format!(
                "sj gate doesn't run this on base (red_on_base = \"skip\"): {first}run sj test {id} \
                 where the suite can run, once without your source change for a red run and once \
                 with it"
            )
        } else {
            format!("{first}run sj gate --base {base} to prove it on the base code")
        };
        format!("{how}, or mark it [keep] if its behaviour is unchanged")
    })
}

/// The base to compare against: `flag`, else the first of `origin/HEAD`, `origin/main`,
/// `origin/master`, `main` and `master` that resolves. `None` outside a git repository or when
/// nothing resolves.
pub fn default_base(root: &Path, flag: Option<&str>) -> Option<String> {
    let git = Git::new(root);
    if !git.is_repo() {
        return None;
    }
    if let Some(f) = flag {
        return Some(f.to_string());
    }
    if let Ok(r) = git.run(&["symbolic-ref", "--quiet", "refs/remotes/origin/HEAD"]) {
        let r = r.trim();
        if let Some(short) = r.strip_prefix("refs/remotes/") {
            if git.resolve(short).is_ok() {
                return Some(short.to_string());
            }
        }
    }
    ["origin/main", "origin/master", "main", "master"]
        .into_iter()
        .find(|b| git.resolve(b).is_ok())
        .map(str::to_string)
}

/// The text of a task: its number is the first word.
pub fn task_number(text: &str) -> &str {
    text.split_whitespace().next().unwrap_or("")
}
