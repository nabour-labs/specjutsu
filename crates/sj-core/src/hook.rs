//! What the agent hooks decide: the session-start bootstrap and the pre-edit check.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};

use crate::agent_loop::{classify_against_base, next, status};
use crate::authoring::{approval, blocks};
use crate::config::{self, Mode};
use crate::gate::{Change, Classifier};
use crate::git::Git;
use crate::ledger;
use crate::testscan::Unreadable;

/// Most bytes the session-start hook prints.
pub const BOOTSTRAP_LIMIT: usize = 1200;

/// Longest line kept when the bootstrap must shrink.
const LINE_LIMIT: usize = 200;

fn cut_line(line: &str, max: usize) -> String {
    if line.len() <= max {
        return line.to_string();
    }
    let mut end = max - '…'.len_utf8();
    while !line.is_char_boundary(end) {
        end -= 1;
    }
    format!("{}…", &line[..end])
}

/// Most characters the warning `additionalContext` holds.
pub const CONTEXT_LIMIT: usize = 10_000;

/// The PreToolUse JSON a warning is printed as: one object whose `additionalContext` is every
/// reason on its own `specjutsu: ` line. No `permissionDecision`, so the edit is allowed as usual.
pub fn warn_output(reasons: &[String]) -> String {
    let context = reasons
        .iter()
        .map(|r| format!("specjutsu: {r}"))
        .collect::<Vec<_>>()
        .join("\n");
    let context = if context.chars().count() > CONTEXT_LIMIT {
        let kept: String = context.chars().take(CONTEXT_LIMIT - 1).collect();
        format!("{kept}…")
    } else {
        context
    };
    serde_json::json!({
        "hookSpecificOutput": {
            "hookEventName": "PreToolUse",
            "additionalContext": context,
        }
    })
    .to_string()
}

fn join(lines: &[String]) -> String {
    lines.iter().map(|l| format!("{l}\n")).collect()
}

/// The session-start text: every open change's status and the active task, within
/// [`BOOTSTRAP_LIMIT`] bytes.
pub fn session_start(root: &Path) -> Result<String> {
    let config = config::load(root)?;
    let spec_root = root.join(&config.spec_root);
    let rows = status::status(root, &spec_root, None)?;
    if rows.is_empty() {
        return Ok("specjutsu: no open changes\n".to_string());
    }
    // (line, droppable): the per-state ID lines go first when space runs out.
    let mut lines: Vec<(String, bool)> = Vec::new();
    for r in &rows {
        for (i, l) in status::render(r).into_iter().enumerate() {
            let droppable = i > 0 && !l.starts_with("  next ") && l != "  all tasks done";
            lines.push((l, droppable));
        }
    }
    if let Some((c, t)) = next::pick(root, &spec_root, None)? {
        lines.push((format!("active {}: next {}", c.name, t.text), false));
        lines.push((
            "run `sj next` for its scenarios, files and test commands".to_string(),
            true,
        ));
    }
    let all: Vec<String> = lines.iter().map(|(l, _)| l.clone()).collect();
    if join(&all).len() <= BOOTSTRAP_LIMIT {
        return Ok(join(&all));
    }
    let kept: Vec<String> = lines
        .iter()
        .filter(|(_, d)| !d)
        .map(|(l, _)| cut_line(l, LINE_LIMIT))
        .collect();
    let mut text = join(&kept);
    if text.len() > BOOTSTRAP_LIMIT {
        let mut end = BOOTSTRAP_LIMIT - "…\n".len();
        while !text.is_char_boundary(end) {
            end -= 1;
        }
        text = format!("{}…\n", &text[..end]);
    }
    Ok(text)
}

/// What the pre-edit hook does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Decision {
    Allow,
    /// Advisory mode: allowed, with these reasons.
    Warn(Vec<String>),
    /// Guided and strict modes: blocked, with these reasons.
    Block(Vec<String>),
}

/// `path` made absolute and resolved through symlinks, as far as it exists.
fn resolve(path: &Path) -> PathBuf {
    let mut existing = path.to_path_buf();
    let mut rest: Vec<std::ffi::OsString> = Vec::new();
    while !existing.exists() {
        match (existing.file_name(), existing.parent()) {
            (Some(name), Some(parent)) => {
                rest.push(name.to_os_string());
                existing = parent.to_path_buf();
            }
            _ => return path.to_path_buf(),
        }
    }
    let mut out = existing.canonicalize().unwrap_or(existing);
    for name in rest.into_iter().rev() {
        out.push(name);
    }
    out
}

/// The nearest folder at or above `path`'s folder with a `.git` entry: a folder for a main
/// checkout, a file for a linked worktree.
fn work_tree_of(path: &Path) -> Option<PathBuf> {
    work_tree_at(path.parent()?)
}

/// The nearest folder at or above `dir` with a `.git` entry.
fn work_tree_at(dir: &Path) -> Option<PathBuf> {
    dir.ancestors()
        .find(|d| d.join(".git").exists())
        .map(Path::to_path_buf)
}

/// Where the edit check's trace lives, under a git directory (ADAPT-062).
const EDITS_FILE: &str = "specjutsu/edits";

/// The git directory of the work tree `tree`: its `.git` folder, or for a linked worktree
/// the folder its `.git` file names in a `gitdir: <path>` line, relative to `tree` when not
/// absolute (ADAPT-063). Read rather than asked of git, so an edit spawns no process.
fn git_dir_of(tree: &Path) -> Option<PathBuf> {
    let dot_git = tree.join(".git");
    if dot_git.is_dir() {
        return Some(dot_git);
    }
    let text = std::fs::read_to_string(&dot_git).ok()?;
    let target = text.lines().find_map(|l| l.strip_prefix("gitdir:"))?.trim();
    let dir = tree.join(target);
    dir.is_dir().then_some(dir)
}

/// Append `target`'s path, relative to `tree`, the git work tree that holds it, as one line
/// to that tree's `<git-dir>/specjutsu/edits`. The trace is best effort: the caller ignores
/// a failure, which must not change the decision.
fn record_edit(tree: &Path, target: &Path) -> std::io::Result<()> {
    use std::io::Write;
    let Some(git_dir) = git_dir_of(tree) else {
        return Ok(());
    };
    let Ok(rel) = target.strip_prefix(tree) else {
        return Ok(());
    };
    let file = git_dir.join(EDITS_FILE);
    std::fs::create_dir_all(file.parent().expect("EDITS_FILE has a folder"))?;
    let mut out = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&file)?;
    // One write per line: with O_APPEND, hooks running at once never split a line.
    let line = format!("{}\n", rel.to_string_lossy().replace('\\', "/"));
    out.write_all(line.as_bytes())
}

/// Changed implementation files the edit hook never checked (LOOP-073, LOOP-074).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Unchecked {
    /// The work tree has no trace at all.
    NeverRun,
    /// The changed files the trace doesn't hold, sorted.
    Files(Vec<String>),
}

/// The source files changed since the merge-base `mb` that the edit trace of `root`'s work
/// tree misses, when an agent's pre-edit hook is installed: `None` with no hook installed,
/// nothing missed, or git or the trace unreadable. A deleted file is never missed, as no hook
/// sees a deletion (LOOP-078).
pub fn unchecked_edits(root: &Path, mb: &str, classifier: &Classifier) -> Option<Unchecked> {
    // Reading the adapters' settings is cheaper than asking git for the changed files.
    if !hook_installed(root) {
        return None;
    }
    let mut changed: Vec<String> = Git::new(root)
        .changed_files(mb)
        .ok()?
        .into_iter()
        .filter(|f| classifier.is_impl(f) && root.join(f).exists())
        .collect();
    if changed.is_empty() {
        return None;
    }
    let abs = resolve(&std::path::absolute(root).ok()?);
    let tree = work_tree_at(&abs)?;
    let trace = match std::fs::read_to_string(git_dir_of(&tree)?.join(EDITS_FILE)) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Some(Unchecked::NeverRun),
        Err(_) => return None,
    };
    // The trace holds paths relative to the work tree; `changed` are relative to `root`.
    let prefix = abs
        .strip_prefix(&tree)
        .ok()?
        .to_string_lossy()
        .replace('\\', "/");
    let prefix = if prefix.is_empty() {
        prefix
    } else {
        format!("{prefix}/")
    };
    let seen: BTreeSet<&str> = trace
        .lines()
        .filter_map(|l| l.strip_prefix(prefix.as_str()))
        .collect();
    changed.retain(|f| !seen.contains(f.as_str()));
    changed.sort();
    (!changed.is_empty()).then_some(Unchecked::Files(changed))
}

/// Whether any agent's pre-edit hook is installed in `root` (an `sj doctor` line `<agent>: hook`).
fn hook_installed(root: &Path) -> bool {
    sj_adapters::enforcement::levels(root)
        .iter()
        .any(|(_, level)| *level == "hook")
}

/// The classifier for `root`: package sources are a declaration only when the project file
/// exists (GATE-035).
fn classifier(root: &Path, config: &config::Config, spec_root: &str) -> Result<Classifier> {
    if root.join(config::FILE).is_file() {
        Classifier::new(config, spec_root)
    } else {
        Ok(Classifier::builtin(spec_root))
    }
}

/// The single `notice:` line `sj status` and `sj next` print for `u`: the count and at most
/// three paths (LOOP-075, LOOP-076).
pub fn render_unchecked(u: &Unchecked) -> String {
    match u {
        Unchecked::NeverRun => "notice: the edit hook has never run in this work tree".to_string(),
        Unchecked::Files(files) => {
            let mut shown = files.iter().take(3).cloned().collect::<Vec<_>>().join(", ");
            if files.len() > 3 {
                shown.push_str(", …");
            }
            let noun = if files.len() == 1 { "file" } else { "files" };
            format!(
                "notice: {} source {noun} changed without the edit hook ({shown})",
                files.len()
            )
        }
    }
}

/// [`render_unchecked`] for `root`, with its specs in `spec_root`, against the merge-base of
/// the default branch (or `base`) and `HEAD`; `None` when no pre-edit hook is installed, there
/// is nothing to notice, or it cannot be worked out.
pub fn unchecked_notice(root: &Path, spec_root: &Path, base: Option<&str>) -> Option<String> {
    if !hook_installed(root) {
        return None;
    }
    let base = crate::agent_loop::default_base(root, base)?;
    let mb = Git::new(root).merge_base(&base, "HEAD").ok()?;
    let config = config::load(root).ok()?;
    let spec_root = spec_root
        .strip_prefix(root)
        .unwrap_or(spec_root)
        .to_string_lossy()
        .replace('\\', "/");
    let classifier = classifier(root, &config, &spec_root).ok()?;
    unchecked_edits(root, &mb, &classifier).map(|u| render_unchecked(&u))
}

/// Decide on a Claude Code `PreToolUse` payload (the JSON on the hook's stdin).
pub fn pre_edit(root: &Path, payload: &str) -> Result<Decision> {
    let v: serde_json::Value =
        serde_json::from_str(payload).context("the hook input is not JSON")?;
    let input = &v["tool_input"];
    let Some(target) = input["file_path"]
        .as_str()
        .or_else(|| input["notebook_path"].as_str())
    else {
        return Ok(Decision::Allow);
    };
    decide(root, target)
}

/// The pre-edit decision for one target path, absolute or relative to `root`, with no
/// agent-specific input or output. Every agent's hook protocol ends here.
///
/// The decision uses the git work tree that holds the target, so an edit in a linked
/// worktree is judged by that worktree's config, active task and ledger, wherever it sits
/// relative to `root`. A target in no work tree, or in the work tree that holds `root`, is
/// judged by `root`.
pub fn decide(root: &Path, target: &str) -> Result<Decision> {
    decide_with(root, target, true, None, &mut Branches::default())
}

/// Each project's own changes, worked out once for the checks that share it.
#[derive(Debug, Default)]
pub struct Branches(BTreeMap<PathBuf, Option<next::Branch>>);

/// [`decide`] without appending `target` to the edit trace (ADAPT-062): for checks that are
/// not an agent's edit, such as the git pre-commit hook, so the "changed without the edit
/// hook" notice still counts the file.
pub fn decide_untraced(root: &Path, target: &str, branches: &mut Branches) -> Result<Decision> {
    decide_with(root, target, false, None, branches)
}

/// [`decide_untraced`] for a commit that names its scenarios: `ids` need the red run, in
/// place of the active task's (ADAPT-089, ADAPT-090), and each must be a scenario (ADAPT-094).
/// IDs with a prefix no scenario uses, such as `UTF-8`, name no scenarios: the active task's
/// are judged (ADAPT-093). When the shared specs can't be read, such IDs may be shared ones, so
/// they need a red run too, beside the active task's (LOOP-241).
pub fn decide_named(
    root: &Path,
    target: &str,
    ids: &[String],
    branches: &mut Branches,
) -> Result<Decision> {
    decide_with(root, target, false, Some(ids), branches)
}

/// The scenario IDs a `feat(…):` or `fix(…):` commit message names, when its whole scope is a
/// comma-separated list of IDs or ranges; `None` for any other message. The subject is the
/// first line that is neither blank nor a comment, without its autosquash prefixes.
pub fn message_ids(message: &str) -> Option<Vec<String>> {
    let mut rest = message
        .lines()
        .find(|l| !l.trim().is_empty() && !l.starts_with('#'))?;
    while let Some(stripped) = ["fixup! ", "squash! ", "amend! "]
        .iter()
        .find_map(|p| rest.strip_prefix(p))
    {
        rest = stripped;
    }
    let rest = rest
        .strip_prefix("feat(")
        .or_else(|| rest.strip_prefix("fix("))?;
    let (scope, rest) = rest.split_once(')')?;
    if !rest.strip_prefix('!').unwrap_or(rest).starts_with(':') {
        return None;
    }
    let whole = regex::Regex::new(r"^[A-Z][A-Z0-9]*-[0-9]+(?:\.\.(?:[A-Z][A-Z0-9]*-)?[0-9]+)?$")
        .expect("valid regex");
    let mut ids = Vec::new();
    for part in scope.split(',').map(str::trim) {
        let found = blocks::task_ids(part);
        if !whole.is_match(part) || found.is_empty() {
            return None;
        }
        ids.extend(found);
    }
    Some(ids)
}

/// The warning for an edit to `rel`, a delta spec under `<spec_root>/changes/<change>/specs/`
/// of an open change that has an approval file and needs one (ADAPT-122). Only that change's
/// proposal and approval file are read.
fn approved_delta(root: &Path, spec_root: &str, rel: &str) -> Option<String> {
    let spec_root = spec_root.trim_end_matches('/');
    let changes = match spec_root {
        "" | "." => "changes/".to_string(),
        s => format!("{}/changes/", s.trim_start_matches("./")),
    };
    let (name, rest) = rel.strip_prefix(&changes)?.split_once('/')?;
    if name == "archive" || !rest.starts_with("specs/") {
        return None;
    }
    let dir = root.join(spec_root).join("changes").join(name);
    if !dir.join(approval::FILE).is_file() {
        return None;
    }
    if approval::skipped(&dir).unwrap_or(false) {
        return None;
    }
    Some(format!(
        "{name} is approved; changing its scenarios needs the user's approval again \
         (sj spec approve {name})"
    ))
}

fn decide_with(
    root: &Path,
    target: &str,
    trace: bool,
    named: Option<&[String]>,
    branches: &mut Branches,
) -> Result<Decision> {
    let given = resolve(&std::path::absolute(root).unwrap_or_else(|_| root.to_path_buf()));
    let target = Path::new(target);
    let target = resolve(&if target.is_absolute() {
        target.to_path_buf()
    } else {
        given.join(target)
    });
    // A work tree at or above the given root is the given project itself (it may sit in a
    // subfolder of its repository); any other one is a separate checkout, such as a worktree.
    let tree = work_tree_of(&target);
    let root_abs = match &tree {
        Some(tree) if !given.starts_with(tree) => tree.clone(),
        _ => given,
    };
    let root = root_abs.as_path();
    let config = config::load(root)?;
    let Ok(rel) = target.strip_prefix(&root_abs).map(Path::to_path_buf) else {
        return Ok(Decision::Allow);
    };
    let rel = rel.to_string_lossy().replace('\\', "/");
    if let Some(reason) = approved_delta(root, &config.spec_root, &rel) {
        return Ok(Decision::Warn(vec![reason]));
    }
    let classifier = classifier(root, &config, &config.spec_root)?;
    if !classifier.is_impl(&rel) {
        return Ok(Decision::Allow);
    }
    if let Some(tree) = tree.as_ref().filter(|_| trace) {
        let _ = record_edit(tree, &target);
    }

    let spec_root = root.join(&config.spec_root);
    // Shared specs that can't be loaded must not open the edit: the local scenarios answer, and
    // the error joins the reasons.
    let load = || -> Result<_> {
        Ok(
            match crate::spec::load_with_shared(root, &spec_root, &config) {
                Ok(loaded) => (loaded.scenarios(), None),
                Err(e) => (
                    crate::spec::load_scenarios(&spec_root)?,
                    Some(format!("{e:#}")),
                ),
            },
        )
    };
    let mut loaded = None;
    let mut unknown: Vec<String> = Vec::new();
    let mut named = named;
    // Whether the active task is judged along with the named IDs.
    let mut with_active = false;
    if let Some(ids) = named {
        let (scenarios, unloaded) = loaded.insert(load()?);
        let known: BTreeSet<&str> = scenarios.iter().filter_map(|s| s.id.as_deref()).collect();
        let prefix = |id: &str| id.rsplit_once('-').map(|(p, _)| p.to_string());
        let prefixes: BTreeSet<_> = known.iter().map(|id| prefix(id)).collect();
        if ids.iter().all(|id| prefixes.contains(&prefix(id))) {
            unknown = ids
                .iter()
                .filter(|id| !known.contains(id.as_str()))
                .cloned()
                .collect();
        } else if unloaded.is_some() {
            // The unknown prefix may be a shared one, so the named IDs still need a red run.
            with_active = true;
        } else {
            named = None;
        }
    }
    let mut ids: Vec<String> = Vec::new();
    let mut add = |id: String| {
        if !unknown.contains(&id) && !ids.contains(&id) {
            ids.push(id);
        }
    };
    named.into_iter().flatten().cloned().for_each(&mut add);
    let mut active = None;
    // The active task's IDs and what a refusal for one of them says of its change, when it names
    // it.
    let mut wanted_by: Option<(Vec<String>, String)> = None;
    if named.is_none() || with_active {
        let not_gated = match next::gate(&spec_root, &rel, || {
            branches
                .0
                .entry(root.to_path_buf())
                .or_insert_with(|| next::Branch::of(root, &spec_root))
                .as_ref()
        })? {
            next::Gate::Change(change, task, several) => {
                let task_ids = blocks::task_ids(&task.text);
                if several {
                    wanted_by = Some((task_ids.clone(), format!(", for change {}", change.name)));
                }
                active = Some(change);
                task_ids.into_iter().for_each(&mut add);
                None
            }
            next::Gate::Claimed(change, task) => {
                let task_ids = blocks::task_ids(&task.text);
                // Named even when it is the only one open: the branch never touched it.
                let of_change = format!(
                    ", for change {}, whose Files: line covers this file; other work needs its \
                     own change (sj spec new)",
                    change.name
                );
                wanted_by = Some((task_ids.clone(), of_change));
                active = Some(change);
                task_ids.into_iter().for_each(&mut add);
                None
            }
            next::Gate::NotOfBranch => Some(
                "no active task gates this edit: no change of this branch has an open task; \
                 run `sj next <change>` for another's",
            ),
            next::Gate::NoTask => {
                Some("no active task gates this edit; run `sj next` to see the task")
            }
        };
        if let Some(warning) = not_gated.filter(|_| named.is_none()) {
            return Ok(Decision::Warn(vec![warning.to_string()]));
        }
    }
    if ids.is_empty() && unknown.is_empty() {
        return Ok(Decision::Allow);
    }
    let red: BTreeSet<String> = ledger::load(root)?
        .records
        .into_iter()
        .filter(|r| r.result.is_red())
        .flat_map(|r| r.ids)
        .collect();
    // A `[keep]` scenario passes on base, so it never has a red run (ADAPT-043).
    let (scenarios, unloaded) = match loaded {
        Some(loaded) => loaded,
        None => load()?,
    };
    let keep = crate::spec::marked_ids(&scenarios, |s| s.keep);
    let mut missing: Vec<&String> = ids
        .iter()
        .filter(|id| !red.contains(*id) && !keep.contains(*id))
        .collect();
    // Nor does a scenario classified as unchanged or implemented against the merge-base
    // (ADAPT-048), as `sj task done` judges it: a waiting one is added or modified, taken on or
    // not (ADAPT-138). Worked out only when needed; when it fails, every scenario still needs a
    // red run, and a test file that can't be read is one of the reasons (ADAPT-132).
    let mut unreadable = None;
    if !missing.is_empty() {
        match classify_against_base(root, &spec_root) {
            Ok((Some(changes), _)) => missing.retain(|id| {
                !matches!(
                    changes.get(id.as_str()),
                    Some(Change::Unchanged | Change::Implemented)
                )
            }),
            Ok((None, _)) => {}
            Err(e) => unreadable = e.is::<Unreadable>().then(|| format!("{e:#}")),
        }
    }
    let mut reasons: Vec<String> = unknown
        .iter()
        .map(|id| format!("no scenario {id}"))
        .chain(unreadable)
        .chain(missing.iter().map(|id| {
            let change = match &wanted_by {
                Some((ids, of_change)) if ids.contains(id) => of_change.as_str(),
                _ => "",
            };
            format!("write a failing test for {id} first (sj test {id}){change}")
        }))
        .collect();
    if !reasons.is_empty() {
        reasons.extend(unloaded);
    }
    // With every red run in place, the active change's specs must still match its approval
    // (ADAPT-123); an unreadable approval counts as changed (ADAPT-124). Only that change is
    // read.
    if let (true, Some(change)) = (reasons.is_empty(), &active) {
        if let Some(differences) = approval::state(change)?.differences() {
            reasons.push(format!(
                "specs changed since approval: {differences}; ask the user, then sj spec approve {}",
                change.name
            ));
        }
    }
    Ok(match (reasons.is_empty(), config.mode) {
        (true, _) => Decision::Allow,
        (false, Mode::Advisory) => Decision::Warn(reasons),
        (false, _) => Decision::Block(reasons),
    })
}

#[cfg(test)]
mod tests {
    use super::{render_unchecked, Unchecked};

    fn files(n: usize) -> Unchecked {
        Unchecked::Files((0..n).map(|i| format!("src/{i}.rs")).collect())
    }

    #[test]
    fn render_unchecked_names_one_file_in_the_singular() {
        assert_eq!(
            render_unchecked(&files(1)),
            "notice: 1 source file changed without the edit hook (src/0.rs)"
        );
    }

    #[test]
    fn render_unchecked_lists_three_files_without_an_ellipsis() {
        assert_eq!(
            render_unchecked(&files(3)),
            "notice: 3 source files changed without the edit hook (src/0.rs, src/1.rs, src/2.rs)"
        );
    }

    #[test]
    fn render_unchecked_cuts_four_files_to_three_and_an_ellipsis() {
        assert_eq!(
            render_unchecked(&files(4)),
            "notice: 4 source files changed without the edit hook \
             (src/0.rs, src/1.rs, src/2.rs, …)"
        );
    }

    #[test]
    fn render_unchecked_says_when_the_hook_has_never_run() {
        assert_eq!(
            render_unchecked(&Unchecked::NeverRun),
            "notice: the edit hook has never run in this work tree"
        );
    }
}
