//! `sj test` CLI scenarios (specjutsu/changes/test-ledger).

use crate::support;

use assert_cmd::Command;
use predicates::prelude::*;
use support::{spec_md, Repo};

const PASSING: &str = "#[test]\nfn foo_001_adds() {}\n\n#[test]\nfn foo_002_subtracts() {}\n";
const ONE_FAILING: &str =
    "#[test]\nfn foo_001_adds() { panic!(\"boom 001\"); }\n\n#[test]\nfn foo_002_subtracts() {}\n";

fn fixture(tests: &str) -> Repo {
    let repo = Repo::with_lib("");
    repo.write(
        "openspec/specs/math/spec.md",
        &spec_md(&[("FOO-001", "Add"), ("FOO-002", "Subtract")]),
    );
    repo.write("tests/math.rs", tests);
    repo
}

fn sj(root: &std::path::Path) -> Command {
    let mut c = Command::cargo_bin("sj").unwrap();
    c.arg("test").arg("--root").arg(root);
    c
}

#[test]
fn run_005_all_passing_prints_one_line() {
    let repo = fixture(PASSING);
    sj(repo.path())
        .assert()
        .success()
        .stdout("test: pass — 2 passed\n");
}

#[test]
fn run_006_failing_test_is_listed_with_ids_and_excerpt() {
    let repo = fixture(ONE_FAILING);
    sj(repo.path())
        .assert()
        .code(1)
        .stdout(predicate::str::starts_with(
            "test: fail — 1 failed, 1 passed\n",
        ))
        .stdout(predicate::str::contains("fail    foo_001_adds  FOO-001\n"))
        .stdout(predicate::str::contains("boom 001"))
        .stdout(predicate::str::contains("foo_002").not());
}

#[test]
fn run_008_build_failure_shows_compiler_errors() {
    let repo = fixture("#[test]\nfn foo_001_adds() { nope(); }\n");
    sj(repo.path())
        .assert()
        .code(1)
        .stdout(predicate::str::starts_with("test: fail — build failed\n"))
        .stdout(predicate::str::contains("error"))
        .stdout(predicate::str::contains("0 passed").not());
}

#[test]
fn run_009_exit_codes_distinguish_pass_fail_and_error() {
    sj(fixture(PASSING).path()).assert().code(0);
    sj(fixture(ONE_FAILING).path()).assert().code(1);
    let empty = tempfile::tempdir().unwrap();
    sj(empty.path())
        .assert()
        .code(2)
        .stderr(predicate::str::contains("no Cargo.toml"));
}

#[test]
fn run_003_unmapped_scenario_exits_two() {
    let repo = fixture(PASSING);
    sj(repo.path())
        .arg("FOO-009")
        .assert()
        .code(2)
        .stderr(predicate::str::contains("FOO-009 has no mapped test"));
}

#[test]
fn run_010_json_lists_every_test_with_ids_and_result() {
    let repo = fixture(ONE_FAILING);
    let out = sj(repo.path())
        .arg("--json")
        .assert()
        .code(1)
        .get_output()
        .stdout
        .clone();
    let v: serde_json::Value = serde_json::from_slice(&out).expect("stdout is one JSON object");
    assert_eq!(v["pass"], false);
    assert_eq!(v["build_failed"], false);
    let tests = v["tests"].as_array().unwrap();
    assert_eq!(tests.len(), 2);
    let get = |name: &str| tests.iter().find(|t| t["path"] == name).unwrap();
    assert_eq!(get("foo_001_adds")["result"], "failed");
    assert_eq!(get("foo_001_adds")["ids"], serde_json::json!(["FOO-001"]));
    assert_eq!(get("foo_002_subtracts")["result"], "passed");
}

#[test]
fn ledger_006_no_ledger_writes_nothing() {
    let repo = fixture(PASSING);
    sj(repo.path()).arg("--no-ledger").assert().success();
    assert!(!repo.path().join(".specjutsu").exists());
    sj(repo.path()).assert().success();
    assert!(repo.path().join(".specjutsu/ledger/runs.jsonl").is_file());
}

#[test]
fn ledger_007_outside_git_tests_run_and_recording_is_skipped() {
    let dir = tempfile::tempdir().unwrap();
    let w = |rel: &str, s: &str| {
        let p = dir.path().join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, s).unwrap();
    };
    w(
        "Cargo.toml",
        "[package]\nname = \"demo\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[workspace]\n",
    );
    w("src/lib.rs", "");
    w("tests/t.rs", "#[test]\nfn t() {}\n");
    sj(dir.path())
        .assert()
        .success()
        .stdout("test: pass — 1 passed\n")
        .stderr(predicate::str::contains(
            "not a git repository; run not recorded",
        ));
    assert!(!dir.path().join(".specjutsu").exists());
}

/// A failing test that prints `noise` plain lines, then panics with the RUN-022 message.
fn long_failing(noise: usize) -> String {
    format!(
        "#[test]\nfn foo_001_adds() {{\n    for i in 0..{noise} {{ println!(\"noise line {{i}}\"); }}\n    panic!(\"assertion failed: left == right\");\n}}\n\n#[test]\nfn foo_002_subtracts() {{}}\n"
    )
}

/// The indented excerpt lines under the `fail` line, and the count in the marker (0 if none).
fn excerpt_of(out: &str) -> (Vec<String>, usize) {
    let mut lines = Vec::new();
    let mut omitted = 0;
    for l in out.lines().filter(|l| l.starts_with("        ")) {
        let t = l.trim();
        if let Some(rest) = t.strip_prefix("… ") {
            omitted = rest.split(' ').next().unwrap().parse().unwrap();
        } else {
            lines.push(t.to_string());
        }
    }
    (lines, omitted)
}

#[test]
fn run_022_failure_message_past_the_limit_is_still_shown() {
    let repo = fixture(&long_failing(22));
    let out = sj(repo.path()).output().unwrap();
    let out = String::from_utf8(out.stdout).unwrap();
    let (lines, omitted) = excerpt_of(&out);
    assert!(
        lines
            .iter()
            .any(|l| l.contains("assertion failed: left == right")),
        "panic message missing:\n{out}"
    );
    assert!(omitted > 0, "expected a truncation marker:\n{out}");
    // 26 lines in all: 22 noise, the panic location, the message (line 24), a blank and cargo's note.
    // The first 20 are shown, the message and location kept; the other 4 are counted.
    assert_eq!(omitted, 4, "marker counts only left-out lines:\n{out}");
    assert_eq!(lines.len(), 22, "{out}");
}

#[test]
fn run_023_verbose_prints_the_whole_failure_output() {
    let repo = fixture(&long_failing(21));
    let out = sj(repo.path()).arg("--verbose").output().unwrap();
    let out = String::from_utf8(out.stdout).unwrap();
    let (lines, omitted) = excerpt_of(&out);
    assert_eq!(omitted, 0, "{out}");
    assert!(!out.contains("more line"), "{out}");
    for i in 0..21 {
        assert!(lines.contains(&format!("noise line {i}")), "{out}");
    }
    assert!(
        lines
            .iter()
            .any(|l| l.contains("assertion failed: left == right")),
        "{out}"
    );
    assert_eq!(lines.len(), 25, "{out}");
}

/// RUN-068 (specjutsu/changes/empty-scoped-run).
#[test]
fn run_068_a_cargo_test_left_out_of_the_build_is_not_a_pass() {
    let repo = Repo::with_lib("");
    repo.add_change("demo", &[("AUTH-001", "adds")]);
    repo.write(
        "tests/auth.rs",
        "#[cfg(any())]\n#[test]\nfn auth_001_adds() {}\n",
    );
    let out = sj(repo.path()).arg("AUTH-001").output().unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    assert_eq!(
        out.status.code(),
        Some(1),
        "{text}{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(text.lines().any(|l| l == "test: fail — 0 passed"), "{text}");
    assert!(
        text.lines()
            .any(|l| l == "no test of AUTH-001 ran in .:cargo"),
        "{text}"
    );
    let ledger = std::fs::read_to_string(repo.path().join(".specjutsu/ledger/runs.jsonl"))
        .unwrap_or_default();
    assert_eq!(ledger, "", "no record expected");
}
