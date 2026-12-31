//! The project file, `specjutsu.toml`: spec root, mode and packages with their test suites.
//!
//! Parsing happens in two stages. Raw structs reject unknown keys with their position, then
//! validation turns them into the typed model and names the package in every error.

use std::collections::BTreeMap;
use std::path::{Component, Path, PathBuf};

use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};

/// The project file's name, at the repository root.
pub const FILE: &str = "specjutsu.toml";

/// The `.gitignore` line that keeps the local run ledger out of commits (CONF-038).
pub const LEDGER_IGNORE: &str = ".specjutsu/ledger/";

/// What specjutsu writes for itself, relative to the project root: the ledger folder and the
/// coverage map. Git may not ignore them, so the tree hash leaves them out (LEDGER-023,
/// DRIFT-013) and the gate doesn't count them as source (GATE-095, GATE-097).
pub const OWN_FILES: [&str; 2] = [LEDGER_IGNORE, crate::drift::MAP_PATH];

/// Whether `rel` is one of [`OWN_FILES`]: an entry ending in `/` covers the whole folder.
pub fn is_own_file(rel: &str) -> bool {
    OWN_FILES
        .iter()
        .any(|own| rel == *own || (own.ends_with('/') && rel.starts_with(own)))
}

/// What [`ignore_ledger`] would do, or did, to the root `.gitignore`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LedgerIgnore {
    /// A line already ignores the ledger.
    Present,
    /// The line is appended to an existing file.
    Change,
    /// The file is created with the line.
    Create,
}

/// What adding the ledger line to `<root>/.gitignore` involves, without writing.
pub fn ledger_ignore(root: &Path) -> LedgerIgnore {
    match std::fs::read_to_string(root.join(".gitignore")) {
        Err(_) => LedgerIgnore::Create,
        Ok(text) => {
            let covered = text.lines().map(str::trim).any(|l| {
                matches!(
                    l.strip_prefix('/').unwrap_or(l),
                    ".specjutsu/ledger/" | ".specjutsu/ledger" | ".specjutsu/" | ".specjutsu"
                )
            });
            if covered {
                LedgerIgnore::Present
            } else {
                LedgerIgnore::Change
            }
        }
    }
}

/// Add [`LEDGER_IGNORE`] to `<root>/.gitignore` unless a line already covers it, keeping the
/// file's other lines (CONF-038).
pub fn ignore_ledger(root: &Path) -> Result<LedgerIgnore> {
    let action = ledger_ignore(root);
    let path = root.join(".gitignore");
    match action {
        LedgerIgnore::Present => {}
        LedgerIgnore::Create => std::fs::write(&path, format!("{LEDGER_IGNORE}\n"))?,
        LedgerIgnore::Change => {
            let mut text = std::fs::read_to_string(&path)?;
            if !text.is_empty() && !text.ends_with('\n') {
                text.push('\n');
            }
            text.push_str(LEDGER_IGNORE);
            text.push('\n');
            std::fs::write(&path, text)?;
        }
    }
    Ok(action)
}

/// The only schema version this build reads and writes.
pub const SCHEMA: u32 = 1;

/// The spec root used when the file is missing or does not set one.
pub const DEFAULT_SPEC_ROOT: &str = "specjutsu";

/// The spec root of projects created before `specjutsu` became the default.
pub const LEGACY_SPEC_ROOT: &str = "openspec";

/// The spec root for `root` when `spec_root` is not set: `specjutsu`, unless the repository has
/// an `openspec/` folder and no `specjutsu/` folder.
pub fn default_spec_root(root: &Path) -> String {
    if !root.join(DEFAULT_SPEC_ROOT).is_dir() && root.join(LEGACY_SPEC_ROOT).is_dir() {
        LEGACY_SPEC_ROOT.into()
    } else {
        DEFAULT_SPEC_ROOT.into()
    }
}

/// Folder names that hold test helpers and fixtures rather than product code. `sj adopt`
/// declares them as `support` globs (CONF-039), and the gate checks files the change added or
/// modified under them for helpers missing on base (GATE-056/062). The gate does not treat them
/// as support: only files under `tests/` and those a suite's `tests` or `support` glob matches
/// are overlaid.
pub const HELPER_DIRS: [&str; 8] = [
    "testing",
    "test-utils",
    "test-helpers",
    "testutils",
    "fixtures",
    "__fixtures__",
    "mocks",
    "__mocks__",
];

/// Whether a path segment names a helper folder (see [`HELPER_DIRS`]).
pub fn is_helper_dir(segment: &str) -> bool {
    HELPER_DIRS.contains(&segment)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    Advisory,
    #[default]
    Guided,
    Strict,
}

impl Mode {
    const ALL: [Mode; 3] = [Mode::Advisory, Mode::Guided, Mode::Strict];

    pub fn as_str(self) -> &'static str {
        match self {
            Mode::Advisory => "advisory",
            Mode::Guided => "guided",
            Mode::Strict => "strict",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Runner {
    Cargo,
    Jest,
    Junit,
    Playwright,
    Pytest,
    Vitest,
}

impl Runner {
    /// Every known runner, in alphabetical order.
    pub const ALL: [Runner; 6] = [
        Runner::Cargo,
        Runner::Jest,
        Runner::Junit,
        Runner::Playwright,
        Runner::Pytest,
        Runner::Vitest,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Runner::Cargo => "cargo",
            Runner::Jest => "jest",
            Runner::Junit => "junit",
            Runner::Playwright => "playwright",
            Runner::Pytest => "pytest",
            Runner::Vitest => "vitest",
        }
    }

    fn known_list() -> String {
        Runner::ALL.map(Runner::as_str).join(", ")
    }
}

/// Whether the gate runs a suite's target tests on the base code.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum RedOnBase {
    #[default]
    Run,
    /// Only an assertion failure on base counts as red (GATE-061).
    Assert,
    Skip,
}

impl RedOnBase {
    pub const ALL: [RedOnBase; 3] = [RedOnBase::Run, RedOnBase::Assert, RedOnBase::Skip];

    pub fn as_str(self) -> &'static str {
        match self {
            RedOnBase::Run => "run",
            RedOnBase::Assert => "assert",
            RedOnBase::Skip => "skip",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Suite {
    pub runner: Runner,
    /// Globs relative to the repository root.
    pub tests: Vec<String>,
    /// Replaces the runner's launcher (built-in runners) or is the whole command (`junit`).
    pub command: Option<String>,
    /// `junit` only: the report the command writes, relative to the package directory.
    pub report: Option<String>,
    /// `junit` only: a regex with one capture group that finds test names in the test files.
    pub test_pattern: Option<String>,
    /// Extra environment for the run.
    pub env: BTreeMap<String, String>,
    /// Run in the base package directory before the gate's first base run of this suite.
    pub setup: Option<String>,
    /// Root-relative globs of helpers and fixtures the gate overlays on base with the tests.
    pub support: Vec<String>,
    pub red_on_base: RedOnBase,
    /// Why red-on-base is skipped (required with `red_on_base = "skip"`).
    pub reason: Option<String>,
    /// Report tests the gate cannot verify on base as warnings (skipped suites only).
    pub allow_unverifiable: bool,
    /// A command that runs the selected tests and writes LCOV to `{lcov}` (DRIFT-001).
    pub coverage: Option<String>,
}

impl Suite {
    pub fn new(runner: Runner, tests: Vec<String>) -> Suite {
        Suite {
            runner,
            tests,
            command: None,
            report: None,
            test_pattern: None,
            env: BTreeMap::new(),
            setup: None,
            support: Vec::new(),
            red_on_base: RedOnBase::Run,
            reason: None,
            allow_unverifiable: false,
            coverage: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Package {
    /// Forward-slash path relative to the repository root; `.` is the root.
    pub path: String,
    /// Globs relative to the repository root.
    pub sources: Vec<String>,
    pub suites: Vec<Suite>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Config {
    pub schema: u32,
    /// Forward-slash path relative to the repository root.
    pub spec_root: String,
    /// Whether the file's `spec_root` key names the OpenSpec folder, as opposed to the folder
    /// being picked by [`default_spec_root`].
    #[serde(skip)]
    pub spec_root_names_openspec: bool,
    pub mode: Mode,
    /// Root-relative globs of files that never need a scenario, on top of the built-in list.
    pub non_source: Vec<String>,
    /// `[ids.prefixes]`: capability folder name to the prefix `sj ids` gives its new scenarios.
    pub id_prefixes: BTreeMap<String, String>,
    pub packages: Vec<Package>,
    /// `[audit] assert_helpers`: functions or macros `sj audit` counts as assertions.
    pub assert_helpers: Vec<String>,
    /// `[drift] fail`: drift findings fail the gate (DRIFT-010).
    pub drift_fail: bool,
    /// `[drift] shared_threshold` in thousandths (default 500): lines run by more than this
    /// share of mapped scenarios are shared, not owned (DRIFT-003).
    pub drift_shared_permille: u32,
    /// `language`: the BCP-47 tag specs are written in (CONF-012); `None` means English.
    pub language: Option<String>,
    /// `[watch] stuck_after` (default 5, at least 2): test runs in a row leaving a scenario
    /// not passed after which `sj watch` reports it as stuck (CONF-042).
    pub watch_stuck_after: u32,
    /// `[test] slow_after` (default 5, at least 1): seconds at which a test counts as slow
    /// (CONF-043).
    pub test_slow_after: u32,
    /// `[models]`, `[review]` and `[apply]`: the model per stage, when changes are reviewed and
    /// how tasks are paired.
    #[serde(skip)]
    pub stages: sj_adapters::stages::Stages,
    /// `[orchestrate]`: how `sj-orchestrate` runs (CONF-075).
    pub orchestrate: Orchestrate,
    /// `[overlap]`: files that worktrees may both change (CONF-087).
    pub overlap: Overlap,
    /// `[gate] unarchived` (default `fail`): whether a finished change left unarchived fails
    /// the gate or only warns (CONF-090).
    pub gate_unarchived: Unarchived,
    /// `[gate] uncovered` (default `fail`): whether an open change's scenario that no task names
    /// fails the gate or only warns (CONF-115).
    pub gate_uncovered: Uncovered,
    /// `[shared]`: the specs of a git submodule this repo implements (CONF-101). Resolve it with
    /// [`crate::spec::shared_specs`].
    pub shared: Option<Shared>,
}

/// The `[shared]` table. Both keys are required.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Shared {
    /// The submodule's folder, relative to the repository root.
    pub path: String,
    pub capabilities: Vec<String>,
}

/// The values of `[gate] unarchived` (CONF-090).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Unarchived {
    #[default]
    Fail,
    Warn,
}

/// The values of `[gate] uncovered` (CONF-115).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Uncovered {
    #[default]
    Fail,
    Warn,
}

/// Check the raw `[gate]` table; every error names the key (CONF-091, CONF-116).
fn parse_gate(raw: Option<&toml::Value>) -> std::result::Result<(Unarchived, Uncovered), String> {
    let mut unarchived = Unarchived::default();
    let mut uncovered = Uncovered::default();
    let Some(raw) = raw else {
        return Ok((unarchived, uncovered));
    };
    let table = raw
        .as_table()
        .ok_or_else(|| format!("gate must be a table, got {raw}"))?;
    let bad = |k: &str, v: &toml::Value| format!("gate.{k} must be \"fail\" or \"warn\", got {v}");
    for (k, v) in table {
        match k.as_str() {
            "unarchived" => {
                unarchived = match v.as_str() {
                    Some("fail") => Unarchived::Fail,
                    Some("warn") => Unarchived::Warn,
                    _ => return Err(bad(k, v)),
                }
            }
            "uncovered" => {
                uncovered = match v.as_str() {
                    Some("fail") => Uncovered::Fail,
                    Some("warn") => Uncovered::Warn,
                    _ => return Err(bad(k, v)),
                }
            }
            _ => {
                return Err(format!(
                    "gate.{k} is an unknown key (known: unarchived, uncovered)"
                ))
            }
        }
    }
    Ok((unarchived, uncovered))
}

/// The `[overlap]` table. Absent, no file is shared (CONF-087).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Overlap {
    /// Valid globs, matched with `/` as a literal separator.
    pub shared: Vec<String>,
}

impl Overlap {
    /// Check the raw table; every error names the key (CONF-087).
    fn parse(raw: Option<&toml::Value>) -> std::result::Result<Overlap, String> {
        let mut o = Overlap::default();
        let Some(raw) = raw else { return Ok(o) };
        let table = raw
            .as_table()
            .ok_or_else(|| format!("overlap must be a table, got {raw}"))?;
        for (k, v) in table {
            if k != "shared" {
                return Err(format!("overlap.{k} is an unknown key (known: shared)"));
            }
            let not_globs = || format!("overlap.shared must be a list of globs, got {v}");
            for item in v.as_array().ok_or_else(not_globs)? {
                let glob = item.as_str().ok_or_else(not_globs)?;
                globset::GlobBuilder::new(glob)
                    .literal_separator(true)
                    .build()
                    .map_err(|e| {
                        format!("overlap.shared: `{glob}` is not a valid glob: {}", e.kind())
                    })?;
                o.shared.push(glob.to_owned());
            }
        }
        Ok(o)
    }
}

/// The `[orchestrate]` table. Absent, usage is off and nothing else is set (CONF-075).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Orchestrate {
    /// Whether `sj-orchestrate` reads token usage.
    pub usage: bool,
    /// Tokens per feature, at least 1; only with `usage` (CONF-077, CONF-078).
    pub token_budget: Option<u64>,
    /// A path relative to the repository root; only its type is checked.
    pub backlog: Option<String>,
    /// A non-empty GitHub label (CONF-079).
    pub issue_label: Option<String>,
    /// The orchestrator session's model, a model name or alias (CONF-081, CONF-082).
    pub model: Option<String>,
    /// The orchestrator session's effort, one of the `[models]` efforts (CONF-083).
    pub effort: Option<String>,
    /// The model of each feature session (CONF-081, CONF-082).
    pub feature_model: Option<String>,
    /// The effort of each feature session (CONF-083).
    pub feature_effort: Option<String>,
}

impl Orchestrate {
    /// Check the raw table; every error names the key (CONF-076..083).
    fn parse(raw: Option<&toml::Value>) -> std::result::Result<Orchestrate, String> {
        let mut o = Orchestrate::default();
        let Some(raw) = raw else { return Ok(o) };
        let table = raw
            .as_table()
            .ok_or_else(|| format!("orchestrate must be a table, got {raw}"))?;
        let mut budget = None;
        for (k, v) in table {
            match k.as_str() {
                "usage" => {
                    o.usage = v.as_bool().ok_or_else(|| {
                        format!("orchestrate.usage must be true or false, got {v}")
                    })?
                }
                "token_budget" => budget = Some(v),
                "backlog" => {
                    let b = v
                        .as_str()
                        .ok_or_else(|| format!("orchestrate.backlog must be a path, got {v}"))?;
                    o.backlog = Some(b.to_owned());
                }
                "issue_label" => match v.as_str() {
                    Some("") => return Err("orchestrate.issue_label must not be empty".into()),
                    Some(l) => o.issue_label = Some(l.to_owned()),
                    None => {
                        return Err(format!("orchestrate.issue_label must be a label, got {v}"))
                    }
                },
                "model" => o.model = Some(Self::model_name(k, v)?),
                "feature_model" => o.feature_model = Some(Self::model_name(k, v)?),
                "effort" => o.effort = Some(Self::effort_name(k, v)?),
                "feature_effort" => o.feature_effort = Some(Self::effort_name(k, v)?),
                other => {
                    return Err(format!(
                        "orchestrate.{other} is an unknown key \
                         (known: usage, token_budget, backlog, issue_label, model, effort, \
                         feature_model, feature_effort)"
                    ))
                }
            }
        }
        if let Some(v) = budget {
            if !o.usage {
                return Err("orchestrate.token_budget needs usage = true".into());
            }
            let n = v
                .as_integer()
                .filter(|n| *n >= 1)
                .and_then(|n| u64::try_from(n).ok())
                .ok_or_else(|| {
                    format!(
                        "orchestrate.token_budget must be a whole number of at least 1, got {v}"
                    )
                })?;
            o.token_budget = Some(n);
        }
        Ok(o)
    }

    /// A model the way `[models]` checks one (CONF-082).
    fn model_name(key: &str, v: &toml::Value) -> std::result::Result<String, String> {
        v.as_str()
            .filter(|m| sj_adapters::stages::is_model_name(m))
            .map(str::to_owned)
            .ok_or_else(|| format!("orchestrate.{key} must be a model name or alias, got {v}"))
    }

    /// One of the `[models]` efforts (CONF-083).
    fn effort_name(key: &str, v: &toml::Value) -> std::result::Result<String, String> {
        let efforts = sj_adapters::stages::EFFORTS;
        v.as_str()
            .filter(|e| efforts.contains(e))
            .map(str::to_owned)
            .ok_or_else(|| {
                let (last, rest) = efforts.split_last().expect("EFFORTS is not empty");
                format!(
                    "orchestrate.{key} must be {} or {last}, got {v}",
                    rest.join(", ")
                )
            })
    }
}

/// The default `[drift] shared_threshold`, in thousandths.
pub const DRIFT_SHARED_PERMILLE: u32 = 500;

/// The default `[watch] stuck_after`.
pub const WATCH_STUCK_AFTER: u32 = 5;

/// The default `[test] slow_after`, in seconds.
pub const TEST_SLOW_AFTER: u32 = 5;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawConfig {
    schema: Option<u32>,
    spec_root: Option<String>,
    mode: Option<String>,
    language: Option<String>,
    #[serde(default)]
    non_source: Vec<String>,
    ids: Option<RawIds>,
    audit: Option<RawAudit>,
    drift: Option<RawDrift>,
    watch: Option<RawWatch>,
    test: Option<RawTest>,
    /// Checked by [`sj_adapters::stages::Stages::parse`].
    models: Option<toml::Value>,
    review: Option<toml::Value>,
    apply: Option<toml::Value>,
    /// Checked by [`Orchestrate::parse`].
    orchestrate: Option<toml::Value>,
    /// Checked by [`Overlap::parse`].
    overlap: Option<toml::Value>,
    /// Checked by [`parse_gate`].
    gate: Option<toml::Value>,
    shared: Option<Shared>,
    #[serde(default, rename = "package")]
    packages: Vec<RawPackage>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawDrift {
    #[serde(default)]
    fail: bool,
    shared_threshold: Option<f64>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawWatch {
    /// Any TOML value, so a string or a float gets the same error as a small integer.
    stuck_after: Option<toml::Value>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawTest {
    /// Any TOML value, so a string or a float gets the same error as zero.
    slow_after: Option<toml::Value>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawAudit {
    #[serde(default)]
    assert_helpers: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawIds {
    #[serde(default)]
    prefixes: BTreeMap<String, String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawPackage {
    path: String,
    #[serde(default)]
    sources: Vec<String>,
    #[serde(default, rename = "suite")]
    suites: Vec<RawSuite>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawSuite {
    runner: String,
    #[serde(default)]
    tests: Vec<String>,
    command: Option<String>,
    report: Option<String>,
    test_pattern: Option<String>,
    #[serde(default)]
    env: BTreeMap<String, String>,
    setup: Option<String>,
    #[serde(default)]
    support: Vec<String>,
    red_on_base: Option<String>,
    reason: Option<String>,
    allow_unverifiable: Option<bool>,
    coverage: Option<String>,
}

/// Whether `tag` is a well-formed BCP-47 language tag: a 2–3 letter language, then optional
/// script, region and variant subtags (`fr`, `pt-BR`, `zh-Hant-TW`, `de-CH-1996`).
pub fn is_language_tag(tag: &str) -> bool {
    use std::sync::OnceLock;
    static R: OnceLock<regex::Regex> = OnceLock::new();
    R.get_or_init(|| {
        regex::Regex::new(
            r"^[A-Za-z]{2,3}(-[A-Za-z]{4})?(-(?:[A-Za-z]{2}|[0-9]{3}))?(-(?:[A-Za-z0-9]{5,8}|[0-9][A-Za-z0-9]{3}))*$",
        )
        .unwrap()
    })
    .is_match(tag)
}

/// Where a write to the absolute `path` lands, whether or not it is there yet: each symlink on
/// the way is followed before a later `..` applies. Windows applies `..` to the spelling first.
fn resolved(path: &Path) -> PathBuf {
    let mut parts: Vec<Component> = Vec::new();
    for part in path.components() {
        match part {
            Component::CurDir => {}
            Component::ParentDir if cfg!(windows) => {
                parts.pop();
            }
            part => parts.push(part),
        }
    }
    let mut out = PathBuf::new();
    for part in parts {
        if part == Component::ParentDir {
            out.pop();
            continue;
        }
        out.push(part);
        // A Windows drive alone names the folder that is current there.
        if !matches!(part, Component::Prefix(_)) {
            if let Ok(real) = out.canonicalize() {
                out = real;
            }
        }
    }
    out
}

/// Load `<root>/specjutsu.toml`, or the defaults for `root` when it does not exist.
pub fn load(root: &Path) -> Result<Config> {
    let path = root.join(FILE);
    match std::fs::read_to_string(&path) {
        Ok(text) => {
            let mut config = Config::parse(&text)?;
            let set = toml::from_str::<toml::Table>(&text)
                .map(|t| t.contains_key("spec_root"))
                .unwrap_or(true);
            if !set {
                config.spec_root = default_spec_root(root);
            }
            Ok(config)
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Config::default_for(root)),
        Err(e) => Err(e).with_context(|| format!("{FILE}: cannot read {}", path.display())),
    }
}

impl Config {
    /// Refuse the spec root in effect, `spec_root` under `root`, when it overlaps the `[shared]`
    /// folder: inside it, or with a `specs/` or `changes/` that is inside it or holds it
    /// (CONF-106..109). Either way `sj` would read or write the shared specs as its own. Links
    /// deeper than those two folders aren't followed. Case is ignored, as some disks do.
    pub fn check_spec_root(&self, root: &Path, spec_root: &Path) -> Result<()> {
        let Some(shared) = &self.shared else {
            return Ok(());
        };
        let root = root.canonicalize().unwrap_or_else(|_| root.to_path_buf());
        let parts = |path: &Path| -> Vec<String> {
            resolved(&root.join(path))
                .components()
                .map(|c| c.as_os_str().to_string_lossy().to_lowercase())
                .collect()
        };
        let other = parts(Path::new(&shared.path));
        let held = ["specs", "changes"].iter().any(|folder| {
            let folder = parts(&spec_root.join(folder));
            folder.starts_with(&other) || other.starts_with(&folder)
        });
        if parts(spec_root).starts_with(&other) || held {
            bail!(
                "{FILE}: spec_root `{}` overlaps the shared folder `{}` (shared.path); set \
                 `spec_root`, or `--spec-root`, to a folder apart from it",
                spec_root.display(),
                shared.path
            );
        }
        Ok(())
    }

    /// The `env` of every `cargo` suite in one map, for the Cargo runs. [`Config::parse`] refuses
    /// suites that disagree (CONF-110).
    pub fn cargo_env(&self) -> BTreeMap<String, String> {
        cargo_suites(&self.packages)
            .flat_map(|(_, suite)| suite.env.clone())
            .collect()
    }

    /// Whether the project under `root` still uses the OpenSpec CLI: the file sets `spec_root`
    /// to `openspec`, and `openspec/config.yaml`, which `sj migrate` removes, is there.
    pub fn uses_openspec_cli(&self, root: &Path) -> bool {
        self.spec_root_names_openspec && root.join(LEGACY_SPEC_ROOT).join("config.yaml").is_file()
    }

    /// Whether a test that took `ms` milliseconds is slow: at least `[test] slow_after`
    /// seconds (RUN-020).
    pub fn is_slow(&self, ms: u64) -> bool {
        ms >= u64::from(self.test_slow_after) * 1000
    }

    /// The configuration of a repository that has no project file: spec root from
    /// [`default_spec_root`], mode
    /// `guided`, and one root package with a `cargo` suite when a root `Cargo.toml` exists.
    pub fn default_for(root: &Path) -> Config {
        let packages = if root.join("Cargo.toml").is_file() {
            vec![Package {
                path: ".".into(),
                sources: vec!["**/*.rs".into()],
                suites: vec![Suite::new(Runner::Cargo, vec!["**/*.rs".into()])],
            }]
        } else {
            Vec::new()
        };
        Config {
            schema: SCHEMA,
            spec_root: default_spec_root(root),
            spec_root_names_openspec: false,
            mode: Mode::default(),
            non_source: Vec::new(),
            assert_helpers: Vec::new(),
            drift_fail: false,
            drift_shared_permille: DRIFT_SHARED_PERMILLE,
            language: None,
            watch_stuck_after: WATCH_STUCK_AFTER,
            test_slow_after: TEST_SLOW_AFTER,
            stages: Default::default(),
            orchestrate: Orchestrate::default(),
            overlap: Overlap::default(),
            gate_unarchived: Unarchived::default(),
            gate_uncovered: Uncovered::default(),
            shared: None,
            id_prefixes: BTreeMap::new(),
            packages,
        }
    }

    /// Parse and validate the text of a project file.
    pub fn parse(text: &str) -> Result<Config> {
        let raw: RawConfig = toml::from_str(text)
            .map_err(|e| anyhow::anyhow!("{FILE}: {}", e.to_string().trim_end()))?;
        let schema = match raw.schema {
            Some(SCHEMA) => SCHEMA,
            Some(n) => bail!("{FILE}: unsupported schema {n} (this sj reads schema {SCHEMA})"),
            None => bail!("{FILE}: missing `schema` (add `schema = {SCHEMA}`)"),
        };
        let spec_root_names_openspec =
            matches!(&raw.spec_root, Some(s) if Path::new(s) == Path::new(LEGACY_SPEC_ROOT));
        let spec_root = match raw.spec_root {
            Some(s) => {
                check_path(&s, false).map_err(|why| anyhow::anyhow!("{FILE}: spec_root {why}"))?;
                s
            }
            None => DEFAULT_SPEC_ROOT.into(),
        };
        let mode = match raw.mode.as_deref() {
            None => Mode::default(),
            Some(m) => Mode::ALL
                .into_iter()
                .find(|x| x.as_str() == m)
                .ok_or_else(|| {
                    anyhow::anyhow!(
                        "{FILE}: unknown mode `{m}` (known: {})",
                        Mode::ALL.map(Mode::as_str).join(", ")
                    )
                })?,
        };

        if let Some(tag) = &raw.language {
            if !is_language_tag(tag) {
                bail!("{FILE}: language `{tag}` is not a BCP-47 tag (for example `fr` or `pt-BR`)");
            }
        }

        let stages = sj_adapters::stages::Stages::parse(
            raw.models.as_ref(),
            raw.review.as_ref(),
            raw.apply.as_ref(),
        )
        .map_err(|e| anyhow::anyhow!("{FILE}: {e}"))?;
        let orchestrate = Orchestrate::parse(raw.orchestrate.as_ref())
            .map_err(|e| anyhow::anyhow!("{FILE}: {e}"))?;
        let overlap =
            Overlap::parse(raw.overlap.as_ref()).map_err(|e| anyhow::anyhow!("{FILE}: {e}"))?;
        let (gate_unarchived, gate_uncovered) =
            parse_gate(raw.gate.as_ref()).map_err(|e| anyhow::anyhow!("{FILE}: {e}"))?;

        if let Some(s) = &raw.shared {
            check_path(&s.path, false)
                .map_err(|why| anyhow::anyhow!("{FILE}: shared.path {why}"))?;
        }

        let id_prefixes = raw.ids.map(|i| i.prefixes).unwrap_or_default();
        for (cap, prefix) in &id_prefixes {
            if !crate::ids::is_prefix(prefix) {
                bail!(
                    "{FILE}: ids.prefixes: `{cap}` maps to `{prefix}`, which is not a prefix \
                     (an uppercase letter, then uppercase letters or digits)"
                );
            }
        }

        let mut packages: Vec<Package> = Vec::with_capacity(raw.packages.len());
        for p in raw.packages {
            check_path(&p.path, true)
                .map_err(|why| anyhow::anyhow!("{FILE}: package path {why}"))?;
            if packages.iter().any(|q| q.path == p.path) {
                bail!("{FILE}: duplicate package path `{}`", p.path);
            }
            let mut suites: Vec<Suite> = Vec::with_capacity(p.suites.len());
            for s in p.suites {
                let runner = Runner::ALL
                    .into_iter()
                    .find(|r| r.as_str() == s.runner)
                    .ok_or_else(|| {
                        anyhow::anyhow!(
                            "{FILE}: package {}: unknown runner `{}` (known: {})",
                            p.path,
                            s.runner,
                            Runner::known_list()
                        )
                    })?;
                let what = format!("{FILE}: package {}: {} suite", p.path, s.runner);
                if s.coverage.as_ref().is_some_and(|c| !c.contains("{lcov}")) {
                    bail!(
                        "{FILE}: suite {} ({}): coverage must contain {{lcov}}",
                        s.runner,
                        p.path
                    );
                }
                match (runner, &s.command, &s.report) {
                    (Runner::Junit, None, _) => bail!("{what} needs `command`"),
                    (Runner::Junit, _, None) => bail!("{what} needs `report`"),
                    (Runner::Junit, _, _) | (_, _, None) => {}
                    (_, _, Some(_)) => bail!("{what}: `report` is only for the junit runner"),
                }
                if let Some(t) = &s.test_pattern {
                    if runner != Runner::Junit {
                        bail!("{what}: `test_pattern` is only for the junit runner");
                    }
                    let re = regex::Regex::new(t)
                        .map_err(|e| anyhow::anyhow!("{what}: `test_pattern` is invalid: {e}"))?;
                    if re.captures_len() != 2 {
                        bail!("{what}: `test_pattern` needs exactly one capture group");
                    }
                }
                if let Some(r) = &s.report {
                    check_path(r, false).map_err(|why| anyhow::anyhow!("{what}: report {why}"))?;
                }
                let red_on_base = match s.red_on_base.as_deref() {
                    None => RedOnBase::Run,
                    Some(v) => RedOnBase::ALL
                        .into_iter()
                        .find(|x| x.as_str() == v)
                        .ok_or_else(|| {
                            anyhow::anyhow!(
                                "{what}: unknown red_on_base `{v}` (known: {})",
                                RedOnBase::ALL.map(RedOnBase::as_str).join(", ")
                            )
                        })?,
                };
                match (red_on_base, &s.reason) {
                    (RedOnBase::Skip, None) => {
                        bail!("{what}: red_on_base = \"skip\" needs a `reason`")
                    }
                    (RedOnBase::Run | RedOnBase::Assert, Some(_)) => {
                        bail!("{what}: `reason` is only for red_on_base = \"skip\"")
                    }
                    _ => {}
                }
                if s.allow_unverifiable.is_some() {
                    if runner == Runner::Cargo {
                        bail!(
                            "{what}: `allow_unverifiable` is not for cargo suites, which always \
                             run on base"
                        );
                    }
                    if red_on_base != RedOnBase::Skip {
                        bail!("{what}: `allow_unverifiable` is only for red_on_base = \"skip\"");
                    }
                    if suites.iter().any(|x| x.runner == runner) {
                        bail!(
                            "{what}: `allow_unverifiable` belongs on the first {} suite of the \
                             package",
                            s.runner
                        );
                    }
                }
                suites.push(Suite {
                    runner,
                    tests: s.tests,
                    command: s.command,
                    report: s.report,
                    test_pattern: s.test_pattern,
                    env: s.env,
                    setup: s.setup,
                    support: s.support,
                    red_on_base,
                    reason: s.reason,
                    allow_unverifiable: s.allow_unverifiable.unwrap_or(false),
                    coverage: s.coverage,
                });
            }
            packages.push(Package {
                path: p.path,
                sources: p.sources,
                suites,
            });
        }

        let mut cargo_env = BTreeMap::new();
        for (path, suite) in cargo_suites(&packages) {
            for (name, value) in &suite.env {
                let (first, other) = *cargo_env.entry(name).or_insert((value, path));
                if first != value {
                    let suites = if other == path {
                        format!("two cargo suites of package {path}")
                    } else {
                        format!("the cargo suites of packages {other} and {path}")
                    };
                    bail!(
                        "{FILE}: {suites} set `{name}` to different values; every Cargo run gets \
                         one environment"
                    );
                }
            }
        }

        let (drift_fail, drift_shared_permille) = match &raw.drift {
            Some(d) => {
                let t = d.shared_threshold.unwrap_or(0.5);
                if !(0.0..=1.0).contains(&t) {
                    bail!("{FILE}: [drift] shared_threshold must be between 0 and 1, got {t}");
                }
                (d.fail, (t * 1000.0).round() as u32)
            }
            None => (false, DRIFT_SHARED_PERMILLE),
        };
        let watch_stuck_after = match raw.watch.and_then(|w| w.stuck_after) {
            None => WATCH_STUCK_AFTER,
            Some(v) => v
                .as_integer()
                .filter(|n| *n >= 2)
                .and_then(|n| u32::try_from(n).ok())
                .ok_or_else(|| {
                    anyhow::anyhow!(
                        "{FILE}: watch.stuck_after must be a whole number, at least 2, got {v}"
                    )
                })?,
        };
        let test_slow_after = match raw.test.and_then(|t| t.slow_after) {
            None => TEST_SLOW_AFTER,
            Some(v) => v
                .as_integer()
                .filter(|n| *n >= 1)
                .and_then(|n| u32::try_from(n).ok())
                .ok_or_else(|| {
                    anyhow::anyhow!(
                        "{FILE}: test.slow_after must be a whole number of seconds, at least 1, got {v}"
                    )
                })?,
        };
        Ok(Config {
            schema,
            spec_root,
            spec_root_names_openspec,
            mode,
            non_source: raw.non_source,
            id_prefixes,
            packages,
            assert_helpers: raw.audit.map(|a| a.assert_helpers).unwrap_or_default(),
            drift_fail,
            drift_shared_permille,
            language: raw.language,
            watch_stuck_after,
            test_slow_after,
            stages,
            orchestrate,
            overlap,
            gate_unarchived,
            gate_uncovered,
            shared: raw.shared,
        })
    }

    /// Render the project file: fixed key order, one table per package and suite.
    pub fn to_toml(&self) -> String {
        let mut out = format!(
            "schema = {}\nspec_root = {}\nmode = {}\n",
            self.schema,
            quote(&self.spec_root),
            quote(self.mode.as_str())
        );
        if let Some(l) = &self.language {
            out.push_str(&format!("language = {}\n", quote(l)));
        }
        if !self.non_source.is_empty() {
            out.push_str(&format!("non_source = {}\n", list(&self.non_source)));
        }
        if !self.id_prefixes.is_empty() {
            out.push_str("\n[ids.prefixes]\n");
            for (cap, prefix) in &self.id_prefixes {
                out.push_str(&format!("{} = {}\n", quote(cap), quote(prefix)));
            }
        }
        for p in &self.packages {
            out.push_str(&format!(
                "\n[[package]]\npath = {}\nsources = {}\n",
                quote(&p.path),
                list(&p.sources)
            ));
            for s in &p.suites {
                out.push_str(&format!(
                    "\n[[package.suite]]\nrunner = {}\ntests = {}\n",
                    quote(s.runner.as_str()),
                    list(&s.tests)
                ));
                if let Some(c) = &s.command {
                    out.push_str(&format!("command = {}\n", quote(c)));
                }
                if let Some(r) = &s.report {
                    out.push_str(&format!("report = {}\n", quote(r)));
                }
                if let Some(t) = &s.test_pattern {
                    out.push_str(&format!("test_pattern = {}\n", quote(t)));
                }
                if !s.env.is_empty() {
                    let pairs: Vec<String> = s
                        .env
                        .iter()
                        .map(|(k, v)| format!("{} = {}", quote(k), quote(v)))
                        .collect();
                    out.push_str(&format!("env = {{ {} }}\n", pairs.join(", ")));
                }
                if let Some(c) = &s.setup {
                    out.push_str(&format!("setup = {}\n", quote(c)));
                }
                if !s.support.is_empty() {
                    out.push_str(&format!("support = {}\n", list(&s.support)));
                }
                if s.red_on_base != RedOnBase::Run {
                    out.push_str(&format!(
                        "red_on_base = {}\n",
                        quote(s.red_on_base.as_str())
                    ));
                }
                if let Some(r) = &s.reason {
                    out.push_str(&format!("reason = {}\n", quote(r)));
                }
                if s.allow_unverifiable {
                    out.push_str("allow_unverifiable = true\n");
                }
            }
        }
        out.push_str("\n# Default model per stage; uncomment to change. model = \"inherit\" uses the session's model.\n# [models]\n");
        for stage in sj_adapters::stages::Stage::ALL {
            let (model, effort) = stage.recommended();
            out.push_str(&format!(
                "# {} = {{ model = {}, effort = {} }}\n",
                stage.as_str(),
                quote(model),
                quote(effort)
            ));
        }
        out.push_str(
            "\n# Recommended sj-orchestrate settings; uncomment to use.\n# [orchestrate]\n# usage = true\n",
        );
        for (key, value) in sj_adapters::stages::ORCHESTRATE_RECOMMENDED {
            out.push_str(&format!("# {key} = {}\n", quote(value)));
        }
        out
    }

    /// The package that owns `rel` (a forward-slash path relative to the repository root): the
    /// one whose path is the longest prefix of `rel`, compared per path component.
    pub fn package_for(&self, rel: &str) -> Option<&Package> {
        self.packages
            .iter()
            .filter(|p| owns(&p.path, rel))
            .max_by_key(|p| if p.path == "." { 0 } else { p.path.len() + 1 })
    }
}

/// Each `cargo` suite, with its package's path.
fn cargo_suites(packages: &[Package]) -> impl Iterator<Item = (&str, &Suite)> {
    packages
        .iter()
        .flat_map(|p| p.suites.iter().map(move |s| (p.path.as_str(), s)))
        .filter(|(_, s)| s.runner == Runner::Cargo)
}

fn quote(s: &str) -> String {
    toml::Value::String(s.to_owned()).to_string()
}

fn list(items: &[String]) -> String {
    let quoted: Vec<String> = items.iter().map(|s| quote(s)).collect();
    format!("[{}]", quoted.join(", "))
}

fn owns(pkg: &str, rel: &str) -> bool {
    pkg == "." || rel == pkg || rel.strip_prefix(pkg).is_some_and(|r| r.starts_with('/'))
}

/// A path must be relative, use forward slashes, and have no `.`/`..`/empty components.
/// `.` alone is allowed only where it means the repository root (`allow_root`).
fn check_path(p: &str, allow_root: bool) -> std::result::Result<(), String> {
    if p == "." && allow_root {
        return Ok(());
    }
    let bad = p.is_empty()
        || p.contains('\\')
        || p.starts_with('/')
        || p.split('/').any(|c| c.is_empty() || c == "." || c == "..");
    if bad {
        Err(format!(
            "`{p}` must be relative to the repository root, use forward slashes, \
             and have no `.`, `..` or empty parts"
        ))
    } else {
        Ok(())
    }
}
