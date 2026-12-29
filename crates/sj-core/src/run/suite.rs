//! Non-Cargo suites: the command each runner gets, and joining its JUnit report to traced tests.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use anyhow::{bail, Result};

use crate::config::{Config, Package, Runner, Suite};
use crate::testscan::TestFn;

/// What to run in a suite.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Pick {
    /// The whole suite.
    All,
    /// Only these traced tests (paths relative to the repository root).
    Tests(Vec<TestFn>),
}

/// A process to start.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Invocation {
    pub program: String,
    pub args: Vec<String>,
    pub cwd: PathBuf,
    pub env: BTreeMap<String, String>,
}

/// The package directory on disk.
pub fn package_dir(root: &Path, pkg: &Package) -> PathBuf {
    if pkg.path == "." {
        root.to_path_buf()
    } else {
        root.join(&pkg.path)
    }
}

/// The report a `junit` suite's command writes, if it declares one.
pub fn declared_report(root: &Path, pkg: &Package, suite: &Suite) -> Option<PathBuf> {
    suite
        .report
        .as_ref()
        .map(|r| package_dir(root, pkg).join(r))
}

/// The command for `suite` in `pkg`, writing its JUnit report to `report` (ignored by `junit`,
/// which writes its declared report).
pub fn invocation(
    root: &Path,
    pkg: &Package,
    suite: &Suite,
    pick: &Pick,
    report: &Path,
) -> Result<Invocation> {
    let cwd = package_dir(root, pkg);
    let report = report.to_string_lossy().into_owned();
    let tests: &[TestFn] = match pick {
        Pick::All => &[],
        Pick::Tests(t) => t,
    };
    let mut env = BTreeMap::new();

    let (launcher, args): (Vec<String>, Vec<String>) = match suite.runner {
        Runner::Cargo => bail!("cargo suites run through cargo_test_detailed"),
        Runner::Junit => {
            let Some(cmd) = &suite.command else {
                bail!("package {}: junit suite needs `command`", pkg.path);
            };
            let shell = if cfg!(windows) {
                vec!["cmd".to_string(), "/C".into()]
            } else {
                vec!["sh".to_string(), "-c".into()]
            };
            (shell, vec![cmd.clone()])
        }
        Runner::Vitest | Runner::Jest | Runner::Playwright => {
            let bin = match suite.runner {
                Runner::Vitest => "vitest",
                Runner::Jest => "jest",
                _ => "playwright",
            };
            let mut args: Vec<String> = Vec::new();
            match suite.runner {
                Runner::Vitest => {
                    args.extend(
                        ["run", "--reporter=default", "--reporter=junit"].map(String::from),
                    );
                    args.push(format!("--outputFile.junit={report}"));
                    // A package without test files is an empty pass, not a failed suite.
                    args.push("--passWithNoTests".into());
                    args.extend(js_files_and_titles(&cwd, root, tests));
                }
                Runner::Jest => {
                    args.extend(
                        [
                            "--ci",
                            "--reporters=default",
                            "--reporters=jest-junit",
                            "--passWithNoTests",
                        ]
                        .map(String::from),
                    );
                    args.extend(js_files_and_titles(&cwd, root, tests));
                    env.insert("JEST_JUNIT_OUTPUT_FILE".into(), report.clone());
                    env.insert("JEST_JUNIT_ADD_FILE_ATTRIBUTE".into(), "true".into());
                    env.insert("JEST_JUNIT_CLASSNAME".into(), "{classname}".into());
                    env.insert("JEST_JUNIT_TITLE".into(), "{title}".into());
                    env.insert("JEST_JUNIT_ANCESTOR_SEPARATOR".into(), " > ".into());
                }
                _ => {
                    args.extend(["test", "--reporter=junit"].map(String::from));
                    args.extend(
                        tests
                            .iter()
                            .map(|t| format!("{}:{}", rel_to(&cwd, root, &t.file), t.line)),
                    );
                    env.insert("PLAYWRIGHT_JUNIT_OUTPUT_NAME".into(), report.clone());
                }
            }
            let launcher = match &suite.command {
                Some(c) => split(c),
                None => node_launcher(root, &cwd, bin),
            };
            (launcher, args)
        }
        Runner::Pytest => {
            let mut args = vec![
                format!("--junitxml={report}"),
                "-o".into(),
                "junit_family=xunit1".into(),
            ];
            args.extend(
                tests
                    .iter()
                    .map(|t| format!("{}::{}", rel_to(&cwd, root, &t.file), t.name)),
            );
            let launcher = match &suite.command {
                Some(c) => split(c),
                None if has_up(root, &cwd, "uv.lock") => {
                    vec!["uv".into(), "run".into(), "pytest".into()]
                }
                None => {
                    let py = if cfg!(windows) { "python" } else { "python3" };
                    vec![py.into(), "-m".into(), "pytest".into()]
                }
            };
            (launcher, args)
        }
    };

    for (k, v) in &suite.env {
        env.insert(k.clone(), v.clone());
    }
    let mut it = launcher.into_iter();
    let Some(program) = it.next() else {
        bail!("package {}: empty `command`", pkg.path);
    };
    let mut all: Vec<String> = it.collect();
    all.extend(args);
    Ok(Invocation {
        program,
        args: all,
        cwd,
        env,
    })
}

/// `pnpm exec`, `yarn` or `npx --no-install`, from the nearest lockfile between `dir` and `root`.
fn node_launcher(root: &Path, dir: &Path, bin: &str) -> Vec<String> {
    let mut cur = Some(dir);
    while let Some(d) = cur {
        if d.join("pnpm-lock.yaml").is_file() {
            return vec!["pnpm".into(), "exec".into(), bin.into()];
        }
        if d.join("yarn.lock").is_file() {
            return vec!["yarn".into(), bin.into()];
        }
        if d.join("package-lock.json").is_file() || d == root {
            break;
        }
        cur = d.parent();
    }
    vec!["npx".into(), "--no-install".into(), bin.into()]
}

/// Whether `file` exists in `dir` or a parent up to and including `root`.
fn has_up(root: &Path, dir: &Path, file: &str) -> bool {
    let mut cur = Some(dir);
    while let Some(d) = cur {
        if d.join(file).is_file() {
            return true;
        }
        if d == root {
            return false;
        }
        cur = d.parent();
    }
    false
}

/// Test files (relative to the package) and a `-t` pattern of their leaf titles.
fn js_files_and_titles(cwd: &Path, root: &Path, tests: &[TestFn]) -> Vec<String> {
    if tests.is_empty() {
        return Vec::new();
    }
    let mut files: Vec<String> = tests.iter().map(|t| rel_to(cwd, root, &t.file)).collect();
    files.sort();
    files.dedup();
    let mut titles: Vec<String> = Vec::new();
    for t in tests {
        let leaf = t.name.rsplit(" > ").next().unwrap_or(&t.name);
        let pat = title_pattern(leaf);
        if !titles.contains(&pat) {
            titles.push(pat);
        }
    }
    files.push("-t".into());
    files.push(titles.join("|"));
    files
}

/// A regex for a test title, with `.each` placeholders (`%s`, `$name`) as wildcards.
pub fn title_pattern(title: &str) -> String {
    let mut out = String::new();
    let mut lit = String::new();
    let chars: Vec<char> = title.chars().collect();
    let mut i = 0;
    let flush = |lit: &mut String, out: &mut String| {
        out.push_str(&escape(lit));
        lit.clear();
    };
    while i < chars.len() {
        let c = chars[i];
        let next = chars.get(i + 1).copied();
        if c == '%' && next.is_some_and(|n| "sdifjoO#".contains(n)) {
            flush(&mut lit, &mut out);
            out.push_str(".*");
            i += 2;
        } else if c == '$' && next.is_some_and(|n| n.is_ascii_alphanumeric() || n == '_') {
            flush(&mut lit, &mut out);
            out.push_str(".*");
            i += 1;
            while i < chars.len()
                && (chars[i].is_ascii_alphanumeric() || matches!(chars[i], '_' | '.'))
            {
                i += 1;
            }
        } else {
            lit.push(c);
            i += 1;
        }
    }
    flush(&mut lit, &mut out);
    out
}

/// Escape the characters that are special in both JavaScript and Rust regexes (not `-` or `/`,
/// which only matter inside classes or JS literals), so `-t` patterns stay readable.
fn escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        if "\\^$.*+?()[]{}|".contains(c) {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

/// Whether a title holds `.each` placeholders.
fn has_placeholder(title: &str) -> bool {
    title_pattern(title).contains(".*")
}

/// `file` (relative to the repository root) relative to `cwd`, with forward slashes.
fn rel_to(cwd: &Path, root: &Path, file: &Path) -> String {
    let abs = root.join(file);
    abs.strip_prefix(cwd)
        .unwrap_or(file)
        .to_string_lossy()
        .replace('\\', "/")
}

fn split(cmd: &str) -> Vec<String> {
    cmd.split_whitespace().map(String::from).collect()
}

/// A traced test's (or a loose case's) result in one suite run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum JoinedOutcome {
    Passed,
    Failed,
    Skipped,
    BuildFailed,
}

/// One result: a traced test (`test` is its index) or a case no traced test claimed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Joined {
    pub test: Option<usize>,
    /// `<file>::<name>` (repository-relative for traced tests, as reported otherwise).
    pub path: String,
    pub outcome: JoinedOutcome,
    pub message: Option<String>,
    /// Milliseconds the runner reported, summed over every case joined into this result.
    pub ms: Option<u64>,
    /// Runner cases folded into this result (0 for a file that failed to load).
    pub cases: usize,
}

/// One title segment of a traced test: exact, or a pattern for `.each` placeholders.
enum Seg {
    Exact(String),
    Pattern(regex::Regex),
}

impl Seg {
    fn new(s: &str) -> Seg {
        if !has_placeholder(s) {
            return Seg::Exact(s.to_string());
        }
        regex::Regex::new(&format!("^{}$", title_pattern(s)))
            .map_or(Seg::Exact(s.to_string()), Seg::Pattern)
    }

    fn matches(&self, s: &str) -> bool {
        match self {
            Seg::Exact(e) => e == s,
            Seg::Pattern(r) => r.is_match(s),
        }
    }
}

struct Traced {
    /// Path components without the extension for pytest (`tests/test_inv` → [tests, test_inv]).
    file: Vec<String>,
    segs: Vec<Seg>,
}

/// Join a suite's JUnit cases to its traced tests. Several cases for one test (`.each`,
/// parametrize) aggregate: any failure fails it, otherwise any pass passes it. A file that
/// failed to load (a case named after the file) turns the traced tests in it into build
/// failures.
pub fn match_cases(
    runner: Runner,
    traced: &[TestFn],
    cases: &[sj_runners::junit::Case],
) -> Vec<Joined> {
    match_named(runner, traced, cases, &ReportFiles::default())
}

/// [`match_cases`], with the suite files the report's names stand for.
fn match_named(
    runner: Runner,
    traced: &[TestFn],
    cases: &[sj_runners::junit::Case],
    names: &ReportFiles,
) -> Vec<Joined> {
    use sj_runners::junit::CaseOutcome;

    let pytest = runner == Runner::Pytest;
    let index: Vec<Traced> = traced
        .iter()
        .map(|t| {
            let f = t.file.to_string_lossy().replace('\\', "/");
            let f = if pytest {
                f.trim_end_matches(".py").to_string()
            } else {
                f
            };
            let sep = if pytest { "::" } else { " > " };
            Traced {
                file: f.split('/').map(String::from).collect(),
                segs: t.name.split(sep).map(Seg::new).collect(),
            }
        })
        .collect();
    // Basename → traced indices, so a case is only compared with tests in its own file.
    let mut by_base: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for (i, t) in index.iter().enumerate() {
        if let Some(b) = t.file.last() {
            by_base.entry(b.as_str()).or_default().push(i);
        }
    }

    let mut results: BTreeMap<usize, (JoinedOutcome, Option<String>, Option<u64>, usize)> =
        BTreeMap::new();
    let mut loose: Vec<Joined> = Vec::new();
    let mut file_errors: Vec<(Vec<String>, String)> = Vec::new();

    for c in cases {
        let outcome = match c.outcome {
            CaseOutcome::Passed => JoinedOutcome::Passed,
            CaseOutcome::Failed => JoinedOutcome::Failed,
            CaseOutcome::Skipped => JoinedOutcome::Skipped,
        };
        if let Some(file) = file_level_error(runner, c) {
            file_errors.push((file, c.message.clone()));
            continue;
        }
        let (file, titles) = case_key(runner, c);
        let module = if pytest { names.module(&file) } else { None };
        let hit = candidates(&by_base, &file, pytest).into_iter().find(|&i| {
            let t = &index[i];
            if pytest {
                // [module…, classes…, func] as a component suffix either way.
                let mut want: Vec<&str> = t.file.iter().map(String::as_str).collect();
                want.extend(t.segs.iter().map(|s| match s {
                    Seg::Exact(e) => e.as_str(),
                    Seg::Pattern(_) => "",
                }));
                let got: Vec<&str> = file
                    .iter()
                    .map(String::as_str)
                    .chain(titles.iter().map(String::as_str))
                    .collect();
                let fa = &want[..t.file.len()];
                module.as_ref().map_or(true, |m| names.means(fa, m))
                    && got.len() >= 2
                    && (ends_with(&want, &got) || ends_with(&got, &want))
            } else {
                let fa: Vec<&str> = t.file.iter().map(String::as_str).collect();
                let same_file = file.is_empty() || names.means(&fa, &file.join("/"));
                let full = t.segs.len() == titles.len()
                    && t.segs.iter().zip(&titles).all(|(s, x)| s.matches(x));
                // A generic report may only carry the leaf title.
                let leaf = runner == Runner::Junit
                    && titles.len() == 1
                    && t.segs.last().is_some_and(|s| s.matches(&titles[0]));
                same_file && (full || leaf)
            }
        });
        let message = (outcome == JoinedOutcome::Failed).then(|| c.message.clone());
        match hit {
            Some(i) => match results.entry(i) {
                std::collections::btree_map::Entry::Vacant(v) => {
                    v.insert((outcome, message, c.ms, 1));
                }
                std::collections::btree_map::Entry::Occupied(mut o) => {
                    let e = o.get_mut();
                    e.3 += 1;
                    if rank(outcome) > rank(e.0) {
                        (e.0, e.1) = (outcome, message);
                    }
                    e.2 = match (e.2, c.ms) {
                        (Some(a), Some(b)) => Some(a + b),
                        (a, b) => a.or(b),
                    };
                }
            },
            None => loose.push(Joined {
                test: None,
                path: format!("{}::{}", c.file.as_deref().unwrap_or(&c.classname), c.name),
                outcome,
                message,
                ms: c.ms,
                cases: 1,
            }),
        }
    }

    let mut out = Vec::new();
    let mut claimed = vec![false; file_errors.len()];
    for (i, t) in traced.iter().enumerate() {
        let path = format!(
            "{}::{}",
            t.file.to_string_lossy().replace('\\', "/"),
            t.name
        );
        if let Some((outcome, message, ms, cases)) = results.remove(&i) {
            out.push(Joined {
                test: Some(i),
                path,
                outcome,
                message,
                ms,
                cases,
            });
            continue;
        }
        let fa: Vec<&str> = index[i].file.iter().map(String::as_str).collect();
        if let Some(k) = file_errors
            .iter()
            .position(|(f, _)| names.means(&fa, &f.join("/")))
        {
            claimed[k] = true;
            out.push(Joined {
                test: Some(i),
                path,
                outcome: JoinedOutcome::BuildFailed,
                message: Some(file_errors[k].1.clone()),
                ms: None,
                cases: 0,
            });
        }
    }
    out.extend(loose);
    for ((file, message), used) in file_errors.into_iter().zip(claimed) {
        if !used {
            out.push(Joined {
                test: None,
                path: file.join("/"),
                outcome: JoinedOutcome::BuildFailed,
                message: Some(message),
                ms: None,
                cases: 0,
            });
        }
    }
    out
}

/// Failed beats passed beats skipped when several cases fold into one test.
fn rank(o: JoinedOutcome) -> u8 {
    match o {
        JoinedOutcome::Skipped => 0,
        JoinedOutcome::Passed => 1,
        JoinedOutcome::Failed => 2,
        JoinedOutcome::BuildFailed => 3,
    }
}

/// A case that stands for a whole file failing to load: vitest names it after the file, and
/// pytest reports a collection error with an empty classname and the dotted module as name.
fn file_level_error(runner: Runner, c: &sj_runners::junit::Case) -> Option<Vec<String>> {
    use sj_runners::junit::CaseOutcome;
    if c.outcome != CaseOutcome::Failed {
        return None;
    }
    let file = c.file.as_deref().unwrap_or(&c.classname);
    match runner {
        Runner::Pytest if c.classname.is_empty() && !c.name.is_empty() => {
            Some(c.name.split('.').map(String::from).collect())
        }
        Runner::Vitest | Runner::Jest | Runner::Playwright
            if !file.is_empty() && c.name == file =>
        {
            Some(file.split('/').map(String::from).collect())
        }
        _ => None,
    }
}

/// The traced tests in the file or `describe` block of each failed hook case: Vitest names one
/// after the file or the block, jest-junit `Test execution failure: …` (RUN-073, RUN-075). A
/// name is the block of a traced test only if the report has a case of that test inside it.
fn hook_failures(
    runner: Runner,
    traced: &[TestFn],
    cases: &[sj_runners::junit::Case],
    names: &ReportFiles,
) -> Vec<HookFailed> {
    use sj_runners::junit::CaseOutcome;

    let mut out = Vec::new();
    for c in cases.iter().filter(|c| c.outcome == CaseOutcome::Failed) {
        let file = c.file.as_deref().unwrap_or(&c.classname);
        let (message, block) = match runner {
            Runner::Vitest if c.name == file => (c.message.clone(), None),
            // A case that is a traced test's stays a test failure.
            Runner::Vitest
                if match_named(runner, traced, std::slice::from_ref(c), names)
                    .iter()
                    .all(|j| j.test.is_none()) =>
            {
                (c.message.clone(), Some(c.name.as_str()))
            }
            Runner::Jest if c.name.starts_with("Test execution failure:") => {
                (jest_message(&c.message), None)
            }
            _ => continue,
        };
        let first = message.lines().next().unwrap_or("hook failed");
        for (i, t) in traced.iter().enumerate() {
            let in_block = block.map_or(true, |b| runs_in_block(traced, t, file, b, cases));
            let own = t.file.to_string_lossy().replace('\\', "/");
            let own: Vec<&str> = own.split('/').collect();
            if in_block && names.means(&own, file) {
                out.push(HookFailed {
                    test: i,
                    message: first.to_string(),
                    file: file.to_string(),
                });
            }
        }
    }
    out
}

/// Whether a case of `t` in the report's `file` lies in the block called `block`: one named
/// with all of `t`'s titles, and not exactly as another traced test of the file, that has
/// `block` as whole segments before `t`'s own title.
fn runs_in_block(
    traced: &[TestFn],
    t: &TestFn,
    file: &str,
    block: &str,
    cases: &[sj_runners::junit::Case],
) -> bool {
    let segs: Vec<Seg> = t.name.split(" > ").map(Seg::new).collect();
    let own = t.titles.last().map_or(1, |s| s.split(" > ").count());
    let inside = format!(" > {block} > ");
    cases.iter().any(|o| {
        let titles: Vec<&str> = o.name.split(" > ").collect();
        o.file.as_deref().unwrap_or(&o.classname) == file
            && titles.len() == segs.len()
            && segs.iter().zip(&titles).all(|(s, x)| s.matches(x))
            && !traced
                .iter()
                .any(|u| u.name != t.name && u.file == t.file && u.name == o.name)
            && format!(" > {} > ", titles[..titles.len() - own].join(" > ")).contains(&inside)
    })
}

/// The text of jest-junit's `{"message":…,"stack":…}` failure: `message`, or `stack` when that
/// is empty. Any other text is kept.
fn jest_message(text: &str) -> String {
    let json: serde_json::Value = serde_json::from_str(text).unwrap_or_default();
    ["message", "stack"]
        .iter()
        .find_map(|k| json[*k].as_str().filter(|s| !s.is_empty()))
        .unwrap_or(text)
        .to_string()
}

/// The suite files each file name of a report stands for. Pytest names modules, so its names
/// and files are paths without `.py`.
#[derive(Default)]
struct ReportFiles(BTreeMap<String, Vec<String>>);

impl ReportFiles {
    /// Resolve the report's `names` against the suite's test `files`, all repository-relative.
    /// A runner names every file from one root, so the names are judged together. `other` says
    /// whether a name longer than a suite file is that of another file on disk.
    fn resolve(
        names: &BTreeSet<&str>,
        files: &BTreeSet<String>,
        picked: &BTreeSet<String>,
        other: impl Fn(&str, &str) -> bool,
    ) -> ReportFiles {
        let by_base = by_basename(files);
        // How many of the report's names are files under each root, counted once.
        let mut explained: BTreeMap<Vec<&str>, usize> = BTreeMap::new();
        let mut longest_first: Vec<&str> = names.iter().copied().collect();
        longest_first.sort_by_key(|n| std::cmp::Reverse(n.split('/').count()));
        // What the longer names that end with a shorter one have to themselves.
        let mut taken: BTreeMap<&str, BTreeSet<String>> = BTreeMap::new();

        let mut out = ReportFiles::default();
        for name in longest_first {
            let want: Vec<&str> = name.split('/').collect();
            let near = want.last().and_then(|b| by_base.get(b));
            let near = near.map_or(&[][..], Vec::as_slice);
            let mut ending: Vec<&(Vec<&str>, &String)> =
                near.iter().filter(|(f, _)| ends_with(f, &want)).collect();
            let meant: Vec<String> = if ending.is_empty() {
                // A longer name: the longest suite file it ends with, unless it is another.
                let longest = near
                    .iter()
                    .filter(|(f, _)| ends_with(&want, f))
                    .max_by_key(|(f, _)| f.len());
                // No suite file at all: `means` compares it as before.
                let Some((_, path)) = longest else {
                    continue;
                };
                (!other(name, path))
                    .then(|| (*path).clone())
                    .into_iter()
                    .collect()
            } else {
                if let Some(taken) = taken.get(name) {
                    ending.retain(|(_, path)| !taken.contains(*path));
                }
                if ending.len() > 1 {
                    // Best first: the root that explains most, a picked file, the fewest folders.
                    let ranked: Vec<_> = ending
                        .iter()
                        .map(|(f, path)| {
                            let root = &f[..f.len() - want.len()];
                            let count = *explained.entry(root.to_vec()).or_insert_with(|| {
                                let under =
                                    |n: &&&str| files.contains(&[root, &[**n]].concat().join("/"));
                                names.iter().filter(under).count()
                            });
                            let picked = picked.contains(*path);
                            ((count, picked, std::cmp::Reverse(f.len())), *path)
                        })
                        .collect();
                    let best = ranked.iter().map(|(rank, _)| *rank).max();
                    ranked
                        .into_iter()
                        .filter(|(rank, _)| Some(*rank) == best)
                        .map(|(_, path)| path.clone())
                        .collect()
                } else {
                    ending.iter().map(|(_, path)| (*path).clone()).collect()
                }
            };
            for (at, _) in name.match_indices('/') {
                let shorter = taken.entry(&name[at + 1..]).or_default();
                shorter.extend(meant.iter().cloned());
            }
            out.0.insert(name.to_string(), meant);
        }
        out
    }

    /// The module a pytest classname starts with, as resolved: the longest such name.
    fn module(&self, classname: &[String]) -> Option<String> {
        (1..=classname.len())
            .rev()
            .map(|n| classname[..n].join("/"))
            .find(|m| self.0.contains_key(m))
    }

    /// Whether the report's file `name` stands for the traced file of components `own`. A name
    /// that was not resolved means any file that either path ends.
    fn means(&self, own: &[&str], name: &str) -> bool {
        match self.0.get(name) {
            Some(files) => files.contains(&own.join("/")),
            None => {
                let name: Vec<&str> = name.split('/').collect();
                ends_with(own, &name) || ends_with(&name, own)
            }
        }
    }
}

/// Paths as their components, by the last one.
fn by_basename(files: &BTreeSet<String>) -> BTreeMap<&str, Vec<(Vec<&str>, &String)>> {
    let mut out: BTreeMap<&str, Vec<(Vec<&str>, &String)>> = BTreeMap::new();
    for path in files {
        let parts: Vec<&str> = path.split('/').collect();
        if let Some(&base) = parts.last() {
            out.entry(base).or_default().push((parts, path));
        }
    }
    out
}

/// The module a pytest classname (or collection error name) starts with: the longest of its
/// prefixes that ends a suite file or ends with one. What follows it names classes.
fn pytest_module<'a>(
    dotted: &'a str,
    by_base: &BTreeMap<&str, Vec<(Vec<&str>, &String)>>,
) -> Option<&'a str> {
    let parts: Vec<&str> = dotted.split('/').collect();
    let n = (1..=parts.len()).rev().find(|&n| {
        let p = &parts[..n];
        by_base
            .get(p[n - 1])
            .is_some_and(|near| near.iter().any(|(f, _)| ends_with(f, p) || ends_with(p, f)))
    })?;
    let len = parts[..n].iter().map(|p| p.len() + 1).sum::<usize>() - 1;
    Some(&dotted[..len])
}

/// The file a case names, for the runners that name files by path. Pytest names modules.
fn named_file(runner: Runner, c: &sj_runners::junit::Case) -> Option<&str> {
    match runner {
        Runner::Vitest | Runner::Playwright => Some(c.file.as_deref().unwrap_or(&c.classname)),
        Runner::Jest | Runner::Junit => c.file.as_deref(),
        Runner::Pytest | Runner::Cargo => None,
    }
}

/// What the names in a suite's report stand for.
fn report_files(
    root: &Path,
    config: &Config,
    pkg: &Package,
    runner: Runner,
    traced: &[TestFn],
    pick: &Pick,
    cases: &[sj_runners::junit::Case],
) -> Result<ReportFiles> {
    let pytest = runner == Runner::Pytest;
    // Pytest's dotted classnames as paths, to be cut down to their modules below.
    let dotted: Vec<String> = cases
        .iter()
        .filter(|_| pytest)
        .map(|c| {
            let collection_error = c.classname.is_empty();
            let dotted = if collection_error {
                &c.name
            } else {
                &c.classname
            };
            dotted.replace('.', "/")
        })
        .collect();
    let mut names: BTreeSet<&str> = cases.iter().filter_map(|c| named_file(runner, c)).collect();
    if names.is_empty() && dotted.is_empty() {
        return Ok(ReportFiles::default());
    }
    let ext = if pytest { ".py" } else { "" };
    let stem = |path: String| match path.strip_suffix(ext) {
        Some(stem) => stem.to_string(),
        None => path,
    };
    let path = |t: &TestFn| stem(t.file.to_string_lossy().replace('\\', "/"));
    let suite = crate::testscan::suite_files(root, config, &pkg.path, runner)?;
    let mut files: BTreeSet<String> = suite.into_iter().map(stem).collect();
    files.extend(traced.iter().map(path));
    let by_base = by_basename(&files);
    names.extend(dotted.iter().filter_map(|d| pytest_module(d, &by_base)));
    let picked = match pick {
        Pick::All => BTreeSet::new(),
        Pick::Tests(tests) => tests.iter().map(path).collect(),
    };
    // The name itself when absolute, as joining it keeps it.
    let other = |name: &str, file: &str| {
        let own = root.join(format!("{file}{ext}")).canonicalize().ok();
        [root.to_path_buf(), root.join(&pkg.path)]
            .iter()
            .any(|dir| {
                let found = dir.join(format!("{name}{ext}"));
                found.is_file() && found.canonicalize().ok() != own
            })
    };
    Ok(ReportFiles::resolve(&names, &files, &picked, other))
}

/// A case's file components and title segments.
fn case_key(runner: Runner, c: &sj_runners::junit::Case) -> (Vec<String>, Vec<String>) {
    let split = |s: &str, sep: &str| -> Vec<String> {
        if s.is_empty() {
            Vec::new()
        } else {
            s.split(sep).map(String::from).collect()
        }
    };
    match runner {
        Runner::Pytest => {
            let name = c.name.split('[').next().unwrap_or(&c.name).to_string();
            (split(&c.classname, "."), vec![name])
        }
        Runner::Playwright => (split(&c.classname, "/"), split(&c.name, " › ")),
        Runner::Jest => {
            let file = c.file.as_deref().map(|f| split(f, "/")).unwrap_or_default();
            let mut titles = split(&c.classname, " > ");
            titles.push(c.name.clone());
            (file, titles)
        }
        Runner::Vitest => (split(&c.classname, "/"), split(&c.name, " > ")),
        Runner::Junit | Runner::Cargo => {
            let file = c.file.as_deref().map(|f| split(f, "/")).unwrap_or_default();
            (file, vec![c.name.clone()])
        }
    }
}

/// Traced tests worth comparing with a case: those whose file basename appears in the case's
/// file (or, for pytest, any of its dotted components). With no file, every test.
fn candidates(by_base: &BTreeMap<&str, Vec<usize>>, file: &[String], pytest: bool) -> Vec<usize> {
    let mut out: Vec<usize> = if pytest {
        file.iter()
            .filter_map(|c| by_base.get(c.as_str()))
            .flatten()
            .copied()
            .collect()
    } else if let Some(b) = file.last() {
        by_base.get(b.as_str()).cloned().unwrap_or_default()
    } else {
        by_base.values().flatten().copied().collect()
    };
    out.sort_unstable();
    out.dedup();
    out
}

fn ends_with(long: &[&str], short: &[&str]) -> bool {
    !short.is_empty() && long.len() >= short.len() && long[long.len() - short.len()..] == *short
}

/// What one non-Cargo suite run produced.
#[derive(Debug, Clone, Default)]
pub struct SuiteResult {
    pub joined: Vec<Joined>,
    /// No parsable report: the suite failed before running (RUN-013).
    pub no_report: bool,
    /// The runner exited non-zero with a report that has no test case, and did not just find
    /// no test (RUN-070). Only scenario runs read it.
    pub failed_before_tests: bool,
    /// The last lines of the runner's output, when there is no report or it failed before any
    /// test.
    pub build_errors: Vec<String>,
    /// Combined stdout and stderr bytes of the runner process.
    pub output_bytes: u64,
    /// The runner exited 0.
    pub exit_ok: bool,
    /// Selected traced tests a throwing hook covers. Kept beside `joined`, which `sj gate`
    /// reads as before.
    pub hook_failed: Vec<HookFailed>,
}

/// A traced test a throwing hook covers.
#[derive(Debug, Clone)]
pub struct HookFailed {
    /// Index in the traced tests.
    pub test: usize,
    /// The failure's first line.
    pub message: String,
    /// The file the report's hook case names.
    pub file: String,
}

/// Most output lines kept when a suite fails without a report.
pub const BUILD_ERROR_LINES: usize = 20;

/// Run one suite and join its report to `traced` (the suite's traced tests). With
/// `Pick::Tests`, results are post-filtered to the picked tests.
pub fn run_suite(
    root: &Path,
    config: &Config,
    pkg: &Package,
    suite: &Suite,
    traced: &[TestFn],
    pick: &Pick,
) -> Result<SuiteResult> {
    use anyhow::Context;

    let tmp = tempfile::tempdir()?;
    let report = match declared_report(root, pkg, suite) {
        Some(r) => {
            // Never read a stale report from an earlier run.
            let _ = std::fs::remove_file(&r);
            r
        }
        None => tmp.path().join("report.xml"),
    };
    let inv = invocation(root, pkg, suite, pick, &report)?;
    // Resolve through PATH (and PATHEXT on Windows, where `pnpm` is `pnpm.cmd`).
    let program =
        crate::doctor::on_path(&inv.program).unwrap_or_else(|| PathBuf::from(&inv.program));
    let mut command = std::process::Command::new(&program);
    shell_args(&mut command, suite.runner, &inv.args);
    let out = command
        .current_dir(&inv.cwd)
        .envs(&inv.env)
        .stdin(std::process::Stdio::null())
        .output()
        .with_context(|| {
            format!(
                "cannot run `{}` for {}:{} in {}",
                inv.program,
                pkg.path,
                suite.runner.as_str(),
                inv.cwd.display()
            )
        })?;

    let mut result = SuiteResult {
        exit_ok: out.status.success(),
        output_bytes: (out.stdout.len() + out.stderr.len()) as u64,
        ..SuiteResult::default()
    };
    let cases = std::fs::read_to_string(&report)
        .ok()
        .and_then(|xml| sj_runners::junit::parse(&xml).ok());
    let Some(cases) = cases else {
        result.no_report = true;
        result.build_errors = last_lines(&out);
        if result.build_errors.is_empty() {
            result.build_errors.push(format!(
                "{} exited with {} and wrote no report",
                inv.program, out.status
            ));
        }
        return Ok(result);
    };
    if cases.is_empty() && !result.exit_ok && !found_no_test(suite.runner, &out) {
        result.failed_before_tests = true;
        result.build_errors = last_lines(&out);
        if result.build_errors.is_empty() {
            result.build_errors.push(format!(
                "{} exited with {} before any test",
                inv.program, out.status
            ));
        }
    }
    let names = report_files(root, config, pkg, suite.runner, traced, pick, &cases)?;
    let mut joined = match_named(suite.runner, traced, &cases, &names);
    let mut hooked = hook_failures(suite.runner, traced, &cases, &names);
    // A file that failed to load has already made its tests with no result build failures.
    hooked.retain(|h| {
        !joined
            .iter()
            .any(|j| j.test == Some(h.test) && j.outcome == JoinedOutcome::BuildFailed)
    });
    if let Pick::Tests(picked) = pick {
        let keep: Vec<bool> = traced
            .iter()
            .map(|t| picked.iter().any(|p| p.file == t.file && p.name == t.name))
            .collect();
        joined.retain(|j| j.test.is_some_and(|i| keep[i]));
        hooked.retain(|h| keep[h.test]);
    }
    result.joined = joined;
    result.hook_failed = hooked;
    Ok(result)
}

/// The runner's stdout, then its stderr.
fn output_text(out: &std::process::Output) -> String {
    format!(
        "{}\n{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

/// The last [`BUILD_ERROR_LINES`] non-blank lines of the runner's output.
fn last_lines(out: &std::process::Output) -> Vec<String> {
    let text = output_text(out);
    let lines: Vec<&str> = text
        .lines()
        .map(str::trim_end)
        .filter(|l| !l.trim().is_empty())
        .collect();
    let from = lines.len().saturating_sub(BUILD_ERROR_LINES);
    lines[from..].iter().map(|l| l.to_string()).collect()
}

/// Whether the runner only says it found no test: pytest exits 4 or 5, and Playwright prints
/// `Error: No tests found` with no other error (RUN-071, RUN-076).
fn found_no_test(runner: Runner, out: &std::process::Output) -> bool {
    match runner {
        Runner::Pytest => matches!(out.status.code(), Some(4 | 5)),
        Runner::Playwright => {
            static ANSI: OnceLock<regex::Regex> = OnceLock::new();
            static ERROR: OnceLock<regex::Regex> = OnceLock::new();
            let ansi = ANSI.get_or_init(|| regex::Regex::new(r"\x1b\[[0-9;]*m").unwrap());
            // `Error:`, `SyntaxError:`, Node's `Error [ERR_…]:`.
            let error =
                ERROR.get_or_init(|| regex::Regex::new(r"^\s*\w*Error( \[\w+\])?:").unwrap());
            let text = output_text(out);
            let text = ansi.replace_all(&text, "");
            let mut errors = text.lines().filter(|l| error.is_match(l)).peekable();
            errors.peek().is_some()
                && errors.all(|l| l.trim_start().starts_with("Error: No tests found"))
        }
        _ => false,
    }
}

/// Adds the invocation's arguments. On Windows a `junit` command goes to
/// `cmd /S /C` verbatim: Rust's argument quoting would escape any `"` in it
/// in a way cmd.exe does not read.
#[cfg(windows)]
fn shell_args(command: &mut std::process::Command, runner: Runner, args: &[String]) {
    use std::os::windows::process::CommandExt;
    match (runner, args.split_last()) {
        (Runner::Junit, Some((cmd, flags))) => {
            command.arg("/S").args(flags).raw_arg(format!("\"{cmd}\""));
        }
        _ => {
            command.args(args);
        }
    }
}

#[cfg(not(windows))]
fn shell_args(command: &mut std::process::Command, _runner: Runner, args: &[String]) {
    command.args(args);
}

/// `cmd` through the platform shell: `sh -c`, or `cmd /S /C` with the command passed verbatim
/// on Windows.
pub(crate) fn shell(cmd: &str) -> std::process::Command {
    let program = if cfg!(windows) { "cmd" } else { "sh" };
    let mut c = std::process::Command::new(program);
    shell_args(
        &mut c,
        Runner::Junit,
        &[
            if cfg!(windows) { "/C" } else { "-c" }.to_string(),
            cmd.to_string(),
        ],
    );
    c
}
