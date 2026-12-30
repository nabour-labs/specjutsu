//! `sj next`: the context for the next task, and which open tasks can run in parallel.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use anyhow::Result;
use regex::Regex;
use serde::Serialize;
use sj_adapters::stages::Pairing;

use super::default_base;
use super::watch::files_matcher;
use crate::authoring::{self, approval, blocks, Change};
use crate::git::Git;
use crate::{spec, testscan, trace};

/// Most bytes `sj next` prints besides the scenario texts (LOOP-002).
pub const BUDGET: usize = 1600;

/// Room kept for the `  … <n> more` line when the file list is cut.
const MORE_LINE: usize = 24;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ScenarioText {
    pub id: String,
    /// The heading and its steps; `None` when no spec defines the ID.
    pub text: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Next {
    pub change: String,
    /// The `⚠ specs changed since approval: …` line when the deltas differ from the
    /// approval (LOOP-212). Printed by [`render`] only, never in a subagent's brief.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub approval_warning: Option<String>,
    pub task: String,
    /// The `Files:` globs of the task's group; empty when it has none.
    pub task_files: Vec<String>,
    pub scenarios: Vec<ScenarioText>,
    /// Changed since the merge-base, repository-relative; `None` without git or a base.
    pub files: Option<Vec<String>>,
    pub files_omitted: usize,
    /// `<spec_root>/principles.md`, repository-relative, when it exists.
    pub principles: Option<String>,
    pub commands: Vec<String>,
    /// `[review]` from the project file, for the `sj-apply` controller.
    pub review: ReviewSettings,
    /// `[apply] pairing` resolved for this task: `split` or `single`; `None` with no scenario.
    pub pairing: Option<&'static str>,
}

/// The pairing of a task naming `scenarios`: `auto` is `single` only for one scenario that can
/// be read and has no `FOR ALL` step.
fn resolve_pairing(setting: Pairing, scenarios: &[ScenarioText]) -> Option<&'static str> {
    if scenarios.is_empty() {
        return None;
    }
    let resolved = match (setting, scenarios) {
        (Pairing::Auto, [ScenarioText { text: Some(t), .. }])
            if !t
                .lines()
                .any(|l| crate::spec::step_keyword(l) == Some(crate::spec::Step::ForAll)) =>
        {
            Pairing::Single
        }
        (Pairing::Auto, _) => Pairing::Split,
        (p, _) => p,
    };
    Some(resolved.as_str())
}

/// The review settings `sj next` reports.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ReviewSettings {
    pub plan: bool,
    pub per_task: bool,
    #[serde(rename = "final")]
    pub final_review: bool,
    pub max_rounds: u32,
}

impl ReviewSettings {
    fn from(r: &sj_adapters::stages::Review) -> ReviewSettings {
        ReviewSettings {
            plan: r.plan,
            per_task: r.per_task,
            final_review: r.final_review,
            max_rounds: r.max_rounds,
        }
    }

    fn line(&self) -> String {
        sj_adapters::stages::Review {
            plan: self.plan,
            per_task: self.per_task,
            final_review: self.final_review,
            max_rounds: self.max_rounds,
        }
        .line()
    }
}

fn rel(path: &Path, root: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/")
}

/// The full text of scenario `id` in `text`: its heading up to the next heading, trailing blank
/// lines dropped, ending in one newline.
pub fn scenario_text(text: &str, id: &str) -> Option<String> {
    static HEAD: OnceLock<Regex> = OnceLock::new();
    let head = HEAD.get_or_init(|| {
        Regex::new(r"^####\s+Scenario:\s*([A-Z][A-Z0-9]*-[0-9]+)(?:\s|$)").unwrap()
    });
    let lines: Vec<&str> = text.split('\n').collect();
    let mask = blocks::fence_mask(&lines);
    let start = (0..lines.len())
        .find(|&i| !mask[i] && head.captures(lines[i]).is_some_and(|c| &c[1] == id))?;
    let mut end = start + 1;
    while end < lines.len() && (mask[end] || !lines[end].starts_with('#')) {
        end += 1;
    }
    while end > start + 1 && lines[end - 1].trim().is_empty() {
        end -= 1;
    }
    let mut out = lines[start..end].join("\n");
    out.push('\n');
    Some(out)
}

/// The text of `id` in the change's deltas, the local specs or an owned shared spec. Of the
/// shared copies the last wins, so a shared open change's does.
fn find_scenario(
    root: &Path,
    change: &Change,
    spec_root: &Path,
    id: &str,
) -> Result<Option<String>> {
    let mut files = authoring::spec_files(&change.dir.join("specs"))?;
    files.extend(authoring::spec_files(&spec_root.join("specs"))?);
    for f in files {
        if let Some(t) = scenario_text(&authoring::read(&f)?, id) {
            return Ok(Some(t));
        }
    }
    let config = crate::config::load(root)?;
    let shared = spec::load_shared(root, &config)?.shared;
    match shared.iter().rev().find(|s| s.id.as_deref() == Some(id)) {
        Some(s) => Ok(scenario_text(&authoring::read(&s.file)?, id)),
        None => Ok(None),
    }
}

/// Files changed since the merge-base of `base` and `HEAD`; `None` when that cannot be worked out.
fn changed_files(root: &Path, base: Option<&str>) -> Option<Vec<String>> {
    let base = default_base(root, base)?;
    let git = Git::new(root);
    let mb = git.merge_base(&base, "HEAD").ok()?;
    git.changed_files(&mb).ok()
}

/// What the branch has of its own under `<spec_root>/changes`.
#[derive(Debug)]
pub struct Branch {
    /// The change folders that differ from the merge-base of the default branch and `HEAD`.
    changes: BTreeSet<String>,
    /// Whether `HEAD` is that merge-base.
    at_base: bool,
    root: PathBuf,
    merge_base: String,
}

impl Branch {
    /// `None` without git or a merge-base.
    pub fn of(root: &Path, spec_root: &Path) -> Option<Branch> {
        let base = default_base(root, None)?;
        let git = Git::new(root);
        let mb = git.merge_base(&base, "HEAD").ok()?;
        // Without a git hook's `GIT_DIR`, which alone makes git take the folder it runs in for
        // the top of the work tree.
        let files = Git::checkout(&spec_root.join("changes"))
            .changed_files(&mb)
            .ok()?;
        Some(Branch {
            changes: files
                .iter()
                .filter_map(|f| f.split_once('/'))
                .map(|(name, _)| name.to_string())
                .collect(),
            at_base: git.resolve("HEAD").ok()? == mb,
            root: root.to_path_buf(),
            merge_base: mb,
        })
    }
}

/// Which open change's task gates an edit.
pub enum Gate {
    /// The change, its first open task, and whether other changes are open too.
    Change(Change, authoring::Task, bool),
    /// A branch with no change folder of its own, and the change and open task whose `Files:`
    /// line covers the file and names a scenario waiting for its code.
    Claimed(Change, authoring::Task),
    /// Open changes have open tasks, but none of them may gate on this branch.
    NotOfBranch,
    /// No open change has an open task.
    NoTask,
}

/// The open change that gates an edit to `file`, relative to the project root. `branch` is asked
/// only when a change has an open task. A branch with no change folder of its own is gated only by
/// a change that claims `file` ([`Gate::Claimed`]).
pub fn gate<'a>(
    spec_root: &Path,
    file: &str,
    branch: impl FnOnce() -> Option<&'a Branch>,
) -> Result<Gate> {
    let changes = authoring::open_changes(spec_root)?;
    let several = changes.len() > 1;
    let names: Vec<String> = changes.iter().map(|c| c.name.clone()).collect();
    // Each change with an open task, and its open tasks.
    let mut open = Vec::new();
    for change in changes {
        let mut tasks = authoring::tasks(&change.dir.join("tasks.md"))?;
        tasks.retain(|t| !t.done);
        if !tasks.is_empty() {
            open.push((change, tasks));
        }
    }
    if open.is_empty() {
        return Ok(Gate::NoTask);
    }
    let mut chosen = 0;
    if let Some(branch) = branch() {
        if branch.changes.is_empty() && !branch.at_base {
            return Ok(match claim(branch, spec_root, file, open)? {
                Some((change, task)) => Gate::Claimed(change, task),
                None => Gate::NotOfBranch,
            });
        }
        let own = |c: &Change| branch.changes.contains(&c.name);
        // With no change folder of its own that differs, `HEAD` at the merge-base leaves every
        // open change a candidate.
        let any_own = names.iter().any(|n| branch.changes.contains(n));
        if any_own || !branch.at_base {
            open.retain(|(c, _)| own(c));
        }
        if any_own {
            for (i, (change, tasks)) in open.iter().enumerate() {
                let groups = authoring::task_groups(&change.dir.join("tasks.md"))?;
                let mut globs = Vec::new();
                for task in tasks {
                    if let Some(group) = authoring::group_of(&groups, task) {
                        globs.extend(group.files.iter().cloned());
                    }
                }
                if files_matcher(&globs)?.is_match(file) {
                    chosen = i;
                    break;
                }
            }
        }
    }
    Ok(match open.into_iter().nth(chosen) {
        Some((change, mut tasks)) => Gate::Change(change, tasks.remove(0), several),
        None => Gate::NotOfBranch,
    })
}

/// The first task of `open`, in order, whose group's `Files:` line matches `file` and which
/// names a scenario of its change that waits for its code on the merge base. The waiting ones
/// are read only once a line matches.
fn claim(
    branch: &Branch,
    spec_root: &Path,
    file: &str,
    open: Vec<(Change, Vec<authoring::Task>)>,
) -> Result<Option<(Change, authoring::Task)>> {
    let mut waiting = None;
    for (change, tasks) in open {
        let groups = authoring::task_groups(&change.dir.join("tasks.md"))?;
        for task in tasks {
            let Some(group) = authoring::group_of(&groups, &task) else {
                continue;
            };
            if !files_matcher(&group.files)?.is_match(file) {
                continue;
            }
            let waiting = match &mut waiting {
                Some(w) => w,
                None => waiting.insert(crate::gate::claimable(
                    &branch.root,
                    &rel(spec_root, &branch.root),
                    &branch.merge_base,
                )?),
            };
            if blocks::task_ids(&task.text)
                .iter()
                .any(|id| waiting.get(id).is_some_and(|by| by.contains(&change.name)))
            {
                return Ok(Some((change, task)));
            }
        }
    }
    Ok(None)
}

/// The change to work on: the one named, or the first open change with an unchecked task,
/// taking the branch's own changes (see [`Branch`]) before the others.
pub fn pick(
    root: &Path,
    spec_root: &Path,
    change: Option<&str>,
) -> Result<Option<(Change, authoring::Task)>> {
    pick_task(root, spec_root, change, None)
}

/// Like [`pick`], but with `task` the open task numbered `task`; an error when there is none.
pub fn pick_task(
    root: &Path,
    spec_root: &Path,
    change: Option<&str>,
    task: Option<&str>,
) -> Result<Option<(Change, authoring::Task)>> {
    pick_task_in(root, spec_root, change, task, false)
}

/// Like [`pick_task`]; with `include_done` a named `task` may also be a done one.
fn pick_task_in(
    root: &Path,
    spec_root: &Path,
    change: Option<&str>,
    task: Option<&str>,
    include_done: bool,
) -> Result<Option<(Change, authoring::Task)>> {
    let candidates = match change {
        Some(name) => vec![authoring::find_change(spec_root, name)?],
        None => {
            let mut all = authoring::open_changes(spec_root)?;
            if let Some(branch) = Branch::of(root, spec_root) {
                // Stable, so each half stays in name order.
                all.sort_by_key(|c| !branch.changes.contains(&c.name));
            }
            all
        }
    };
    for c in candidates {
        let tasks = authoring::tasks(&c.dir.join("tasks.md"))?;
        if let Some(t) = tasks.into_iter().find(|t| {
            (include_done && task.is_some() || !t.done)
                && task.map_or(true, |n| super::task_number(&t.text) == n)
        }) {
            return Ok(Some((c, t)));
        }
    }
    match (task, change) {
        (Some(n), Some(name)) => anyhow::bail!("{name} has no open task {n}"),
        (Some(n), None) => anyhow::bail!("no open task {n}"),
        (None, _) => Ok(None),
    }
}

/// The next task's context, or `None` when no task is open.
pub fn next(
    root: &Path,
    spec_root: &Path,
    change: Option<&str>,
    base: Option<&str>,
) -> Result<Option<Next>> {
    next_task(root, spec_root, change, None, base)
}

/// Like [`next`], but with `task` the context of the open task numbered `task` (see
/// [`pick_task`]).
pub fn next_task(
    root: &Path,
    spec_root: &Path,
    change: Option<&str>,
    task: Option<&str>,
    base: Option<&str>,
) -> Result<Option<Next>> {
    next_task_in(root, spec_root, change, task, base, false)
}

/// Like [`next_task`]; with `include_done` the named `task` may be a done one (used by `--brief`).
pub fn next_task_in(
    root: &Path,
    spec_root: &Path,
    change: Option<&str>,
    task: Option<&str>,
    base: Option<&str>,
    include_done: bool,
) -> Result<Option<Next>> {
    let Some((c, task)) = pick_task_in(root, spec_root, change, task, include_done)? else {
        return Ok(None);
    };
    let mut ids: Vec<String> = Vec::new();
    for id in blocks::task_ids(&task.text) {
        if !ids.contains(&id) {
            ids.push(id);
        }
    }
    let mut scenarios = Vec::new();
    for id in &ids {
        scenarios.push(ScenarioText {
            id: id.clone(),
            text: find_scenario(root, &c, spec_root, id)?,
        });
    }
    let groups = authoring::task_groups(&c.dir.join("tasks.md"))?;
    let task_files = authoring::group_of(&groups, &task)
        .map(|g| g.files.clone())
        .unwrap_or_default();
    let principles = spec_root.join("principles.md");
    let stages = crate::config::load(root)?.stages;
    let mut review = ReviewSettings::from(&stages.review);
    // A one-task change's task review already reads the whole diff (LOOP-144).
    if review.per_task
        && !ids.is_empty()
        && !task.text.contains("(no-scenario:")
        && authoring::tasks(&c.dir.join("tasks.md"))?.len() == 1
    {
        review.final_review = false;
    }
    let mut n = Next {
        change: c.name.clone(),
        approval_warning: approval_warning(&c)?,
        task: task.text.clone(),
        task_files,
        pairing: (!task.text.contains("(no-scenario:"))
            .then(|| resolve_pairing(stages.pairing, &scenarios))
            .flatten(),
        scenarios,
        files: None,
        files_omitted: 0,
        principles: principles.is_file().then(|| rel(&principles, root)),
        commands: ids.iter().map(|id| format!("sj test {id}")).collect(),
        review,
    };
    if let Some(all) = changed_files(root, base) {
        n.files = Some(Vec::new());
        let fixed = render(&n).len() - scenario_bytes(&n);
        let mut room = BUDGET.saturating_sub(fixed);
        let mut kept = Vec::new();
        for (i, f) in all.iter().enumerate() {
            let line = f.len() + 3;
            let rest_needs = if i + 1 < all.len() { MORE_LINE } else { 0 };
            if line + rest_needs > room {
                break;
            }
            room -= line;
            kept.push(f.clone());
        }
        n.files_omitted = all.len() - kept.len();
        n.files = Some(kept);
    }
    Ok(Some(n))
}

fn scenario_bytes(n: &Next) -> usize {
    n.scenarios
        .iter()
        .filter_map(|s| s.text.as_ref())
        .map(String::len)
        .sum()
}

/// The compact text of [`next`].
pub fn render(n: &Next) -> String {
    render_with(n, true)
}

/// [`render`] for a subagent's brief: without the approval warning, the changed-files list
/// and the `review:` and `pairing:` lines, which are for the controller.
pub fn render_brief(n: &Next) -> String {
    render_with(n, false)
}

/// The warning line for change `c` when its deltas differ from its approval; an unreadable
/// approval counts as changed, as in `sj status`.
fn approval_warning(c: &Change) -> Result<Option<String>> {
    Ok(approval::state(c)?.differences().map(|differences| {
        format!(
            "⚠ specs changed since approval: {differences} (ask the user, then sj spec approve {})",
            c.name
        )
    }))
}

fn render_with(n: &Next, controller: bool) -> String {
    let mut out = String::new();
    // Controller only: a subagent cannot ask the user, so its brief never carries the line.
    if let Some(w) = n.approval_warning.as_ref().filter(|_| controller) {
        out.push_str(w);
        out.push('\n');
    }
    out.push_str(&format!("change {}\ntask {}\n", n.change, n.task));
    if !n.task_files.is_empty() {
        out.push_str(&format!("files: {}\n", n.task_files.join(", ")));
    }
    out.push('\n');
    for s in &n.scenarios {
        match &s.text {
            Some(t) => {
                out.push_str(t);
                out.push('\n');
            }
            None => out.push_str(&format!("missing {}\n\n", s.id)),
        }
    }
    if let Some(files) = n.files.as_ref().filter(|_| controller) {
        out.push_str("files\n");
        for f in files {
            out.push_str(&format!("  {f}\n"));
        }
        if n.files_omitted > 0 {
            out.push_str(&format!("  … {} more\n", n.files_omitted));
        }
    }
    if controller {
        out.push_str(&n.review.line());
        out.push('\n');
        if let Some(p) = n.pairing {
            out.push_str(&format!("pairing: {p}\n"));
        }
    }
    if let Some(p) = &n.principles {
        out.push_str(&format!("principles {p}\n"));
    }
    if !n.commands.is_empty() {
        out.push_str("run\n");
        for c in &n.commands {
            out.push_str(&format!("  {c}\n"));
        }
    }
    out
}

/// The change's unchecked `[P]` tasks in batches that share no test file, in task order.
pub fn parallel(root: &Path, spec_root: &Path, change: &str) -> Result<Vec<Vec<String>>> {
    let c = authoring::find_change(spec_root, change)?;
    let tasks: Vec<authoring::Task> = authoring::tasks(&c.dir.join("tasks.md"))?
        .into_iter()
        .filter(|t| !t.done && t.text.contains("[P]"))
        .collect();
    if tasks.is_empty() {
        return Ok(Vec::new());
    }
    let config = crate::config::load(root)?;
    let scenarios = spec::load_with_shared(root, spec_root, &config)?.scenarios();
    let scan = testscan::scan_project(root, &config)?;
    let report = trace::build_report(&scenarios, &scan.tests);
    let files_of = |text: &str| -> BTreeSet<PathBuf> {
        let ids = blocks::task_ids(text);
        report
            .mapped
            .iter()
            .filter(|m| ids.contains(&m.id))
            .flat_map(|m| m.tests.iter().map(|t| t.file.clone()))
            .collect()
    };
    let mut batches: Vec<(Vec<String>, BTreeSet<PathBuf>)> = Vec::new();
    for t in tasks {
        let files = files_of(&t.text);
        match batches
            .iter_mut()
            .find(|(_, used)| used.is_disjoint(&files))
        {
            Some((texts, used)) => {
                texts.push(t.text);
                used.extend(files);
            }
            None => batches.push((vec![t.text], files)),
        }
    }
    Ok(batches.into_iter().map(|(t, _)| t).collect())
}

/// The change `sj next --parallel` looks at: the one named, else the one [`pick`] takes.
pub fn parallel_change(
    root: &Path,
    spec_root: &Path,
    change: Option<&str>,
) -> Result<Option<String>> {
    if let Some(name) = change {
        return Ok(Some(authoring::find_change(spec_root, name)?.name));
    }
    Ok(pick(root, spec_root, None)?.map(|(c, _)| c.name))
}
