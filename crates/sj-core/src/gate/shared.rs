//! The base side of `[shared]`: the specs of the submodule commit the merge base records.

use std::path::{Path, PathBuf};

use anyhow::{bail, Context, Result};

use crate::git::{Git, Tree};
use crate::ids::place;
use crate::spec::{self, under_root, SharedSpecs};

/// What the merge base's `[shared]` table names.
pub(super) struct BaseShared {
    /// The merge base's `shared.path`.
    pub path: String,
    /// Each spec file in a capability the head owns, as (repository path, content), `specs/`
    /// first, then the open changes.
    pub specs: Vec<(String, String)>,
}

/// Read the base shared specs, or `None` when the merge base has no `[shared]` table. The path
/// is the merge base's, so renaming the folder hides nothing (GATE-238); the commit is read
/// from the head's submodule, and ownership is the head's.
pub(super) fn read(
    root: &Path,
    base_tree: &Tree,
    mb: &str,
    head: &SharedSpecs,
) -> Result<Option<BaseShared>> {
    let path = base_tree
        .read(crate::config::FILE)?
        .and_then(|text| toml::from_str::<toml::Table>(&text).ok())
        .and_then(|t| t.get("shared")?.get("path")?.as_str().map(str::to_string));
    let Some(path) = path else {
        return Ok(None);
    };
    let entry = Git::new(root).run(&["ls-tree", "-z", mb, "--", &path])?;
    let commit = entry
        .split_once('\t')
        .and_then(|(meta, _)| meta.strip_prefix("160000 commit "));
    let mut specs = Vec::new();
    if let Some(commit) = commit {
        let submodule = Git::new(&root.join(&head.path));
        if submodule.object_types(&[commit])?[0].as_deref() != Some("commit") {
            bail!(
                "the merge base records `{path}` at commit {commit}, which the submodule \
                 `{at}` doesn't have; run `git -C {at} fetch`",
                at = head.path
            );
        }
        let tree = submodule.tree(commit)?;
        let files = tree.paths();
        // As `shared_specs` picks the folder at head.
        let spec_root = ["specjutsu", "openspec"]
            .into_iter()
            .find(|dir| {
                let under = |p: &String| {
                    p.starts_with(&format!("{dir}/specs/"))
                        || p.starts_with(&format!("{dir}/changes/"))
                };
                files.iter().any(under)
            })
            .map_or(path.clone(), |dir| format!("{path}/{dir}"));
        let specs_dir = under_root(&spec_root, "specs/");
        for file in files {
            let at = format!("{path}/{file}");
            let owned = spec::is_spec_path(&at, &spec_root)
                && place(Path::new(&spec_root), Path::new(&at))
                    .capability
                    .is_some_and(|c| head.capabilities.contains(&c));
            if owned {
                let content = tree
                    .show(&file)
                    .with_context(|| format!("reading {at} at commit {commit}"))?;
                specs.push((at, content));
            }
        }
        // By path components, as `discover_spec_files` sorts the head's.
        specs.sort_by_key(|(at, _)| (!at.starts_with(&specs_dir), PathBuf::from(at)));
    }
    Ok(Some(BaseShared { path, specs }))
}
