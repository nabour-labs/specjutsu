//! LOOP-267 (specjutsu/changes/adoption-fixes): the `unarchived` fix line of `sj verify`, and its
//! `hint` in `--json`, name `openspec archive` when `specjutsu.toml` names an OpenSpec folder
//! that still has its `config.yaml`.

use crate::support;

use std::path::Path;

use assert_cmd::Command;
use support::Repo;

const PACKAGE: &str = "[[package]]\npath = \".\"\nsources = [\"src/**\"]\n\n\
                       [[package.suite]]\nrunner = \"cargo\"\ntests = [\"tests/**/*.rs\"]\n";

const OPENSPEC_HINT: &str =
    "once the final review approves, run openspec archive add-login (or sj spec archive add-login)";
const SJ_FIX: &str = "        fix: once the final review approves, run sj spec archive add-login";

const WARN: &str = "warn    unarchived add-login (1/1 tasks done)";

fn sj(root: &Path, args: &[&str]) -> Command {
    let mut c = Command::cargo_bin("sj").unwrap();
    c.args(args).arg("--root").arg(root);
    c.env("SJ_TODAY", "2026-12-30");
    for name in ["CI", "GITHUB_ACTIONS", "GIT_DIR", "GIT_WORK_TREE"] {
        c.env_remove(name);
    }
    c
}

struct Out {
    code: Option<i32>,
    stdout: String,
    /// stdout then stderr.
    all: String,
}

/// `sj verify` re-running every test, so no `info    cached` line stands between the report's
/// lines.
fn verify(root: &Path, extra: &[&str]) -> Out {
    let mut args = vec!["verify", "--fresh"];
    args.extend_from_slice(extra);
    let out = sj(root, &args).output().unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    let all = format!("{stdout}{}", String::from_utf8_lossy(&out.stderr));
    Out {
        code: out.status.code(),
        stdout,
        all,
    }
}

impl Out {
    /// Asserts the `unarchived` line is printed with `fix` as the very next line.
    fn assert_fix(&self, fix: &str) {
        let lines: Vec<&str> = self.stdout.lines().collect();
        let i = lines
            .iter()
            .position(|l| *l == WARN)
            .unwrap_or_else(|| panic!("no `{WARN}` line on stdout:\n{}", self.all));
        assert_eq!(lines.get(i + 1).copied(), Some(fix), "{}", self.all);
        // Every other check passes.
        assert_eq!(self.code, Some(0), "{}", self.all);
    }
}

/// An OpenSpec project whose change `add-login` under `openspec/changes/` has 1 of 1 tasks
/// checked, its test proven red then green.
fn finished_login() -> Repo {
    let repo = Repo::with_lib("pub fn login() -> u16 {\n    0\n}\n");
    repo.write(".gitignore", "target/\nCargo.lock\n.specjutsu/\n");
    repo.write(
        "specjutsu.toml",
        &format!("schema = 1\nspec_root = \"openspec\"\nmode = \"guided\"\n\n{PACKAGE}"),
    );
    repo.write("openspec/config.yaml", "schema: spec-driven\n");
    repo.commit("config");

    repo.branch("feature");
    let dir = "openspec/changes/add-login";
    repo.write(
        &format!("{dir}/proposal.md"),
        "## Why\n\nReason for add-login.\n\n## What Changes\n\n- Something.\n",
    );
    repo.write(
        &format!("{dir}/specs/add-login/spec.md"),
        "## ADDED Requirements\n\n### Requirement: Login\nThe system SHALL log users in.\n\n\
         #### Scenario: AUTH-005 Redirect\n- **WHEN** the user logs in\n- **THEN** the status is 200\n",
    );
    repo.write(
        &format!("{dir}/tasks.md"),
        "# Tasks\n\n- [x] 1.1 Redirect (AUTH-005)\n",
    );
    sj(repo.path(), &["spec", "approve", "add-login"])
        .assert()
        .success();
    repo.write(
        "tests/login.rs",
        "#[test]\nfn auth_005_logs_in() {\n    assert_eq!(demo::login(), 200);\n}\n",
    );
    repo.commit("red");
    sj(repo.path(), &["test"]).assert().code(1);
    repo.write("src/lib.rs", "pub fn login() -> u16 {\n    200\n}\n");
    repo.commit("green");
    sj(repo.path(), &["test"]).assert().success();
    repo
}

#[test]
fn loop_267_verify_names_openspec_archive_when_the_config_names_an_openspec_folder() {
    let repo = finished_login();

    verify(repo.path(), &[]).assert_fix(&format!("        fix: {OPENSPEC_HINT}"));

    let out = verify(repo.path(), &["--json"]);
    let json: serde_json::Value =
        serde_json::from_str(&out.stdout).unwrap_or_else(|e| panic!("{e}: {}", out.all));
    let entries = json["unarchived"]
        .as_array()
        .unwrap_or_else(|| panic!("no `unarchived` list: {json}"));
    assert_eq!(entries.len(), 1, "{json}");
    assert_eq!(entries[0]["hint"], OPENSPEC_HINT, "{json}");

    std::fs::remove_file(repo.path().join("openspec/config.yaml")).unwrap();
    verify(repo.path(), &[]).assert_fix(SJ_FIX);
}
