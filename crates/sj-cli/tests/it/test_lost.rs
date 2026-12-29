//! RUN-063..066, RUN-077 and RUN-078 (specjutsu/changes/fail-lost-test-result): a `sj test <ID>`
//! run on a Cargo suite fails when a selected test reported no result because a test binary
//! stopped early. LOOP-250 and LOOP-251: `sj verify` reports each such test as a problem.

use crate::approved;
use crate::support;

use std::path::Path;
use std::process::Output;

use assert_cmd::Command;
use serde_json::{json, Value};
use support::{spec_md, Repo};

const PASSES: &str = "#[test]\nfn foo_001_adds() {}\n";
const ABORTS: &str = "#[test]\nfn foo_001_aborts() { std::process::abort(); }\n";
const ABORTS_LOST: &str =
    "lost    foo_001_aborts (FOO-001): no result, a test binary stopped early\n";

/// A Cargo repo whose only scenario is FOO-001, with `files` written over it.
fn fixture(files: &[(&str, &str)]) -> Repo {
    let repo = Repo::with_lib("");
    repo.write(".gitignore", "target/\nCargo.lock\n.specjutsu/\nz-ran\n");
    repo.write(
        "openspec/specs/math/spec.md",
        &spec_md(&[("FOO-001", "Add")]),
    );
    for (path, content) in files {
        repo.write(path, content);
    }
    repo
}

fn sj(root: &Path, args: &[&str]) -> Output {
    Command::cargo_bin("sj")
        .unwrap()
        .args(args)
        .arg("--root")
        .arg(root)
        .output()
        .unwrap()
}

fn stdout(out: &Output) -> String {
    String::from_utf8(out.stdout.clone()).unwrap()
}

fn parsed(out: &Output) -> Value {
    serde_json::from_slice(&out.stdout)
        .unwrap_or_else(|e| panic!("stdout is not one JSON object ({e}): {out:?}"))
}

/// The ledger holds a `failed` record for FOO-001 from `test`.
fn assert_recorded_failed(root: &Path, test: &str) {
    let text = std::fs::read_to_string(root.join(".specjutsu/ledger/runs.jsonl"))
        .unwrap_or_else(|e| panic!("no ledger: {e}"));
    assert!(
        text.lines()
            .map(|l| serde_json::from_str::<Value>(l).unwrap())
            .any(|r| r["test"] == test
                && r["ids"] == json!(["FOO-001"])
                && r["result"] == "failed"),
        "no failed record from {test}:\n{text}"
    );
}

#[test]
fn run_063_an_aborting_test_fails_a_scenario_run() {
    let repo = fixture(&[("tests/a.rs", PASSES), ("tests/b.rs", ABORTS)]);

    let out = sj(repo.path(), &["test", "FOO-001"]);
    let shown = stdout(&out);
    assert_eq!(out.status.code(), Some(1), "{shown}");
    assert!(shown.starts_with("test: fail"), "{shown}");
    assert!(shown.contains(ABORTS_LOST), "{shown}");

    let out = sj(repo.path(), &["test", "FOO-001", "--json"]);
    let v = parsed(&out);
    assert_eq!(out.status.code(), Some(1), "{v}");
    assert_eq!(v["pass"], false, "{v}");
    assert_eq!(
        v["lost"],
        json!([{"name": "foo_001_aborts", "ids": ["FOO-001"]}]),
        "{v}"
    );
}

#[test]
fn run_064_a_passing_test_with_the_same_name_doesnt_stand_in_for_a_lost_one() {
    let repo = fixture(&[
        ("tests/a.rs", PASSES),
        (
            "tests/b.rs",
            "#[test]\nfn foo_001_adds() { std::process::abort(); }\n",
        ),
    ]);

    let out = sj(repo.path(), &["test", "FOO-001"]);
    let shown = stdout(&out);
    assert_eq!(out.status.code(), Some(1), "{shown}");
    assert!(
        shown.contains("lost    foo_001_adds (FOO-001): no result, a test binary stopped early\n"),
        "{shown}"
    );
}

#[test]
fn run_065_a_test_that_exits_the_process_is_lost_although_cargo_succeeds() {
    let repo = fixture(&[(
        "tests/math.rs",
        "#[test]\nfn foo_001_quits() { std::process::exit(0); }\n",
    )]);

    let out = sj(repo.path(), &["test", "FOO-001"]);
    let shown = stdout(&out);
    assert_eq!(out.status.code(), Some(1), "{shown}");
    assert!(
        shown.contains("lost    foo_001_quits (FOO-001): no result, a test binary stopped early\n"),
        "{shown}"
    );
}

#[test]
fn run_066_a_crash_that_loses_no_selected_result_doesnt_fail_the_run() {
    let repo = fixture(&[
        ("src/lib.rs", PASSES),
        (
            "tests/z.rs",
            "#[test]\nfn xfoo_001_adds() {\n    \
             std::fs::write(concat!(env!(\"CARGO_MANIFEST_DIR\"), \"/z-ran\"), \"\").unwrap();\n    \
             std::process::abort();\n}\n",
        ),
    ]);

    let out = sj(repo.path(), &["test", "FOO-001"]);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert_eq!(stdout(&out), "test: pass — 1 passed\n");
    // The crash happened in this run, so the pass is not for want of running `tests/z.rs`.
    assert!(repo.path().join("z-ran").is_file(), "tests/z.rs didn't run");

    let out = sj(repo.path(), &["test", "FOO-001", "--json"]);
    let v = parsed(&out);
    assert_eq!(out.status.code(), Some(0), "{v}");
    assert_eq!(v["pass"], true, "{v}");
    let tests = v["tests"].as_array().unwrap();
    assert_eq!(tests.len(), 1, "{v}");
    assert_eq!(tests[0]["path"], "foo_001_adds", "{v}");
    assert!(v.get("lost").is_none(), "{v}");
}

#[test]
fn run_077_a_lost_test_leaves_its_scenario_red_in_the_ledger() {
    let repo = fixture(&[("tests/a.rs", PASSES), ("tests/b.rs", ABORTS)]);

    sj(repo.path(), &["test", "FOO-001"]);

    assert_recorded_failed(repo.path(), "foo_001_aborts");
    let out = sj(repo.path(), &["ledger", "FOO-001"]);
    assert_eq!(
        stdout(&out),
        "ledger: 1 scenario, 0 proven red-before-green\nopen    FOO-001  latest failed\n"
    );
}

#[test]
fn run_078_a_lost_cargo_test_is_reported_in_a_project_with_another_runner() {
    let repo = fixture(&[
        (
            "specjutsu.toml",
            "schema = 1\nspec_root = \"openspec\"\n\n\
             [[package]]\npath = \".\"\nsources = [\"src/**\"]\n\n\
             [[package.suite]]\nrunner = \"cargo\"\ntests = [\"tests/*.rs\"]\n\n\
             [[package]]\npath = \"svc\"\nsources = []\n\n\
             [[package.suite]]\nrunner = \"junit\"\ntests = [\"svc/tests/**\"]\n\
             command = \"exit 1\"\nreport = \"build/junit.xml\"\n",
        ),
        ("svc/tests/a.test.js", "it(\"works\", () => {})\n"),
        ("tests/math.rs", ABORTS),
    ]);

    let out = sj(repo.path(), &["test", "FOO-001"]);
    let shown = stdout(&out);
    assert_eq!(out.status.code(), Some(1), "{shown}");
    assert!(shown.contains(ABORTS_LOST), "{shown}");
    assert_recorded_failed(repo.path(), "foo_001_aborts");
}

#[test]
fn run_064_two_passing_tests_of_one_file_dont_stand_in_for_a_lost_one() {
    let repo = fixture(&[
        (
            "tests/a.rs",
            "mod x {\n    #[test]\n    fn foo_001_adds() {}\n}\n\
             mod y {\n    #[test]\n    fn foo_001_adds() {}\n}\n",
        ),
        (
            "tests/b.rs",
            "#[test]\nfn foo_001_adds() { std::process::abort(); }\n",
        ),
    ]);

    let out = sj(repo.path(), &["test", "FOO-001"]);
    let shown = stdout(&out);
    assert_eq!(out.status.code(), Some(1), "{shown}");
    assert!(
        shown.contains("lost    foo_001_adds (FOO-001): no result, a test binary stopped early\n"),
        "{shown}"
    );
}

/// RUN-079 (specjutsu/changes/empty-scoped-run).
#[test]
fn run_079_a_lost_test_is_reported_as_lost_not_as_not_run() {
    let repo = Repo::with_lib("");
    repo.add_change("demo", &[("AUTH-001", "adds")]);
    repo.write(
        "tests/auth.rs",
        "#[test]\nfn auth_001_aborts() { std::process::abort(); }\n",
    );

    let out = sj(repo.path(), &["test", "AUTH-001"]);
    let shown = stdout(&out);
    assert_eq!(out.status.code(), Some(1), "{shown}");
    assert!(
        shown
            .lines()
            .any(|l| l
                == "lost    auth_001_aborts (AUTH-001): no result, a test binary stopped early"),
        "{shown}"
    );
    assert!(!shown.contains("no test of"), "{shown}");
}

const MAPPED_ABORTS: &str = "// spec: FOO-001\n#[test]\nfn adds() {\n    \
     std::thread::sleep(std::time::Duration::from_millis(500));\n    \
     std::process::abort();\n}\n";

fn assert_adds_lost(files: &[(&str, &str)]) {
    let repo = fixture(files);
    let out = sj(repo.path(), &["test", "FOO-001"]);
    let shown = stdout(&out);
    assert_eq!(out.status.code(), Some(1), "{shown}");
    assert!(
        shown.contains("lost    adds (FOO-001): no result, a test binary stopped early\n"),
        "{shown}"
    );
}

#[test]
fn run_064_an_unmapped_test_of_the_same_file_doesnt_stand_in_for_a_lost_one() {
    let file = format!("mod x {{\n#[test]\nfn adds() {{}}\n}}\nmod y {{\n{MAPPED_ABORTS}}}\n");
    assert_adds_lost(&[("tests/a.rs", &file)]);
}

#[test]
fn run_064_an_unmapped_test_of_the_same_target_doesnt_stand_in_for_a_lost_one() {
    assert_adds_lost(&[
        ("tests/it/main.rs", "mod a;\nmod b;\n"),
        ("tests/it/a.rs", MAPPED_ABORTS),
        ("tests/it/b.rs", "#[test]\nfn adds() {}\n"),
    ]);
}

const LOST_FIX: &str = "run sj test FOO-001; a test binary stopped early (a crash or \
     std::process::exit), so fix that";

// Each asserts something, so `sj verify`'s audit has nothing else to report.
const CHECKS: &str = "#[test]\nfn foo_001_adds() { assert_eq!(1 + 1, 2); }\n";
const CHECKS_THEN_ABORTS: &str = "#[test]\nfn foo_001_aborts() {\n    \
     assert_eq!(1 + 1, 2);\n    std::process::abort();\n}\n";

/// [`fixture`] on a `feature` branch whose approved change `add` adds FOO-001, so `sj verify`
/// checks it.
fn verify_fixture(files: &[(&str, &str)]) -> Repo {
    let repo = Repo::with_lib("");
    repo.write(".gitignore", "target/\nCargo.lock\n.specjutsu/\nz-ran\n");
    repo.branch("feature");
    repo.add_change("add", &[("FOO-001", "Add")]);
    repo.write("openspec/changes/add/tasks.md", "- [ ] 1.1 Add (FOO-001)\n");
    for (path, content) in files {
        repo.write(path, content);
    }
    approved::approve(repo.path(), "add");
    repo.commit("add");
    repo
}

/// `out` is a failed verify that shows `test` as lost, with its fix line, and doesn't count
/// FOO-001 as passing.
fn assert_verify_lost(out: &Output, test: &str) {
    let shown = stdout(out);
    assert_eq!(out.status.code(), Some(1), "{shown}");
    // The lost test alone is what keeps verify from being ok.
    assert!(shown.contains("verify: 1 problem\n"), "{shown}");
    assert!(
        shown.contains(&format!("lost {test}  FOO-001\n        fix: {LOST_FIX}\n")),
        "{shown}"
    );
    // Only a passing scenario is checked for a red run.
    assert!(!shown.contains("unproven FOO-001"), "{shown}");
}

#[test]
fn loop_250_a_lost_test_is_a_verify_problem() {
    let repo = verify_fixture(&[("tests/a.rs", CHECKS), ("tests/b.rs", CHECKS_THEN_ABORTS)]);

    let out = sj(repo.path(), &["verify"]);
    assert_verify_lost(&out, "foo_001_aborts");

    let out = sj(repo.path(), &["verify", "--json"]);
    let v = parsed(&out);
    assert_eq!(out.status.code(), Some(1), "{v}");
    assert!(
        v["problems"]
            .as_array()
            .unwrap()
            .iter()
            .any(|p| p["kind"] == "lost" && p["id"] == "FOO-001" && p["hint"] == LOST_FIX),
        "{v}"
    );
}

#[test]
fn loop_251_a_run_with_a_lost_same_named_test_isnt_reused() {
    let repo = verify_fixture(&[
        ("tests/a.rs", CHECKS),
        (
            "tests/b.rs",
            "#[test]\nfn foo_001_adds() {\n    assert_eq!(1 + 1, 2);\n    \
             std::fs::write(concat!(env!(\"CARGO_MANIFEST_DIR\"), \"/z-ran\"), \"\").unwrap();\n    \
             std::process::abort();\n}\n",
        ),
    ]);
    let ran = repo.path().join("z-ran");

    let out = sj(repo.path(), &["verify"]);
    assert!(ran.is_file(), "tests/b.rs didn't run: {out:?}");
    // Ignored by git, so the second verify sees the same tree.
    std::fs::remove_file(&ran).unwrap();

    let out = sj(repo.path(), &["verify"]);
    assert!(ran.is_file(), "tests/b.rs didn't run again: {out:?}");
    assert!(!stdout(&out).contains("cached FOO-001"), "{out:?}");
    assert_verify_lost(&out, "foo_001_adds");
}

/// LOOP-252 (specjutsu/changes/empty-scoped-run).
#[test]
fn loop_252_a_test_that_stopped_being_built_isnt_proven_by_its_old_runs() {
    let repo = verify_fixture(&[(
        "tests/a.rs",
        "#[test]\nfn foo_001_adds() { assert_eq!(1 + 1, 3); }\n",
    )]);
    let red = sj(repo.path(), &["test", "FOO-001"]);
    assert_eq!(red.status.code(), Some(1), "{red:?}");
    assert_recorded_failed(repo.path(), "foo_001_adds");
    repo.write("tests/a.rs", CHECKS);
    let green = sj(repo.path(), &["test", "FOO-001"]);
    assert_eq!(green.status.code(), Some(0), "{green:?}");
    assert_eq!(stdout(&green), "test: pass — 1 passed\n");
    repo.write("tests/a.rs", &format!("#[cfg(any())]\n{CHECKS}"));

    let out = sj(repo.path(), &["verify"]);
    let shown = stdout(&out);
    assert_eq!(out.status.code(), Some(1), "{shown}");
    assert!(!shown.contains("verify: ok"), "{shown}");
    let mut lines = shown.lines().skip_while(|l| *l != "not-run FOO-001");
    assert!(
        lines.next().is_some(),
        "no `not-run FOO-001` line:\n{shown}"
    );
    assert_eq!(
        lines.next(),
        Some(
            "        fix: no linked test ran: un-skip it, check the runner's config or run on a \
             platform that builds it, then run sj test FOO-001"
        ),
        "{shown}"
    );
}

/// LOOP-260 (specjutsu/changes/empty-scoped-run).
#[test]
fn loop_260_a_lost_test_gets_no_not_run_line() {
    let repo = verify_fixture(&[("tests/a.rs", CHECKS_THEN_ABORTS)]);

    let out = sj(repo.path(), &["verify"]);
    let shown = stdout(&out);
    assert!(
        shown.lines().any(|l| l == "lost foo_001_aborts  FOO-001"),
        "{shown}"
    );
    assert!(!shown.lines().any(|l| l.starts_with("not-run")), "{shown}");
}
