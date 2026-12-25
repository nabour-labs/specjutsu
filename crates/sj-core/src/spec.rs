//! Scenario extraction from spec Markdown.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use std::sync::OnceLock;

use anyhow::{bail, Result};
use regex::Regex;
use serde::Serialize;

use crate::config::Config;
use crate::git::{Git, Tree};
use crate::ids::{capability_folders, place};

/// One `#### Scenario:` heading.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Scenario {
    /// `PREFIX-NNN`, or `None` when the heading has no ID.
    pub id: Option<String>,
    pub name: String,
    pub file: PathBuf,
    pub line: usize,
    /// The heading carries `[keep]`: behaviour the change must not alter (GATE-039).
    pub keep: bool,
    /// The heading carries `[assumed]`: a contract the change relies on but cannot prove (SPEC-075).
    pub assumed: bool,
    /// A step reads `- **FOR ALL** <inputs>`: the scenario is a property (SPEC-072).
    pub property: bool,
}

/// The `[keep]` marker allowed between a scenario's ID and its name (a heading carries at most one marker).
pub const KEEP: &str = "keep";
/// The `[assumed]` marker allowed between a scenario's ID and its name (SPEC-075).
pub const ASSUMED: &str = "assumed";

/// Split a leading `[word] ` marker off a scenario name: `[keep] Refunds` → (`Some("keep")`,
/// `Refunds`). A name with no marker comes back whole.
pub fn split_marker(name: &str) -> (Option<&str>, &str) {
    static MARKER: OnceLock<Regex> = OnceLock::new();
    let re = MARKER.get_or_init(|| Regex::new(r"^\[([A-Za-z][A-Za-z-]*)\]\s+(.*)$").unwrap());
    match re.captures(name) {
        Some(c) => (Some(c.get(1).unwrap().as_str()), c.get(2).unwrap().as_str()),
        None => (None, name),
    }
}

/// The keyword of a scenario step line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    ForAll,
    When,
    Then,
}

/// The keyword a step line opens with: `- **WHEN** ...`, `* **then** ...`, `- **FOR ALL** ...`.
/// Bullets may be `-` or `*` and keywords any case. Other lines give `None`.
pub fn step_keyword(line: &str) -> Option<Step> {
    static STEP: OnceLock<Regex> = OnceLock::new();
    let re =
        STEP.get_or_init(|| Regex::new(r"(?i)^\s*[-*]\s+\*\*(WHEN|THEN|FOR\s+ALL)\*\*").unwrap());
    let c = re.captures(line)?;
    let k = &c[1];
    Some(if k.eq_ignore_ascii_case("WHEN") {
        Step::When
    } else if k.eq_ignore_ascii_case("THEN") {
        Step::Then
    } else {
        Step::ForAll
    })
}

/// A scenario heading with where it sits in the file's bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Located {
    pub scenario: Scenario,
    /// Byte offset of the heading's title (the ID when there is one, else the name).
    pub title_offset: usize,
    /// The `### Requirement:` the scenario sits under, reset by any `## ` heading.
    pub requirement: Option<String>,
}

/// Parse every scenario heading in one spec file. Lines inside fenced code are skipped.
pub fn parse_scenarios(file: &Path, content: &str) -> Vec<Scenario> {
    locate_scenarios(file, content)
        .into_iter()
        .map(|l| l.scenario)
        .collect()
}

/// Every scenario heading with its byte offset and requirement. Lines inside fenced code are
/// skipped. Line ends (`\n` or `\r\n`) are handled as [`str::lines`] does.
pub fn locate_scenarios(file: &Path, content: &str) -> Vec<Located> {
    static HEADING: OnceLock<Regex> = OnceLock::new();
    static REQUIREMENT: OnceLock<Regex> = OnceLock::new();
    static ID: OnceLock<Regex> = OnceLock::new();
    let heading = HEADING.get_or_init(|| Regex::new(r"^####\s+Scenario:\s*(.*?)\s*$").unwrap());
    let requirement =
        REQUIREMENT.get_or_init(|| Regex::new(r"^###\s+Requirement:\s*(.*?)\s*$").unwrap());
    let id_re = ID.get_or_init(|| Regex::new(r"^([A-Z][A-Z0-9]*-[0-9]+)(?:\s+(.*))?$").unwrap());

    let mut out: Vec<Located> = Vec::new();
    let mut fence: Option<&str> = None;
    let mut current_req: Option<String> = None;
    let mut offset = 0;
    // Inside a scenario's steps: after its heading, before the next heading.
    let mut in_steps = false;
    for (i, raw) in content.split_inclusive('\n').enumerate() {
        let line_start = offset;
        offset += raw.len();
        let line = raw.strip_suffix('\n').unwrap_or(raw);
        let line = line.strip_suffix('\r').unwrap_or(line);
        let trimmed = line.trim_start();
        let marker = if trimmed.starts_with("```") {
            Some("```")
        } else if trimmed.starts_with("~~~") {
            Some("~~~")
        } else {
            None
        };
        if let Some(m) = marker {
            match fence {
                None => fence = Some(m),
                Some(open) if open == m => fence = None,
                Some(_) => {}
            }
            continue;
        }
        if fence.is_some() {
            continue;
        }
        if trimmed.starts_with('#') {
            in_steps = false;
        } else if in_steps && step_keyword(line) == Some(Step::ForAll) {
            if let Some(last) = out.last_mut() {
                last.scenario.property = true;
            }
            continue;
        }
        if let Some(c) = requirement.captures(line) {
            current_req = Some(c[1].to_string());
            continue;
        }
        if line.starts_with("## ") || line == "##" {
            current_req = None;
            continue;
        }
        let Some(caps) = heading.captures(line) else {
            continue;
        };
        let title_match = caps.get(1).unwrap();
        let title = title_match.as_str().to_string();
        let (id, name) = match id_re.captures(&title) {
            Some(c) => (
                Some(c[1].to_string()),
                c.get(2).map_or(String::new(), |m| m.as_str().to_string()),
            ),
            None => (None, title),
        };
        let (keep, assumed, name) = match split_marker(&name) {
            (Some(KEEP), rest) => (true, false, rest.to_string()),
            (Some(ASSUMED), rest) => (false, true, rest.to_string()),
            _ => (false, false, name),
        };
        out.push(Located {
            scenario: Scenario {
                id,
                name,
                file: file.to_path_buf(),
                line: i + 1,
                keep,
                assumed,
                property: false,
            },
            title_offset: line_start + title_match.start(),
            requirement: current_req.clone(),
        });
        in_steps = true;
    }
    out
}

/// Find `specs/**/spec.md` and `changes/*/specs/**/spec.md` under `spec_root`, excluding `changes/archive/`.
pub fn discover_spec_files(spec_root: &Path) -> Result<Vec<PathBuf>> {
    let mut out = Vec::new();
    collect_spec_md(&spec_root.join("specs"), &mut out)?;
    let changes = spec_root.join("changes");
    if changes.is_dir() {
        let mut entries: Vec<_> = std::fs::read_dir(&changes)?
            .filter_map(|e| e.ok())
            .filter(|e| e.path().is_dir() && e.file_name() != "archive")
            .map(|e| e.path())
            .collect();
        entries.sort();
        for change in entries {
            collect_spec_md(&change.join("specs"), &mut out)?;
        }
    }
    Ok(out)
}

fn collect_spec_md(dir: &Path, out: &mut Vec<PathBuf>) -> Result<()> {
    if !dir.is_dir() {
        return Ok(());
    }
    let mut entries: Vec<PathBuf> = std::fs::read_dir(dir)?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            collect_spec_md(&path, out)?;
        } else if path.file_name().is_some_and(|n| n == "spec.md") {
            out.push(path);
        }
    }
    Ok(())
}

/// The IDs whose scenario matches `marked`, judged by each ID's last occurrence: an open
/// change's copy comes after `specs/`, so its version wins for an ID that appears in both.
pub fn marked_ids(
    scenarios: &[Scenario],
    marked: impl Fn(&Scenario) -> bool,
) -> std::collections::BTreeSet<String> {
    let mut by_id = std::collections::BTreeMap::new();
    for s in scenarios {
        if let Some(id) = &s.id {
            by_id.insert(id.clone(), marked(s));
        }
    }
    by_id
        .into_iter()
        .filter_map(|(id, m)| m.then_some(id))
        .collect()
}

/// The IDs whose scenario carries `[assumed]`, sorted (LOOP-055, LOOP-056). By
/// [`marked_ids`], so a change whose copy drops the marker confirms the scenario (LOOP-058).
pub fn assumed_ids(scenarios: &[Scenario]) -> std::collections::BTreeSet<String> {
    marked_ids(scenarios, |s| s.assumed)
}

/// IDs of FOR ALL scenarios, by [`marked_ids`].
pub fn property_ids(scenarios: &[Scenario]) -> std::collections::BTreeSet<String> {
    marked_ids(scenarios, |s| s.property)
}

/// Discover and parse every spec file under `spec_root`.
pub fn load_scenarios(spec_root: &Path) -> Result<Vec<Scenario>> {
    let mut out = Vec::new();
    for file in discover_spec_files(spec_root)? {
        let content = std::fs::read_to_string(&file)?;
        out.extend(parse_scenarios(&file, &content));
    }
    Ok(out)
}

/// A project's scenarios, local and shared apart. Commands that write specs use the local root
/// only, through [`load_scenarios`].
#[derive(Debug, Clone, Default)]
pub struct Loaded {
    /// From the project's own spec root.
    pub local: Vec<Scenario>,
    /// From `[shared]`, in a capability this repo owns.
    pub shared: Vec<Scenario>,
    /// IDs under `[shared]` that another repo owns: known, but not this repo's to prove.
    pub unowned: BTreeSet<String>,
    /// The `[shared]` table, resolved.
    pub specs: Option<SharedSpecs>,
}

impl Loaded {
    /// Every scenario this repo answers for, local ones first.
    pub fn scenarios(&self) -> Vec<Scenario> {
        self.local.iter().chain(&self.shared).cloned().collect()
    }

    /// The IDs of the owned shared scenarios.
    pub fn shared_ids(&self) -> BTreeSet<String> {
        self.shared.iter().filter_map(|s| s.id.clone()).collect()
    }
}

/// [`load_scenarios`] under `spec_root`, plus the shared scenarios of `[shared]` in the
/// repository at `root`.
pub fn load_with_shared(root: &Path, spec_root: &Path, config: &Config) -> Result<Loaded> {
    Ok(Loaded {
        local: load_scenarios(spec_root)?,
        ..load_shared(root, config)?
    })
}

/// [`load_with_shared`] without reading any local spec: `local` is empty.
pub fn load_shared(root: &Path, config: &Config) -> Result<Loaded> {
    let mut out = Loaded::default();
    let Some(shared) = shared_specs(root, config)? else {
        return Ok(out);
    };
    let shared_root = root.join(&shared.spec_root);
    for scenario in load_scenarios(&shared_root)? {
        let capability = place(&shared_root, &scenario.file).capability;
        if capability.is_some_and(|c| shared.capabilities.contains(&c)) {
            out.shared.push(scenario);
        } else {
            out.unowned.extend(scenario.id);
        }
    }
    out.specs = Some(shared);
    Ok(out)
}

/// The shared specs a project declares in `[shared]`, checked. Paths are relative to the
/// repository root, with forward slashes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SharedSpecs {
    /// The submodule's folder.
    pub path: String,
    /// The first of `<path>/specjutsu`, `<path>/openspec` and `<path>` with `specs/` or
    /// `changes/`.
    pub spec_root: String,
    /// The capabilities this repo implements.
    pub capabilities: BTreeSet<String>,
}

/// Resolve `[shared]`, or `None` without the table. Errors when `path` is not a git submodule
/// (CONF-104), isn't checked out (TRACE-048) or has no spec for a listed capability (CONF-102).
pub fn shared_specs(root: &Path, config: &Config) -> Result<Option<SharedSpecs>> {
    let Some(shared) = &config.shared else {
        return Ok(None);
    };
    let path = &shared.path;
    // A submodule is a `160000` (commit) entry in the index.
    let index = Git::new(root).run(&["ls-files", "--stage", "-z", "--", path])?;
    let is_submodule = index.split('\0').any(|entry| {
        entry
            .split_once('\t')
            .is_some_and(|(meta, p)| p == path && meta.starts_with("160000 "))
    });
    if !is_submodule {
        bail!("specjutsu.toml: shared.path: `{path}` is not a git submodule");
    }
    // An initialised submodule has its own `.git`; without one the folder is empty.
    if !root.join(path).join(".git").exists() {
        bail!(
            "specjutsu.toml: shared.path: `{path}` isn't checked out; run \
             `git submodule update --init {path}`"
        );
    }
    let spec_root = ["/specjutsu", "/openspec"]
        .map(|dir| format!("{path}{dir}"))
        .into_iter()
        .find(|dir| {
            let dir = root.join(dir);
            dir.join("specs").is_dir() || dir.join("changes").is_dir()
        })
        .unwrap_or_else(|| path.clone());

    let found = capability_folders(&root.join(&spec_root))?;
    if let Some(missing) = shared.capabilities.iter().find(|c| !found.contains(*c)) {
        bail!(
            "specjutsu.toml: shared.capabilities: `{missing}` has no spec under `{path}`, \
             in `specs/` or in an open change"
        );
    }
    Ok(Some(SharedSpecs {
        path: path.clone(),
        spec_root,
        capabilities: shared.capabilities.iter().cloned().collect(),
    }))
}

/// A scenario's identity and normalised content, used to tell modified scenarios from unchanged ones.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fingerprint {
    pub id: String,
    /// Heading name plus step lines, whitespace-collapsed, blank lines dropped.
    pub text: String,
    /// The heading carries `[keep]`, so `text` opens with the marker.
    pub keep: bool,
}

/// Every scenario in one spec file with its normalised text: heading name plus step lines,
/// whitespace-collapsed, blank lines dropped (fenced code skipped). The ID is not part of the text.
pub fn scenario_texts(file: &Path, content: &str) -> Vec<(Scenario, String)> {
    let lines: Vec<&str> = content.lines().collect();
    parse_scenarios(file, content)
        .into_iter()
        .map(|s| {
            // `[keep]` is part of the text: adding it modifies a scenario (GATE-077). The gate
            // forgives dropping it (GATE-078).
            // `[assumed]` deliberately isn't: dropping it once the contract is proven leaves the
            // scenario unchanged (GATE-076).
            let shown = if s.keep {
                format!("[{KEEP}] {}", s.name)
            } else {
                s.name.clone()
            };
            let mut parts = vec![collapse(&shown)];
            for line in lines.iter().skip(s.line) {
                let t = line.trim_start();
                if t.starts_with('#') || t.starts_with("```") || t.starts_with("~~~") {
                    break;
                }
                let c = collapse(line);
                if !c.is_empty() {
                    parts.push(c);
                }
            }
            let text = parts.join("\n");
            (s, text)
        })
        .collect()
}

/// Fingerprint every identified scenario in one spec file (fenced code skipped).
pub fn fingerprints(content: &str) -> Vec<Fingerprint> {
    scenario_texts(Path::new(""), content)
        .into_iter()
        .filter_map(|(s, text)| {
            let keep = s.keep;
            s.id.map(|id| Fingerprint { id, text, keep })
        })
        .collect()
}

fn collapse(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Whether a repo-relative path (forward slashes) is a spec file under `spec_root` by the
/// discovery rule: `specs/**/spec.md` or `changes/<change>/specs/**/spec.md`, archive excluded.
pub fn is_spec_path(rel: &str, spec_root: &str) -> bool {
    let root = spec_root.trim_end_matches('/');
    let Some(rest) = rel.strip_prefix(root).and_then(|r| r.strip_prefix('/')) else {
        return false;
    };
    if !rest.ends_with("/spec.md") {
        return false;
    }
    if rest.starts_with("specs/") {
        return true;
    }
    let mut parts = rest.split('/');
    parts.next() == Some("changes")
        && parts.next().is_some_and(|c| c != "archive")
        && parts.next() == Some("specs")
}

/// `name` under the repo-relative spec root `root` (`""` or `"."` is the repo root).
pub(crate) fn under_root(root: &str, name: &str) -> String {
    match root.trim_end_matches('/') {
        "" | "." => name.to_string(),
        r => format!("{r}/{name}"),
    }
}

/// The spec root base scenarios are read from (GATE-044): the head's when it holds specs at
/// base, otherwise the base commit's own setting or default, so moving the folder changes nothing.
pub(crate) fn base_spec_root(tree: &Tree, head: &str, paths: &[String]) -> Result<String> {
    if paths.iter().any(|p| is_spec_path(p, head)) {
        return Ok(head.to_string());
    }
    let set = tree
        .read(crate::config::FILE)?
        .and_then(|text| toml::from_str::<toml::Table>(&text).ok())
        .and_then(|t| t.get("spec_root")?.as_str().map(str::to_string));
    if let Some(root) = set {
        return Ok(root);
    }
    let has = |dir: &str| paths.iter().any(|p| p.starts_with(&format!("{dir}/")));
    let (default, legacy) = (
        crate::config::DEFAULT_SPEC_ROOT,
        crate::config::LEGACY_SPEC_ROOT,
    );
    Ok(if !has(default) && has(legacy) {
        legacy.to_string()
    } else {
        default.to_string()
    })
}
