//! `sj test --affected`: what the files changed since the merge-base with the base branch
//! could break.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use anyhow::{anyhow, bail, Context, Result};

use crate::config::{Config, Runner};
use crate::git::Git;

/// The Cargo part of an affected set.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum CargoPick {
    /// No Cargo test runs.
    #[default]
    None,
    /// A root build file changed: every member runs.
    Workspace,
    /// These members, by name.
    Members(BTreeSet<String>),
}

/// What `sj test --affected` runs.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Affected {
    /// The base branch the changes are measured from.
    pub base: String,
    pub cargo: CargoPick,
    /// Each other suite to run whole, as (package path, runner).
    pub suites: Vec<(String, Runner)>,
}

impl Affected {
    /// The names printed after `affected: `: the Cargo members in name order (or `workspace`),
    /// then the other suites as `<package>:<runner>`. Empty when nothing is affected.
    pub fn names(&self) -> Vec<String> {
        let mut names: Vec<String> = match &self.cargo {
            CargoPick::None => Vec::new(),
            CargoPick::Workspace => vec!["workspace".to_string()],
            CargoPick::Members(m) => m.iter().cloned().collect(),
        };
        names.extend(
            self.suites
                .iter()
                .map(|(p, r)| format!("{p}:{}", r.as_str())),
        );
        names
    }

    /// Whether `runner`'s suite in package `path` runs.
    pub fn runs(&self, path: &str, runner: Runner) -> bool {
        if runner == Runner::Cargo {
            self.cargo != CargoPick::None
        } else {
            self.suites.iter().any(|(p, r)| p == path && *r == runner)
        }
    }
}

/// Files at the Cargo workspace root whose change can affect any member.
fn is_root_build_file(path: &str) -> bool {
    matches!(
        path,
        "Cargo.toml" | "Cargo.lock" | "rust-toolchain" | "rust-toolchain.toml"
    ) || path.starts_with(".cargo/")
}

/// The affected set at `root`, measured from the merge-base of `base` (else the default base
/// `sj next` uses) and `HEAD`, counting uncommitted and untracked files. Only the suites
/// `config` lists count: with no Cargo suite, no Cargo member is looked for.
pub fn affected(root: &Path, config: &Config, base: Option<&str>) -> Result<Affected> {
    let base = crate::agent_loop::default_base(root, base)
        .ok_or_else(|| anyhow!("no base branch found; pass --base <ref>"))?;
    let git = Git::new(root);
    let mb = git.merge_base(&base, "HEAD")?;
    let changed = git.changed_files(&mb)?;
    let mut cargo = None;
    let mut suites = Vec::new();
    for p in &config.packages {
        for s in &p.suites {
            if s.runner == Runner::Cargo {
                // The Cargo suite runs at the root, as one workspace.
                if cargo.is_none() && root.join("Cargo.toml").is_file() {
                    cargo = Some(cargo_pick(root, &changed)?);
                }
            } else if !suites.contains(&(p.path.clone(), s.runner))
                && changed.iter().any(|f| in_package(f, &p.path))
            {
                suites.push((p.path.clone(), s.runner));
            }
        }
    }
    Ok(Affected {
        base,
        cargo: cargo.unwrap_or_default(),
        suites,
    })
}

/// Whether root-relative `file` is in the package at `path`.
fn in_package(file: &str, path: &str) -> bool {
    let path = path.trim_start_matches("./").trim_end_matches('/');
    path.is_empty() || path == "." || file.starts_with(&format!("{path}/"))
}

/// The names of the members in the package at `path`, or `None` when `config` lists no Cargo
/// suite there. A member is in the deepest package with a Cargo suite that holds its folder.
pub(super) fn package_members(
    root: &Path,
    config: &Config,
    path: &str,
) -> Result<Option<BTreeSet<String>>> {
    let cargo: Vec<&str> = config
        .packages
        .iter()
        .filter(|p| p.suites.iter().any(|s| s.runner == Runner::Cargo))
        .map(|p| p.path.as_str())
        .collect();
    if !cargo.contains(&path) {
        return Ok(None);
    }
    Ok(Some(
        members(root)?
            .into_iter()
            .filter(|(_, (dir, _))| {
                cargo
                    .iter()
                    .filter(|p| crate::config::owns(p, dir))
                    // `.` is the shallowest, though it is as long as a one-letter folder.
                    .max_by_key(|p| if **p == "." { 0 } else { p.len() })
                    == Some(&path)
            })
            .map(|(name, _)| name)
            .collect(),
    ))
}

/// A workspace member: its folder relative to the root, `/`-separated, and the names of its
/// member path dependencies.
type Member = (String, Vec<String>);

/// The Cargo workspace members under `root`, by name.
fn members(root: &Path) -> Result<BTreeMap<String, Member>> {
    let out = std::process::Command::new("cargo")
        .args(["metadata", "--no-deps", "--format-version", "1"])
        .current_dir(root)
        .output()
        .context("running cargo metadata")?;
    if !out.status.success() {
        bail!(
            "cargo metadata failed: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        );
    }
    let meta: serde_json::Value = serde_json::from_slice(&out.stdout)?;
    let root_abs = std::fs::canonicalize(root)?;
    let mut members = BTreeMap::new();
    for p in meta["packages"].as_array().into_iter().flatten() {
        let (Some(name), Some(manifest)) = (p["name"].as_str(), p["manifest_path"].as_str()) else {
            continue;
        };
        let dir = Path::new(manifest).parent().unwrap_or(Path::new(""));
        let dir = std::fs::canonicalize(dir).unwrap_or_else(|_| dir.to_path_buf());
        // A member outside the root holds no changed file and is in no package.
        let Ok(rel) = dir.strip_prefix(&root_abs) else {
            continue;
        };
        let rel = rel.to_string_lossy().replace('\\', "/");
        let deps = p["dependencies"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|d| d["path"].is_string())
            .filter_map(|d| d["name"].as_str().map(str::to_string))
            .collect();
        members.insert(name.to_string(), (rel, deps));
    }
    Ok(members)
}

/// The members holding a changed file and every member that depends on one of them.
fn cargo_pick(root: &Path, changed: &[String]) -> Result<CargoPick> {
    if changed.iter().any(|f| is_root_build_file(f)) {
        return Ok(CargoPick::Workspace);
    }
    let members = members(root)?;

    // Each changed file belongs to the member with the deepest folder holding it.
    let mut picked: BTreeSet<String> = BTreeSet::new();
    for f in changed {
        let owner = members
            .iter()
            .filter(|(_, (dir, _))| dir.is_empty() || f.starts_with(&format!("{dir}/")))
            .max_by_key(|(_, (dir, _))| dir.len());
        if let Some((name, _)) = owner {
            picked.insert(name.clone());
        }
    }
    // Close over reverse dependencies.
    loop {
        let more: Vec<String> = members
            .iter()
            .filter(|(n, (_, deps))| {
                !picked.contains(*n) && deps.iter().any(|d| picked.contains(d))
            })
            .map(|(n, _)| n.clone())
            .collect();
        if more.is_empty() {
            break;
        }
        picked.extend(more);
    }
    Ok(if picked.is_empty() {
        CargoPick::None
    } else {
        CargoPick::Members(picked)
    })
}
