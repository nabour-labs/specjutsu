//! `cargo test` runner: runs libtest and parses its stable text output.

use std::collections::BTreeMap;
use std::path::Path;
use std::process::Command;
use std::sync::OnceLock;

use anyhow::{Context, Result};
use regex::Regex;
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Outcome {
    Passed,
    Failed,
    Ignored,
}

/// One libtest result line, e.g. `test tests::foo ... ok`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TestResult {
    /// libtest path, e.g. `tests::foo` or `foo`.
    pub path: String,
    pub outcome: Outcome,
}

/// The result of one `cargo test` invocation.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Run {
    /// Cargo exited 0.
    pub success: bool,
    pub results: Vec<TestResult>,
}

impl Run {
    /// Outcome of the test whose function name is `name` (matches `name` or `…::name`).
    pub fn outcome(&self, name: &str) -> Option<Outcome> {
        let suffix = format!("::{name}");
        self.results
            .iter()
            .find(|r| r.path == name || r.path.ends_with(&suffix))
            .map(|r| r.outcome)
    }
}

/// Parse libtest result lines from captured output.
pub fn parse_libtest(output: &str) -> Vec<TestResult> {
    static LINE: OnceLock<Regex> = OnceLock::new();
    let re = LINE.get_or_init(|| {
        Regex::new(r"^test (\S+)(?: - should panic)? \.\.\. (ok|FAILED|ignored)").unwrap()
    });
    output
        .lines()
        .filter_map(|l| re.captures(l.trim_end()))
        .map(|c| TestResult {
            path: c[1].to_string(),
            outcome: match &c[2] {
                "ok" => Outcome::Passed,
                "FAILED" => Outcome::Failed,
                _ => Outcome::Ignored,
            },
        })
        .collect()
}

/// Environment variables set on a Cargo build or test run.
pub type Env = BTreeMap<String, String>;

fn cargo_command(dir: &Path, env: &Env) -> Command {
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let mut cmd = Command::new(cargo);
    cmd.envs(env).current_dir(dir);
    cmd
}

/// Run `cargo test <args>` in `dir` with `env`, optionally with a separate target directory,
/// which wins over a `CARGO_TARGET_DIR` in `env`.
pub fn cargo_test(dir: &Path, args: &[&str], target_dir: Option<&Path>, env: &Env) -> Result<Run> {
    Ok(cargo_test_failures(dir, args, target_dir, env)?.run)
}

/// What [`cargo_test_failures`] saw.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Failures {
    pub run: Run,
    /// libtest path → captured failure output, for each failing test.
    pub failures: BTreeMap<String, String>,
    /// Cargo refused the run: the package has no test target of the `--test` name.
    pub no_test_target: bool,
    /// Compiler `error` lines and their `-->` locations, when the tests did not compile.
    pub build_errors: Vec<String>,
    /// The run ended without libtest printing its summary, e.g. a test aborted the binary.
    pub unfinished: bool,
}

/// [`cargo_test`], also returning each failing test's captured output ([`parse_failures`]).
pub fn cargo_test_failures(
    dir: &Path,
    args: &[&str],
    target_dir: Option<&Path>,
    env: &Env,
) -> Result<Failures> {
    let mut cmd = cargo_command(dir, env);
    cmd.arg("test").args(["--color", "never"]).args(args);
    if let Some(t) = target_dir {
        cmd.env("CARGO_TARGET_DIR", t);
    }
    let out = cmd
        .output()
        .with_context(|| format!("running cargo test in {}", dir.display()))?;
    let stdout = String::from_utf8_lossy(&out.stdout);
    let run = Run {
        success: out.status.success(),
        results: parse_libtest(&stdout),
    };
    let stderr = String::from_utf8_lossy(&out.stderr);
    Ok(Failures {
        no_test_target: !run.success
            && run.results.is_empty()
            && stderr
                .lines()
                .any(|l| l.starts_with("error: no test target named")),
        build_errors: if !run.success
            && run.results.is_empty()
            && stderr
                .lines()
                .any(|l| l.starts_with("error: could not compile"))
        {
            parse_build_errors(&stderr, usize::MAX)
        } else {
            Vec::new()
        },
        unfinished: !stdout.lines().any(|l| l.starts_with("test result:")),
        failures: parse_failures(&stdout),
        run,
    })
}

/// A `cargo test` run with build-failure detection and per-test failure output.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Detailed {
    pub run: Run,
    /// The tests did not compile; `run.results` is empty.
    pub build_failed: bool,
    /// Compiler `error` lines and their `-->` locations (capped), when the build failed.
    pub build_errors: Vec<String>,
    /// libtest path → captured failure output, for each failing test.
    pub failures: BTreeMap<String, String>,
    /// A test binary stopped before printing its result line, e.g. a test aborted or exited.
    pub stopped_early: bool,
    /// Combined stdout and stderr bytes of the cargo processes.
    #[serde(skip)]
    pub output_bytes: u64,
}

/// Most build-error lines kept from cargo's stderr.
pub const BUILD_ERROR_CAP: usize = 40;

/// Build with `cargo test --no-run <cargo_args>`, then run
/// `cargo test --no-fail-fast <cargo_args> -- <filters>`, so a failing test binary doesn't stop
/// the ones after it. A failed build is reported as such instead of as an empty run.
pub fn cargo_test_detailed(dir: &Path, cargo_args: &[&str], filters: &[&str]) -> Result<Detailed> {
    cargo_test_detailed_env(dir, cargo_args, filters, &Env::new())
}

/// [`cargo_test_detailed`] with `env` set on both runs.
pub fn cargo_test_detailed_env(
    dir: &Path,
    cargo_args: &[&str],
    filters: &[&str],
    env: &Env,
) -> Result<Detailed> {
    let build = cargo_command(dir, env)
        .args(["test", "--no-run", "--color", "never"])
        .args(cargo_args)
        .output()
        .with_context(|| format!("running cargo test --no-run in {}", dir.display()))?;
    if !build.status.success() {
        let stderr = String::from_utf8_lossy(&build.stderr);
        return Ok(Detailed {
            build_failed: true,
            build_errors: parse_build_errors(&stderr, BUILD_ERROR_CAP),
            output_bytes: output_bytes(&build),
            ..Detailed::default()
        });
    }
    let out = cargo_command(dir, env)
        .args(["test", "--no-fail-fast", "--color", "never"])
        .args(cargo_args)
        .arg("--")
        .args(filters)
        .output()
        .with_context(|| format!("running cargo test in {}", dir.display()))?;
    let stdout = String::from_utf8_lossy(&out.stdout);
    Ok(Detailed {
        run: Run {
            success: out.status.success(),
            results: parse_libtest(&stdout),
        },
        build_failed: false,
        build_errors: Vec::new(),
        failures: parse_failures(&stdout),
        stopped_early: stopped_early(&stdout),
        output_bytes: output_bytes(&build) + output_bytes(&out),
    })
}

/// Whether fewer test binaries printed their result line than started. Counted, because a binary
/// that stops early is followed by the output of the ones after it.
fn stopped_early(stdout: &str) -> bool {
    let started = stdout
        .lines()
        .filter(|l| l.starts_with("running ") && (l.ends_with(" test") || l.ends_with(" tests")))
        .count();
    let finished = stdout
        .lines()
        .filter(|l| l.starts_with("test result:"))
        .count();
    started > finished
}

/// The root directory of the Cargo workspace that `dir` belongs to.
pub fn cargo_workspace_root(dir: &Path) -> Result<std::path::PathBuf> {
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let out = Command::new(&cargo)
        .args(["locate-project", "--workspace", "--message-format", "plain"])
        .current_dir(dir)
        .output()
        .with_context(|| format!("running cargo locate-project in {}", dir.display()))?;
    let manifest = String::from_utf8_lossy(&out.stdout).trim().to_string();
    match std::path::Path::new(&manifest).parent() {
        Some(p) if out.status.success() && !manifest.is_empty() => Ok(p.to_path_buf()),
        _ => Ok(dir.to_path_buf()),
    }
}

/// Build every test target of the workspace at `dir` once (`cargo test --workspace --no-run`).
/// Returns the compiler `error` lines and their `-->` locations; empty when the build passed.
pub fn cargo_build_workspace_tests(dir: &Path, env: &Env) -> Result<Vec<String>> {
    let build = cargo_command(dir, env)
        .args(["test", "--workspace", "--no-run", "--color", "never"])
        .output()
        .with_context(|| {
            format!(
                "running cargo test --workspace --no-run in {}",
                dir.display()
            )
        })?;
    if build.status.success() {
        return Ok(Vec::new());
    }
    let stderr = String::from_utf8_lossy(&build.stderr);
    let mut errors = parse_build_errors(&stderr, usize::MAX);
    if errors.is_empty() {
        errors.push("error: cargo test --workspace --no-run failed".to_string());
    }
    Ok(errors)
}

fn output_bytes(out: &std::process::Output) -> u64 {
    (out.stdout.len() + out.stderr.len()) as u64
}

/// Parse libtest's `---- <path> stdout ----` sections into path → failure text.
pub fn parse_failures(output: &str) -> BTreeMap<String, String> {
    static HEADER: OnceLock<Regex> = OnceLock::new();
    let re = HEADER.get_or_init(|| Regex::new(r"^---- (\S+) std(?:out|err) ----$").unwrap());
    let mut out: BTreeMap<String, String> = BTreeMap::new();
    let mut current: Option<(String, Vec<&str>)> = None;
    let flush = |cur: &mut Option<(String, Vec<&str>)>, out: &mut BTreeMap<String, String>| {
        if let Some((path, lines)) = cur.take() {
            let text = lines.join("\n").trim_end().to_string();
            let entry = out.entry(path).or_default();
            if !entry.is_empty() && !text.is_empty() {
                entry.push('\n');
            }
            entry.push_str(&text);
        }
    };
    for line in output.lines() {
        let line = line.trim_end_matches('\r');
        if let Some(c) = re.captures(line) {
            flush(&mut current, &mut out);
            current = Some((c[1].to_string(), Vec::new()));
        } else if matches!(line, "failures:" | "successes:") || line.starts_with("test result:") {
            flush(&mut current, &mut out);
        } else if let Some((_, lines)) = current.as_mut() {
            lines.push(line);
        }
    }
    flush(&mut current, &mut out);
    out
}

/// Keep cargo's `error` lines and the `-->` location line that follows each, up to `cap` lines.
pub fn parse_build_errors(stderr: &str, cap: usize) -> Vec<String> {
    let mut out = Vec::new();
    let mut after_error = false;
    for line in stderr.lines() {
        let line = line.trim_end();
        if line.starts_with("error") {
            out.push(line.to_string());
            after_error = true;
        } else if after_error && line.trim_start().starts_with("-->") {
            out.push(line.to_string());
            after_error = false;
        } else if !line.trim().is_empty() && !line.trim_start().starts_with('|') {
            after_error = false;
        }
        if out.len() >= cap {
            out.truncate(cap);
            break;
        }
    }
    out
}
