//! `sj usage`: token totals from coding-agent transcripts, per stage, model and task.
//!
//! A [`Source`] reads one agent's transcripts into [`Call`] records; selection and totals are pure
//! functions over those records.

pub mod claude;

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use anyhow::Result;

/// The four token counts of one API call, or a sum of them.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Tokens {
    pub input: u64,
    pub output: u64,
    pub cache_write: u64,
    pub cache_read: u64,
}

impl Tokens {
    pub fn total(&self) -> u64 {
        self.input + self.output + self.cache_write + self.cache_read
    }

    fn add(&mut self, o: &Tokens) {
        self.input += o.input;
        self.output += o.output;
        self.cache_write += o.cache_write;
        self.cache_read += o.cache_read;
    }
}

/// One API call, as a transcript records it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Call {
    pub session: String,
    pub branch: Option<String>,
    /// When the transcript recorded the call; `None` when its timestamp is missing or unreadable.
    pub time: Option<chrono::DateTime<chrono::FixedOffset>>,
    pub message_id: Option<String>,
    pub model: Option<String>,
    pub stage: String,
    /// The task number a subagent's brief or description names; `None` for the main conversation.
    pub task: Option<String>,
    pub tokens: Tokens,
}

/// The calls a source read, deduplicated, the sessions whose transcripts it read, how many lines
/// it could not read, and for each change name the branches whose sessions ran `sj` naming it.
#[derive(Debug, Default)]
pub struct Loaded {
    pub calls: Vec<Call>,
    pub sessions: BTreeSet<String>,
    pub skipped: usize,
    pub change_branches: BTreeMap<String, BTreeSet<String>>,
}

/// The branches that worked on `change`, without `main`, `master`, `HEAD` and the default branch
/// (`refs/remotes/origin/HEAD`'s target, when it resolves).
pub fn change_branches(loaded: &Loaded, root: &Path, change: &str) -> BTreeSet<String> {
    let default = crate::git::Git::new(root)
        .run(&[
            "symbolic-ref",
            "--quiet",
            "--short",
            "refs/remotes/origin/HEAD",
        ])
        .ok()
        .map(|b| {
            let b = b.trim();
            b.strip_prefix("origin/").unwrap_or(b).to_string()
        });
    loaded
        .change_branches
        .get(change)
        .into_iter()
        .flatten()
        .filter(|b| !["main", "master", "HEAD"].contains(&b.as_str()))
        .filter(|b| default.as_deref() != Some(b.as_str()))
        .cloned()
        .collect()
}

/// One coding agent's transcripts for a repository.
pub trait Source {
    fn load(&self, root: &Path) -> Result<Loaded>;
}

/// Calls and tokens summed over a group of calls.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Totals {
    pub calls: u64,
    pub tokens: Tokens,
}

impl Totals {
    fn add(&mut self, c: &Call) {
        self.calls += 1;
        self.tokens.add(&c.tokens);
    }
}

/// Which calls to count: those on one of `branches` or in one of `sessions`, at or after `since`.
#[derive(Debug, Clone, Default)]
pub struct Selection {
    pub branches: Vec<String>,
    pub sessions: Vec<String>,
    pub since: Option<chrono::DateTime<chrono::FixedOffset>>,
}

/// The calls `sel` selects. With `since`, a call with no readable time is left out.
pub fn select(calls: Vec<Call>, sel: &Selection) -> Vec<Call> {
    calls
        .into_iter()
        .filter(|c| {
            c.branch.as_ref().is_some_and(|b| sel.branches.contains(b))
                || sel.sessions.contains(&c.session)
        })
        .filter(|c| sel.since.map_or(true, |s| c.time.is_some_and(|t| t >= s)))
        .collect()
}

/// The branch `root`'s HEAD is on; an error when `root` is not in a git repository (or git
/// fails) or HEAD is detached.
pub fn current_branch(root: &Path) -> Result<String> {
    let git = crate::git::Git::new(root);
    if !git.is_repo() {
        anyhow::bail!(
            "{} is not in a git repository: pass --branch or --session",
            root.display()
        );
    }
    let out = git
        .run(&["symbolic-ref", "--quiet", "--short", "HEAD"])
        .map_err(|_| anyhow::anyhow!("HEAD is not on a branch: pass --branch or --session"))?;
    Ok(out.trim().to_string())
}

/// Totals of all calls.
pub fn total(calls: &[Call]) -> Totals {
    let mut t = Totals::default();
    calls.iter().for_each(|c| t.add(c));
    t
}

const STAGE_ORDER: [&str; 6] = [
    "main",
    "sj-tests",
    "sj-implement",
    "sj-single",
    "sj-review",
    "sj-finish",
];

/// Totals per stage: the known stages in workflow order, then the rest alphabetically.
pub fn by_stage(calls: &[Call]) -> Vec<(String, Totals)> {
    let mut groups: BTreeMap<String, Totals> = BTreeMap::new();
    for c in calls {
        groups.entry(c.stage.clone()).or_default().add(c);
    }
    let mut rows: Vec<(String, Totals)> = groups.into_iter().collect();
    rows.sort_by_key(|(s, _)| {
        (
            STAGE_ORDER
                .iter()
                .position(|k| k == s)
                .unwrap_or(STAGE_ORDER.len()),
            s.clone(),
        )
    });
    rows
}

/// Totals per model, alphabetically; a call with no model is `-`, last.
pub fn by_model(calls: &[Call]) -> Vec<(String, Totals)> {
    let mut groups: BTreeMap<String, Totals> = BTreeMap::new();
    for c in calls {
        groups
            .entry(c.model.clone().unwrap_or_else(|| "-".to_string()))
            .or_default()
            .add(c);
    }
    let mut rows: Vec<(String, Totals)> = groups.into_iter().collect();
    rows.sort_by_key(|(m, _)| (m == "-", m.clone()));
    rows
}

/// Totals per task, numerically by dotted part; calls with no task are `-`, last.
pub fn by_task(calls: &[Call]) -> Vec<(String, Totals)> {
    // Key: (no task, dotted parts, name), so `-` sorts last and tasks sort numerically.
    let mut groups: BTreeMap<(bool, Vec<u64>, String), Totals> = BTreeMap::new();
    for c in calls {
        let parts = c.task.iter().flat_map(|t| t.split('.'));
        let key = (
            c.task.is_none(),
            parts.map(|p| p.parse().unwrap_or(u64::MAX)).collect(),
            c.task.clone().unwrap_or_else(|| "-".to_string()),
        );
        groups.entry(key).or_default().add(c);
    }
    groups.into_iter().map(|((_, _, n), t)| (n, t)).collect()
}
