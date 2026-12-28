//! `sj watch`: a live feed of the agent's work, built by polling the ledger and `tasks.md`.
//!
//! This is the testable core: no sleeping and no printing. The CLI calls [`WatchState::poll`]
//! on an interval and prints each [`Line`] after a local `HH:MM:SS` timestamp.

use std::collections::BTreeMap;
use std::fmt;
use std::hash::{DefaultHasher, Hasher};
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use anyhow::{Context, Result};
use globset::{GlobBuilder, GlobSet, GlobSetBuilder};

use super::task_number;
use crate::authoring::{self, blocks, Change};
use crate::git::Git;
use crate::ledger::{self, LedgerResult, Record};
use crate::{config, spec, testscan, trace};

/// One feed line, without its timestamp.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Line {
    /// A scenario's result after a new run: `test <IDs> <result>`, plus ` (was <prev>)` when its
    /// result after the run before differs. The result is the worst of its tests' current
    /// results, so a failure the run didn't rerun stays. Scenarios named by the same records of
    /// the run share a line when both results match, their IDs joined with `, `.
    Test {
        ids: Vec<String>,
        result: LedgerResult,
        was: Option<LedgerResult>,
    },
    /// A task checked since the last poll: `task <number> done <checked>/<total>`.
    Task {
        number: String,
        checked: usize,
        total: usize,
    },
    /// A path whose content changed since the last poll (a deleted file included), or that
    /// appeared in `git status`: `edit <path>`, `/`-separated. A path that left `git status`
    /// is reported only when its content changed, so a commit prints nothing.
    Edit { path: String },
    /// An edit outside the current task group's scope, right after its edit line:
    /// `⚠ out of scope <path> (<heading>: <globs>)`, globs joined with `, `.
    OutOfScope {
        path: String,
        heading: String,
        globs: Vec<String>,
    },
    /// A scenario whose last `runs` records all failed, after the test lines of the run with the
    /// record that completed the streak: `⚠ stuck <ID> red <runs> runs in a row`. Printed once
    /// per streak; a `passed` record starts a new one.
    Stuck { id: String, runs: u32 },
    /// No change named and none open yet: `no open changes, waiting`, printed once.
    Waiting,
}

impl fmt::Display for Line {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Line::Test { ids, result, was } => {
                write!(f, "test {} {}", ids.join(", "), result.as_str())?;
                if let Some(was) = was {
                    write!(f, " (was {})", was.as_str())?;
                }
                Ok(())
            }
            Line::Task {
                number,
                checked,
                total,
            } => write!(f, "task {number} done {checked}/{total}"),
            Line::Edit { path } => write!(f, "edit {path}"),
            Line::OutOfScope {
                path,
                heading,
                globs,
            } => write!(f, "⚠ out of scope {path} ({heading}: {})", globs.join(", ")),
            Line::Stuck { id, runs } => write!(f, "⚠ stuck {id} red {runs} runs in a row"),
            Line::Waiting => write!(f, "no open changes, waiting"),
        }
    }
}

/// No change was named and more than one is open: `several open changes: <names>; name one`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeveralOpen(pub Vec<String>);

impl fmt::Display for SeveralOpen {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "several open changes: {}; name one", self.0.join(", "))
    }
}

impl std::error::Error for SeveralOpen {}

/// The watched change, resolved on each poll until there is one: a [`WatchState`] once the
/// change is known, before that a wait for the first open change.
#[derive(Debug)]
pub struct Watch {
    root: PathBuf,
    spec_root: PathBuf,
    stuck_after: u32,
    state: Option<WatchState>,
    said_waiting: bool,
}

impl Watch {
    /// Watch `change`, or with none named the only open change. With none open, polls wait
    /// for one. Fails with [`SeveralOpen`] when none is named and several are open, and with
    /// [`authoring::find_change`]'s `no open change` error when the named change is not open.
    pub fn start(
        root: &Path,
        spec_root: &Path,
        change: Option<&str>,
        stuck_after: u32,
    ) -> Result<Self> {
        let mut watch = Watch {
            root: root.to_path_buf(),
            spec_root: spec_root.to_path_buf(),
            stuck_after,
            state: None,
            said_waiting: false,
        };
        match change {
            Some(name) => {
                let change = authoring::find_change(spec_root, name)?;
                watch.state = Some(watch.state_for(change));
            }
            None => watch.resolve()?,
        }
        Ok(watch)
    }

    /// Lines since the last poll. While no change is open, [`Line::Waiting`] once; the poll
    /// that finds the change takes its baseline and reports nothing, so its edits are
    /// reported from the next poll on.
    pub fn poll(&mut self) -> Result<Vec<Line>> {
        if self.state.is_none() {
            self.resolve()?;
        }
        match self.state.as_mut() {
            Some(state) => state.poll(),
            None if self.said_waiting => Ok(Vec::new()),
            None => {
                self.said_waiting = true;
                Ok(vec![Line::Waiting])
            }
        }
    }

    /// Pick the only open change; fail when several are open.
    fn resolve(&mut self) -> Result<()> {
        let mut open = authoring::open_changes(&self.spec_root)?;
        if open.len() > 1 {
            return Err(SeveralOpen(open.into_iter().map(|c| c.name).collect()).into());
        }
        if let Some(change) = open.pop() {
            self.state = Some(self.state_for(change));
        }
        Ok(())
    }

    fn state_for(&self, change: Change) -> WatchState {
        WatchState::new(&self.root, &self.spec_root, change).with_stuck_after(self.stuck_after)
    }
}

/// What the last poll saw. The first poll only fills it in and reports nothing.
#[derive(Debug)]
pub struct WatchState {
    root: PathBuf,
    spec_root: PathBuf,
    change: Change,
    baseline_taken: bool,
    /// Bytes of the ledger already read (always at a line end).
    ledger_offset: u64,
    /// Each ID's ledger records, in file order.
    history: BTreeMap<String, Vec<Record>>,
    /// Not-passed records in a row after which an ID is stuck.
    stuck_after: u32,
    /// Each ID's current run of not-passed records, and whether it was already reported.
    streaks: BTreeMap<String, (u32, bool)>,
    /// Task number to checked, as of the last poll.
    tasks: BTreeMap<String, bool>,
    /// Each path in `git status` to its content fingerprint, as of the last poll.
    files: BTreeMap<String, Fingerprint>,
    /// The test files linked to the current group's scenarios, kept until the group or its IDs
    /// change or an edit touches a test file, a spec or the config.
    linked: Option<LinkedTests>,
}

/// [`WatchState::linked_test_files`] for one group heading line and ID set.
#[derive(Debug)]
struct LinkedTests {
    group_line: usize,
    ids: Vec<String>,
    files: Vec<String>,
}

/// What scenarios sharing a test line agree on: the run's records that name them, their result
/// and their previous one.
type Shared = (Vec<usize>, LedgerResult, Option<LedgerResult>);

/// Files larger than this are compared by size and mtime instead of hashed.
const HASH_LIMIT: u64 = 4 * 1024 * 1024;

/// What a listed path looked like at a poll.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Fingerprint {
    Hash(u64),
    Meta(u64, Option<SystemTime>),
    Missing,
}

impl WatchState {
    /// Watch `change` of the project at `root`, whose specs are under `spec_root`.
    pub fn new(root: &Path, spec_root: &Path, change: Change) -> Self {
        WatchState {
            root: root.to_path_buf(),
            spec_root: spec_root.to_path_buf(),
            change,
            baseline_taken: false,
            ledger_offset: 0,
            history: BTreeMap::new(),
            stuck_after: config::WATCH_STUCK_AFTER,
            streaks: BTreeMap::new(),
            tasks: BTreeMap::new(),
            files: BTreeMap::new(),
            linked: None,
        }
    }

    /// Report a scenario as stuck after `n` not-passed records in a row (default
    /// [`config::WATCH_STUCK_AFTER`]).
    pub fn with_stuck_after(mut self, n: u32) -> Self {
        self.stuck_after = n;
        self
    }

    /// Read what changed since the last poll and return its lines, in order: each new run's test
    /// lines in ledger order followed by its stuck lines, then task lines in tasks.md order, then
    /// edit lines in path order, each followed by its out-of-scope line when it has one.
    pub fn poll(&mut self) -> Result<Vec<Line>> {
        let report = self.baseline_taken;
        self.baseline_taken = true;
        let mut out = Vec::new();
        let records = self.new_records()?;
        // `sj gate`'s base and head records share a run ID but not a tree.
        for run in records.chunk_by(|a, b| a.run == b.run && a.tree == b.tree) {
            for r in run {
                for id in &r.ids {
                    self.history.entry(id.clone()).or_default().push(r.clone());
                }
            }
            let stuck: Vec<Line> = run.iter().flat_map(|r| self.stuck_lines(r)).collect();
            if report {
                out.extend(self.test_lines(run));
                out.extend(stuck);
            }
        }
        // tasks.md is parsed once per poll, for the task lines and the current group.
        let tasks_md = self.change.dir.join("tasks.md");
        let tasks = authoring::tasks(&tasks_md)?;
        out.extend(self.task_lines(&tasks, report));
        let edited = self.edited_paths()?;
        self.forget_linked_tests(&edited)?;
        if report && !edited.is_empty() {
            let groups = authoring::task_groups(&tasks_md)?;
            let flagged = self.out_of_scope(&tasks, &groups, &edited)?;
            for path in edited {
                let flag = flagged.as_ref().filter(|(_, paths)| paths.contains(&path));
                let flag = flag.map(|(g, _)| Line::OutOfScope {
                    path: path.clone(),
                    heading: g.heading.clone(),
                    globs: g.files.clone(),
                });
                out.push(Line::Edit { path });
                out.extend(flag);
            }
        }
        Ok(out)
    }

    /// The current task group (the group of the first unchecked task) and those of `paths`
    /// outside its scope: matching none of its `Files:` globs, not under the change's folder,
    /// and not the file of a test linked to a scenario named by any of the group's tasks.
    /// `None` when there is no current group or it has no `Files:` line.
    fn out_of_scope(
        &mut self,
        tasks: &[authoring::Task],
        groups: &[authoring::TaskGroup],
        paths: &[String],
    ) -> Result<Option<(authoring::TaskGroup, Vec<String>)>> {
        let Some(group) = tasks
            .iter()
            .find(|t| !t.done)
            .and_then(|t| authoring::group_of(groups, t))
        else {
            return Ok(None);
        };
        if group.files.is_empty() {
            return Ok(None);
        }
        let set = files_matcher(&group.files)?;
        let folder = format!("{}/", rel_canonical(&self.change.dir, &self.root));
        let mut outside: Vec<String> = paths
            .iter()
            .filter(|p| !set.is_match(p.as_str()) && !p.starts_with(&folder))
            .cloned()
            .collect();
        if !outside.is_empty() {
            // Only scan for linked tests when something would be flagged.
            let ids: Vec<String> = tasks
                .iter()
                .filter(|t| authoring::group_of(groups, t).map(|g| g.line) == Some(group.line))
                .flat_map(|t| blocks::task_ids(&t.text))
                .collect();
            let tests = self.linked_test_files(group.line, ids)?;
            outside.retain(|p| !tests.contains(p));
        }
        Ok(Some((group.clone(), outside)))
    }

    /// Root-relative, `/`-separated files of the tests linked to `ids`, the scenarios of the
    /// group at `group_line`. Cached until [`Self::forget_linked_tests`] drops it.
    fn linked_test_files(&mut self, group_line: usize, ids: Vec<String>) -> Result<&[String]> {
        let fresh = self
            .linked
            .as_ref()
            .is_some_and(|l| l.group_line == group_line && l.ids == ids);
        if !fresh {
            let scenarios = spec::load_scenarios(&self.spec_root)?;
            let scan = testscan::scan_project(&self.root, &config::load(&self.root)?)?;
            let report = trace::build_report(&scenarios, &scan.tests);
            let files = ids
                .iter()
                .flat_map(|id| report.tests_for(id))
                .map(|t| t.file.to_string_lossy().replace('\\', "/"))
                .collect();
            self.linked = Some(LinkedTests {
                group_line,
                ids,
                files,
            });
        }
        Ok(self.linked.as_ref().map_or(&[], |l| &l.files))
    }

    /// Drop the cached linked tests when an edit could change them: a file the test scan
    /// reads, a file under the spec root, or the config.
    fn forget_linked_tests(&mut self, edited: &[String]) -> Result<()> {
        if self.linked.is_none() || edited.is_empty() {
            return Ok(());
        }
        let specs = format!("{}/", rel_canonical(&self.spec_root, &self.root));
        let config = config::load(&self.root)?;
        for p in edited {
            if p == config::FILE
                || p.starts_with(&specs)
                || testscan::is_test_file(&self.root, &config, p)?
            {
                self.linked = None;
                break;
            }
        }
        Ok(())
    }

    /// Paths whose fingerprint differs from the last poll, including paths that appeared in
    /// `git status`, and paths that left it with different content on disk, sorted. Outside a
    /// git repo there are none.
    fn edited_paths(&mut self) -> Result<Vec<String>> {
        let git = Git::new(&self.root);
        let listed = match git.status_paths() {
            Ok(paths) => paths,
            Err(_) if !git.is_repo() => return Ok(Vec::new()),
            Err(e) => return Err(e),
        };
        let now: BTreeMap<String, Fingerprint> = listed
            .into_iter()
            .map(|p| {
                let fp = fingerprint(&self.root.join(&p));
                (p, fp)
            })
            .collect();
        let mut edited: Vec<String> = now
            .iter()
            .filter(|(p, fp)| self.files.get(*p) != Some(fp))
            .map(|(p, _)| p.clone())
            .collect();
        // A path that left `git status` (committed, reverted or deleted) is an edit only when
        // its content changed since the last poll, so a commit doesn't replay its files.
        edited.extend(
            self.files
                .iter()
                .filter(|(p, fp)| !now.contains_key(*p) && fingerprint(&self.root.join(p)) != **fp)
                .map(|(p, _)| p.clone()),
        );
        edited.sort();
        self.files = now;
        Ok(edited)
    }

    /// Records appended since the last poll. A trailing partial line is left for the next poll.
    fn new_records(&mut self) -> Result<Vec<Record>> {
        let p = ledger::path(&self.root);
        let mut f = match std::fs::File::open(&p) {
            Ok(f) => f,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(e) => return Err(e).with_context(|| format!("opening {}", p.display())),
        };
        let len = f.metadata()?.len();
        if len < self.ledger_offset {
            // The ledger was replaced or truncated: read it again from the start.
            self.ledger_offset = 0;
            self.history.clear();
        }
        f.seek(SeekFrom::Start(self.ledger_offset))?;
        let mut buf = Vec::new();
        f.read_to_end(&mut buf)
            .with_context(|| format!("reading {}", p.display()))?;
        let Some(end) = buf.iter().rposition(|&b| b == b'\n') else {
            return Ok(Vec::new());
        };
        self.ledger_offset += end as u64 + 1;
        Ok(String::from_utf8_lossy(&buf[..end])
            .lines()
            .filter_map(|l| serde_json::from_str::<Record>(l).ok())
            .filter(|r| r.v == ledger::FORMAT)
            .collect())
    }

    /// The test lines of one run's records, already in the history, in the order the records
    /// first name their scenarios.
    fn test_lines(&self, run: &[Record]) -> Vec<Line> {
        // Each ID in that order, with the records of the run that name it.
        let mut named: Vec<(&String, Vec<usize>)> = Vec::new();
        for (i, r) in run.iter().enumerate() {
            for id in &r.ids {
                match named.iter_mut().find(|(n, _)| *n == id) {
                    Some((_, records)) => records.push(i),
                    None => named.push((id, vec![i])),
                }
            }
        }
        let mut lines: Vec<(Shared, Vec<String>)> = Vec::new();
        for (id, records) in named {
            let steps = ledger::steps(id, &self.history[id]);
            let mut latest = steps.iter().rev().map(|s| s.latest);
            let Some(result) = latest.next() else {
                continue;
            };
            let prev = latest.next();
            let shared = (records, result, prev);
            match lines.iter_mut().find(|(s, _)| *s == shared) {
                Some((_, ids)) => ids.push(id.clone()),
                None => lines.push((shared, vec![id.clone()])),
            }
        }
        lines
            .into_iter()
            .map(|((_, result, prev), ids)| Line::Test {
                ids,
                result,
                was: prev.filter(|p| *p != result),
            })
            .collect()
    }

    /// Count the record into each ID's streak; a stuck line for each ID whose streak reached
    /// `stuck_after` with it. Baseline records count too, and a streak complete at the baseline
    /// is marked reported, so it never prints.
    fn stuck_lines(&mut self, r: &Record) -> Vec<Line> {
        let mut out = Vec::new();
        for id in &r.ids {
            let (runs, reported) = self.streaks.entry(id.clone()).or_default();
            if r.result == LedgerResult::Passed {
                (*runs, *reported) = (0, false);
                continue;
            }
            *runs += 1;
            if *runs >= self.stuck_after && !*reported {
                *reported = true;
                out.push(Line::Stuck {
                    id: id.clone(),
                    runs: *runs,
                });
            }
        }
        out
    }

    /// A line for each task that was unchecked last poll and is checked now.
    fn task_lines(&mut self, tasks: &[authoring::Task], report: bool) -> Vec<Line> {
        let total = tasks.len();
        let newly =
            |t: &authoring::Task| t.done && self.tasks.get(task_number(&t.text)) == Some(&false);
        // Count up per line, so two tasks checked in one poll read 3/7 then 4/7.
        let before = tasks.iter().filter(|t| t.done && !newly(t)).count();
        let mut out = Vec::new();
        for (i, t) in tasks.iter().filter(|t| newly(t)).enumerate() {
            if report {
                out.push(Line::Task {
                    number: task_number(&t.text).to_string(),
                    checked: before + i + 1,
                    total,
                });
            }
        }
        self.tasks = tasks
            .iter()
            .map(|t| (task_number(&t.text).to_string(), t.done))
            .collect();
        out
    }
}

/// What the globs of a `Files:` line match. `*` stops at a `/`. A bad glob matches nothing: the
/// out-of-scope warning shows it, and `sj spec validate` reports it.
pub(super) fn files_matcher(globs: &[String]) -> Result<GlobSet> {
    let mut set = GlobSetBuilder::new();
    for g in globs {
        if let Ok(glob) = GlobBuilder::new(g).literal_separator(true).build() {
            set.add(glob);
        }
    }
    Ok(set.build()?)
}

/// `dir` relative to `root`, `/`-separated. Both are canonicalized first, so an absolute spec
/// root under a relative project root still gives a relative folder.
fn rel_canonical(dir: &Path, root: &Path) -> String {
    let canon = |p: &Path| std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
    let (dir, root) = (canon(dir), canon(root));
    dir.strip_prefix(&root)
        .unwrap_or(&dir)
        .to_string_lossy()
        .replace('\\', "/")
}

/// A file's content hash, or its size and mtime when it is over [`HASH_LIMIT`] or not a file.
fn fingerprint(path: &Path) -> Fingerprint {
    let Ok(meta) = std::fs::metadata(path) else {
        return Fingerprint::Missing;
    };
    if meta.is_file() && meta.len() <= HASH_LIMIT {
        if let Ok(bytes) = std::fs::read(path) {
            let mut h = DefaultHasher::new();
            h.write(&bytes);
            return Fingerprint::Hash(h.finish());
        }
    }
    Fingerprint::Meta(meta.len(), meta.modified().ok())
}
