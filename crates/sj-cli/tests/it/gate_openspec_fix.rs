//! GATE-269 (specjutsu/changes/adoption-fixes): the `unarchived` fix line of `sj gate --base`
//! names `openspec archive` when `specjutsu.toml` names an OpenSpec folder that still has its
//! `config.yaml`.

use crate::approved;
use crate::support;

use std::path::Path;

use assert_cmd::Command;
use support::Repo;

const PACKAGE: &str = "[[package]]\npath = \".\"\nsources = [\"src/**\"]\n\n\
                       [[package.suite]]\nrunner = \"cargo\"\ntests = [\"tests/**/*.rs\"]\n";

const OPENSPEC_FIX: &str = "        fix: once the final review approves, run openspec archive \
                            add-login (or sj spec archive add-login)";
const SJ_FIX: &str = "        fix: once the final review approves, run sj spec archive add-login";

const UNARCHIVED: &str = "fail    unarchived add-login (2/2 tasks done)";

struct Out {
    code: Option<i32>,
    stdout: String,
    /// stdout then stderr.
    all: String,
}

fn gate(root: &Path) -> Out {
    let mut c = Command::cargo_bin("sj").unwrap();
    c.args(["gate", "--base", "main", "--root"]).arg(root);
    c.env("SJ_TODAY", "2026-12-30");
    for name in ["CI", "GITHUB_ACTIONS", "GIT_DIR", "GIT_WORK_TREE"] {
        c.env_remove(name);
    }
    let out = c.output().unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    let all = format!("{stdout}{}", String::from_utf8_lossy(&out.stderr));
    Out {
        code: out.status.code(),
        stdout,
        all,
    }
}

impl Out {
    /// Asserts every other rule passes: the only `fail` line is the `unarchived` one.
    fn assert_only_unarchived_fails(&self) {
        let fails: Vec<&str> = self
            .stdout
            .lines()
            .filter(|l| l.starts_with("fail"))
            .collect();
        assert_eq!(fails, [UNARCHIVED], "{}", self.all);
    }

    /// Asserts the `unarchived` line is printed with `fix` as the very next line.
    fn assert_fix(&self, fix: &str) {
        let lines: Vec<&str> = self.stdout.lines().collect();
        let i = lines
            .iter()
            .position(|l| *l == UNARCHIVED)
            .unwrap_or_else(|| panic!("no `{UNARCHIVED}` line in:\n{}", self.all));
        assert_eq!(lines.get(i + 1).copied(), Some(fix), "{}", self.all);
    }
}

/// An OpenSpec project on `main` in mode `guided`, then a `feature` branch that adds `add-login`
/// under `openspec/changes/` with 2 of 2 tasks checked, its tests and its code.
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
         #### Scenario: AUTH-005 Redirect\n- **WHEN** the user logs in\n- **THEN** the status is 200\n\n\
         #### Scenario: AUTH-006 Callback\n- **WHEN** the user logs in\n- **THEN** the status is 200\n",
    );
    repo.write(
        &format!("{dir}/tasks.md"),
        "# Tasks\n\n- [x] 1.1 Redirect (AUTH-005)\n- [x] 1.2 Callback (AUTH-006)\n",
    );
    approved::approve(repo.path(), "add-login");
    repo.commit("spec: add-login");

    repo.write(
        "tests/login.rs",
        "#[test]\nfn auth_005_logs_in() {\n    assert_eq!(demo::login(), 200);\n}\n\n\
         #[test]\nfn auth_006_logs_in() {\n    assert_eq!(demo::login(), 200);\n}\n",
    );
    repo.write("src/lib.rs", "pub fn login() -> u16 {\n    200\n}\n");
    repo.commit("feat: login");
    repo
}

#[test]
fn gate_269_the_gate_names_openspec_archive_when_the_config_names_an_openspec_folder() {
    let repo = finished_login();
    let out = gate(repo.path());
    out.assert_only_unarchived_fails();
    out.assert_fix(OPENSPEC_FIX);
    assert_eq!(out.code, Some(1), "{}", out.all);

    // As `sj migrate --from openspec` leaves it.
    std::fs::remove_file(repo.path().join("openspec/config.yaml")).unwrap();
    repo.commit("chore: drop openspec/config.yaml");
    let out = gate(repo.path());
    out.assert_only_unarchived_fails();
    out.assert_fix(SJ_FIX);
}
