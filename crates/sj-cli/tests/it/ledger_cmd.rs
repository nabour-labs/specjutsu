//! `sj ledger` CLI scenarios (specjutsu/changes/test-ledger).

use crate::support;

use assert_cmd::Command;
use predicates::prelude::*;
use support::{spec_md, Repo};

fn sj(root: &std::path::Path, cmd: &str) -> Command {
    let mut c = Command::cargo_bin("sj").unwrap();
    c.arg(cmd).arg("--root").arg(root);
    c
}

/// FOO-001 red (failing test) on one tree, then green on another; FOO-002 green only.
fn red_then_green() -> Repo {
    let repo = Repo::with_lib("");
    repo.write(
        "openspec/specs/math/spec.md",
        &spec_md(&[("FOO-001", "Add"), ("FOO-002", "Subtract")]),
    );
    repo.write(
        "tests/math.rs",
        "#[test]\nfn foo_001_adds() { panic!(\"red\"); }\n\n#[test]\nfn foo_002_subtracts() {}\n",
    );
    sj(repo.path(), "test").assert().code(1);
    repo.write(
        "tests/math.rs",
        "#[test]\nfn foo_001_adds() {}\n\n#[test]\nfn foo_002_subtracts() {}\n",
    );
    sj(repo.path(), "test").assert().success();
    repo
}

#[test]
fn ledger_008_red_then_green_is_reported_proven() {
    let repo = red_then_green();
    sj(repo.path(), "ledger")
        .arg("FOO-001")
        .assert()
        .success()
        .stdout("ledger: 1 scenario, 1 proven red-before-green\nproven  FOO-001  latest passed\n");
    sj(repo.path(), "ledger")
        .assert()
        .success()
        .stdout(predicate::str::contains("open    FOO-002  latest passed\n"));
}

#[test]
fn ledger_023_red_then_green_without_a_code_change_is_not_proven() {
    // `with_lib`'s `.gitignore` doesn't cover `.specjutsu/`.
    let repo = Repo::with_lib("");
    let outside = tempfile::tempdir().unwrap();
    let marker = outside.path().join("marker");
    std::fs::write(&marker, "").unwrap();
    repo.write(
        "openspec/specs/math/spec.md",
        &spec_md(&[("FOO-001", "Add")]),
    );
    repo.write(
        "tests/math.rs",
        &format!(
            "#[test]\nfn foo_001_adds() {{ assert!(!std::path::Path::new({marker:?}).exists()); }}\n"
        ),
    );
    sj(repo.path(), "test").assert().code(1);
    std::fs::remove_file(&marker).unwrap();
    sj(repo.path(), "test").assert().success();

    let runs = std::fs::read_to_string(repo.path().join(".specjutsu/ledger/runs.jsonl")).unwrap();
    let trees: Vec<String> = runs
        .lines()
        .map(|l| serde_json::from_str::<serde_json::Value>(l).unwrap()["tree"].to_string())
        .collect();
    assert_eq!(trees.len(), 2, "{runs}");
    assert_eq!(trees[0], trees[1]);
    sj(repo.path(), "ledger")
        .arg("FOO-001")
        .assert()
        .success()
        .stdout(predicate::str::ends_with(
            "open    FOO-001  latest passed\n",
        ));
}

#[test]
fn ledger_011_json_has_an_entry_per_scenario() {
    let repo = red_then_green();
    let out = sj(repo.path(), "ledger")
        .arg("--json")
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let v: serde_json::Value = serde_json::from_slice(&out).unwrap();
    let s = v["scenarios"].as_array().unwrap();
    assert_eq!(s.len(), 2);
    assert_eq!(s[0]["id"], "FOO-001");
    assert_eq!(s[0]["latest"], "passed");
    assert_eq!(s[0]["proven"], true);
    assert_eq!(s[1]["proven"], false);
}

#[test]
fn ledger_012_corrupt_line_is_skipped_with_a_warning() {
    let repo = red_then_green();
    let p = repo.path().join(".specjutsu/ledger/runs.jsonl");
    let mut text = std::fs::read_to_string(&p).unwrap();
    text.push_str("garbage\n");
    std::fs::write(&p, text).unwrap();
    sj(repo.path(), "ledger")
        .arg("FOO-001")
        .assert()
        .success()
        .stdout(predicate::str::contains("proven  FOO-001"))
        .stderr(predicate::str::contains("skipped 1 unreadable ledger line"));
}

/// Write ledger lines in order: (run, tree, test, ID, result). No line carries `whole`.
pub(crate) fn write_ledger(root: &std::path::Path, records: &[(&str, &str, &str, &str, &str)]) {
    let mut s = String::new();
    for (i, (run, tree, test, id, result)) in records.iter().enumerate() {
        s.push_str(&format!(
            "{{\"v\":1,\"run\":\"{run}\",\"ts\":{i},\"tree\":\"{tree}\",\"test\":\"{test}\",\"ids\":[\"{id}\"],\"result\":\"{result}\"}}\n"
        ));
    }
    let p = root.join(".specjutsu/ledger/runs.jsonl");
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, s).unwrap();
}

/// The stdout of a successful `sj ledger` on a ledger holding `records`, all from one run.
fn ledger_of_one_run(records: &[(&str, &str, &str)]) -> String {
    let dir = tempfile::tempdir().unwrap();
    let lines: Vec<_> = records
        .iter()
        .map(|&(test, id, result)| ("r1", "A", test, id, result))
        .collect();
    write_ledger(dir.path(), &lines);
    let out = sj(dir.path(), "ledger")
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    String::from_utf8(out).unwrap()
}

#[test]
fn ledger_032_a_failing_test_outranks_the_tests_recorded_after_it() {
    let out = ledger_of_one_run(&[
        ("auth_007_a", "AUTH-007", "failed"),
        ("auth_007_b", "AUTH-007", "passed"),
        ("auth_007_c", "AUTH-007", "passed"),
        ("auth_008_a", "AUTH-008", "build-failed"),
        ("auth_008_b", "AUTH-008", "passed"),
        ("auth_009_a", "AUTH-009", "failed"),
        ("auth_009_b", "AUTH-009", "build-failed"),
        ("auth_010_a", "AUTH-010", "failed"),
        ("auth_010_a", "AUTH-010", "passed"),
    ]);
    for line in [
        "AUTH-007  latest failed\n",
        "AUTH-008  latest build-failed\n",
        "AUTH-009  latest failed\n",
        "AUTH-010  latest failed\n",
    ] {
        assert!(out.contains(line), "{line:?} not in:\n{out}");
    }
}

#[test]
fn ledger_033_a_passing_test_outranks_an_ignored_one() {
    let out = ledger_of_one_run(&[
        ("auth_007_a", "AUTH-007", "passed"),
        ("auth_007_b", "AUTH-007", "ignored"),
        ("auth_008_a", "AUTH-008", "ignored"),
    ]);
    for line in ["AUTH-007  latest passed\n", "AUTH-008  latest ignored\n"] {
        assert!(out.contains(line), "{line:?} not in:\n{out}");
    }
}

#[test]
fn ledger_036_a_whole_run_drops_a_test_it_no_longer_ran() {
    let dir = tempfile::tempdir().unwrap();
    write_ledger(
        dir.path(),
        &[
            ("r1", "A", "auth_007_old", "AUTH-007", "failed"),
            ("r2", "B", "auth_007_new", "AUTH-007", "passed"),
        ],
    );
    sj(dir.path(), "ledger")
        .arg("AUTH-007")
        .assert()
        .success()
        .stdout("ledger: 1 scenario, 1 proven red-before-green\nproven  AUTH-007  latest passed\n");
}

#[test]
fn ledger_008_unknown_scenario_has_no_records() {
    let repo = red_then_green();
    sj(repo.path(), "ledger")
        .arg("FOO-404")
        .assert()
        .success()
        .stdout("ledger: no records for FOO-404\n");
}
