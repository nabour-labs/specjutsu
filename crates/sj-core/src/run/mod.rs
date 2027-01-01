//! `sj test`: choose the tests in scope, run them, and join results to scenario IDs.

pub mod affected;
pub mod suite;

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use anyhow::{bail, Result};
use regex::Regex;
use serde::Serialize;
use sj_runners::cargo::cargo_test_detailed_env;
pub use sj_runners::cargo::Outcome;

use crate::config::Runner;
use crate::{spec, testscan, trace};

/// Most failure-output lines shown per failing test.
pub const EXCERPT_LINES: usize = 20;

/// What `sj test [SCOPE]` runs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Scope {
    All,
    /// Only the tests mapped to this scenario ID.
    Scenario(String),
    /// A configured package path (every suite in it), or otherwise one Cargo package by name.
    Package(String),
    /// Every suite of one runner in a package: `<package>:<runner>`.
    Suite {
        package: String,
        runner: String,
    },
    /// What the branch's changes could break (`sj test --affected`).
    Affected(affected::Affected),
}

impl Scope {
    /// A scope shaped like a scenario ID (`PREFIX-NNN`) is a scenario; anything else is a package.
    pub fn parse(arg: Option<&str>) -> Scope {
        static ID: OnceLock<Regex> = OnceLock::new();
        let id = ID.get_or_init(|| Regex::new(r"^[A-Z][A-Z0-9]*-[0-9]+$").unwrap());
        match arg {
            None => Scope::All,
            Some(s) if id.is_match(s) => Scope::Scenario(s.to_string()),
            Some(s) => match s.rsplit_once(':') {
                Some((package, runner)) if !package.is_empty() && !runner.is_empty() => {
                    Scope::Suite {
                        package: package.to_string(),
                        runner: runner.to_string(),
                    }
                }
                _ => Scope::Package(s.to_string()),
            },
        }
    }
}

/// How to invoke the runner for a scope.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Selection {
    pub cargo_args: Vec<String>,
    pub filters: Vec<String>,
    /// For a scenario scope: the mapped test names and their IDs. Results for other names are dropped.
    pub only: Option<BTreeMap<String, Vec<String>>>,
    /// Test function name → mapped scenario IDs, for every test in source.
    pub ids: BTreeMap<String, Vec<String>>,
    /// Names of the mapped tests that are property tests.
    pub property: BTreeSet<String>,
    /// For a scenario scope: each mapped test name → the number of files with a test of it, and
    /// the number of test functions of it, among the files the run builds for the scenario.
    pub copies: BTreeMap<String, (usize, usize)>,
}

/// The first lines of a failure's output.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Excerpt {
    pub lines: Vec<String>,
    /// Lines cut after the limit.
    pub omitted: usize,
}

/// The first `limit` lines, plus any later line that states the failure (RUN-022), in order.
/// `omitted` counts only the lines left out.
pub fn excerpt(text: &str, limit: usize) -> Excerpt {
    let all: Vec<&str> = text.lines().collect();
    let mut lines: Vec<String> = all.iter().take(limit).map(|l| l.to_string()).collect();
    let mut kept = lines.len();
    for l in all.iter().skip(limit) {
        if is_failure_line(l) {
            lines.push(l.to_string());
            kept += 1;
        }
    }
    Excerpt {
        lines,
        omitted: all.len() - kept,
    }
}

/// Whether a line looks like a failure message: a panic, an assertion, its left/right values,
/// an error, or an expected/received pair.
fn is_failure_line(line: &str) -> bool {
    let t = line.trim_start();
    line.contains("panicked at")
        || line.contains("assertion")
        || t.starts_with("left:")
        || t.starts_with("right:")
        || line.contains("Error")
        || line.contains("expected")
        || line.contains("received")
}

/// `ms` milliseconds as seconds to one decimal place, halves rounded up: 31204 is `31.2`,
/// 7250 is `7.3` (RUN-020).
pub fn format_secs(ms: u64) -> String {
    let tenths = (ms + 50) / 100;
    format!("{}.{}", tenths / 10, tenths % 10)
}

/// One test that ran.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TestCase {
    /// libtest path, e.g. `tests::foo` or `foo`.
    pub path: String,
    pub result: Outcome,
    pub ids: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub excerpt: Option<Excerpt>,
    /// The input a failing property test printed (LEDGER-013).
    #[serde(skip)]
    pub counterexample: Option<String>,
    /// Milliseconds the runner reported for the test; `None` for Cargo, which reports none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ms: Option<u64>,
}

/// The outcome of `sj test`, independent of the runner.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct TestRun {
    pub pass: bool,
    pub build_failed: bool,
    pub passed: usize,
    pub failed: usize,
    pub ignored: usize,
    /// Runner cases behind the counts: an `.each`/parametrize test counts once in
    /// `passed`/`failed`/`ignored` but once per case here.
    pub cases: usize,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub build_errors: Vec<String>,
    pub tests: Vec<TestCase>,
    /// Selected Cargo tests that reported no result because a test binary stopped early.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub lost: Vec<Lost>,
    /// For a scenario scope: the selected test names and IDs (used to record build failures).
    #[serde(skip)]
    pub selected: Vec<(String, Vec<String>)>,
    /// Each suite that ran, in order.
    pub suites: Vec<SuiteRun>,
    /// For a scenario scope: the suites that built but ran none of its mapped tests there. A
    /// suite with a lost test is left out (RUN-079).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub not_run: Vec<String>,
    /// Selected tests that could not build while other suites ran (recorded as build-failed).
    #[serde(skip)]
    pub partial_build_failed: Vec<(String, Vec<String>)>,
    /// Combined stdout and stderr bytes of every runner process.
    #[serde(skip)]
    pub raw_bytes: u64,
    /// The scenarios the run ran whole, as its records carry it (LEDGER-037).
    #[serde(skip)]
    pub whole: Option<Vec<String>>,
}

/// A selected test that reported no result because a test binary stopped early (RUN-063).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Lost {
    /// The test's function name.
    pub name: String,
    pub ids: Vec<String>,
}

/// One suite's part of a run.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct SuiteRun {
    /// `<package>:<runner>`.
    pub name: String,
    pub pass: bool,
    pub build_failed: bool,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub build_errors: Vec<String>,
}

/// Work out what to run for `scope`. A scenario with no mapped test is an error.
pub fn resolve(root: &Path, spec_root: &Path, scope: &Scope) -> Result<Selection> {
    let config = crate::config::load(root)?;
    let scenarios = spec::load_with_shared(root, &root.join(spec_root), &config)?.scenarios();
    let tests = testscan::scan_tree(root)?;
    let report = trace::build_report(&scenarios, &tests);
    let mut ids: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut property = BTreeSet::new();
    for m in &report.mapped {
        for t in &m.tests {
            if t.property {
                property.insert(t.name.clone());
            }
            let v = ids.entry(t.name.clone()).or_default();
            if !v.contains(&m.id) {
                v.push(m.id.clone());
            }
        }
    }
    let mut sel = Selection {
        ids,
        property,
        ..Selection::default()
    };
    match scope {
        Scope::All | Scope::Suite { .. } => sel.cargo_args.push("--workspace".into()),
        Scope::Package(p) => sel.cargo_args.extend(["-p".to_string(), p.clone()]),
        Scope::Affected(a) => match &a.cargo {
            affected::CargoPick::Workspace => sel.cargo_args.push("--workspace".into()),
            affected::CargoPick::Members(m) => {
                for p in m {
                    sel.cargo_args.extend(["-p".to_string(), p.clone()]);
                }
            }
            affected::CargoPick::None => bail!("no Cargo member is affected"),
        },
        Scope::Scenario(id) => {
            let Some(m) = report.mapped.iter().find(|m| &m.id == id) else {
                bail!("scenario {id} has no mapped test");
            };
            let names: BTreeSet<&str> = m.tests.iter().map(|t| t.name.as_str()).collect();
            let mut only: BTreeMap<String, Vec<String>> = names
                .iter()
                .map(|n| (n.to_string(), sel.ids[*n].clone()))
                .collect();
            let files: BTreeSet<&Path> = m.tests.iter().map(|t| t.file.as_path()).collect();
            let picked = test_targets(root, files.iter().copied());
            match &picked {
                Some((pkg, targets)) => {
                    sel.cargo_args.extend(["-p".to_string(), pkg.clone()]);
                    for t in targets {
                        sel.cargo_args.extend(["--test".to_string(), t.clone()]);
                    }
                    // Only this scenario's test files run, so a result carries the IDs of
                    // the tests of that name in those files, not of a same-named test in
                    // another binary (RUN-052).
                    for (name, ids) in only.iter_mut() {
                        ids.retain(|i| {
                            report.mapped.iter().any(|o| {
                                &o.id == i
                                    && o.tests.iter().any(|t| {
                                        &t.name == name && files.contains(t.file.as_path())
                                    })
                            })
                        });
                    }
                }
                None => sel.cargo_args.push("--workspace".into()),
            }
            // Every test of the name counts, mapped or not: the filter selects it, and its
            // result has the same name. That takes in the other modules of a picked target.
            let built = |file: &Path| {
                files.contains(file)
                    || picked.as_ref().is_some_and(|(pkg, targets)| {
                        file_target(&root.join(file))
                            .is_some_and(|f| &f.package == pkg && targets.contains(&f.name))
                    })
            };
            sel.copies = names
                .iter()
                .map(|n| {
                    let of_name: Vec<&Path> = tests
                        .iter()
                        .filter(|t| t.name == *n && built(&t.file))
                        .map(|t| t.file.as_path())
                        .collect();
                    let in_files: BTreeSet<&Path> = of_name.iter().copied().collect();
                    (n.to_string(), (in_files.len(), of_name.len()))
                })
                .collect();
            sel.filters = names.iter().map(|n| n.to_string()).collect();
            sel.only = Some(only);
        }
    }
    Ok(sel)
}

/// The one package and its integration-test targets holding every file, or `None` when
/// any file is in another kind of target or the files span packages (RUN-027).
fn test_targets<'a>(
    root: &Path,
    files: impl Iterator<Item = &'a Path>,
) -> Option<(String, BTreeSet<String>)> {
    let mut pkg: Option<String> = None;
    let mut targets = BTreeSet::new();
    for file in files {
        let file = if file.is_absolute() {
            file.to_path_buf()
        } else {
            root.join(file)
        };
        let found = file_target(&file)?;
        if pkg.as_ref().is_some_and(|p| p != &found.package) {
            return None;
        }
        pkg = Some(found.package);
        targets.insert(found.name);
    }
    Some((pkg?, targets))
}

/// The test target that builds one test file.
pub(crate) struct FileTarget {
    pub package: String,
    pub name: String,
    /// The package's folder.
    pub dir: PathBuf,
    /// The target's root file, relative to `dir`: the file itself, or the `main.rs` it is a
    /// module of.
    pub root_file: PathBuf,
}

/// The package and test target of one test file, for `sj test` and `sj gate` alike.
pub(crate) fn file_target(file: &Path) -> Option<FileTarget> {
    let mut dir = file.parent()?;
    loop {
        let manifest = dir.join("Cargo.toml");
        if let Ok(text) = std::fs::read_to_string(&manifest) {
            let doc: toml::Value = toml::from_str(&text).ok()?;
            let name = doc.get("package")?.get("name")?.as_str()?.to_string();
            let rel = file.strip_prefix(dir).ok()?;
            // A file under `tests/<d>/` is a module of `tests/<d>/main.rs`, when that
            // file exists (RUN-058).
            let parts: Vec<&str> = rel.iter().filter_map(|c| c.to_str()).collect();
            let main = match parts.as_slice() {
                ["tests", d, _, ..] => Some(Path::new("tests").join(d).join("main.rs")),
                _ => None,
            }
            .filter(|m| dir.join(m).is_file());
            let mut module_of = None;
            for t in doc
                .get("test")
                .and_then(|t| t.as_array())
                .into_iter()
                .flatten()
            {
                let n = t.get("name").and_then(|v| v.as_str());
                // A `[[test]]` with no `path` uses Cargo's default: `tests/<name>.rs`, or
                // else `tests/<name>/main.rs`.
                let p = t
                    .get("path")
                    .and_then(|v| v.as_str())
                    .map(String::from)
                    .or_else(|| {
                        [format!("tests/{}.rs", n?), format!("tests/{}/main.rs", n?)]
                            .into_iter()
                            .find(|p| dir.join(p).is_file())
                    });
                if let (Some(n), Some(p)) = (n, p) {
                    let declared = Path::new(&p.replace('\\', "/"))
                        .components()
                        .filter(|c| !matches!(c, std::path::Component::CurDir))
                        .collect::<PathBuf>();
                    if declared == rel {
                        return Some(FileTarget {
                            package: name,
                            name: n.to_string(),
                            dir: dir.to_path_buf(),
                            root_file: declared,
                        });
                    }
                    if Some(&declared) == main.as_ref() {
                        module_of = Some((n.to_string(), declared));
                    }
                }
            }
            if let Some((n, root_file)) = module_of {
                return Some(FileTarget {
                    package: name,
                    name: n,
                    dir: dir.to_path_buf(),
                    root_file,
                });
            }
            // RUN-032: with `autotests = false`, only declared `[[test]]`s are targets.
            if doc
                .get("package")
                .and_then(|p| p.get("autotests"))
                .and_then(|v| v.as_bool())
                == Some(false)
            {
                return None;
            }
            let (target, root_file) = match (parts.as_slice(), main) {
                (["tests", f], _) => (f.strip_suffix(".rs")?, rel.to_path_buf()),
                (["tests", d, ..], Some(main)) => (*d, main),
                _ => return None,
            };
            return Some(FileTarget {
                package: name,
                name: target.to_string(),
                dir: dir.to_path_buf(),
                root_file,
            });
        }
        dir = dir.parent()?;
    }
}

/// Run every suite in `scope` and join the results to scenario IDs.
pub fn run_tests(root: &Path, spec_root: &Path, scope: &Scope) -> Result<TestRun> {
    run_tests_limited(root, spec_root, scope, EXCERPT_LINES)
}

/// As `run_tests`, with failure excerpts of `limit` leading lines (RUN-023: `usize::MAX`
/// keeps the whole output).
pub fn run_tests_limited(
    root: &Path,
    spec_root: &Path,
    scope: &Scope,
    limit: usize,
) -> Result<TestRun> {
    let config = crate::config::load(root)?;
    if config.packages.iter().all(|p| p.suites.is_empty()) {
        bail!(
            "no test suite in {} (no Cargo.toml, and specjutsu.toml lists no suites); run `sj adopt`",
            root.display()
        );
    }
    let has_non_cargo = config
        .packages
        .iter()
        .flat_map(|p| &p.suites)
        .any(|s| s.runner != Runner::Cargo);
    // A package or suite scope is planned below, whatever the runners.
    if !has_non_cargo && !matches!(scope, Scope::Package(_) | Scope::Suite { .. }) {
        // Cargo only: one run of the whole scope.
        let (mut run, complete) = run_cargo(root, spec_root, scope, limit, &config.cargo_env())?;
        let name = config
            .packages
            .iter()
            .find(|p| !p.suites.is_empty())
            .map(|p| format!("{}:cargo", p.path))
            .unwrap_or_default();
        let ran = run.passed + run.failed + run.lost.len();
        if ran_none(scope, run.build_failed, ran) {
            run.pass = false;
            run.not_run.push(name.clone());
        }
        run.suites.push(SuiteRun {
            name,
            pass: run.pass,
            build_failed: run.build_failed,
            build_errors: run.build_errors.clone(),
        });
        run.whole = ran_whole(scope, run.pass && complete);
        return Ok(run);
    }

    let scenarios = spec::load_with_shared(root, &root.join(spec_root), &config)?.scenarios();
    let scan = testscan::scan_project(root, &config)?;
    let report = trace::build_report(&scenarios, &scan.tests);
    let mut ids: BTreeMap<(PathBuf, String), Vec<String>> = BTreeMap::new();
    for m in &report.mapped {
        for t in &m.tests {
            let v = ids.entry((t.file.clone(), t.name.clone())).or_default();
            if !v.contains(&m.id) {
                v.push(m.id.clone());
            }
        }
    }

    // (package index, suite index, what to run, cargo scope for a cargo suite)
    let mut plans: Vec<(usize, usize, suite::Pick, Option<Scope>)> = Vec::new();
    let suites_of = |pi: usize| (0..config.packages[pi].suites.len()).map(move |si| (pi, si));
    match scope {
        Scope::All => {
            for pi in 0..config.packages.len() {
                for (pi, si) in suites_of(pi) {
                    plans.push((pi, si, suite::Pick::All, Some(Scope::All)));
                }
            }
        }
        // A package with no suites has nothing to plan: its path is read as a member name.
        Scope::Package(p) => match config
            .packages
            .iter()
            .position(|x| &x.path == p && !x.suites.is_empty())
        {
            Some(pi) => {
                for (pi, si) in suites_of(pi) {
                    let cargo = cargo_scope_of(root, &config, pi, si)?;
                    plans.push((pi, si, suite::Pick::All, cargo));
                }
            }
            None => {
                let cargo = config.packages.iter().enumerate().find_map(|(pi, x)| {
                    x.suites
                        .iter()
                        .position(|s| s.runner == Runner::Cargo)
                        .map(|si| (pi, si))
                });
                let Some((pi, si)) = cargo else {
                    bail!("no package `{p}` in specjutsu.toml");
                };
                plans.push((pi, si, suite::Pick::All, Some(scope.clone())));
            }
        },
        Scope::Suite { package, runner } => {
            let Some(pi) = config.packages.iter().position(|x| &x.path == package) else {
                bail!("no package `{package}` in specjutsu.toml");
            };
            let mut found = false;
            for (pi, si) in suites_of(pi) {
                let kind = config.packages[pi].suites[si].runner;
                if kind.as_str() == runner {
                    found = true;
                    let cargo = cargo_scope_of(root, &config, pi, si)?;
                    plans.push((pi, si, suite::Pick::All, cargo));
                }
            }
            if !found {
                bail!("package `{package}` has no `{runner}` suite");
            }
        }
        Scope::Affected(a) => {
            for pi in 0..config.packages.len() {
                for (pi, si) in suites_of(pi) {
                    let (pkg, s) = (&config.packages[pi], &config.packages[pi].suites[si]);
                    if a.runs(&pkg.path, s.runner) {
                        plans.push((pi, si, suite::Pick::All, Some(scope.clone())));
                    }
                }
            }
        }
        Scope::Scenario(id) => {
            let Some(m) = report.mapped.iter().find(|m| &m.id == id) else {
                bail!("scenario {id} has no mapped test");
            };
            let mut by_suite: BTreeMap<(usize, usize), Vec<testscan::TestFn>> = BTreeMap::new();
            for t in &m.tests {
                let (Some(pkg), Some(runner)) = (&t.package, t.suite) else {
                    continue;
                };
                let Some(pi) = config.packages.iter().position(|x| &x.path == pkg) else {
                    continue;
                };
                // Cargo runs the workspace, so a package's Cargo suites share one run.
                let si = if runner == Runner::Cargo {
                    config.packages[pi]
                        .suites
                        .iter()
                        .position(|s| s.runner == runner)
                } else {
                    t.suite_index
                };
                let Some(si) = si else {
                    continue;
                };
                if let Some(full) = scan
                    .tests
                    .iter()
                    .find(|x| x.file == t.file && x.name == t.name)
                {
                    by_suite.entry((pi, si)).or_default().push(full.clone());
                }
            }
            for ((pi, si), tests) in by_suite {
                plans.push((pi, si, suite::Pick::Tests(tests), Some(scope.clone())));
            }
        }
    }
    // One Cargo run covers the whole scope, so keep only the first Cargo plan.
    let mut cargo_planned = false;
    plans.retain(|&(pi, si, ..)| {
        config.packages[pi].suites[si].runner != Runner::Cargo
            || !std::mem::replace(&mut cargo_planned, true)
    });

    let mut run = TestRun::default();
    // No suite lost a test's result: its runner succeeded, or every selected test reported.
    let mut complete = true;
    for (pi, si, pick, cargo_scope) in plans {
        let pkg = &config.packages[pi];
        let s = &pkg.suites[si];
        let name = format!("{}:{}", pkg.path, s.runner.as_str());
        if s.runner == Runner::Cargo {
            let (mut sub, sub_complete) = run_cargo(
                root,
                spec_root,
                cargo_scope.as_ref().unwrap_or(&Scope::All),
                limit,
                &config.cargo_env(),
            )?;
            complete &= sub_complete;
            run.passed += sub.passed;
            run.failed += sub.failed;
            run.ignored += sub.ignored;
            run.cases += sub.cases;
            run.raw_bytes += sub.raw_bytes;
            run.tests.extend(sub.tests);
            run.selected.extend(sub.selected.iter().cloned());
            if sub.build_failed {
                run.partial_build_failed.extend(sub.selected);
            }
            let ran = sub.passed + sub.failed + sub.lost.len();
            run.lost.extend(sub.lost);
            if ran_none(scope, sub.build_failed, ran) {
                sub.pass = false;
                run.not_run.push(name.clone());
            }
            run.suites.push(SuiteRun {
                name,
                pass: sub.pass,
                build_failed: sub.build_failed,
                build_errors: sub.build_errors,
            });
            continue;
        }

        let traced: Vec<testscan::TestFn> = scan
            .tests
            .iter()
            .filter(|t| {
                t.package.as_deref() == Some(pkg.path.as_str()) && t.suite_index == Some(si)
            })
            .cloned()
            .collect();
        let ids_of = |t: &testscan::TestFn| {
            ids.get(&(t.file.clone(), t.name.clone()))
                .cloned()
                .unwrap_or_default()
        };
        let scenario_scope = matches!(pick, suite::Pick::Tests(_));
        if let suite::Pick::Tests(picked) = &pick {
            for t in picked {
                run.selected.push((
                    format!(
                        "{}::{}",
                        t.file.to_string_lossy().replace('\\', "/"),
                        t.name
                    ),
                    ids_of(t),
                ));
            }
        }
        let res = suite::run_suite(root, &config, pkg, s, &traced, &pick)?;
        run.raw_bytes += res.output_bytes;
        let mut sr = SuiteRun {
            name,
            ..SuiteRun::default()
        };
        if res.no_report || (scenario_scope && res.failed_before_tests) {
            sr.build_failed = true;
            sr.build_errors = res.build_errors;
            if let suite::Pick::Tests(picked) = &pick {
                for t in picked {
                    run.partial_build_failed.push((
                        format!(
                            "{}::{}",
                            t.file.to_string_lossy().replace('\\', "/"),
                            t.name
                        ),
                        ids_of(t),
                    ));
                }
            }
            run.suites.push(sr);
            continue;
        }
        if let suite::Pick::Tests(picked) = &pick {
            complete &= res.exit_ok
                || picked.iter().all(|p| {
                    res.joined.iter().any(|j| {
                        j.outcome != suite::JoinedOutcome::BuildFailed
                            && j.test.is_some_and(|i| {
                                traced[i].file == p.file && traced[i].name == p.name
                            })
                    })
                });
        }
        let mut failed = 0;
        let ran_before = run.passed + run.failed;
        for j in res.joined {
            let tids = j.test.map(|i| ids_of(&traced[i])).unwrap_or_default();
            let result = match j.outcome {
                suite::JoinedOutcome::Passed => Outcome::Passed,
                suite::JoinedOutcome::Failed => Outcome::Failed,
                suite::JoinedOutcome::Skipped => Outcome::Ignored,
                suite::JoinedOutcome::BuildFailed => {
                    // A file's own case that its hooked tests report is not listed twice.
                    if j.test.is_none() && res.hook_failed.iter().any(|h| h.file == j.path) {
                        continue;
                    }
                    let first = j
                        .message
                        .as_deref()
                        .and_then(|m| m.lines().next())
                        .unwrap_or("failed to load");
                    sr.build_errors.push(format!("{}: {first}", j.path));
                    // A file that failed to load is evidence for the traced tests in it,
                    // whatever the run's scope: their scenarios are red (compile).
                    if j.test.is_some() {
                        run.partial_build_failed.push((j.path.clone(), tids));
                    }
                    continue;
                }
            };
            run.cases += j.cases;
            match result {
                Outcome::Passed => run.passed += 1,
                Outcome::Failed => {
                    run.failed += 1;
                    failed += 1;
                }
                Outcome::Ignored => run.ignored += 1,
            }
            run.tests.push(TestCase {
                path: j.path,
                result,
                ids: tids,
                excerpt: (result == Outcome::Failed)
                    .then(|| j.message.as_deref().map(|m| excerpt(m, limit)))
                    .flatten(),
                counterexample: (result == Outcome::Failed
                    && j.test.is_some_and(|i| traced[i].property))
                .then(|| {
                    j.message
                        .as_deref()
                        .and_then(crate::counterexample::counterexample)
                })
                .flatten(),
                ms: j.ms,
            });
        }
        // A test a throwing hook covers is a build failure, once, whatever it reported.
        for h in res.hook_failed {
            let t = &traced[h.test];
            let file = t.file.to_string_lossy().replace('\\', "/");
            let path = format!("{file}::{}", t.name);
            let line = format!("{file}: {}", h.message);
            if !sr.build_errors.contains(&line) {
                sr.build_errors.push(line);
            }
            if !run.partial_build_failed.iter().any(|(p, _)| *p == path) {
                run.partial_build_failed.push((path, ids_of(t)));
            }
        }
        sr.pass = failed == 0 && sr.build_errors.is_empty() && (scenario_scope || res.exit_ok);
        let ran = run.passed + run.failed - ran_before;
        if ran_none(scope, !sr.build_errors.is_empty(), ran) {
            sr.pass = false;
            run.not_run.push(sr.name.clone());
        }
        run.suites.push(sr);
    }

    run.build_failed = !run.suites.is_empty() && run.suites.iter().all(|s| s.build_failed);
    if run.build_failed {
        run.partial_build_failed.clear();
    }
    run.build_errors = if run.suites.len() == 1 {
        run.suites[0].build_errors.clone()
    } else {
        run.suites
            .iter()
            .filter(|s| s.build_failed)
            .flat_map(|s| {
                std::iter::once(format!("{}:", s.name))
                    .chain(s.build_errors.iter().map(|l| format!("  {l}")))
            })
            .collect()
    };
    run.pass = !run.suites.is_empty() && run.suites.iter().all(|s| s.pass);
    run.whole = ran_whole(scope, run.pass && complete);
    Ok(run)
}

/// What suite `si` of package `pi` gives Cargo when its package is the scope: the package's
/// members for a Cargo suite, an error when it holds none.
fn cargo_scope_of(
    root: &Path,
    config: &crate::config::Config,
    pi: usize,
    si: usize,
) -> Result<Option<Scope>> {
    let pkg = &config.packages[pi];
    // With no `Cargo.toml`, `run_cargo` reports that.
    if pkg.suites[si].runner != Runner::Cargo || !root.join("Cargo.toml").is_file() {
        return Ok(None);
    }
    match affected::package_members(root, config, &pkg.path)? {
        // The selection `--affected` makes of named members.
        Some(m) if !m.is_empty() => Ok(Some(Scope::Affected(affected::Affected {
            cargo: affected::CargoPick::Members(m),
            ..Default::default()
        }))),
        _ => bail!("package `{}` holds no Cargo member", pkg.path),
    }
}

/// Whether a suite of a scenario run built but reported none of the mapped tests there as
/// passed or failed (RUN-067) and lost none of them (RUN-079): `ran` counts all three.
fn ran_none(scope: &Scope, build_failed: bool, ran: usize) -> bool {
    matches!(scope, Scope::Scenario(_)) && !build_failed && ran == 0
}

/// A record's `whole` for a run of `scope`: only an unscoped or a scenario run that `passed`
/// and lost no result ran anything whole.
fn ran_whole(scope: &Scope, passed: bool) -> Option<Vec<String>> {
    match scope {
        Scope::All if passed => None,
        Scope::Scenario(id) if passed => Some(vec![id.clone()]),
        _ => Some(Vec::new()),
    }
}

/// Run the Cargo suite at `root` (a Cargo project) and join results to scenario IDs. Also
/// returns whether no result was lost: cargo succeeded, or every selected test reported one.
fn run_cargo(
    root: &Path,
    spec_root: &Path,
    scope: &Scope,
    limit: usize,
    env: &sj_runners::cargo::Env,
) -> Result<(TestRun, bool)> {
    if !root.join("Cargo.toml").is_file() {
        bail!(
            "no Cargo.toml in {}; sj test supports Cargo projects only for now",
            root.display()
        );
    }
    let sel = resolve(root, spec_root, scope)?;
    let args: Vec<&str> = sel.cargo_args.iter().map(String::as_str).collect();
    let filters: Vec<&str> = sel.filters.iter().map(String::as_str).collect();
    let d = cargo_test_detailed_env(root, &args, &filters, env)?;
    let selected: Vec<(String, Vec<String>)> = sel
        .only
        .as_ref()
        .map(|o| o.iter().map(|(n, i)| (n.clone(), i.clone())).collect())
        .unwrap_or_default();
    if d.build_failed {
        let run = TestRun {
            build_failed: true,
            build_errors: d.build_errors,
            selected,
            raw_bytes: d.output_bytes,
            ..TestRun::default()
        };
        return Ok((run, false));
    }
    let mut run = TestRun {
        selected,
        raw_bytes: d.output_bytes,
        ..TestRun::default()
    };
    for r in &d.run.results {
        let name = r.path.rsplit("::").next().unwrap_or(&r.path);
        if let Some(only) = &sel.only {
            if !only.contains_key(name) {
                continue;
            }
        }
        run.cases += 1;
        match r.outcome {
            Outcome::Passed => run.passed += 1,
            Outcome::Failed => run.failed += 1,
            Outcome::Ignored => run.ignored += 1,
        }
        let failure = (r.outcome == Outcome::Failed)
            .then(|| d.failures.get(&r.path))
            .flatten();
        run.tests.push(TestCase {
            path: r.path.clone(),
            result: r.outcome,
            ids: sel
                .only
                .as_ref()
                .and_then(|o| o.get(name))
                .or(sel.ids.get(name))
                .cloned()
                .unwrap_or_default(),
            excerpt: failure.map(|t| excerpt(t, limit)),
            counterexample: failure
                .filter(|_| sel.property.contains(name))
                .and_then(|t| crate::counterexample::counterexample(t)),
            ms: None,
        });
    }
    // Each selected name with its reported results, files and test functions.
    let counts: Vec<_> = sel
        .only
        .iter()
        .flatten()
        .map(|(name, ids)| {
            let reported = run
                .tests
                .iter()
                .filter(|t| t.path.rsplit("::").next() == Some(name))
                .count();
            (name, ids, reported, sel.copies[name])
        })
        .collect();
    // By file, so `#[cfg]` alternatives of one test in one file don't need a result each.
    let complete = d.run.success
        || (sel.only.is_some() && counts.iter().all(|(_, _, n, (files, _))| n >= files));
    // A test binary that stopped early loses the tests that didn't report (RUN-063), one per
    // test function of the name (RUN-064).
    if d.stopped_early {
        for (name, ids, reported, (_, fns)) in counts {
            run.lost.extend((reported..fns).map(|_| Lost {
                name: name.clone(),
                ids: ids.clone(),
            }));
        }
    }
    // With a post-filter, a dropped unrelated failure must not fail the run.
    run.pass = run.failed == 0 && run.lost.is_empty() && (sel.only.is_some() || d.run.success);
    Ok((run, complete))
}
