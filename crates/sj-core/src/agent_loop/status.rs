//! `sj status`: where each open change stands.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Component, Path, PathBuf};

use anyhow::Result;
use serde::Serialize;

use super::{targets, watch, Evidence, Ledger};
use crate::authoring::{self, approval, archive, Change};
use crate::git::Git;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Scenarios {
    pub proven: Vec<String>,
    pub green_unproven: Vec<String>,
    pub red: Vec<String>,
    pub untested: Vec<String>,
}

impl Scenarios {
    pub fn total(&self) -> usize {
        self.proven.len() + self.green_unproven.len() + self.red.len() + self.untested.len()
    }

    /// (state, IDs) in display order.
    pub fn by_state(&self) -> [(Evidence, &Vec<String>); 4] {
        [
            (Evidence::Proven, &self.proven),
            (Evidence::GreenUnproven, &self.green_unproven),
            (Evidence::Red, &self.red),
            (Evidence::Untested, &self.untested),
        ]
    }
}

/// One change's status.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Status {
    pub name: String,
    pub tasks_done: usize,
    pub tasks_total: usize,
    pub scenarios: Scenarios,
    /// The first unchecked task's text.
    pub next: Option<String>,
    /// How the change's deltas stand against its approval (LOOP-211); in the JSON as
    /// `approved`, `unapproved`, `changed` or `skipped`.
    #[serde(serialize_with = "approval_word")]
    pub approval: approval::State,
}

/// The JSON word for an approval state: an unreadable approval counts as `changed`.
fn approval_word<S: serde::Serializer>(s: &approval::State, ser: S) -> Result<S::Ok, S::Error> {
    ser.serialize_str(match s {
        approval::State::Skipped => "skipped",
        approval::State::Approved => "approved",
        approval::State::Unapproved => "unapproved",
        approval::State::Changed { .. } | approval::State::Unreadable { .. } => "changed",
    })
}

/// The `  approval: …` line, or `None` when the change is approved or needs no approval.
fn render_approval(s: &approval::State) -> Option<String> {
    match s {
        approval::State::Unapproved => Some("  approval: unapproved".to_string()),
        _ => s
            .differences()
            .map(|d| format!("  approval: changed ({d})")),
    }
}

pub fn status_of(change: &Change, ledger: &Ledger) -> Result<Status> {
    let tasks = authoring::tasks(&change.dir.join("tasks.md"))?;
    let mut scenarios = Scenarios::default();
    for id in targets(change)? {
        let bucket = match ledger.evidence(&id) {
            Evidence::Proven => &mut scenarios.proven,
            Evidence::GreenUnproven => &mut scenarios.green_unproven,
            Evidence::Red => &mut scenarios.red,
            Evidence::Untested => &mut scenarios.untested,
        };
        bucket.push(id);
    }
    Ok(Status {
        name: change.name.clone(),
        tasks_done: tasks.iter().filter(|t| t.done).count(),
        tasks_total: tasks.len(),
        scenarios,
        next: tasks.iter().find(|t| !t.done).map(|t| t.text.clone()),
        approval: approval::state(change)?,
    })
}

/// Status of the named change, or of every open change in name order.
pub fn status(root: &Path, spec_root: &Path, change: Option<&str>) -> Result<Vec<Status>> {
    status_of_changes(root, &changes(spec_root, change)?)
}

/// The named change, or every open change in name order: what `status` reports on.
pub fn changes(spec_root: &Path, change: Option<&str>) -> Result<Vec<Change>> {
    Ok(match change {
        Some(name) => vec![authoring::find_change(spec_root, name)?],
        None => authoring::open_changes(spec_root)?,
    })
}

/// Status of each of `changes`, in order.
pub fn status_of_changes(root: &Path, changes: &[Change]) -> Result<Vec<Status>> {
    let ledger = Ledger::load(root)?;
    changes.iter().map(|c| status_of(c, &ledger)).collect()
}

/// One git worktree's open changes, read from its own spec root and ledger.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct WorktreeStatus {
    /// The worktree's folder relative to the one the command runs in (`.` for that one).
    pub path: String,
    /// The checked-out branch; `None` when detached.
    pub branch: Option<String>,
    /// Whether this is the worktree the command runs in.
    pub current: bool,
    /// Whether git still lists the worktree but its folder is gone (LOOP-181).
    pub missing: bool,
    pub changes: Vec<Status>,
    /// Each open change's name and the `Files:` globs of all its task groups, in change
    /// order; what [`overlaps`] compares. Not part of the JSON.
    #[serde(skip)]
    pub files: Vec<(String, Vec<String>)>,
    /// The name of each open change, and of each change archived on the branch, and the
    /// requirements its delta edits in place, as (capability, name); compared like `files`.
    /// Not part of the JSON.
    #[serde(skip)]
    pub edits: Vec<(String, Vec<(String, String)>)>,
    /// The change the worktree works on and the files its branch changed, sorted, without those
    /// an open change's own `Files:` globs match; empty when they can't be told. Not part of the
    /// JSON.
    #[serde(skip)]
    pub changed: Vec<(String, Vec<String>)>,
    /// Why `changed` can't be told though there is a base; what [`not_compared`] lists. Not part
    /// of the JSON.
    #[serde(skip)]
    pub not_compared: Option<String>,
}

/// Changed files that could not be compared, and why (LOOP-224).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct NotCompared {
    /// The worktree's path as in [`WorktreeStatus`]; `None` for every worktree, when there is no
    /// base (LOOP-217).
    pub path: Option<String>,
    pub reason: String,
}

/// Two changes in different worktrees that may collide, and where.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct Overlap {
    /// The two changes, in name order.
    pub changes: [String; 2],
    #[serde(flatten)]
    pub on: OverlapOn,
}

/// What two changes overlap on.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum OverlapOn {
    /// Their `Files:` globs: the overlapping glob of each, in the order of the changes
    /// (LOOP-183).
    Files { globs: [String; 2] },
    /// A requirement both edit in place (LOOP-214).
    Requirement {
        capability: String,
        requirement: String,
    },
    /// Files one changed without listing them, which the other lists or changed too, sorted
    /// (LOOP-215).
    Changed { paths: Vec<String> },
}

/// The `[overlap] shared` files on which two changes in different worktrees meet (LOOP-218).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Shared {
    /// The two changes, in name order.
    pub changes: [String; 2],
    /// Sorted, each once; a listed glob where neither change names a path.
    pub paths: Vec<String>,
}

/// For each pair of changes, in name order, the paths they meet on.
type PathsByPair = BTreeMap<[String; 2], BTreeSet<String>>;

/// Whether a `Files:` glob has a `*`, `?` or `[`; without one it is a path.
fn has_wildcard(glob: &str) -> bool {
    glob.contains(['*', '?', '['])
}

/// What to name a pair of overlapping `Files:` globs by when it is shared: when one is a path
/// that `matcher`, built from `listed`, matches, or is written exactly as a `listed` glob. That
/// is the side that is a path, or the listed glob when neither is (LOOP-218).
fn shared_entry<'a>(
    globs: [&'a String; 2],
    listed: &[String],
    matcher: &globset::GlobSet,
) -> Option<&'a String> {
    let is_path = |g: &&String| !has_wildcard(g);
    let matched = globs
        .into_iter()
        .find(|g| is_path(g) && matcher.is_match(g));
    matched.or_else(|| {
        let exact = globs.into_iter().find(|g| listed.contains(g))?;
        Some(globs.into_iter().find(is_path).unwrap_or(exact))
    })
}

/// Whether two `Files:` globs may match the same path: the part of one before its first
/// `*`, `?` or `[` is a prefix of the other's, or the reverse (LOOP-183).
pub fn globs_overlap(a: &str, b: &str) -> bool {
    let literal = |g: &str| -> String { g.chars().take_while(|c| !"*?[".contains(*c)).collect() };
    let (a, b) = (literal(a), literal(b));
    a.starts_with(&b) || b.starts_with(&a)
}

/// Every overlap between different changes of different worktrees: the `Files:` glob
/// pairs in worktree order, then the requirements both edit, sorted and each once per pair of
/// changes, then the unlisted changed files, one per pair of changes. Changes in the same
/// worktree are never compared, nor a change with itself in another checkout (a stacked
/// branch). Each overlap names its changes in name order.
///
/// Glob pairs and changed files that meet on the `shared` globs are left out and returned
/// apart, one entry per pair of changes, sorted. A requirement is never shared.
pub fn overlaps(
    worktrees: &[WorktreeStatus],
    shared: &[String],
) -> Result<(Vec<Overlap>, Vec<Shared>)> {
    let matcher = watch::files_matcher(shared)?;
    let mut apart = PathsByPair::new();
    let mut out = Vec::new();
    for ((cx, gx), (cy, gy)) in pairs(worktrees, |w| &w.files) {
        for a in gx {
            for b in gy.iter().filter(|b| globs_overlap(a, b)) {
                let mut sides = [(cx, a), (cy, b)];
                sides.sort_by_key(|(change, _)| *change);
                let changes = sides.map(|(change, _)| change.clone());
                if let Some(entry) = shared_entry(sides.map(|(_, glob)| glob), shared, &matcher) {
                    apart.entry(changes).or_default().insert(entry.clone());
                    continue;
                }
                out.push(Overlap {
                    changes,
                    on: OverlapOn::Files {
                        globs: sides.map(|(_, glob)| glob.clone()),
                    },
                });
            }
        }
    }
    let mut requirements = BTreeSet::new();
    for ((cx, ex), (cy, ey)) in pairs(worktrees, |w| &w.edits) {
        let mut changes = [cx, cy];
        changes.sort();
        for (capability, requirement) in ex.iter().filter(|e| ey.contains(e)) {
            requirements.insert(Overlap {
                changes: changes.map(String::clone),
                on: OverlapOn::Requirement {
                    capability: capability.clone(),
                    requirement: requirement.clone(),
                },
            });
        }
    }
    let mut requirements: Vec<Overlap> = requirements.into_iter().collect();
    // By the line's text, where `auth-x:` comes before `auth:` (LOOP-219).
    requirements.sort_by_cached_key(|o| (o.changes.clone(), render_overlap(o)));
    out.extend(requirements);
    for (changes, paths) in changed_overlaps(worktrees)? {
        let (common, paths): (Vec<String>, Vec<String>) =
            paths.into_iter().partition(|p| matcher.is_match(p));
        if !common.is_empty() {
            apart.entry(changes.clone()).or_default().extend(common);
        }
        if !paths.is_empty() {
            out.push(Overlap {
                changes,
                on: OverlapOn::Changed { paths },
            });
        }
    }
    let apart = apart
        .into_iter()
        .map(|(changes, paths)| Shared {
            changes,
            paths: paths.into_iter().collect(),
        })
        .collect();
    Ok((out, apart))
}

/// What [`overlaps`] finds for a planned feature, whose `globs` act as the `Files:` of a change in
/// a worktree of its own: each overlap once, with `planned` first in its pair (LOOP-220).
pub fn planned_overlaps(
    worktrees: &[WorktreeStatus],
    globs: &[String],
    shared: &[String],
) -> Result<(Vec<Overlap>, Vec<Shared>)> {
    // Compared under an empty name: it sorts first, and no change can have it, while one can be
    // called `planned`.
    let mut all = vec![WorktreeStatus {
        files: vec![(String::new(), globs.to_vec())],
        ..WorktreeStatus::default()
    }];
    all.extend_from_slice(worktrees);
    let (found, mut apart) = overlaps(&all, shared)?;
    let name_planned = |changes: &mut [String; 2]| {
        let is_planned = changes[0].is_empty();
        if is_planned {
            changes[0] = "planned".to_string();
        }
        is_planned
    };
    let mut out: Vec<Overlap> = Vec::new();
    for mut o in found {
        if name_planned(&mut o.changes) && !out.contains(&o) {
            out.push(o);
        }
    }
    apart.retain_mut(|s| name_planned(&mut s.changes));
    Ok((out, apart))
}

/// For each pair of changes in different worktrees, the files one changed without listing them
/// that a `Files:` glob of the other matches, or that the other changed without listing too.
fn changed_overlaps(worktrees: &[WorktreeStatus]) -> Result<PathsByPair> {
    let mut out = PathsByPair::new();
    let mut add = |a: &String, b: &String, path: &String| {
        let mut changes = [a.clone(), b.clone()];
        changes.sort();
        out.entry(changes).or_default().insert(path.clone());
    };
    for (i, x) in worktrees.iter().enumerate() {
        for (a, paths) in &x.changed {
            // Both orders of each two worktrees: either side's files may meet the other's globs.
            for (_, y) in worktrees.iter().enumerate().filter(|(j, _)| *j != i) {
                for (b, globs) in y.files.iter().filter(|(b, _)| b != a) {
                    let listed = watch::files_matcher(globs)?;
                    for p in paths.iter().filter(|p| listed.is_match(p)) {
                        add(a, b, p);
                    }
                }
                for (b, theirs) in y.changed.iter().filter(|(b, _)| b != a) {
                    for p in paths.iter().filter(|p| theirs.contains(p)) {
                        add(a, b, p);
                    }
                }
            }
        }
    }
    Ok(out)
}

/// A change's name and what one worktree lists for it.
type Listed<T> = (String, Vec<T>);

/// Each two different changes of different worktrees, in worktree order, with what `items`
/// lists for them.
fn pairs<T>(
    worktrees: &[WorktreeStatus],
    items: impl Fn(&WorktreeStatus) -> &Vec<Listed<T>>,
) -> Vec<(&Listed<T>, &Listed<T>)> {
    let mut out = Vec::new();
    for (i, x) in worktrees.iter().enumerate() {
        for y in &worktrees[i + 1..] {
            for a in items(x) {
                out.extend(items(y).iter().filter(|b| b.0 != a.0).map(|b| (a, b)));
            }
        }
    }
    out
}

/// Names of the open changes with no `Files:` line in any task group, each once even when
/// open in several worktrees, in worktree order (LOOP-184): their reach is unknown, so
/// [`overlaps`] cannot check them.
pub fn without_files(worktrees: &[WorktreeStatus]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for (name, globs) in worktrees.iter().flat_map(|w| &w.files) {
        if globs.is_empty() && !out.contains(name) {
            out.push(name.clone());
        }
    }
    out
}

/// The `worktrees` whose changed files could not be compared with `base`, in worktree order; one
/// entry without a path when there is no base to compare any of them with.
pub fn not_compared(worktrees: &[WorktreeStatus], base: Option<&str>) -> Vec<NotCompared> {
    if base.is_none() {
        return vec![NotCompared {
            path: None,
            reason: "no base".to_string(),
        }];
    }
    worktrees
        .iter()
        .filter_map(|w| {
            Some(NotCompared {
                path: Some(w.path.clone()),
                reason: w.not_compared.clone()?,
            })
        })
        .collect()
}

/// `changed files not compared: <reason>`, or `changed files not compared in <path>: <reason>`.
pub fn render_not_compared(n: &NotCompared) -> String {
    match &n.path {
        Some(path) => format!("changed files not compared in {path}: {}", n.reason),
        None => format!("changed files not compared: {}", n.reason),
    }
}

/// Most paths named on one `changed` line before ` +<n> more`.
const MAX_PATHS: usize = 3;

/// `overlap <change> <change>: ` and `<glob> ~ <glob>`, `requirement <capability>: <name>` or
/// `changed <path>, <path>`.
pub fn render_overlap(o: &Overlap) -> String {
    let on = match &o.on {
        OverlapOn::Files { globs: [a, b] } => format!("{a} ~ {b}"),
        OverlapOn::Requirement {
            capability,
            requirement,
        } => format!("requirement {capability}: {requirement}"),
        OverlapOn::Changed { paths } => {
            let shown = paths[..paths.len().min(MAX_PATHS)].join(", ");
            match paths.len().saturating_sub(MAX_PATHS) {
                0 => format!("changed {shown}"),
                more => format!("changed {shown} +{more} more"),
            }
        }
    };
    format!("overlap {} {}: {on}", o.changes[0], o.changes[1])
}

/// `shared <change> <change>: <path>, <path>`.
pub fn render_shared(s: &Shared) -> String {
    let [a, b] = &s.changes;
    format!("shared {a} {b}: {}", s.paths.join(", "))
}

/// Every worktree of `root`'s repository, the main one first, each with the status of its
/// open changes (LOOP-180). Each worktree is read at the project's folder in it (`root`'s
/// prefix in the repository), with its own config and ledger; `spec_root`, when given,
/// overrides each one's configured spec root. The work of each branch is told from `base`.
pub fn worktrees(
    root: &Path,
    spec_root: Option<&Path>,
    base: Option<&str>,
) -> Result<Vec<WorktreeStatus>> {
    let here = root.canonicalize()?;
    let git = Git::new(&here);
    let prefix = git.prefix()?;
    git.worktrees()?
        .into_iter()
        .map(|w| {
            let project = w.path.join(&prefix);
            let project = canonical(&project);
            if !w.path.exists() {
                return Ok(WorktreeStatus {
                    path: relative(&project, &here),
                    branch: w.branch,
                    current: false,
                    missing: true,
                    changes: Vec::new(),
                    files: Vec::new(),
                    edits: Vec::new(),
                    changed: Vec::new(),
                    not_compared: None,
                });
            }
            let spec_root = match spec_root {
                Some(s) => s.to_path_buf(),
                None => crate::config::load(&project)?.spec_root.into(),
            };
            // An absolute spec root in this project stands for the same folder in each worktree.
            let spec_root = match canonical(&spec_root).strip_prefix(&here) {
                Ok(inside) if spec_root.is_absolute() => project.join(inside),
                _ => project.join(spec_root),
            };
            let open = changes(&spec_root, None)?;
            let files: Vec<Listed<String>> = open
                .iter()
                .map(|c| {
                    let groups = authoring::task_groups(&c.dir.join("tasks.md"))?;
                    // A glob repeated across task groups counts once, first-seen order.
                    let mut globs: Vec<String> = Vec::new();
                    for g in groups.into_iter().flat_map(|g| g.files) {
                        if !globs.contains(&g) {
                            globs.push(g);
                        }
                    }
                    Ok((c.name.clone(), globs))
                })
                .collect::<Result<_>>()?;
            let work = match base {
                Some(base) => branch_work(&project, &spec_root, base, &files)?,
                None => BranchWork::default(),
            };
            let edits = open
                .iter()
                .chain(&work.archived)
                .map(|c| Ok((c.name.clone(), archive::edited_by(c)?)))
                .collect::<Result<_>>()?;
            Ok(WorktreeStatus {
                path: relative(&project, &here),
                branch: w.branch,
                current: project == here,
                missing: false,
                changes: status_of_changes(&project, &open)?,
                files,
                edits,
                changed: work.changed.into_iter().collect(),
                not_compared: work.not_compared,
            })
        })
        .collect()
}

/// What a worktree's branch did since its merge-base with the base.
#[derive(Default)]
struct BranchWork {
    /// The changes it archived, in folder order.
    archived: Vec<Change>,
    /// The change it works on and the files outside the spec root that differ, without those the
    /// change's own globs match while it is open.
    changed: Option<Listed<String>>,
    /// Why `changed` can't be told: there is no merge-base, or it works on several changes.
    not_compared: Option<String>,
}

/// The work of the branch of the worktree at `project`, whose open changes list `files`. The
/// change it works on is the one whose open folder differs or that the branch archived.
fn branch_work(
    project: &Path,
    spec_root: &Path,
    base: &str,
    files: &[Listed<String>],
) -> Result<BranchWork> {
    let mut work = BranchWork::default();
    let git = Git::new(project);
    // A bare repository is listed as a worktree but has no files.
    if !git.is_repo() {
        return Ok(work);
    }
    let Ok(merge_base) = git.merge_base(base, "HEAD") else {
        work.not_compared = Some(format!("no merge-base with {base}"));
        return Ok(work);
    };
    let differing = git.changed_files(&merge_base)?;
    let spec_root = canonical(spec_root);
    let Ok(specs) = spec_root.strip_prefix(project) else {
        return Ok(work);
    };
    let (in_specs, mut paths): (Vec<String>, Vec<String>) = differing
        .into_iter()
        .partition(|p| Path::new(p).starts_with(specs));
    let open_folder = specs.join("changes");
    let archive_folder = open_folder.join("archive");
    let mut archived = folders_in(&archive_folder, &in_specs);
    if !archived.is_empty() {
        // One the merge-base has was only edited here (LOOP-216).
        let before = folders_in(&archive_folder, &git.ls_tree(&merge_base)?);
        archived.retain(|f| !before.contains(f));
    }
    work.archived = archived
        .into_iter()
        .map(|folder| Change {
            name: authoring::show::split_archived(&folder)
                .map_or(folder.as_str(), |(_, name)| name)
                .to_string(),
            dir: project.join(&archive_folder).join(&folder),
        })
        .collect();

    let mut works_on = folders_in(&open_folder, &in_specs);
    works_on.remove("archive");
    works_on.extend(work.archived.iter().map(|c| c.name.clone()));
    if works_on.len() > 1 {
        let names: Vec<String> = works_on.into_iter().collect();
        work.not_compared = Some(format!("it works on {}", names.join(", ")));
        return Ok(work);
    }
    let Some(name) = works_on.pop_first() else {
        return Ok(work);
    };
    if let Some((_, globs)) = files.iter().find(|(open, _)| *open == name) {
        let listed = watch::files_matcher(globs)?;
        paths.retain(|p| !listed.is_match(p));
    } else if work.archived.is_empty() {
        // The branch only deleted the change's folder.
        return Ok(work);
    }
    work.changed = Some((name, paths));
    Ok(work)
}

/// The folders right under `parent` that hold any of `paths`.
fn folders_in(parent: &Path, paths: &[String]) -> BTreeSet<String> {
    paths
        .iter()
        .filter_map(|p| {
            let mut parts = Path::new(p).strip_prefix(parent).ok()?.components();
            let name = parts.next()?.as_os_str().to_string_lossy().into_owned();
            // A file right under `parent` is in no folder of it.
            parts.next().map(|_| name)
        })
        .collect()
}

/// `path` canonicalized; for a folder that is gone, its nearest existing ancestor
/// canonicalized with the rest joined back on, so it compares with canonical paths (on Windows
/// `canonicalize` gives `\\?\C:\…` while git gives `C:/…`) (LOOP-181).
fn canonical(path: &Path) -> PathBuf {
    let mut rest = Vec::new();
    let mut cur = path;
    loop {
        if let Ok(c) = cur.canonicalize() {
            return rest
                .iter()
                .rev()
                .fold(c, |acc: PathBuf, part| acc.join(part));
        }
        match (cur.parent(), cur.file_name()) {
            (Some(parent), Some(name)) => {
                rest.push(name.to_os_string());
                cur = parent;
            }
            _ => return path.to_path_buf(),
        }
    }
}

/// `path` relative to `base`, `/`-separated, climbing with `..` where needed; both absolute.
pub(crate) fn relative(path: &Path, base: &Path) -> String {
    let p: Vec<Component> = path.components().collect();
    let b: Vec<Component> = base.components().collect();
    let common = p.iter().zip(&b).take_while(|(x, y)| x == y).count();
    let mut parts: Vec<String> = vec!["..".to_string(); b.len() - common];
    parts.extend(
        p[common..]
            .iter()
            .map(|c| c.as_os_str().to_string_lossy().into_owned()),
    );
    if parts.is_empty() {
        ".".to_string()
    } else {
        parts.join("/")
    }
}

/// The text for one worktree: a `<path> (<branch>)` header, then its changes indented.
pub fn render_worktree(w: &WorktreeStatus) -> Vec<String> {
    let mut head = match &w.branch {
        Some(b) => format!("{} ({b})", w.path),
        None => format!("{} (detached)", w.path),
    };
    if w.current {
        head.push_str("  current");
    }
    let mut out = vec![head];
    if w.missing {
        out.push("  missing (git worktree prune removes it)".to_string());
    } else if w.changes.is_empty() {
        out.push("  no open changes".to_string());
    }
    for s in &w.changes {
        out.extend(render(s).into_iter().map(|l| format!("  {l}")));
    }
    out
}

/// IDs of the scenarios marked `[assumed]` in the capability specs and open changes, sorted
/// (LOOP-057). Project-wide, whichever change is asked about.
pub fn assumed(spec_root: &Path) -> Result<Vec<String>> {
    let scenarios = crate::spec::load_scenarios(spec_root)?;
    Ok(crate::spec::assumed_ids(&scenarios).into_iter().collect())
}

/// `assumed: <N> (<ID>, …)`, or `None` when nothing is assumed (LOOP-057).
pub fn render_assumed(ids: &[String]) -> Option<String> {
    (!ids.is_empty()).then(|| format!("assumed: {} ({})", ids.len(), ids.join(", ")))
}

/// Most IDs listed on one line before `… +<n>`.
pub const MAX_IDS: usize = 8;

/// The compact text for one change: at most six lines.
pub fn render(s: &Status) -> Vec<String> {
    let counts: Vec<String> = s
        .scenarios
        .by_state()
        .iter()
        .filter(|(_, ids)| !ids.is_empty())
        .map(|(e, ids)| format!("{} {}", ids.len(), e.as_str()))
        .collect();
    let total = s.scenarios.total();
    let noun = if total == 1 { "scenario" } else { "scenarios" };
    let mut head = format!(
        "{}  {}/{} tasks  {total} {noun}",
        s.name, s.tasks_done, s.tasks_total
    );
    if !counts.is_empty() {
        head.push_str(&format!(": {}", counts.join(", ")));
    }
    let mut out = vec![head];
    for (e, ids) in s.scenarios.by_state() {
        if e == Evidence::Proven || ids.is_empty() {
            continue;
        }
        let mut line = format!(
            "  {} {}",
            e.as_str(),
            ids.iter()
                .take(MAX_IDS)
                .cloned()
                .collect::<Vec<_>>()
                .join(", ")
        );
        if ids.len() > MAX_IDS {
            line.push_str(&format!(" … +{}", ids.len() - MAX_IDS));
        }
        out.push(line);
    }
    out.extend(render_approval(&s.approval));
    out.push(match &s.next {
        Some(t) => format!("  next {t}"),
        None => "  all tasks done".to_string(),
    });
    out
}
