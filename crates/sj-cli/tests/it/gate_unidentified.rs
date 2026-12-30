//! GATE-268 (specjutsu/changes/adoption-fixes): under an `unidentified` failure `sj gate` prints
//! how to give the scenario an ID.

use crate::support;

use std::path::Path;

use assert_cmd::Command;
use support::Repo;

const CONFIG: &str = "schema = 1\nspec_root = \"specjutsu\"\nmode = \"guided\"\n\n\
                      [[package]]\npath = \".\"\nsources = [\"src/**\"]\n\n\
                      [[package.suite]]\nrunner = \"cargo\"\ntests = [\"tests/**/*.rs\"]\n";

const PROPOSAL: &str = "## Why\n\nTokens cannot be revoked.\n\n## What Changes\n\n- Revocation.\n";

const DELTA: &str = "## ADDED Requirements\n\n### Requirement: Revocation\n\
                     The system SHALL refuse a revoked token.\n\n\
                     #### Scenario: Revoked token\n\
                     - **WHEN** a revoked token is used\n\
                     - **THEN** the status is 401\n";

const FIX: &str = "        fix: give the scenario an ID in its heading; \
                   sj ids --write does it for this project's own specs";

fn sj(root: &Path, args: &[&str]) -> Command {
    let mut c = Command::cargo_bin("sj").unwrap();
    c.args(args).arg("--root").arg(root);
    c.env("SJ_TODAY", "2026-12-30");
    for name in ["CI", "GITHUB_ACTIONS", "GIT_DIR", "GIT_WORK_TREE"] {
        c.env_remove(name);
    }
    c
}

/// The exit code, stdout, and stdout followed by stderr, of `sj gate --base main`.
fn gate(root: &Path) -> (Option<i32>, String, String) {
    let out = sj(root, &["gate", "--base", "main"]).output().unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    let all = format!("{stdout}{}", String::from_utf8_lossy(&out.stderr));
    (out.status.code(), stdout, all)
}

#[test]
fn gate_268_an_unidentified_scenario_is_told_how_to_get_an_id() {
    let repo = Repo::with_lib("");
    repo.write(".gitignore", "target/\nCargo.lock\n.specjutsu/\n");
    repo.write("specjutsu.toml", CONFIG);
    repo.commit("chore: set up specjutsu");
    repo.branch("feature");
    repo.write("specjutsu/changes/add-revocation/proposal.md", PROPOSAL);
    repo.write("specjutsu/changes/add-revocation/specs/auth/spec.md", DELTA);
    repo.commit("spec: add-revocation");

    let (code, stdout, all) = gate(repo.path());
    let lines: Vec<&str> = stdout.lines().collect();
    let fails: Vec<usize> = (0..lines.len())
        .filter(|&i| lines[i].starts_with("fail"))
        .collect();
    assert_eq!(fails.len(), 1, "one failure:\n{all}");
    let i = fails[0];
    assert!(
        lines[i].starts_with("fail    unidentified Revoked token ("),
        "{all}"
    );
    assert_eq!(lines.get(i + 1).copied(), Some(FIX), "{all}");
    assert_eq!(code, Some(1), "{all}");

    sj(repo.path(), &["ids", "--write"]).assert().success();
    repo.commit("spec: give the scenario an ID");
    let (_, stdout, all) = gate(repo.path());
    assert!(!all.contains("unidentified"), "{all}");
    // The gate got as far as its report: an error would print no `unidentified` line either.
    assert!(stdout.lines().any(|l| l.starts_with("gate:")), "{all}");
}
