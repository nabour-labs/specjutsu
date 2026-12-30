//! Scenarios merged ahead of their code (GATE-246): which of them wait for it on the merge base,
//! and which of those the branch takes on.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use anyhow::Result;

use super::{classify, scanned, Change};
use crate::authoring::{self, blocks, Task};
use crate::git::Git;
use crate::spec::{self, base_spec_root, under_root};
use crate::testscan::{self, TestFn};
use crate::trace::Report;

/// A scenario waiting for its code on the merge base.
pub(super) struct Waiting {
    /// `Added` when the merge base's `specs/` lacks its ID, otherwise `Modified`.
    pub change: Change,
    /// The open changes it waits in.
    by: Vec<String>,
}

/// The waiting scenarios of the merge base: those an open change adds, or really modifies, with
/// an unchecked task naming them and no checked one. `specs` are the local spec root's files
/// there as (path, content), and `tasks` each open change's tasks there.
pub(super) fn on_base(
    base_root: &str,
    specs: &[(String, String)],
    tasks: &BTreeMap<String, Vec<Task>>,
) -> BTreeMap<String, Waiting> {
    let specs_dir = under_root(base_root, "specs/");
    let changes_dir = under_root(base_root, "changes/");
    let mut current = Vec::new();
    // Texts of current scenarios without an ID: gaining one is not a change (GATE-036).
    let mut unidentified = BTreeSet::new();
    for (path, content) in specs.iter().filter(|(p, _)| p.starts_with(&specs_dir)) {
        current.extend(spec::fingerprints(content));
        for (s, text) in spec::scenario_texts(Path::new(path), content) {
            if s.id.is_none() {
                unidentified.insert(text);
            }
        }
    }
    let mut out: BTreeMap<String, Waiting> = BTreeMap::new();
    for (name, tasks) in tasks {
        let dir = format!("{changes_dir}{name}/");
        let delta: Vec<_> = specs
            .iter()
            .filter(|(p, _)| p.starts_with(&dir))
            .flat_map(|(_, content)| spec::fingerprints(content))
            .collect();
        let (done, open): (Vec<&Task>, Vec<&Task>) = tasks.iter().partition(|t| t.done);
        let ids = |tasks: Vec<&Task>| -> BTreeSet<String> {
            tasks
                .iter()
                .flat_map(|t| blocks::task_ids(&t.text))
                .collect()
        };
        let (done, open) = (ids(done), ids(open));
        let changed = classify(&current, &delta);
        for f in &delta {
            let change = match changed.get(&f.id) {
                Some(Change::Added) if unidentified.contains(&f.text) => continue,
                Some(c @ (Change::Added | Change::Modified)) => *c,
                _ => continue,
            };
            if !open.contains(&f.id) || done.contains(&f.id) {
                continue;
            }
            let w = out.entry(f.id.clone()).or_insert_with(|| Waiting {
                change,
                by: Vec::new(),
            });
            w.by.push(name.clone());
        }
    }
    out
}

/// Each waiting scenario of the merge base `mb` that its change doesn't mark `[keep]`, with
/// the open changes it waits in: what a `Files:` line can claim an edit for (ADAPT-140). Read
/// from the local spec root `spec_root` (relative to `root`) as it is at `mb`.
pub(crate) fn claimable(
    root: &Path,
    spec_root: &str,
    mb: &str,
) -> Result<BTreeMap<String, Vec<String>>> {
    let tree = Git::checkout(root).tree(mb)?;
    let mut paths = tree.paths();
    let base_root = base_spec_root(&tree, spec_root, &paths)?;
    let changes_dir = under_root(&base_root, "changes/");
    // By path components, as `prepare` reads them.
    paths.sort_by_key(|p| PathBuf::from(p));
    let mut specs = Vec::new();
    let mut tasks = BTreeMap::new();
    for path in &paths {
        if spec::is_spec_path(path, &base_root) {
            specs.push((path.clone(), tree.show(path)?));
        } else if let Some((name, "tasks.md")) = path
            .strip_prefix(&changes_dir)
            .and_then(|p| p.split_once('/'))
        {
            if name != "archive" {
                tasks.insert(name.to_string(), authoring::tasks_in(&tree.show(path)?));
            }
        }
    }
    let mut waiting = on_base(&base_root, &specs, &tasks);
    for (id, w) in &mut waiting {
        w.by.retain(|name| {
            let dir = format!("{changes_dir}{name}/");
            !specs
                .iter()
                .filter(|(p, _)| p.starts_with(&dir))
                .flat_map(|(_, content)| spec::fingerprints(content))
                .any(|f| f.keep && f.id == *id)
        });
    }
    Ok(waiting.into_iter().map(|(id, w)| (id, w.by)).collect())
}

/// What the branch did at head, to tell which waiting scenarios it takes on.
pub(super) struct Head<'a> {
    pub root: &'a Path,
    pub spec_root: &'a Path,
    /// Folder names in `changes/archive/` on the merge base.
    pub base_archived: &'a BTreeSet<String>,
    pub report: &'a Report,
    pub tests: &'a [TestFn],
    /// The untouched-test keys of the tests linked to each ID on the merge base.
    pub base_mapped: &'a BTreeMap<String, BTreeSet<String>>,
}

impl Head<'_> {
    /// The IDs of `waiting` the branch takes on: a checked task of their change names them, it
    /// archived that change, or a test linked to them is new or edited.
    pub(super) fn taken_on(&self, waiting: &BTreeMap<String, Waiting>) -> Result<BTreeSet<String>> {
        let changes = self.spec_root.join("changes");
        let mut contents: BTreeMap<PathBuf, Option<String>> = BTreeMap::new();
        let mut out = BTreeSet::new();
        for (id, w) in waiting {
            for name in &w.by {
                let tasks = authoring::tasks(&changes.join(name).join("tasks.md"))?;
                let archived = authoring::find_archived_change(self.spec_root, name)?
                    .and_then(|c| Some(c.dir.file_name()?.to_string_lossy().into_owned()))
                    .is_some_and(|dir| !self.base_archived.contains(&dir));
                if archived
                    || tasks
                        .iter()
                        .any(|t| t.done && blocks::task_ids(&t.text).contains(id))
                {
                    out.insert(id.clone());
                }
            }
            for t in self.report.tests_for(id) {
                let Some(full) = scanned(self.tests, t) else {
                    continue;
                };
                if !contents.contains_key(&t.file) {
                    let rel = t.file.to_string_lossy().replace('\\', "/");
                    let content = testscan::read_test_file(self.root, &rel)?;
                    contents.insert(t.file.clone(), content);
                }
                let Some(content) = &contents[&t.file] else {
                    continue;
                };
                let key = crate::audit::untouched_key(full, content);
                if !self.base_mapped.get(id).is_some_and(|k| k.contains(&key)) {
                    out.insert(id.clone());
                }
            }
        }
        Ok(out)
    }
}
