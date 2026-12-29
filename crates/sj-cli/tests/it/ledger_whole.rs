//! LEDGER-034, 035, 037..039, 041, 042 (specjutsu/changes/keep-failing-tests-red): a record's
//! `whole` names the scenarios its run ran whole, and only such a run replaces their results.

use crate::support;

use std::path::Path;

use assert_cmd::Command;
use serde_json::{json, Value};
use support::{spec_md, Repo};

const RUNS: &str = ".specjutsu/ledger/runs.jsonl";

fn sj(root: &Path, args: &[&str]) -> Command {
    let mut c = Command::cargo_bin("sj").unwrap();
    c.args(args).arg("--root").arg(root);
    c
}

/// The stdout of a successful `sj ledger [args]`.
fn ledger(root: &Path, args: &[&str]) -> String {
    let out = sj(root, &["ledger"])
        .args(args)
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    String::from_utf8(out).unwrap()
}

/// The ledger's records in file order.
fn records(root: &Path) -> Vec<Value> {
    std::fs::read_to_string(root.join(RUNS))
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}

/// One ledger line; `whole` is left out when `None`.
fn line(run: &str, tree: &str, test: &str, id: &str, result: &str, whole: Option<Value>) -> String {
    let mut r = json!({
        "v": 1, "run": run, "ts": 1, "tree": tree, "test": test, "ids": [id], "result": result,
    });
    if let Some(whole) = whole {
        r["whole"] = whole;
    }
    format!("{r}\n")
}

/// A Cargo repo ignoring the ledger, with `ids` as main scenarios.
fn repo_with(ids: &[&str]) -> Repo {
    let repo = Repo::with_lib("");
    repo.write(".gitignore", "target/\nCargo.lock\n.specjutsu/\n");
    let scenarios: Vec<(&str, &str)> = ids.iter().map(|id| (*id, "Works")).collect();
    repo.write("openspec/specs/auth/spec.md", &spec_md(&scenarios));
    repo
}

#[test]
fn ledger_034_a_run_with_a_failing_test_proves_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let lines = [
        line("r1", "A", "auth_007_a", "AUTH-007", "failed", None),
        line("r2", "B", "auth_007_a", "AUTH-007", "failed", None),
        line("r2", "B", "auth_007_b", "AUTH-007", "passed", None),
        line("r3", "A", "auth_008_a", "AUTH-008", "failed", None),
        line("r3", "A", "auth_008_b", "AUTH-008", "passed", None),
        line(
            "r4",
            "B",
            "auth_008_a",
            "AUTH-008",
            "ignored",
            Some(json!([])),
        ),
    ];
    let p = dir.path().join(RUNS);
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(&p, lines.concat()).unwrap();

    assert_eq!(
        ledger(dir.path(), &["AUTH-007"]),
        "ledger: 1 scenario, 0 proven red-before-green\nopen    AUTH-007  latest failed\n"
    );
    let all: Value = serde_json::from_str(&ledger(dir.path(), &["--json"])).unwrap();
    let entry = |id: &str| {
        all["scenarios"]
            .as_array()
            .unwrap()
            .iter()
            .find(|s| s["id"] == id)
            .unwrap_or_else(|| panic!("no {id} in {all}"))
            .clone()
    };
    assert_eq!(entry("AUTH-007")["proven"], false);
    assert_eq!(entry("AUTH-008")["latest"], "passed");
    assert_eq!(entry("AUTH-008")["proven"], false);
}

#[test]
fn ledger_035_a_run_of_another_scenario_keeps_a_failing_test_it_did_not_run() {
    let repo = repo_with(&["AUTH-007", "AUTH-008"]);
    repo.write(
        "tests/auth.rs",
        "#[test]\nfn auth_007_rejects() { panic!(\"red\"); }\n\n\
         // spec: AUTH-007, AUTH-008\n#[test]\nfn shared_check() {}\n",
    );

    sj(repo.path(), &["test", "AUTH-007"]).assert().code(1);
    sj(repo.path(), &["test", "AUTH-008"]).assert().success();

    assert_eq!(
        ledger(repo.path(), &["AUTH-007"]),
        "ledger: 1 scenario, 0 proven red-before-green\nopen    AUTH-007  latest failed\n"
    );
}

#[test]
fn ledger_037_sj_test_records_what_each_run_ran_whole() {
    let repo = Repo::with_lib("pub fn ok() -> bool { true }\n");
    repo.write(".gitignore", "target/\nCargo.lock\n.specjutsu/\n");
    repo.add_change("auth", &[("AUTH-007", "Works")]);
    repo.write(
        "tests/auth.rs",
        "#[test]\nfn auth_007_works() { assert!(demo::ok()); }\n",
    );
    repo.commit("feat(AUTH-007): works");
    // A changed source file, so `--affected` has a package to run.
    repo.branch("feature");
    repo.write(
        "src/lib.rs",
        "pub fn ok() -> bool { true }\npub fn other() {}\n",
    );

    // The `whole` of the one record `sj <args>` writes. The ledger starts empty each time, so
    // `sj verify` has no earlier run to reuse.
    let whole_of = |args: &[&str]| {
        let _ = std::fs::remove_file(repo.path().join(RUNS));
        let out = sj(repo.path(), args).output().unwrap();
        let shown = format!(
            "sj {args:?}:\n{}\n{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        assert!(repo.path().join(RUNS).is_file(), "no record: {shown}");
        let recs = records(repo.path());
        assert_eq!(recs.len(), 1, "{recs:?}\n{shown}");
        (args.join(" "), recs[0].get("whole").cloned())
    };
    let expect = |args: &str, whole: Option<Value>| (args.to_string(), whole);

    let passing: Vec<_> = [
        &["test"][..],
        &["test", "AUTH-007"],
        &["verify"],
        &["test", "--affected"],
        &["test", "demo"],
        &["test", ".:cargo"],
    ]
    .into_iter()
    .map(whole_of)
    .collect();
    assert_eq!(
        passing,
        [
            expect("test", None),
            expect("test AUTH-007", Some(json!(["AUTH-007"]))),
            expect("verify", Some(json!(["AUTH-007"]))),
            expect("test --affected", Some(json!([]))),
            expect("test demo", Some(json!([]))),
            expect("test .:cargo", Some(json!([]))),
        ]
    );

    repo.write(
        "tests/auth.rs",
        "#[test]\nfn auth_007_works() { assert!(!demo::ok()); }\n",
    );
    let failing: Vec<_> = [&["test"][..], &["test", "AUTH-007"]]
        .into_iter()
        .map(whole_of)
        .collect();
    assert_eq!(
        failing,
        [
            expect("test", Some(json!([]))),
            expect("test AUTH-007", Some(json!([]))),
        ]
    );
}

#[test]
fn ledger_038_a_later_result_replaces_a_build_failure_recorded_by_name() {
    let dir = tempfile::tempdir().unwrap();
    let lines = [
        line("r1", "A", "math_001_adds", "MATH-001", "build-failed", None),
        line(
            "r2",
            "B",
            "mult::math_001_adds",
            "MATH-001",
            "passed",
            Some(json!([])),
        ),
    ];
    let p = dir.path().join(RUNS);
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(&p, lines.concat()).unwrap();

    let out = ledger(dir.path(), &["MATH-001"]);
    assert!(out.contains("MATH-001  latest passed\n"), "{out}");
}

#[test]
fn ledger_039_a_run_where_a_suite_did_not_build_is_not_whole() {
    let repo = repo_with(&["AUTH-007"]);
    // The junit suite writes no report, which is a build failure.
    repo.write(
        "specjutsu.toml",
        "schema = 1\nspec_root = \"openspec\"\n\n\
         [[package]]\npath = \".\"\nsources = [\"src/**\"]\n\n\
         [[package.suite]]\nrunner = \"cargo\"\ntests = [\"tests/*.rs\"]\n\n\
         [[package]]\npath = \"svc\"\nsources = []\n\n\
         [[package.suite]]\nrunner = \"junit\"\ntests = [\"svc/tests/**\"]\n\
         command = \"exit 1\"\nreport = \"build/junit.xml\"\n",
    );
    repo.write("svc/tests/a.test.js", "it(\"works\", () => {})\n");
    repo.write("tests/auth.rs", "#[test]\nfn auth_007_works() {}\n");

    sj(repo.path(), &["test"]).assert().code(1);

    let recs = records(repo.path());
    assert!(!recs.is_empty());
    for r in &recs {
        assert_eq!(r.get("whole"), Some(&json!([])), "{r}");
    }
}

#[test]
fn ledger_041_a_run_that_lost_a_tests_result_is_not_whole() {
    let repo = repo_with(&["AUTH-007"]);
    repo.write("tests/a.rs", "#[test]\nfn auth_007_accepts() {}\n");
    repo.write(
        "tests/b.rs",
        "#[test]\nfn auth_007_rejects() { panic!(\"red\"); }\n",
    );
    sj(repo.path(), &["test", "AUTH-007"]).assert().code(1);
    let first = records(repo.path()).len();

    repo.write(
        "tests/b.rs",
        "#[test]\nfn auth_007_rejects() { std::process::abort(); }\n",
    );
    sj(repo.path(), &["test", "AUTH-007"]).output().unwrap();

    let recs = records(repo.path());
    let second = &recs[first..];
    assert!(!second.is_empty(), "{recs:?}");
    for r in second {
        assert_eq!(r.get("whole"), Some(&json!([])), "{r}");
    }
    assert_eq!(
        ledger(repo.path(), &["AUTH-007"]),
        "ledger: 1 scenario, 0 proven red-before-green\nopen    AUTH-007  latest failed\n"
    );
}

#[test]
fn ledger_042_a_passing_run_stays_whole_when_its_filter_matched_another_failing_test() {
    let repo = repo_with(&["AUTH-007"]);
    // The filter `adds` also matches `adds_badly`, so cargo fails while `sj` passes.
    repo.write(
        "tests/auth.rs",
        "// spec: AUTH-007\n#[test]\nfn adds() {}\n\n\
         #[test]\nfn adds_badly() { panic!(\"bad\"); }\n",
    );

    sj(repo.path(), &["test", "AUTH-007"]).assert().success();

    let recs = records(repo.path());
    assert!(!recs.is_empty());
    for r in &recs {
        assert_eq!(r.get("whole"), Some(&json!(["AUTH-007"])), "{r}");
    }
}

#[test]
fn ledger_041_a_run_where_cargo_failed_and_a_selected_test_didnt_report_is_not_whole() {
    let repo = repo_with(&["AUTH-007"]);
    // `auth_007_gone` is compiled out. The filter `auth_007_works` also matches
    // `xauth_007_works`, so cargo fails while `sj` passes.
    repo.write(
        "tests/auth.rs",
        "#[test]\nfn auth_007_works() {}\n\n\
         #[cfg(any())]\n#[test]\nfn auth_007_gone() {}\n\n\
         #[test]\nfn xauth_007_works() { panic!(\"bad\"); }\n",
    );

    sj(repo.path(), &["test", "AUTH-007"]).assert().success();

    let recs = records(repo.path());
    assert!(!recs.is_empty());
    for r in &recs {
        assert_eq!(r.get("whole"), Some(&json!([])), "{r}");
    }
}
