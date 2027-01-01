//! `sj adopt`: detect an existing project's packages and test runners from manifests and
//! config files, without running any tool.

use std::collections::BTreeMap;
use std::path::Path;

use anyhow::{Context, Result};
use globset::{GlobBuilder, GlobSet, GlobSetBuilder};
use serde_json::Value as Json;

use crate::config::{
    default_spec_root, is_helper_dir, Config, Package, Runner, Suite, LEGACY_SPEC_ROOT, SCHEMA,
};

/// Default vitest/jest test files.
const JS_TESTS: &str = "**/*.{test,spec}.{ts,tsx,js,jsx,mts,cts}";

/// The extensions a JS config file can have, the TypeScript ones first.
const CONFIG_EXTS: [&str; 6] = ["ts", "mts", "cts", "js", "mjs", "cjs"];

/// Suite order inside a package: unit runners first, end-to-end last.
const SUITE_ORDER: [Runner; 6] = [
    Runner::Cargo,
    Runner::Vitest,
    Runner::Jest,
    Runner::Pytest,
    Runner::Junit,
    Runner::Playwright,
];

/// The `command` adopt writes for a junit suite: the real one depends on the project.
pub(crate) const PLACEHOLDER_COMMAND: &str = "TODO: a command that writes a JUnit report";

/// The `report` adopt writes for a junit suite.
pub(crate) const PLACEHOLDER_REPORT: &str = "TODO-junit.xml";

/// Manifests of languages with no built-in runner, with the test globs of their junit suite.
const JUNIT_MANIFESTS: [(&str, &[&str]); 5] = [
    ("go.mod", &["**/*_test.go"]),
    ("Gemfile", &["spec/**/*_spec.rb", "test/**/*_test.rb"]),
    ("pom.xml", JVM_TESTS),
    ("build.gradle", JVM_TESTS),
    ("build.gradle.kts", JVM_TESTS),
];

/// Maven's and Gradle's default test files.
const JVM_TESTS: &[&str] = &["src/test/**/*.java", "src/test/**/*.kt"];

/// Directories never searched for packages.
const SKIP_DIRS: [&str; 5] = ["node_modules", ".venv", "venv", "target", ".git"];

/// Tool downloads and build output, skipped for tool detection only (CONF-057).
/// The walker already skips hidden `.terraform` and `.sst`; they guard against a later `.hidden(false)`.
const TOOL_SKIP_DIRS: [&str; 3] = [".terraform", "cdk.out", ".sst"];

/// An infrastructure or build tool: its name, whether a file name shows it is used, and the
/// `non_source` globs adopt writes for it.
struct Tool {
    name: &'static str,
    detect: fn(&str) -> bool,
    globs: &'static [&'static str],
}

/// Tools adopt declares as `non_source`, in output order.
const TOOLS: [Tool; 4] = [
    Tool {
        name: "SST",
        detect: |f| f == "sst.config.ts",
        globs: &["**/sst.config.ts", "**/sst-env.d.ts"],
    },
    Tool {
        name: "Terraform",
        detect: |f| f.ends_with(".tf"),
        globs: &["**/*.tf", "**/.terraform.lock.hcl"],
    },
    Tool {
        name: "AWS CDK",
        detect: |f| f == "cdk.json",
        globs: &["**/cdk.json", "**/cdk.context.json"],
    },
    Tool {
        name: "Docker",
        detect: |f| {
            f == "Dockerfile"
                || f.starts_with("Dockerfile.")
                || (f.starts_with("docker-compose")
                    && (f.ends_with(".yml") || f.ends_with(".yaml")))
                || f == "compose.yml"
                || f == "compose.yaml"
        },
        globs: &[
            "**/Dockerfile",
            "**/Dockerfile.*",
            "**/.dockerignore",
            "**/docker-compose*.yml",
            "**/docker-compose*.yaml",
            "**/compose.yml",
            "**/compose.yaml",
        ],
    },
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Detected {
    pub config: Config,
    /// One line per thing the user should look at, e.g. `no runner detected: packages/ui`.
    pub notes: Vec<String>,
}

/// Detect packages and runners under `root`.
pub fn detect(root: &Path) -> Result<Detected> {
    let manifests = scan(root)?;
    // path → suites found for it so far (several sources can contribute to one directory).
    let mut found: BTreeMap<String, Vec<Suite>> = BTreeMap::new();
    let mut notes = Vec::new();

    for dir in js_packages(root, &manifests.package_json)? {
        let suites = js_suites(root, &dir, &mut notes)?;
        // CONF-095: name the package's other vitest configs; adopt reads only its own.
        for file in &manifests.files {
            if parent(file) == dir && is_other_vitest_config(file_name(file)) {
                notes.push(format!(
                    "vitest: {file} is not a suite; add one by hand if its tests prove scenarios"
                ));
            }
        }
        found.entry(dir).or_default().extend(suites);
    }
    for dir in &manifests.pyproject {
        let text = read(root, &join(dir, "pyproject.toml"))?;
        let doc: toml::Table = toml::from_str(&text)
            .with_context(|| format!("cannot parse {}", join(dir, "pyproject.toml")))?;
        // A root pyproject without `[project]` is a uv workspace root or tool settings only.
        if dir == "." && !doc.contains_key("project") {
            continue;
        }
        let entry = found.entry(dir.clone()).or_default();
        if has_pytest(root, dir, &doc) {
            entry.push(Suite::new(
                Runner::Pytest,
                vec![prefix(dir, "**/test_*.py"), prefix(dir, "**/*_test.py")],
            ));
        }
    }
    for (dir, globs) in &manifests.junit {
        let mut suite = Suite::new(
            Runner::Junit,
            globs.iter().map(|g| prefix(dir, g)).collect(),
        );
        suite.command = Some(PLACEHOLDER_COMMAND.into());
        suite.report = Some(PLACEHOLDER_REPORT.into());
        found.entry(dir.clone()).or_default().push(suite);
    }
    if root.join("Cargo.toml").is_file() {
        found
            .entry(".".into())
            .or_default()
            .push(Suite::new(Runner::Cargo, vec!["**/*.rs".into()]));
    }

    let package_paths: Vec<String> = found.keys().cloned().collect();
    let packages = found
        .into_iter()
        .map(|(path, mut suites)| {
            suites.sort_by_key(|s| SUITE_ORDER.iter().position(|r| *r == s.runner));
            suites.dedup_by_key(|s| s.runner);
            if suites.is_empty() {
                notes.push(format!("no runner detected: {path}"));
            }
            let helpers = helper_dirs(root, &path, &package_paths)?;
            for s in &mut suites {
                if s.runner == Runner::Cargo {
                    continue;
                }
                s.support = support_for(&helpers, &s.tests)?;
                // CONF-041: support files skip the scenario check, so say so.
                for g in &s.support {
                    notes.push(format!(
                        "support: {g} (not source; overlaid on base; remove it if this folder holds product code)"
                    ));
                }
                if s.runner == Runner::Junit {
                    // Adopt knows no lockfile for these; the user fills in the whole suite.
                    notes.push(format!(
                        "placeholder: set command and report for {path}:junit"
                    ));
                    // CONF-070: the default test pattern finds no Java method.
                    if JVM_TESTS.iter().any(|g| s.tests.contains(&prefix(&path, g))) {
                        notes.push(format!(
                            "java: set test_pattern for {path}:junit to find Java tests"
                        ));
                    }
                    continue;
                }
                s.setup = setup_for(root, &path, s.runner);
                if s.setup.is_none() {
                    notes.push(format!(
                        "no lockfile: declare setup for {path}:{}",
                        s.runner.as_str()
                    ));
                }
            }
            let cargo_only = !suites.is_empty() && suites.iter().all(|s| s.runner == Runner::Cargo);
            let sources = match (path.as_str(), cargo_only) {
                (".", true) => vec!["**/*.rs".to_string()],
                (".", false) => vec!["**".to_string()],
                _ => vec![prefix(&path, "**")],
            };
            Ok(Package {
                path,
                sources,
                suites,
            })
        })
        .collect::<Result<_>>()?;

    // Files that can show a tool: not under tool downloads or build output.
    let tool_files: Vec<&str> = manifests
        .files
        .iter()
        .map(String::as_str)
        .filter(|f| !f.split('/').any(|p| TOOL_SKIP_DIRS.contains(&p)))
        .collect();
    let tools = detected_tools(&tool_files);
    // CONF-056: name what each tool's globs take out of the scenario check.
    for t in &tools {
        notes.push(format!(
            "non_source: {} detected: {} (need no scenario; remove any you want specified)",
            t.name,
            t.globs.join(", ")
        ));
    }
    // CONF-053: the CDK app is ordinary code and stays source; say where it is.
    for dir in tool_files
        .iter()
        .filter(|f| file_name(f) == "cdk.json")
        .map(|f| parent(f))
    {
        notes.push(format!(
            "non_source: CDK app code in {dir} stays source; add its folders to non_source if it will have no scenarios"
        ));
    }

    Ok(Detected {
        config: Config {
            schema: SCHEMA,
            spec_root: default_spec_root(root),
            // The written file holds the `spec_root` key.
            spec_root_names_openspec: default_spec_root(root) == LEGACY_SPEC_ROOT,
            mode: Default::default(),
            non_source: tools
                .iter()
                .flat_map(|t| t.globs.iter().map(|g| (*g).to_string()))
                .collect(),
            id_prefixes: Default::default(),
            packages,
            assert_helpers: Vec::new(),
            drift_fail: false,
            drift_shared_permille: crate::config::DRIFT_SHARED_PERMILLE,
            language: None,
            watch_stuck_after: crate::config::WATCH_STUCK_AFTER,
            test_slow_after: crate::config::TEST_SLOW_AFTER,
            stages: Default::default(),
            orchestrate: Default::default(),
            overlap: Default::default(),
            gate_unarchived: Default::default(),
            gate_uncovered: Default::default(),
            shared: None,
        },
        notes,
    })
}

/// Helper folders (root-relative, sorted) inside package `dir`, outside its nested packages.
/// A helper folder inside another one is covered by the outer one and not listed, and so is
/// one under a `tests/` folder, which the gate always overlays.
fn helper_dirs(root: &Path, dir: &str, packages: &[String]) -> Result<Vec<String>> {
    let base = if dir == "." {
        root.to_path_buf()
    } else {
        root.join(dir)
    };
    // Nested packages (root-relative) whose folders belong to them, not to `dir`.
    let nested: Vec<String> = packages
        .iter()
        .filter(|p| *p != dir && owns(dir, p))
        .cloned()
        .collect();
    let walk_root = root.to_path_buf();
    let walker = ignore::WalkBuilder::new(&base)
        .sort_by_file_path(|a, b| a.cmp(b))
        .filter_entry(move |e| {
            let name = e.file_name().to_str().unwrap_or("");
            e.depth() == 0
                || !(e.file_type().is_some_and(|t| t.is_dir())
                    && (SKIP_DIRS.contains(&name) || nested.contains(&rel(&walk_root, e.path()))))
        })
        .build();
    let mut out: Vec<String> = Vec::new();
    for entry in walker {
        let entry = entry?;
        let is_helper = entry.depth() > 0
            && entry.file_type().is_some_and(|t| t.is_dir())
            && entry.file_name().to_str().is_some_and(is_helper_dir);
        let rel = rel(root, entry.path());
        let under_tests = rel.split('/').any(|p| p == "tests");
        if is_helper && !under_tests && !out.iter().any(|o| owns(o, &rel)) {
            out.push(rel);
        }
    }
    out.sort();
    Ok(out)
}

/// `<folder>/**` for each helper folder the suite's `tests` globs do not already cover (CONF-039).
fn support_for(helpers: &[String], tests: &[String]) -> Result<Vec<String>> {
    let mut set = GlobSetBuilder::new();
    for t in tests {
        set.add(GlobBuilder::new(t).literal_separator(true).build()?);
    }
    let set = set.build()?;
    Ok(helpers
        .iter()
        .filter(|h| !set.is_match(format!("{h}/x")))
        .map(|h| format!("{h}/**"))
        .collect())
}

/// Lockfiles that name a JS package manager, with its frozen install command (CONF-035, 036).
pub(crate) const JS_LOCKS: [(&str, &str); 5] = [
    ("pnpm-lock.yaml", "pnpm install --frozen-lockfile"),
    ("package-lock.json", "npm ci"),
    ("yarn.lock", "yarn install --frozen-lockfile"),
    ("bun.lock", "bun install --frozen-lockfile"),
    ("bun.lockb", "bun install --frozen-lockfile"),
];

/// Lockfiles that name a Python environment manager, with its frozen sync command.
pub(crate) const PY_LOCKS: [(&str, &str); 1] = [("uv.lock", "uv sync --frozen")];

/// The base `setup` for a suite: the install command of the first lockfile in the package's
/// folder or its nearest parent up to the root. A base worktree has no installed dependencies.
fn setup_for(root: &Path, dir: &str, runner: Runner) -> Option<String> {
    let locks: &[(&str, &str)] = match runner {
        Runner::Vitest | Runner::Jest | Runner::Playwright => &JS_LOCKS,
        Runner::Pytest => &PY_LOCKS,
        Runner::Cargo | Runner::Junit => return None,
    };
    let mut cur = if dir == "." {
        root.to_path_buf()
    } else {
        root.join(dir)
    };
    loop {
        if let Some((_, cmd)) = locks.iter().find(|(f, _)| cur.join(f).is_file()) {
            return Some((*cmd).to_string());
        }
        if cur == root || !cur.pop() {
            return None;
        }
    }
}

/// The tools one of the files shows, in table order.
fn detected_tools(files: &[&str]) -> Vec<&'static Tool> {
    TOOLS
        .iter()
        .filter(|t| files.iter().any(|f| (t.detect)(file_name(f))))
        .collect()
}

/// Directories (relative, forward slashes, `.` for the root) holding each kind of manifest,
/// and every file seen (root-relative), for tool detection.
struct Manifests {
    package_json: Vec<String>,
    pyproject: Vec<String>,
    /// Directories holding a [`JUNIT_MANIFESTS`] file, with the test globs of all they hold.
    junit: BTreeMap<String, Vec<&'static str>>,
    files: Vec<String>,
}

fn scan(root: &Path) -> Result<Manifests> {
    let walker = ignore::WalkBuilder::new(root)
        .sort_by_file_path(|a, b| a.cmp(b))
        .filter_entry(|e| {
            e.depth() == 0
                || !(e.file_type().is_some_and(|t| t.is_dir())
                    && e.file_name()
                        .to_str()
                        .is_some_and(|n| SKIP_DIRS.contains(&n)))
        })
        .build();
    let mut m = Manifests {
        package_json: Vec::new(),
        pyproject: Vec::new(),
        junit: BTreeMap::new(),
        files: Vec::new(),
    };
    for entry in walker {
        let entry = entry?;
        if !entry.file_type().is_some_and(|t| t.is_file()) {
            continue;
        }
        m.files.push(rel(root, entry.path()));
        let Some(name) = entry.file_name().to_str() else {
            continue;
        };
        let dir = rel(root, entry.path().parent().unwrap_or(root));
        match name {
            "package.json" => m.package_json.push(dir),
            "pyproject.toml" => m.pyproject.push(dir),
            _ => {
                if let Some((_, globs)) = JUNIT_MANIFESTS.iter().find(|(f, _)| *f == name) {
                    let seen = m.junit.entry(dir).or_default();
                    for g in *globs {
                        if !seen.contains(g) {
                            seen.push(g);
                        }
                    }
                }
            }
        }
    }
    Ok(m)
}

/// JS packages: workspace members when the root declares a workspace, else the outermost
/// `package.json` directories.
fn js_packages(root: &Path, dirs: &[String]) -> Result<Vec<String>> {
    let patterns = match workspace_patterns(root)? {
        Some(p) => p,
        // No workspace: every package.json that is not inside another package.
        None => {
            return Ok(dirs
                .iter()
                .filter(|d| !dirs.iter().any(|outer| *outer != **d && owns(outer, d)))
                .cloned()
                .collect());
        }
    };
    let (include, exclude) = globsets(&patterns)?;
    Ok(dirs
        .iter()
        .filter(|d| *d != "." && include.is_match(d.as_str()) && !exclude.is_match(d.as_str()))
        .cloned()
        .collect())
}

/// Workspace member globs from `pnpm-workspace.yaml` or the root `package.json` `workspaces`.
fn workspace_patterns(root: &Path) -> Result<Option<Vec<String>>> {
    let pnpm = root.join("pnpm-workspace.yaml");
    if pnpm.is_file() {
        return Ok(Some(pnpm_packages(&std::fs::read_to_string(pnpm)?)));
    }
    let pj = root.join("package.json");
    if !pj.is_file() {
        return Ok(None);
    }
    let v: Json = serde_json::from_str(&std::fs::read_to_string(&pj)?)
        .context("cannot parse package.json")?;
    let ws = match v.get("workspaces") {
        Some(Json::Array(a)) => a,
        Some(Json::Object(o)) => match o.get("packages") {
            Some(Json::Array(a)) => a,
            _ => return Ok(None),
        },
        _ => return Ok(None),
    };
    Ok(Some(
        ws.iter()
            .filter_map(|x| x.as_str().map(str::to_owned))
            .collect(),
    ))
}

/// The `packages:` list of a pnpm workspace file, read line by line (block or flow style).
fn pnpm_packages(text: &str) -> Vec<String> {
    let clean = |s: &str| {
        s.split(" #")
            .next()
            .unwrap_or("")
            .trim()
            .trim_matches(|c| c == '\'' || c == '"')
            .to_string()
    };
    let mut out = Vec::new();
    let mut inside = false;
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("packages:") {
            let rest = rest.trim();
            if let Some(flow) = rest.strip_prefix('[') {
                let flow = flow.split(']').next().unwrap_or("");
                out.extend(flow.split(',').map(clean).filter(|s| !s.is_empty()));
                return out;
            }
            inside = true;
            continue;
        }
        if !inside {
            continue;
        }
        let t = line.trim_start();
        if t.is_empty() || t.starts_with('#') {
            continue;
        }
        if line.starts_with(|c: char| !c.is_whitespace()) && !t.starts_with('-') {
            break;
        }
        if let Some(item) = t.strip_prefix('-') {
            let item = clean(item);
            if !item.is_empty() {
                out.push(item);
            }
        }
    }
    out
}

fn globsets(patterns: &[String]) -> Result<(GlobSet, GlobSet)> {
    let mut inc = GlobSetBuilder::new();
    let mut exc = GlobSetBuilder::new();
    for p in patterns {
        let (set, pat) = match p.strip_prefix('!') {
            Some(neg) => (&mut exc, neg),
            None => (&mut inc, p.as_str()),
        };
        let pat = pat.trim_start_matches("./").trim_end_matches('/');
        set.add(GlobBuilder::new(pat).literal_separator(true).build()?);
    }
    Ok((inc.build()?, exc.build()?))
}

fn js_suites(root: &Path, dir: &str, notes: &mut Vec<String>) -> Result<Vec<Suite>> {
    let text = read(root, &join(dir, "package.json"))?;
    let v: Json = serde_json::from_str(&text)
        .with_context(|| format!("cannot parse {}", join(dir, "package.json")))?;
    let has_dep = |name: &str| {
        ["dependencies", "devDependencies"]
            .iter()
            .any(|k| v.get(k).and_then(|d| d.get(name)).is_some())
    };
    let has_config = |stem: &str| config_file(root, dir, stem).is_some();
    // `"test": "vitest run"` names the runner even when the workspace root installs it.
    let test_script = v
        .get("scripts")
        .and_then(|s| s.get("test"))
        .and_then(Json::as_str)
        .unwrap_or("");
    let in_script = |bin: &str| {
        test_script
            .split(|c: char| !(c.is_alphanumeric() || c == '-' || c == '_' || c == '@' || c == '/'))
            .any(|w| w == bin || w.ends_with(&format!("/{bin}")))
    };
    // Root dependencies count only where there are tests to run, so a workspace that
    // installs vitest at the root doesn't give every package an empty suite.
    let root_deps = if dir == "." {
        None
    } else {
        root_dep_names(root)
    };
    let mut has_tests = None;
    let mut from_root = |dep: &str| {
        root_deps
            .as_ref()
            .is_some_and(|d| d.iter().any(|n| n == dep))
            && *has_tests.get_or_insert_with(|| has_js_test_file(root, dir))
    };

    let mut suites = Vec::new();
    for (runner, dep, stem) in [
        (Runner::Vitest, "vitest", "vitest.config"),
        (Runner::Jest, "jest", "jest.config"),
    ] {
        if has_dep(dep) || has_config(stem) || in_script(dep) || from_root(dep) {
            let mut tests = vec![prefix(dir, JS_TESTS)];
            let config = config_file(root, dir, stem).filter(|_| runner == Runner::Vitest);
            if let Some(file) = config {
                match std::fs::read(&file).map(|b| vitest_include(&String::from_utf8_lossy(&b))) {
                    Ok(Include::Globs(g)) => tests = g.iter().map(|g| prefix(dir, g)).collect(),
                    Ok(Include::Unusable) | Err(_) => notes.push(format!(
                        "vitest: could not use include from {}; check the tests of {dir}:vitest",
                        rel(root, &file)
                    )),
                    Ok(Include::Absent) => {}
                }
            }
            suites.push(Suite::new(runner, tests));
        }
    }
    if has_dep("@playwright/test") || has_config("playwright.config") {
        let test_dir = config_file(root, dir, "playwright.config")
            .and_then(|f| std::fs::read_to_string(f).ok())
            .and_then(|t| playwright_test_dir(&t))
            .unwrap_or_else(|| "e2e".into());
        suites.push(Suite::new(
            Runner::Playwright,
            vec![prefix(dir, &format!("{test_dir}/**"))],
        ));
    }
    Ok(suites)
}

/// Names in the root `package.json`'s `dependencies` and `devDependencies`.
fn root_dep_names(root: &Path) -> Option<Vec<String>> {
    let text = std::fs::read_to_string(root.join("package.json")).ok()?;
    let v: Json = serde_json::from_str(&text).ok()?;
    Some(
        ["dependencies", "devDependencies"]
            .iter()
            .filter_map(|k| v.get(k).and_then(Json::as_object))
            .flat_map(|o| o.keys().cloned())
            .collect(),
    )
}

/// Whether package `dir` holds a file matching the default JS test glob, outside
/// `node_modules` and the other skipped folders.
fn has_js_test_file(root: &Path, dir: &str) -> bool {
    let Ok(glob) = GlobBuilder::new(JS_TESTS).literal_separator(true).build() else {
        return false;
    };
    let m = glob.compile_matcher();
    let base = root.join(dir);
    ignore::WalkBuilder::new(&base)
        .filter_entry(|e| {
            e.depth() == 0
                || !(e.file_type().is_some_and(|t| t.is_dir())
                    && e.file_name()
                        .to_str()
                        .is_some_and(|n| SKIP_DIRS.contains(&n)))
        })
        .build()
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().is_some_and(|t| t.is_file()))
        .any(|e| e.path().strip_prefix(&base).is_ok_and(|r| m.is_match(r)))
}

pub(crate) fn config_file(root: &Path, dir: &str, stem: &str) -> Option<std::path::PathBuf> {
    config_paths(dir, stem)
        .map(|p| root.join(p))
        .find(|p| p.is_file())
}

/// The paths a `<stem>` config file of `dir` can have, relative to the root, first wins.
pub(crate) fn config_paths<'a>(dir: &'a str, stem: &'a str) -> impl Iterator<Item = String> + 'a {
    CONFIG_EXTS
        .iter()
        .map(move |ext| join(dir, &format!("{stem}.{ext}")))
}

/// Whether `name` is `vitest.<x>.config.<ext>` or `vitest.config.<x>.<ext>`, other than a
/// type declaration: `.d.ts`, `.d.mts` or `.d.cts`.
fn is_other_vitest_config(name: &str) -> bool {
    let Some((stem, ext)) = name
        .strip_prefix("vitest.")
        .and_then(|rest| rest.rsplit_once('.'))
    else {
        return false;
    };
    let declaration = stem.ends_with(".d") && CONFIG_EXTS[..3].contains(&ext);
    if declaration || !CONFIG_EXTS.contains(&ext) {
        return false;
    }
    let before = stem.strip_suffix(".config");
    let after = stem.strip_prefix("config.");
    before.or(after).is_some_and(|n| !n.is_empty())
}

/// What a vitest config says about its test files.
#[derive(Debug, PartialEq, Eq)]
enum Include {
    /// Nothing: the default globs apply.
    Absent,
    /// A literal `test.include`, relative to the package.
    Globs(Vec<String>),
    /// Something the default globs may not match.
    Unusable,
}

/// Read `test.include` from a config's text, without running it.
fn vitest_include(text: &str) -> Include {
    let Some(tokens) = js_tokens(text) else {
        let named = text.split(|c: char| !is_js_word(c)).any(|w| w == "include");
        return if named {
            Include::Unusable
        } else {
            Include::Absent
        };
    };
    // For each open bracket: whether it is `{`, the property whose value is being read, and
    // its token's index.
    let mut open: Vec<(bool, Option<&str>, usize)> = Vec::new();
    // For the top level and each open bracket: whether it sits inside a condition, and
    // whether one has started at this level.
    let mut conditions = vec![(false, false)];
    let mut include = None;
    let (mut moved, mut projects) = (false, false);
    for (i, token) in tokens.iter().enumerate() {
        match token {
            Token::Punct('{' | '[' | '(') => {
                let inside = conditions.last().is_some_and(|&(a, b)| a || b);
                conditions.push((inside, false));
            }
            Token::Punct('}' | ']' | ')') => {
                conditions.pop();
            }
            _ => {
                let before = i.checked_sub(1).map(|p| &tokens[p]);
                if let (Some(now), Some(level)) =
                    (starts_condition(token, before), conditions.last_mut())
                {
                    level.1 = now;
                }
            }
        }
        let (name, quoted) = match token {
            Token::Punct(c @ ('{' | '[' | '(')) => {
                open.push((*c == '{', None, i));
                continue;
            }
            Token::Punct('}' | ']' | ')') => {
                open.pop();
                continue;
            }
            Token::Punct(',' | ';') => {
                if let Some(top) = open.last_mut() {
                    top.1 = None;
                }
                continue;
            }
            Token::Word(w) => (w.as_str(), false),
            Token::Str(s) => (s.as_str(), true),
            _ => continue,
        };
        // A key follows `{` or `,`, so a ternary's `:` doesn't make one.
        let after = i.checked_sub(1).map(|p| &tokens[p]);
        if !matches!(open.last(), Some((true, ..)))
            || !matches!(after, Some(Token::Punct('{' | ',')))
        {
            continue;
        }
        let next = tokens.get(i + 1);
        let colon = next == Some(&Token::Punct(':'));
        // `{ include }`, or a method.
        let short = !quoted && matches!(next, Some(Token::Punct(',' | '}' | '(')));
        if !colon && !short {
            continue;
        }
        let path: Vec<&str> = open[..open.len() - 1].iter().filter_map(|f| f.1).collect();
        match (path.as_slice(), name) {
            ([], "root") | (["test"], "root" | "dir") => moved = true,
            (["test"], "projects" | "workspace") => projects = true,
            (["test"], "include") => {
                let whole = open
                    .last()
                    .is_some_and(|f| is_whole_value(tokens.as_slice(), f.2));
                let unsure = conditions.last().is_some_and(|&(a, b)| a || b);
                include = Some(match include {
                    None if colon && whole && !unsure => string_array(&tokens[i + 2..]),
                    _ => None,
                });
            }
            _ => {}
        }
        if let Some(top) = open.last_mut().filter(|_| colon) {
            top.1 = Some(name);
        }
    }
    match include {
        _ if projects => Include::Unusable,
        None => Include::Absent,
        Some(Some(globs)) if !moved => Include::Globs(globs),
        Some(_) => Include::Unusable,
    }
}

/// Whether `token`, after `before`, starts (`true`) or ends (`false`) a conditional
/// expression or statement at its level.
fn starts_condition(token: &Token, before: Option<&Token>) -> Option<bool> {
    match token {
        Token::Punct('?' | '&' | '|') => Some(true),
        Token::Punct(',' | ';') => Some(false),
        Token::Word(w) => match w.as_str() {
            "if" | "else" | "case" => Some(true),
            "export" | "const" | "let" | "var" => Some(false),
            // `if (x) return`, `else return` and `case y: return` stay conditional.
            "return" => match before {
                Some(Token::Punct(')' | ':')) => None,
                Some(Token::Word(w)) if w == "else" => None,
                _ => Some(false),
            },
            _ => None,
        },
        _ => None,
    }
}

/// Whether the object opened at `tokens[start]` is all of a property's value, not one side
/// of a condition or a spread.
fn is_whole_value(tokens: &[Token], start: usize) -> bool {
    let keyed = matches!(
        &tokens[..start],
        [
            ..,
            Token::Punct('{' | ','),
            Token::Word(_) | Token::Str(_),
            Token::Punct(':')
        ]
    );
    let mut depth = 0usize;
    for (i, token) in tokens.iter().enumerate().skip(start) {
        match token {
            Token::Punct('{') => depth += 1,
            Token::Punct('}') => depth -= 1,
            _ => continue,
        }
        if depth == 0 {
            let next = tokens.get(i + 1);
            return keyed && matches!(next, Some(Token::Punct(',' | '}')));
        }
    }
    false
}

/// The globs of a non-empty array of plain strings that is a property's whole value.
fn string_array(tokens: &[Token]) -> Option<Vec<String>> {
    let mut rest = tokens.strip_prefix(&[Token::Punct('[')])?;
    let mut globs = Vec::new();
    loop {
        let (Token::Str(s), tail) = rest.split_first()? else {
            return None;
        };
        globs.push(package_glob(s)?);
        rest = match tail {
            [Token::Punct(','), Token::Punct(']'), after @ ..]
            | [Token::Punct(']'), after @ ..] => {
                let ends = matches!(after.first(), Some(Token::Punct(',' | '}')));
                return ends.then_some(globs);
            }
            [Token::Punct(','), more @ ..] => more,
            _ => return None,
        };
    }
}

/// `glob` without a leading `./`, when vitest and globset read it alike and it stays inside
/// the package. An allow-list: globset compiles some other syntax but matches nothing with it.
fn package_glob(glob: &str) -> Option<String> {
    let glob = glob.trim_start_matches("./");
    let plain = |c: char| c.is_alphanumeric() || "_-.@+~$ ".contains(c);
    let mut chars = glob.chars();
    // Inside `{…}`: the current alternative is empty, and there was a `,`.
    let mut brace: Option<(bool, bool)> = None;
    let mut last = None;
    while let Some(c) = chars.next() {
        match c {
            '{' if brace.is_none() => brace = Some((true, false)),
            // globset and picomatch read `**` inside braces differently.
            '*' if brace.is_some() && last == Some('*') => return None,
            ',' => match brace {
                Some((false, _)) => brace = Some((true, true)),
                _ => return None,
            },
            '}' if brace == Some((false, true)) => brace = None,
            '.' if brace.is_some() && last == Some('.') => return None,
            '/' if matches!(brace, Some((true, _))) => return None,
            '[' => {
                let mut empty = true;
                loop {
                    match chars.next()? {
                        ']' if !empty => break,
                        c if plain(c) => empty = false,
                        _ => return None,
                    }
                }
            }
            c if plain(c) || "/*?".contains(c) => {}
            _ => return None,
        }
        if let Some(b) = brace.as_mut().filter(|_| !matches!(c, '{' | ',')) {
            b.0 = false;
        }
        last = Some(c);
    }
    let inside = !glob.is_empty() && !glob.starts_with('/') && !glob.split('/').any(|p| p == "..");
    let compiles = GlobBuilder::new(glob)
        .literal_separator(true)
        .build()
        .is_ok();
    (brace.is_none() && inside && compiles).then(|| glob.to_string())
}

/// A JavaScript token, as far as [`vitest_include`] needs one.
#[derive(Debug, PartialEq, Eq)]
enum Token {
    Word(String),
    /// A string or template without `${}`, escapes left as written.
    Str(String),
    Punct(char),
    /// A regular expression or a template with `${}`.
    Other,
}

fn is_js_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_' || c == '$'
}

/// The tokens of `text` without comments. `None` when it ends inside a string, comment or
/// bracket, or its brackets don't match.
fn js_tokens(text: &str) -> Option<Vec<Token>> {
    let c: Vec<char> = text.chars().collect();
    let mut i = 0;
    // The closers still expected; a backtick stands for the `}` of a template's `${`.
    let mut open = Vec::new();
    let mut out = Vec::new();
    while i < c.len() {
        let ch = c[i];
        let next = c.get(i + 1).copied();
        i += 1;
        match ch {
            _ if ch.is_whitespace() => {}
            '/' if next == Some('/') => {
                while c.get(i).is_some_and(|&c| c != '\n') {
                    i += 1;
                }
            }
            '/' if next == Some('*') => {
                i += 1;
                while !(*c.get(i)? == '*' && c.get(i + 1) == Some(&'/')) {
                    i += 1;
                }
                i += 2;
            }
            '/' if regex_may_start(out.last()) => {
                let mut class = false;
                loop {
                    match *c.get(i)? {
                        '\n' => return None,
                        '\\' => i += 1,
                        '[' => class = true,
                        ']' => class = false,
                        '/' if !class => break,
                        _ => {}
                    }
                    i += 1;
                }
                i += 1;
                out.push(Token::Other);
            }
            '\'' | '"' => {
                let start = i;
                while *c.get(i)? != ch {
                    match c[i] {
                        '\n' => return None,
                        '\\' => i += 2,
                        _ => i += 1,
                    }
                }
                out.push(Token::Str(c[start..i].iter().collect()));
                i += 1;
            }
            '`' => match template(&c, &mut i)? {
                Some(s) => out.push(Token::Str(s)),
                None => {
                    open.push('`');
                    out.push(Token::Punct('$'));
                }
            },
            '}' if open.last() == Some(&'`') => {
                if template(&c, &mut i)?.is_some() {
                    open.pop();
                    out.push(Token::Other);
                }
            }
            '{' | '[' | '(' => {
                open.push(match ch {
                    '{' => '}',
                    '[' => ']',
                    _ => ')',
                });
                out.push(Token::Punct(ch));
            }
            '}' | ']' | ')' => {
                if open.pop() != Some(ch) {
                    return None;
                }
                out.push(Token::Punct(ch));
            }
            _ if is_js_word(ch) => {
                let start = i - 1;
                while c.get(i).is_some_and(|&c| is_js_word(c)) {
                    i += 1;
                }
                out.push(Token::Word(c[start..i].iter().collect()));
            }
            _ => out.push(Token::Punct(ch)),
        }
    }
    open.is_empty().then_some(out)
}

/// The rest of a template from `i`: its text, or `None` inside at a `${`.
fn template(c: &[char], i: &mut usize) -> Option<Option<String>> {
    let start = *i;
    loop {
        match *c.get(*i)? {
            '`' => {
                *i += 1;
                return Some(Some(c[start..*i - 1].iter().collect()));
            }
            '$' if c.get(*i + 1) == Some(&'{') => {
                *i += 2;
                return Some(None);
            }
            '\\' => *i += 2,
            _ => *i += 1,
        }
    }
}

/// Whether a `/` after `last` starts a regular expression rather than divides.
fn regex_may_start(last: Option<&Token>) -> bool {
    match last {
        None => true,
        Some(Token::Punct(c)) => !matches!(c, ')' | ']'),
        Some(Token::Word(w)) => matches!(w.as_str(), "return" | "typeof" | "case" | "yield"),
        Some(Token::Str(_) | Token::Other) => false,
    }
}

/// `testDir` when it is a plain string literal, without a leading `./` or trailing `/`.
pub(crate) fn playwright_test_dir(config: &str) -> Option<String> {
    let re = regex::Regex::new(r#"testDir\s*:\s*['"`]([^'"`$]+)['"`]"#).ok()?;
    let d = re.captures(config)?.get(1)?.as_str();
    let d = d.trim_start_matches("./").trim_end_matches('/');
    (!d.is_empty() && !d.starts_with('/') && !d.split('/').any(|c| c == ".."))
        .then(|| d.to_string())
}

/// pytest as a dependency anywhere a Python project lists them, a `[tool.pytest.ini_options]`
/// table, or a `pytest.ini` / `conftest.py` in the package or its `tests/`.
fn has_pytest(root: &Path, dir: &str, doc: &toml::Table) -> bool {
    let mut deps: Vec<String> = Vec::new();
    let mut strings = |v: Option<&toml::Value>| {
        if let Some(a) = v.and_then(|v| v.as_array()) {
            deps.extend(a.iter().filter_map(|x| x.as_str().map(str::to_owned)));
        }
    };
    let project = doc.get("project");
    strings(project.and_then(|p| p.get("dependencies")));
    for table in [
        project.and_then(|p| p.get("optional-dependencies")),
        doc.get("dependency-groups"),
    ]
    .into_iter()
    .flatten()
    {
        if let Some(t) = table.as_table() {
            for v in t.values() {
                strings(Some(v));
            }
        }
    }
    let tool = doc.get("tool");
    strings(
        tool.and_then(|t| t.get("uv"))
            .and_then(|u| u.get("dev-dependencies")),
    );
    let poetry_dep = tool.and_then(|t| t.get("poetry")).is_some_and(|p| {
        let in_table = |t: Option<&toml::Value>| t.and_then(|t| t.get("pytest")).is_some();
        in_table(p.get("dev-dependencies"))
            || p.get("group")
                .and_then(|g| g.as_table())
                .is_some_and(|g| g.values().any(|grp| in_table(grp.get("dependencies"))))
    });
    let ini = tool
        .and_then(|t| t.get("pytest"))
        .and_then(|p| p.get("ini_options"))
        .is_some();
    let files = ["pytest.ini", "conftest.py", "tests/conftest.py"]
        .iter()
        .any(|f| root.join(join(dir, f)).is_file());
    deps.iter().any(|d| is_pytest_req(d)) || poetry_dep || ini || files
}

/// A requirement string naming `pytest` itself, e.g. `pytest>=8` or `pytest[testing]; python_version>"3"`.
fn is_pytest_req(req: &str) -> bool {
    let name: String = req
        .trim()
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
        .collect();
    name.eq_ignore_ascii_case("pytest")
}

fn owns(outer: &str, inner: &str) -> bool {
    outer == "."
        || inner
            .strip_prefix(outer)
            .is_some_and(|r| r.starts_with('/'))
}

fn prefix(dir: &str, glob: &str) -> String {
    if dir == "." {
        glob.to_string()
    } else {
        format!("{dir}/{glob}")
    }
}

fn join(dir: &str, file: &str) -> String {
    prefix(dir, file)
}

fn read(root: &Path, rel: &str) -> Result<String> {
    std::fs::read_to_string(root.join(rel)).with_context(|| format!("cannot read {rel}"))
}

/// The last component of a root-relative path.
fn file_name(rel: &str) -> &str {
    rel.rsplit('/').next().unwrap_or(rel)
}

/// The folder of a root-relative path, `.` for the root.
fn parent(rel: &str) -> &str {
    rel.rsplit_once('/').map_or(".", |(dir, _)| dir)
}

fn rel(root: &Path, p: &Path) -> String {
    let r = p
        .strip_prefix(root)
        .unwrap_or(p)
        .to_string_lossy()
        .replace('\\', "/");
    if r.is_empty() {
        ".".into()
    } else {
        r
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn globs(g: &[&str]) -> Include {
        Include::Globs(g.iter().map(|g| (*g).to_string()).collect())
    }

    #[test]
    fn include_is_read_past_comments_strings_and_regexes() {
        let text = r#"// include: ["no"] {
/* test: { */
const a = /[/"'`{]/g, b = `${ { x: "}" }.x } {`, c = 4 / 2;
export default { plugins: [{ test: { include: ["no"] } }], test: {
  name: ok ? "root" : dir, "include": [`a/**/{b,c}/[de]?.ts`,],
  typecheck: { include: ["no"] },
} };
"#;
        assert_eq!(vitest_include(text), globs(&["a/**/{b,c}/[de]?.ts"]));
    }

    #[test]
    fn what_adopt_cant_follow_is_unusable() {
        for text in [
            "export default { test: { include } }",
            "export default { test: { include: [] } }",
            r#"export default { test: { include: ["a"] as const } }"#,
            r#"export default { test: { include: ["a"].concat(b) } }"#,
            r#"export default { test: { include: ["a"], include: ["b"] } }"#,
            "export default { test: { include: [`${d}/a`] } }",
            r#"export default { test: { include: ["a\\b"] } }"#,
            "export default { test: { include: [\"é",
            r#"export default { ...(process.env.CI ? { test: { include: ["ci/**/*.test.ts"] } } : {}) }"#,
            r#"export default process.env.CI ? { test: { include: ["ci/**/*.test.ts"] } } : {}"#,
            r#"export default process.env.CI ? defineConfig({ test: { include: ["a"] } }) : {}"#,
            r#"export default defineConfig(() => { if (ci) { return { test: { include: ["a"] } } } return {} })"#,
            r#"export default defineConfig(() => { if (ci) return { test: { include: ["a"] } }; return {} })"#,
            r#"export default defineConfig(() => { switch (m) { case "ci": return { test: { include: ["a"] } } } })"#,
            "include )",
            r#"export default { test: { ...(process.env.CI ? { include: ["ci/**/*.test.ts"] } : {}) } }"#,
            r#"export default { test: process.env.CI ? { include: ["ci/**/*.test.ts"] } : {} }"#,
        ] {
            assert_eq!(vitest_include(text), Include::Unusable, "{text}");
        }
        for text in [
            "const ci = a || b\nexport default defineConfig({ test: { include: [\"a\"] } })",
            r#"export default mergeConfig(base, defineConfig({ test: { retry: ci ? 2 : 0, include: ["a"] } }))"#,
            r#"export default defineConfig(({ mode }) => { const x = mode ? 1 : 2; return { define: { y: x || 3 }, test: { include: ["a"] } } })"#,
        ] {
            assert_eq!(vitest_include(text), globs(&["a"]), "{text}");
        }
        for text in ["", "é /* ü", "export default { ...base, root: 'x' }"] {
            assert_eq!(vitest_include(text), Include::Absent, "{text}");
        }
    }

    #[cfg(unix)]
    #[test]
    fn a_vitest_config_that_cant_be_read_is_unusable() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("package.json"), "{}").unwrap();
        let config = dir.path().join("vitest.config.ts");
        std::fs::write(&config, "").unwrap();
        std::fs::set_permissions(&config, std::fs::Permissions::from_mode(0o000)).unwrap();
        // Root reads it anyway.
        if std::fs::read(&config).is_ok() {
            return;
        }
        let mut notes = Vec::new();
        js_suites(dir.path(), ".", &mut notes).unwrap();
        assert_eq!(notes.len(), 1, "{notes:?}");
    }

    #[test]
    fn only_the_shared_glob_syntax_is_kept() {
        assert_eq!(package_glob("./a/*.ts").as_deref(), Some("a/*.ts"));
        for glob in [
            "",
            "{a}",
            "{,a}",
            "{a,}",
            "{a..b,c}",
            "{a,{b,c}}",
            "{/a,b}",
            "a[",
            "a[]",
            "a}",
            "a,b",
            ".//a",
            "a/../b",
            "{a,**}/b",
            "{**/a,b}",
        ] {
            assert_eq!(package_glob(glob), None, "{glob}");
        }
        let both = "{src,test}/**/*.test.ts";
        assert_eq!(package_glob(both).as_deref(), Some(both));
    }
}
