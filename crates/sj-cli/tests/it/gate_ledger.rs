//! LEDGER-016..020 (specjutsu/changes/reworded-scenario-proof): `sj gate --base` records the
//! scenarios it proves red-on-base in the ledger.

use crate::ledger_cmd::write_ledger;
use crate::support;

use assert_cmd::Command;
use predicates::prelude::*;
use support::Repo;

const REFRESH_OLD: &str = "pub fn refresh(ttl: i32) -> bool { let _ = ttl; true }\n";
const REFRESH_NEW: &str = "pub fn refresh(ttl: i32) -> bool { ttl > 0 }\n";
const REJECTS: &str =
    "#[test]\nfn auth_006_rejects_expired() {\n    assert!(!demo::refresh(0));\n}\n";

fn sj(repo: &Repo, cmd: &str) -> Command {
    let mut c = Command::cargo_bin("sj").unwrap();
    c.arg(cmd).arg("--root").arg(repo.path());
    c
}

/// A repo on `main` with `src/lib.rs` = `lib` whose `.gitignore` lists the ledger, as
/// `sj init` writes it.
fn ignoring_ledger(lib: &str) -> Repo {
    let repo = Repo::with_lib(lib);
    repo.write(".gitignore", "target/\nCargo.lock\n.specjutsu/ledger/\n");
    repo.commit("chore: ignore the ledger");
    repo
}

/// `repo` on a new branch `feature` that adds AUTH-006, rewrites `refresh` and adds
/// `tests/auth.rs` = `test`.
fn branch_off(repo: Repo, test: &str) -> Repo {
    repo.branch("feature");
    repo.add_change("auth", &[("AUTH-006", "Rejects expired tokens")]);
    repo.write("src/lib.rs", REFRESH_NEW);
    repo.write("tests/auth.rs", test);
    repo.commit("feat(AUTH-006): reject expired tokens");
    repo
}

/// A repo whose `main` (ignoring the ledger) has `src/lib.rs` = `lib`, branched as `branch_off`.
fn feature(lib: &str, test: &str) -> Repo {
    branch_off(ignoring_ledger(lib), test)
}

fn no_records(repo: &Repo) {
    sj(repo, "ledger")
        .arg("AUTH-006")
        .assert()
        .success()
        .stdout("ledger: no records for AUTH-006\n");
}

#[test]
fn ledger_016_gate_proof_is_red_before_green_in_the_ledger() {
    let repo = feature(REFRESH_OLD, REJECTS);
    sj(&repo, "gate")
        .args(["--base", "main"])
        .assert()
        .success()
        .stdout(predicate::str::starts_with(
            "gate: pass — 1 scenario proven (1 red:assert)\n",
        ));
    sj(&repo, "ledger")
        .arg("AUTH-006")
        .assert()
        .success()
        .stdout("ledger: 1 scenario, 1 proven red-before-green\nproven  AUTH-006  latest passed\n");

    let mb = repo.git(&["merge-base", "main", "HEAD"]).trim().to_string();
    let text = std::fs::read_to_string(repo.path().join(".specjutsu/ledger/runs.jsonl")).unwrap();
    let failed: Vec<serde_json::Value> = text
        .lines()
        .map(|l| serde_json::from_str::<serde_json::Value>(l).unwrap())
        .filter(|r| r["result"] == "failed")
        .collect();
    assert_eq!(failed.len(), 1, "{text}");
    assert_eq!(failed[0]["ids"], serde_json::json!(["AUTH-006"]));
    assert_eq!(failed[0]["base"], mb.as_str());
}

#[test]
fn ledger_043_a_gate_proof_drops_a_test_that_is_gone() {
    let repo = feature(REFRESH_OLD, REJECTS);
    write_ledger(
        repo.path(),
        &[("r1", "A", "auth_006_old", "AUTH-006", "failed")],
    );
    sj(&repo, "gate")
        .args(["--base", "main"])
        .assert()
        .success()
        .stdout(predicate::str::starts_with(
            "gate: pass — 1 scenario proven (1 red:assert)\n",
        ));
    sj(&repo, "ledger")
        .arg("AUTH-006")
        .assert()
        .success()
        .stdout("ledger: 1 scenario, 1 proven red-before-green\nproven  AUTH-006  latest passed\n");
}

#[test]
fn ledger_017_scenario_the_gate_does_not_prove_is_not_recorded() {
    // `main` already rejects expired tokens, so the test passes on base.
    let repo = feature(REFRESH_NEW, REJECTS);
    sj(&repo, "gate")
        .args(["--base", "main"])
        .assert()
        .code(1)
        .stdout(predicate::str::contains(
            "fail    green-on-base AUTH-006 auth_006_rejects_expired\n",
        ));
    no_records(&repo);
}

#[test]
fn ledger_018_base_older_than_the_branch_point_records_nothing() {
    let repo = ignoring_ledger(REFRESH_OLD);
    repo.write("README.md", "demo\n");
    repo.commit("docs: readme");
    repo.branch("feature");
    repo.add_change("auth", &[("AUTH-006", "Rejects expired tokens")]);
    repo.write(
        "src/lib.rs",
        &format!("{REFRESH_OLD}pub fn expired(ttl: i32) -> bool {{ ttl <= 0 }}\n"),
    );
    repo.write(
        "tests/auth.rs",
        "#[test]\nfn auth_006_rejects_expired() {\n    assert!(demo::expired(0));\n}\n",
    );
    repo.commit("feat(AUTH-006): reject expired tokens");
    sj(&repo, "gate")
        .args(["--base", "main~1"])
        .assert()
        .success()
        .stdout(predicate::str::starts_with(
            "gate: pass — 1 scenario proven (1 red:compile)\n",
        ));
    no_records(&repo);
}

#[test]
fn ledger_019_unwritable_ledger_does_not_change_the_gate_result() {
    let repo = feature(REFRESH_OLD, REJECTS);
    repo.write(".specjutsu/ledger", "not a folder\n");
    sj(&repo, "gate")
        .args(["--base", "main"])
        .assert()
        .success()
        .stdout(predicate::str::starts_with(
            "gate: pass — 1 scenario proven (1 red:assert)\n",
        ))
        .stdout(predicate::str::contains("warn    proof not recorded"));
}

#[test]
fn ledger_020_gate_does_not_write_a_ledger_git_would_show() {
    // The fixture's `.gitignore` lists only `target/` and `Cargo.lock`.
    let repo = branch_off(Repo::with_lib(REFRESH_OLD), REJECTS);
    sj(&repo, "gate")
        .args(["--base", "main"])
        .assert()
        .success()
        .stdout(predicate::str::starts_with(
            "gate: pass — 1 scenario proven (1 red:assert)\n",
        ));
    assert!(!repo.path().join(".specjutsu/ledger").exists());
    assert_eq!(repo.git(&["status", "--porcelain"]), "");
}
