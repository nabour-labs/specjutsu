//! `sj spec`: create, list, validate, check and archive spec changes.

pub mod approval;
pub mod archive;
pub mod blocks;
pub mod check;
pub mod infer;
pub mod show;
pub mod validate;

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use anyhow::{bail, Context, Result};
use regex::Regex;
use serde::Serialize;

/// An open change folder: `<spec_root>/changes/<name>/`, not under `archive/`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    pub name: String,
    pub dir: PathBuf,
}

/// Open changes in name order.
pub fn open_changes(spec_root: &Path) -> Result<Vec<Change>> {
    let dir = spec_root.join("changes");
    if !dir.is_dir() {
        return Ok(Vec::new());
    }
    let mut out: Vec<Change> = std::fs::read_dir(&dir)
        .with_context(|| format!("cannot read {}", dir.display()))?
        .filter_map(|e| e.ok())
        .filter(|e| e.path().is_dir() && e.file_name() != "archive")
        .map(|e| Change {
            name: e.file_name().to_string_lossy().into_owned(),
            dir: e.path(),
        })
        .collect();
    out.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(out)
}

/// The open change named `name`, or an error naming it.
pub fn find_change(spec_root: &Path, name: &str) -> Result<Change> {
    let dir = spec_root.join("changes").join(name);
    if name == "archive" || !dir.is_dir() {
        bail!(
            "no open change `{name}` in {}",
            spec_root.join("changes").display()
        );
    }
    Ok(Change {
        name: name.to_string(),
        dir,
    })
}

/// The newest folder `changes/archive/<YYYY-MM-DD>-<name>/`, newest by the date prefix, then by
/// folder name (SPEC-117).
pub fn find_archived_change(spec_root: &Path, name: &str) -> Result<Option<Change>> {
    let dir = spec_root.join("changes").join("archive");
    if !dir.is_dir() {
        return Ok(None);
    }
    let mut folders: Vec<String> = std::fs::read_dir(&dir)
        .with_context(|| format!("cannot read {}", dir.display()))?
        .filter_map(|e| e.ok())
        .filter(|e| e.path().is_dir())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|f| {
            f.get(..11).is_some_and(|date| {
                date.ends_with('-')
                    && chrono::NaiveDate::parse_from_str(&date[..10], "%Y-%m-%d").is_ok()
            }) && f.get(11..) == Some(name)
        })
        .collect();
    folders.sort();
    Ok(folders.pop().map(|f| Change {
        name: name.to_string(),
        dir: dir.join(f),
    }))
}

/// Every `spec.md` under `dir`, sorted, recursively.
pub fn spec_files(dir: &Path) -> Result<Vec<PathBuf>> {
    fn walk(dir: &Path, out: &mut Vec<PathBuf>) -> Result<()> {
        if !dir.is_dir() {
            return Ok(());
        }
        let mut entries: Vec<PathBuf> = std::fs::read_dir(dir)
            .with_context(|| format!("cannot read {}", dir.display()))?
            .filter_map(|e| e.ok().map(|e| e.path()))
            .collect();
        entries.sort();
        for p in entries {
            if p.is_dir() {
                walk(&p, out)?;
            } else if p.file_name().is_some_and(|n| n == "spec.md") {
                out.push(p);
            }
        }
        Ok(())
    }
    let mut out = Vec::new();
    walk(dir, &mut out)?;
    Ok(out)
}

pub(crate) fn read(file: &Path) -> Result<String> {
    std::fs::read_to_string(file)
        .map(|t| blocks::normalize(&t))
        .with_context(|| format!("cannot read {}", file.display()))
}

/// One `- [ ]` / `- [x]` line of `tasks.md`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Task {
    pub done: bool,
    pub text: String,
    pub line: usize,
}

/// Task lines outside fenced code. A missing file has no tasks.
pub fn tasks(file: &Path) -> Result<Vec<Task>> {
    if !file.is_file() {
        return Ok(Vec::new());
    }
    Ok(tasks_in(&read(file)?))
}

/// Task lines of `text` outside fenced code.
pub fn tasks_in(text: &str) -> Vec<Task> {
    static R: OnceLock<Regex> = OnceLock::new();
    let re = R.get_or_init(|| Regex::new(r"^\s*[-*] \[( |x|X)\]\s+(.*?)\s*$").unwrap());
    let lines: Vec<&str> = text.split('\n').collect();
    let mask = blocks::fence_mask(&lines);
    lines
        .iter()
        .enumerate()
        .filter(|(i, _)| !mask[*i])
        .filter_map(|(i, l)| {
            re.captures(l).map(|c| Task {
                done: &c[1] != " ",
                text: c[2].to_string(),
                line: i + 1,
            })
        })
        .collect()
}

/// A change is finished when it has at least one task and every task is checked. The one
/// definition `sj spec archive --all-done`, the gate and `sj verify` share.
pub fn is_finished(tasks: &[Task]) -> bool {
    !tasks.is_empty() && tasks.iter().all(|t| t.done)
}

/// `unarchived <change> (<done>/<total> tasks done)`: the report line for a finished change that
/// is still open.
pub fn unarchived_message(change: &str, tasks: &[Task]) -> String {
    let done = tasks.iter().filter(|t| t.done).count();
    format!("unarchived {change} ({done}/{} tasks done)", tasks.len())
}

/// How to fix [`unarchived_message`]. A project that still uses the OpenSpec CLI (`openspec_cli`)
/// is told its archive command first.
pub fn unarchived_hint(change: &str, openspec_cli: bool) -> String {
    let run = if openspec_cli {
        format!("openspec archive {change} (or sj spec archive {change})")
    } else {
        format!("sj spec archive {change}")
    };
    format!("once the final review approves, run {run}")
}

/// What is wrong with a `Files:` line in `tasks.md`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FilesProblem {
    /// It names no globs.
    Empty,
    /// It is not the first non-blank line under a `## ` group heading.
    Misplaced,
}

/// A `## ` group of `tasks.md` and the globs of its `Files:` line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskGroup {
    /// The heading text after `## `.
    pub heading: String,
    /// 1-based line of the heading.
    pub line: usize,
    /// The `Files:` globs, split on commas and trimmed; empty without a `Files:` line.
    pub files: Vec<String>,
}

/// What [`scan_groups`] finds in `tasks.md`.
#[derive(Default)]
struct GroupScan {
    groups: Vec<TaskGroup>,
    problems: Vec<(usize, FilesProblem)>,
}

/// The one scan of `tasks.md` for groups and `Files:` lines: a `Files:` line counts only when
/// it is the first non-blank line after a `## ` heading. Fenced code and HTML comments are
/// skipped.
fn scan_groups(file: &Path) -> Result<GroupScan> {
    let mut scan = GroupScan::default();
    if !file.is_file() {
        return Ok(scan);
    }
    let text = read(file)?;
    let lines: Vec<&str> = text.split('\n').collect();
    let mask = blocks::fence_and_comment_mask(&lines);
    let mut directly = false;
    for (i, l) in lines.iter().enumerate().filter(|(i, _)| !mask[*i]) {
        if let Some(heading) = l.strip_prefix("## ") {
            scan.groups.push(TaskGroup {
                heading: heading.trim().to_string(),
                line: i + 1,
                files: Vec::new(),
            });
            directly = true;
            continue;
        }
        if l.trim().is_empty() {
            continue;
        }
        if let Some(rest) = l.trim().strip_prefix("Files:") {
            let globs: Vec<String> = rest
                .split(',')
                .map(str::trim)
                .filter(|g| !g.is_empty())
                .map(String::from)
                .collect();
            if !directly {
                scan.problems.push((i + 1, FilesProblem::Misplaced));
            } else if globs.is_empty() {
                scan.problems.push((i + 1, FilesProblem::Empty));
            } else if let Some(g) = scan.groups.last_mut() {
                g.files = globs;
            }
        }
        directly = false;
    }
    Ok(scan)
}

/// The `Files:` lines of `tasks.md` that are misplaced or name no globs, as (1-based line,
/// problem) in line order. Fenced code and HTML comments are skipped. A missing file has none.
pub fn files_problems(file: &Path) -> Result<Vec<(usize, FilesProblem)>> {
    Ok(scan_groups(file)?.problems)
}

/// The `## ` groups of `tasks.md` in file order. A missing file has none.
pub fn task_groups(file: &Path) -> Result<Vec<TaskGroup>> {
    Ok(scan_groups(file)?.groups)
}

/// The group `task` sits in: the last group heading above it.
pub fn group_of<'a>(groups: &'a [TaskGroup], task: &Task) -> Option<&'a TaskGroup> {
    groups.iter().rev().find(|g| g.line < task.line)
}

/// Whether a change name is kebab-case: lowercase letters and digits joined by single hyphens.
pub fn is_kebab(name: &str) -> bool {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| Regex::new(r"^[a-z0-9]+(-[a-z0-9]+)*$").unwrap())
        .is_match(name)
}

const PROPOSAL: &str = "## Why

<!-- The problem or opportunity, and why now. One or two paragraphs. -->

## What Changes

<!-- One bullet per change. Mark breaking changes with **BREAKING**. -->

## Capabilities

### New Capabilities

<!-- Each new capability gets specs/<capability>/spec.md in this change. -->

### Modified Capabilities

<!-- Existing capabilities whose requirements change. -->

## Impact

<!-- Code, APIs, dependencies and systems affected. -->
";

/// The proposal for `sj spec new --bug` (SPEC-040). A change is a bug change when its
/// proposal has a `Kind: bug` line.
pub(crate) const BUG_PROPOSAL: &str = "## Why

<!-- The bug, who hits it and how. One paragraph. -->

Kind: bug

## Current Behaviour

<!-- What happens now, with concrete inputs. Each case becomes a scenario that reproduces
the bug: its test fails on base. -->

## Expected Behaviour

<!-- What should happen instead, for the same inputs. -->

## Unchanged Behaviour

<!-- What must keep working next to the fix. Each case becomes a `[keep]` scenario: its
test must pass on base and at head. -->

## Impact

<!-- Code, APIs, dependencies and systems affected. -->
";

/// Whether a proposal marks its change as a bug fix: a line `Kind: bug`.
pub fn is_bug_proposal(text: &str) -> bool {
    text.lines().any(|l| {
        l.trim()
            .strip_prefix("Kind:")
            .is_some_and(|k| k.trim().eq_ignore_ascii_case("bug"))
    })
}

const DESIGN: &str = "## Context

<!-- Background and the current state. -->

## Goals / Non-Goals

**Goals:**

**Non-Goals:**

## Decisions

<!-- Each decision with the alternatives considered. -->

## Risks / Trade-offs

<!-- [Risk] -> Mitigation -->
";

const TASKS: &str = "# Tasks

<!--
One checkbox line per task, grouped under numbered headings. Each task names the scenario
IDs it covers in parentheses, for example (AUTH-005) or (AUTH-005..007). A task that covers
no scenario says why: (no-scenario: docs). A group may have a `Files:` line of
comma-separated globs directly under its heading; `sj watch` flags edits outside them.
-->
";

const SPEC: &str = "## ADDED Requirements

### Requirement: <name>
The system SHALL <behaviour>.

#### Scenario: <PREFIX-NNN> <short name>
- **WHEN** <condition, with concrete values>
- **THEN** <observable result>
";

/// The template names, in artifact order.
pub const TEMPLATE_NAMES: [&str; 4] = ["proposal.md", "spec.md", "design.md", "tasks.md"];

fn built_in(name: &str) -> Option<&'static str> {
    match name {
        "proposal.md" => Some(PROPOSAL),
        "spec.md" => Some(SPEC),
        "design.md" => Some(DESIGN),
        "tasks.md" => Some(TASKS),
        _ => None,
    }
}

/// One template and where it resolves from (SPEC-034..036).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Template {
    pub name: String,
    /// `<spec_root>/templates/<name>` relative to the repository root, or `built-in:<name>`.
    pub path: String,
    /// `project` or `built-in`.
    pub source: &'static str,
}

/// Resolve `name`: `<spec_root>/templates/<name>` when it exists, otherwise the built-in.
pub fn template(root: &Path, spec_root: &Path, name: &str) -> Template {
    let file = spec_root.join("templates").join(name);
    if file.is_file() {
        Template {
            name: name.to_string(),
            path: file
                .strip_prefix(root)
                .unwrap_or(&file)
                .to_string_lossy()
                .replace('\\', "/"),
            source: "project",
        }
    } else {
        Template {
            name: name.to_string(),
            path: format!("built-in:{name}"),
            source: "built-in",
        }
    }
}

/// Every template, in artifact order.
pub fn templates(root: &Path, spec_root: &Path) -> Vec<Template> {
    TEMPLATE_NAMES
        .iter()
        .map(|n| template(root, spec_root, n))
        .collect()
}

/// The text of template `name`, from the project override when there is one.
pub fn template_text(spec_root: &Path, name: &str) -> Result<String> {
    let file = spec_root.join("templates").join(name);
    if file.is_file() {
        return std::fs::read_to_string(&file)
            .with_context(|| format!("cannot read {}", file.display()));
    }
    built_in(name)
        .map(str::to_string)
        .with_context(|| format!("no template `{name}`"))
}

/// `changes/<name>/` under `spec_root`, after checking `name` is kebab-case, not `archive`,
/// and not already a folder there.
pub fn check_new_change(spec_root: &Path, name: &str) -> Result<PathBuf> {
    if !is_kebab(name) {
        bail!("change name `{name}` must be kebab-case (lowercase letters, digits and hyphens)");
    }
    let dir = spec_root.join("changes").join(name);
    if name == "archive" || dir.exists() {
        bail!("change `{name}` already exists: {}", dir.display());
    }
    Ok(dir)
}

/// Create `changes/<name>/` with the templates and an empty `specs/` folder. With `bug`, the
/// proposal is the bug-fix scaffold instead of the proposal template. With `small`, the
/// proposal gets a `Size: small` line and there is no `design.md` (SPEC-103, SPEC-104).
pub fn new_change(spec_root: &Path, name: &str, bug: bool, small: bool) -> Result<PathBuf> {
    let dir = check_new_change(spec_root, name)?;
    std::fs::create_dir_all(dir.join("specs"))
        .with_context(|| format!("cannot create {}", dir.display()))?;
    for file in ["proposal.md", "design.md", "tasks.md"] {
        if small && file == "design.md" {
            continue;
        }
        let mut text = if bug && file == "proposal.md" {
            BUG_PROPOSAL.to_string()
        } else {
            template_text(spec_root, file)?
        };
        if small && file == "proposal.md" {
            text = mark_small(&text);
        }
        std::fs::write(dir.join(file), text)
            .with_context(|| format!("cannot write {}", dir.join(file).display()))?;
    }
    Ok(dir)
}

/// Whether a proposal marks its change as small, with the line `Size: small`.
pub(crate) fn is_small(text: &str) -> bool {
    text.lines().any(|l| l == "Size: small")
}

/// Whether `text` is a proposal exactly as `--small` scaffolds it, with or without `--bug`.
pub(crate) fn is_fresh_small(text: &str, template: &str) -> bool {
    text == mark_small(template) || text == mark_small(BUG_PROPOSAL)
}

/// Add the line `Size: small` at the end of the proposal's first section, unless it is there.
fn mark_small(text: &str) -> String {
    if is_small(text) {
        return text.to_string();
    }
    match text.find("\n## ") {
        Some(i) => format!("{}\nSize: small\n{}", &text[..=i], &text[i..]),
        None => format!("{}\n\nSize: small\n", text.trim_end()),
    }
}

/// One `sj spec list` row.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Listed {
    pub name: String,
    pub tasks_done: usize,
    pub tasks_total: usize,
    /// Scenarios in the change's ADDED and MODIFIED sections.
    pub scenarios: usize,
}

pub fn list(spec_root: &Path) -> Result<Vec<Listed>> {
    let mut out = Vec::new();
    for c in open_changes(spec_root)? {
        let t = tasks(&c.dir.join("tasks.md"))?;
        let mut scenarios = 0;
        for file in spec_files(&c.dir.join("specs"))? {
            let text = read(&file)?;
            let lines: Vec<&str> = text.split('\n').collect();
            let mask = blocks::fence_mask(&lines);
            let d = blocks::parse_delta(&text);
            for b in d.added.iter().chain(&d.modified) {
                scenarios += blocks::scenarios_in(&lines, &mask, b.lines.clone()).len();
            }
        }
        out.push(Listed {
            name: c.name,
            tasks_done: t.iter().filter(|t| t.done).count(),
            tasks_total: t.len(),
            scenarios,
        });
    }
    Ok(out)
}
