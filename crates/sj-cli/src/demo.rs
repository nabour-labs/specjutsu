//! `sj demo`: the loop on a small project of its own, each step run by this `sj`.

use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Output};
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{bail, Context, Result};
use sj_core::git::{OBJECT_VARS, PLACE_VARS};

/// The test runners `sj demo` has a project for.
#[derive(Clone, Copy, Debug, clap::ValueEnum)]
pub enum Runner {
    Cargo,
    Node,
}

/// The files of one runner's project.
struct Files {
    config: &'static str,
    manifest: (&'static str, &'static str),
    ignore: &'static str,
    source: &'static str,
    stub: &'static str,
    code: &'static str,
    test_file: &'static str,
    test_head: &'static str,
    expired_test: &'static str,
    current_test: &'static str,
}

const CARGO: Files = Files {
    config: CONFIG,
    manifest: ("Cargo.toml", MANIFEST),
    ignore: IGNORE,
    source: "src/lib.rs",
    stub: STUB,
    code: CODE,
    test_file: "tests/auth.rs",
    test_head: "",
    expired_test: EXPIRED_TEST,
    current_test: CURRENT_TEST,
};

const NODE: Files = Files {
    config: NODE_CONFIG,
    manifest: ("package.json", NODE_MANIFEST),
    ignore: NODE_IGNORE,
    source: "src/auth.js",
    stub: NODE_STUB,
    code: NODE_CODE,
    test_file: "test/auth.test.js",
    test_head: NODE_TEST_HEAD,
    expired_test: NODE_EXPIRED_TEST,
    current_test: NODE_CURRENT_TEST,
};

const CONFIG: &str = r#"schema = 1
spec_root = "specjutsu"
mode = "guided"

[[package]]
path = "."
sources = ["src/**/*.rs"]

[[package.suite]]
runner = "cargo"
tests = ["tests/**/*.rs"]
"#;

/// The empty `[workspace]` keeps cargo out of a workspace the project is inside.
const MANIFEST: &str = r#"[package]
name = "sj-demo"
version = "0.0.0"
edition = "2021"

[workspace]
"#;

const IGNORE: &str = ".specjutsu/ledger/\ntarget/\n";

const STUB: &str = r#"/// Whether a token that expires at `expires_at` is accepted at `now`.
pub fn accepts(_expires_at: u64, _now: u64) -> bool {
    todo!("check the expiry")
}
"#;

const CODE: &str = r#"/// Whether a token that expires at `expires_at` is accepted at `now`.
pub fn accepts(expires_at: u64, now: u64) -> bool {
    now < expires_at
}
"#;

const PROPOSAL: &str = "## Why

An expired token must not get in.

Size: small

## What Changes

- Check a token's expiry.

## Capabilities

### New Capabilities

- `auth`: which tokens are accepted.

### Modified Capabilities

None.

## Impact

- `{source}`.
";

const SPEC: &str = "## ADDED Requirements

### Requirement: Token expiry
A token SHALL be accepted only before it expires.

#### Scenario: AUTH-001 Rejects an expired token
- **WHEN** a token that expired at 100 is checked at 200
- **THEN** it is rejected

#### Scenario: AUTH-002 Accepts a current token
- **WHEN** a token that expires at 200 is checked at 100
- **THEN** it is accepted
";

const TASKS: &str = "# Tasks

## 1. Token expiry
- [ ] 1.1 Check the expiry (AUTH-001, AUTH-002)
";

const EXPIRED_TEST: &str = "
#[test]
fn auth_001_rejects_expired_token() {
    assert!(!sj_demo::accepts(100, 200));
}
";

const CURRENT_TEST: &str = "
#[test]
fn auth_002_accepts_current_token() {
    assert!(sj_demo::accepts(200, 100));
}
";

const NODE_CONFIG: &str = r#"schema = 1
spec_root = "specjutsu"
mode = "guided"

[[package]]
path = "."
sources = ["src/**/*.js"]

[[package.suite]]
runner = "junit"
command = "node --test --test-reporter=junit --test-reporter-destination=report.xml"
report = "report.xml"
tests = ["test/**/*.js"]
"#;

const NODE_MANIFEST: &str = r#"{
  "name": "sj-demo",
  "version": "0.0.0",
  "private": true
}
"#;

const NODE_IGNORE: &str = ".specjutsu/ledger/\nreport.xml\n";

const NODE_STUB: &str = r#"// Whether a token that expires at `expiresAt` is accepted at `now`.
exports.accepts = (_expiresAt, _now) => {
  throw new Error("not implemented: check the expiry");
};
"#;

const NODE_CODE: &str = r#"// Whether a token that expires at `expiresAt` is accepted at `now`.
exports.accepts = (expiresAt, now) => now < expiresAt;
"#;

/// Without the stack trace limit, Node prints several lines of its own under each failure.
const NODE_TEST_HEAD: &str = r#"Error.stackTraceLimit = 0;

const test = require("node:test");
const assert = require("node:assert");
const { accepts } = require("../src/auth.js");
"#;

const NODE_EXPIRED_TEST: &str = r#"
test("AUTH-001 rejects an expired token", () => {
  assert.strictEqual(accepts(100, 200), false);
});
"#;

const NODE_CURRENT_TEST: &str = r#"
test("AUTH-002 accepts a current token", () => {
  assert.strictEqual(accepts(200, 100), true);
});
"#;

/// A step that didn't end as the demo expects.
struct Failed {
    step: String,
    expected: String,
}

pub fn run(runner: Option<Runner>, dir: Option<&Path>) -> Result<ExitCode> {
    if let Some(dir) = dir {
        check_folder(dir)?;
    }
    let git = tool("git")?;
    let files = files(runner)?;
    let demo = Demo {
        project: match dir {
            Some(dir) => make_folder(dir)?,
            None => new_folder()?,
        },
        git,
        files,
    };
    let code = match demo.steps()? {
        Ok(()) => {
            println!("demo: ok — the gate passed the proven change and refused the deleted test");
            ExitCode::SUCCESS
        }
        Err(Failed { step, expected }) => {
            println!("demo: failed at `{step}`: expected `{expected}`");
            ExitCode::from(1)
        }
    };
    println!("project {}", demo.project.display());
    if code == ExitCode::SUCCESS {
        println!("hint    run `sj init --agents <your agent>` in your own project, e.g. `--agents claude`");
    }
    Ok(code)
}

/// The project for `runner`, or for the first runner there is: cargo, then Node.
fn files(runner: Option<Runner>) -> Result<&'static Files> {
    match runner {
        Some(Runner::Cargo) => tool("cargo").map(|_| &CARGO),
        Some(Runner::Node) if has_node() => Ok(&NODE),
        Some(Runner::Node) => bail!("demo: --runner node needs Node 22 or later on the PATH"),
        None if tool("cargo").is_ok() => Ok(&CARGO),
        None if has_node() => Ok(&NODE),
        None => bail!("demo needs cargo, or Node 22 or later, on the PATH"),
    }
}

/// Whether the `node` on `PATH` says it is version 22 or later.
fn has_node() -> bool {
    sj_core::doctor::on_path("node")
        .and_then(|p| child(&p).arg("--version").output().ok())
        .filter(|o| o.status.success())
        .and_then(|o| {
            let version = String::from_utf8_lossy(&o.stdout);
            let major = version.trim().strip_prefix('v')?.split('.').next()?;
            major.parse::<u32>().ok()
        })
        .is_some_and(|major| major >= 22)
}

/// The `name` on `PATH`, when `name --version` runs.
fn tool(name: &str) -> Result<PathBuf> {
    sj_core::doctor::on_path(name)
        .filter(|p| {
            child(p)
                .arg("--version")
                .output()
                .is_ok_and(|o| o.status.success())
        })
        .with_context(|| format!("demo needs {name} on the PATH"))
}

/// `program` without the variables that would point its `git` at another repository, or give it
/// settings that override the demo's.
fn child(program: &Path) -> Command {
    let mut cmd = Command::new(program);
    for name in PLACE_VARS.iter().chain(&OBJECT_VARS) {
        cmd.env_remove(name);
    }
    cmd.env_remove("GIT_CONFIG_PARAMETERS");
    cmd
}

/// Refuses a `--dir` that is there and isn't an empty folder.
fn check_folder(dir: &Path) -> Result<()> {
    let reading = || format!("demo: reading {}", dir.display());
    match std::fs::metadata(dir) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e).with_context(reading),
        Ok(found) if !found.is_dir() => bail!("demo: {} is not a folder", dir.display()),
        Ok(_)
            if std::fs::read_dir(dir)
                .with_context(reading)?
                .next()
                .is_some() =>
        {
            bail!("demo: {} is not empty", dir.display())
        }
        Ok(_) => Ok(()),
    }
}

/// The `--dir` folder as an absolute path, created when absent.
fn make_folder(dir: &Path) -> Result<PathBuf> {
    let folder = std::path::absolute(dir)?;
    std::fs::create_dir_all(&folder).with_context(|| format!("creating {}", folder.display()))?;
    Ok(folder)
}

/// A new `sj-demo-` folder in the system's temporary folder.
fn new_folder() -> Result<PathBuf> {
    let unique = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let folder = std::path::absolute(std::env::temp_dir())?
        .join(format!("sj-demo-{}-{unique:x}", std::process::id()));
    std::fs::create_dir(&folder).with_context(|| format!("creating {}", folder.display()))?;
    Ok(folder)
}

struct Demo {
    project: PathBuf,
    git: PathBuf,
    files: &'static Files,
}

impl Demo {
    fn steps(&self) -> Result<Result<(), Failed>> {
        macro_rules! step {
            ($e:expr) => {
                if let Err(failed) = $e? {
                    return Ok(Err(failed));
                }
            };
        }
        let change = "specjutsu/changes/add-token-check";
        let files = self.files;
        let (manifest, manifest_text) = files.manifest;

        println!("# write a project with a function that isn't implemented, and commit it on main");
        self.write("specjutsu.toml", files.config)?;
        self.write(manifest, manifest_text)?;
        self.write(".gitignore", files.ignore)?;
        self.write(files.source, files.stub)?;
        step!(self.git(&["init", "-q", "-b", "main"]));
        step!(self.commit("a token check to write"));

        println!("# on a branch, add a change with two scenarios and their tests");
        step!(self.git(&["checkout", "-q", "-b", "add-token-check"]));
        let proposal = PROPOSAL.replace("{source}", files.source);
        self.write(&format!("{change}/proposal.md"), &proposal)?;
        self.write(&format!("{change}/specs/auth/spec.md"), SPEC)?;
        self.write(&format!("{change}/tasks.md"), TASKS)?;
        self.write_tests(&[files.expired_test, files.current_test])?;

        step!(self.sj(
            &["spec", "approve", "add-token-check"],
            0,
            &["approved add-token-check: 2 scenarios"]
        ));
        step!(self.sj(&["status"], 0, &["add-token-check  0/1 tasks"]));
        step!(self.sj(&["test"], 1, &["test: fail — 2 failed, 0 passed"]));
        println!("# write the code");
        self.write(files.source, files.code)?;
        step!(self.sj(&["test"], 0, &["test: pass — 2 passed"]));
        step!(self.sj(
            &["task", "done", "add-token-check", "1.1"],
            0,
            &["task: done 1.1"]
        ));
        step!(self.sj(&["verify"], 0, &["verify: ok"]));
        step!(self.sj(
            &["spec", "archive", "add-token-check"],
            0,
            &["archived add-token-check"]
        ));
        println!("# commit the change");
        step!(self.commit("check the token's expiry"));
        let gate = ["gate", "--base", "main"];
        step!(self.sj(
            &gate,
            0,
            &["gate: pass — 2 scenarios proven (2 red:assert)"]
        ));

        println!("# merge it into main, then delete the AUTH-001 test on a branch");
        step!(self.git(&["branch", "-f", "main", "HEAD"]));
        step!(self.git(&["checkout", "-q", "-b", "speed-up"]));
        self.write_tests(&[files.current_test])?;
        step!(self.commit("speed up the tests"));
        step!(self.sj(
            &gate,
            1,
            &["gate: fail — 1 problem", "fail    removed-test"]
        ));
        Ok(Ok(()))
    }

    /// Writes the test file with `tests` in it.
    fn write_tests(&self, tests: &[&str]) -> Result<()> {
        let text = format!("{}{}", self.files.test_head, tests.concat());
        self.write(self.files.test_file, text.trim_start())
    }

    fn write(&self, file: &str, text: &str) -> Result<()> {
        let path = self.project.join(file);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(&path, text).with_context(|| format!("writing {}", path.display()))
    }

    /// Runs `program` in the project with the demo's git settings, which the `git` it starts
    /// reads too, and prints what it printed.
    fn output(&self, program: &Path, args: &[&str]) -> Result<Output> {
        let hooks = self.project.join(".git/no-hooks");
        let settings = [
            ("user.name", "sj demo".as_ref()),
            ("user.email", "demo@example.com".as_ref()),
            ("commit.gpgsign", "false".as_ref()),
            ("core.hooksPath", hooks.as_os_str()),
        ];
        let mut cmd = child(program);
        cmd.args(args)
            .current_dir(&self.project)
            .env("GIT_CONFIG_COUNT", settings.len().to_string());
        for (n, (key, value)) in settings.iter().enumerate() {
            cmd.env(format!("GIT_CONFIG_KEY_{n}"), key)
                .env(format!("GIT_CONFIG_VALUE_{n}"), value);
        }
        let out = cmd
            .output()
            .with_context(|| format!("running {}", program.display()))?;
        print!("{}", String::from_utf8_lossy(&out.stdout));
        eprint!("{}", String::from_utf8_lossy(&out.stderr));
        Ok(out)
    }

    fn git(&self, args: &[&str]) -> Result<Result<(), Failed>> {
        let ok = self.output(&self.git, args)?.status.success();
        Ok(ok.then_some(()).ok_or_else(|| Failed {
            step: format!("git {}", args.join(" ")),
            expected: "exit code 0".into(),
        }))
    }

    /// Commits everything in the project.
    fn commit(&self, message: &str) -> Result<Result<(), Failed>> {
        if let Err(failed) = self.git(&["add", "-A"])? {
            return Ok(Err(failed));
        }
        self.git(&["commit", "-q", "-m", message])
    }

    /// `sj <args>`, which must exit with `code` and print a line starting with each of `lines`.
    fn sj(&self, args: &[&str], code: i32, lines: &[&str]) -> Result<Result<(), Failed>> {
        println!("$ sj {}", args.join(" "));
        let out = self.output(&std::env::current_exe()?, args)?;
        let stdout = String::from_utf8_lossy(&out.stdout);
        let missing = lines
            .iter()
            .find(|want| !stdout.lines().any(|l| l.starts_with(*want)));
        let expected = match missing {
            Some(line) => line.to_string(),
            None if out.status.code() != Some(code) => format!("exit code {code}"),
            None => return Ok(Ok(())),
        };
        Ok(Err(Failed {
            step: format!("sj {}", args.join(" ")),
            expected,
        }))
    }
}
