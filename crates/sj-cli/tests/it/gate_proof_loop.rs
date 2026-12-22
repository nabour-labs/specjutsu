//! LOOP-060..063 (specjutsu/changes/reworded-scenario-proof): `sj verify` and `sj task done`
//! accept the red-on-base proof `sj gate --base` records, and say how to get it.

use crate::approved;
use crate::support;

use assert_cmd::Command;
use predicates::prelude::*;
use support::Repo;

const TASKS: &str = "- [ ] 1.1 Reject expired tokens (AUTH-006)\n";

fn sj(repo: &Repo, args: &[&str]) -> Command {
    let mut c = Command::cargo_bin("sj").unwrap();
    c.args(args).arg("--root").arg(repo.path());
    c
}

/// `main` in strict mode, with the ledger ignored as `sj init` writes it and the old `refresh`.
fn strict_main() -> Repo {
    let repo = Repo::with_lib("pub fn refresh(ttl: i32) -> bool { let _ = ttl; true }\n");
    repo.write(".gitignore", "target/\nCargo.lock\n.specjutsu/ledger/\n");
    repo.write(
        "specjutsu.toml",
        "schema = 1\nmode = \"strict\"\n\n[[package]]\npath = \".\"\nsources = [\"src/**\"]\n\n\
         [[package.suite]]\nrunner = \"cargo\"\ntests = [\"tests/**/*.rs\"]\n",
    );
    repo.commit("chore: strict mode");
    repo
}

/// Commits code and a passing test for AUTH-006, with no red run recorded.
fn add_auth_006(repo: &Repo) {
    repo.add_change("auth", &[("AUTH-006", "Rejects expired tokens")]);
    repo.write("openspec/changes/auth/tasks.md", TASKS);
    approved::approve(repo.path(), "auth");
    repo.write(
        "src/lib.rs",
        "pub fn refresh(ttl: i32) -> bool { ttl > 0 }\n",
    );
    repo.write(
        "tests/auth.rs",
        "#[test]\nfn auth_006_rejects_expired() {\n    assert!(!demo::refresh(0));\n}\n",
    );
    repo.commit("chore(AUTH-006): reject expired tokens");
}

/// The branch of LOOP-060: AUTH-006 added on `feature` off strict `main`, with no red run.
fn branch_of_loop_060() -> Repo {
    let repo = strict_main();
    repo.branch("feature");
    add_auth_006(&repo);
    repo
}

#[test]
fn loop_060_scenario_added_after_its_code_passes_verify_once_the_gate_proved_it() {
    let repo = branch_of_loop_060();

    sj(&repo, &["gate", "--base", "main"])
        .assert()
        .success()
        .stdout(predicate::str::starts_with(
            "gate: pass — 1 scenario proven (1 red:assert)\n",
        ));

    sj(&repo, &["verify", "--fresh"])
        .assert()
        .success()
        .stdout("verify: ok\n");
    sj(&repo, &["task", "done", "auth", "1.1"])
        .assert()
        .success()
        .stdout(predicate::str::contains("task: done 1.1"));
    assert_eq!(
        std::fs::read_to_string(repo.path().join("openspec/changes/auth/tasks.md")).unwrap(),
        "- [x] 1.1 Reject expired tokens (AUTH-006)\n"
    );
}

#[test]
fn loop_061_verify_says_how_to_fix_an_unproven_scenario() {
    let repo = branch_of_loop_060();

    let out = sj(&repo, &["verify"])
        .assert()
        .code(1)
        .get_output()
        .stdout
        .clone();
    let out = String::from_utf8(out).unwrap();
    let lines: Vec<&str> = out.lines().collect();
    let at = lines
        .iter()
        .position(|l| *l == "unproven AUTH-006 (no red run recorded)")
        .unwrap_or_else(|| panic!("no unproven line in:\n{out}"));
    assert!(
        lines
            .get(at + 1)
            .is_some_and(|l| l.starts_with("        fix: run sj gate --base main")),
        "no fix line after the unproven line in:\n{out}"
    );

    let out = sj(&repo, &["verify", "--json"])
        .assert()
        .code(1)
        .get_output()
        .stdout
        .clone();
    let json: serde_json::Value = serde_json::from_slice(&out).unwrap();
    let problem = json["problems"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["kind"] == "unproven" && p["id"] == "AUTH-006")
        .unwrap_or_else(|| panic!("no unproven AUTH-006 problem in {json}"));
    assert!(
        problem["hint"]
            .as_str()
            .is_some_and(|h| h.starts_with("run sj gate --base main")),
        "hint: {}",
        problem["hint"]
    );
}

#[test]
fn loop_062_strict_task_done_says_how_to_fix_an_unproven_scenario() {
    let repo = branch_of_loop_060();
    // The branch of LOOP-061: `sj verify` has run, recording AUTH-006's test as passed.
    sj(&repo, &["verify"]).assert().code(1);

    let out = sj(&repo, &["task", "done", "auth", "1.1"])
        .assert()
        .code(1)
        .get_output()
        .stdout
        .clone();
    let out = String::from_utf8(out).unwrap();
    let lines: Vec<&str> = out.lines().collect();
    let at = lines
        .iter()
        .position(|l| *l == "unproven AUTH-006 (no red run recorded)")
        .unwrap_or_else(|| panic!("no unproven line in:\n{out}"));
    assert!(
        lines
            .get(at + 1)
            .is_some_and(|l| l.starts_with("        fix: run sj gate --base main")),
        "no fix line after the unproven line in:\n{out}"
    );
}

#[test]
fn loop_063_no_fix_line_when_there_is_nothing_to_compare_against() {
    // The change is committed on `main` itself; verify records only a passed run for AUTH-006.
    let repo = strict_main();
    add_auth_006(&repo);

    let out = sj(&repo, &["verify"])
        .assert()
        .code(1)
        .get_output()
        .stdout
        .clone();
    let out = String::from_utf8(out).unwrap();
    assert!(
        out.lines()
            .any(|l| l == "unproven AUTH-006 (no red run recorded)"),
        "no unproven line in:\n{out}"
    );
    assert!(!out.contains("fix: run sj gate"), "fix line in:\n{out}");
}
