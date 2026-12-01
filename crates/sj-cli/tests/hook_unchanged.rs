//! The pre-edit hook needs no red run for a scenario the gate classifies as unchanged
//! against the merge-base (specjutsu/changes/fix-hook-unchanged).

use std::path::Path;

use assert_cmd::Command;
use predicates::prelude::*;

#[path = "../../sj-core/tests/support/mod.rs"]
mod support;

const AUTH_002: &str =
    "#### Scenario: AUTH-002 Logs out\n- **WHEN** called\n- **THEN** it works\n\n";
const AUTH_003: &str =
    "#### Scenario: AUTH-003 Logs in\n- **WHEN** called\n- **THEN** it works\n\n";

fn requirement(section: &str, scenarios: &str) -> String {
    format!("## {section} Requirements\n\n### Requirement: Math\nThe system SHALL do math.\n\n{scenarios}")
}

/// Strict mode. Base `main` has AUTH-002; branch `feature` commits a change that copies it
/// unchanged under `## MODIFIED Requirements` (plus AUTH-003 under `## ADDED Requirements`
/// when `added`), whose task names `ids`. The ledger is empty.
fn repo(added: bool, ids: &str) -> support::Repo {
    let repo = support::Repo::with_lib("pub fn logout() {}\n");
    repo.write(
        "specjutsu.toml",
        "schema = 1\nmode = \"strict\"\n\n[[package]]\npath = \".\"\nsources = [\"src/**\"]\n\n\
         [[package.suite]]\nrunner = \"cargo\"\ntests = [\"tests/**\"]\n",
    );
    repo.write(
        "openspec/specs/auth/spec.md",
        &requirement("ADDED", AUTH_002),
    );
    repo.write("tests/auth.rs", "#[test]\nfn auth_002_logs_out() {}\n");
    repo.commit("base: AUTH-002");
    repo.branch("feature");
    repo.write(
        "openspec/changes/touch-auth/proposal.md",
        "## Why\n\nTouch.\n",
    );
    let mut spec = requirement("MODIFIED", AUTH_002);
    if added {
        spec.push_str(&requirement("ADDED", AUTH_003).replace("Math", "Login"));
    }
    repo.write("openspec/changes/touch-auth/specs/auth/spec.md", &spec);
    repo.write(
        "openspec/changes/touch-auth/tasks.md",
        &format!("- [ ] 1.1 Touch auth ({ids})\n"),
    );
    repo.commit("spec: copy AUTH-002");
    repo
}

fn check_edit(root: &Path, path: &str) -> Command {
    let mut c = Command::cargo_bin("sj").unwrap();
    c.current_dir(root)
        .args(["hook", "check-edit", path])
        .env_remove("CLAUDE_PROJECT_DIR");
    c
}

// spec: ADAPT-048
#[test]
fn adapt_048_task_naming_an_unchanged_scenario_allows_source_edits() {
    let repo = repo(false, "AUTH-002");
    check_edit(repo.path(), "src/lib.rs")
        .assert()
        .code(0)
        .stdout("")
        .stderr("");

    let repo = repo_with_added();
    check_edit(repo.path(), "src/lib.rs")
        .assert()
        .code(2)
        .stderr(predicate::str::contains("AUTH-002").not());
}

fn repo_with_added() -> support::Repo {
    repo(true, "AUTH-002, AUTH-003")
}

// spec: ADAPT-049
#[test]
fn adapt_049_added_scenario_without_a_red_run_still_blocks() {
    let repo = repo_with_added();
    check_edit(repo.path(), "src/lib.rs")
        .assert()
        .code(2)
        .stdout("")
        .stderr(predicate::str::contains(
            "write a failing test for AUTH-003 first (sj test AUTH-003)",
        ));
}
