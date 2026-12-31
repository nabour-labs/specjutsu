//! LOOP-122..LOOP-126 and LOOP-130 from specjutsu/changes/verify-cache: `sj verify` reuses a
//! scenario's latest passing run when the work tree is unchanged (or only spec Markdown changed),
//! and `--fresh` turns that off. LOOP-249 (specjutsu/changes/keep-failing-tests-red): a scenario
//! the ledger holds red is run again.
//!
//! A fake `pnpm` on PATH logs each call to `app/pnpm.log` and copies a canned JUnit report to
//! the path `sj` asks vitest for, so whether a test ran is visible (Unix only). The report and
//! the log are git-ignored, so swapping the report leaves the work tree's hash unchanged.

#![cfg(unix)]

use crate::approved;
use crate::support;

use assert_cmd::Command;
use support::Repo;

const CACHED: &str =
    "info    cached AUTO-007 (same tree as their last passing run; --fresh re-runs them)";

const HOLDS: &str = "auto_007 holds the window";
const SHARES: &str = "auto_007 shares the window";

const TEST_FILE: &str =
    "// spec: AUTO-007\nit(\"auto_007 holds the window\", () => { expect(1 + 1).toBe(2) })\n";

/// AUTO-007 has two tests; the second is shared with AUTO-008.
const TWO_TESTS: &str = "// spec: AUTO-007\n\
     it(\"auto_007 holds the window\", () => { expect(1 + 1).toBe(2) })\n\
     // spec: AUTO-007, AUTO-008\n\
     it(\"auto_007 shares the window\", () => { expect(1 + 1).toBe(2) })\n";

/// A JUnit report with one testcase per `(name, failed)`.
fn report(cases: &[(&str, bool)]) -> String {
    let mut s = String::from("<testsuites><testsuite name=\"src/window.test.ts\">");
    for (name, failed) in cases {
        let body = if *failed {
            "<failure>red</failure>"
        } else {
            ""
        };
        s.push_str(&format!(
            "<testcase classname=\"src/window.test.ts\" name=\"{name}\" time=\"0.1\">{body}</testcase>"
        ));
    }
    s.push_str("</testsuite></testsuites>");
    s
}

/// A repo on `main` with a vitest package, then a `feature` branch whose change
/// `autorun-window` adds AUTO-007, not yet tested.
fn repo() -> Repo {
    let repo = Repo {
        dir: tempfile::tempdir().unwrap(),
    };
    repo.git(&["init", "-q", "-b", "main"]);
    project(repo)
}

/// The same project in a subfolder of a git repo at `top`, which `git init` already made.
fn repo_in(top: &std::path::Path) -> Repo {
    project(Repo {
        dir: tempfile::tempdir_in(top).unwrap(),
    })
}

/// Fill `repo`, already inside a git work tree on `main`, with the project of [`repo`].
fn project(repo: Repo) -> Repo {
    use std::os::unix::fs::PermissionsExt;

    repo.write(
        ".gitignore",
        ".specjutsu/\nfakebin/\napp/report.src.xml\napp/pnpm.log\n",
    );
    repo.write(
        "specjutsu.toml",
        "schema = 1\n\n[[package]]\npath = \"app\"\n\
         sources = [\"app/src/**\"]\n\n[[package.suite]]\nrunner = \"vitest\"\n\
         tests = [\"app/src/**/*.test.ts\"]\n",
    );
    repo.write("pnpm-lock.yaml", "");
    repo.write("app/src/window.ts", "export const open = 1;\n");
    let bin = repo.path().join("fakebin");
    std::fs::create_dir_all(&bin).unwrap();
    let pnpm = bin.join("pnpm");
    std::fs::write(
        &pnpm,
        "#!/bin/sh\necho \"$*\" >> pnpm.log\nfor a in \"$@\"; do\n  case \"$a\" in --outputFile.junit=*) cp report.src.xml \"${a#--outputFile.junit=}\" ;; esac\ndone\n",
    )
    .unwrap();
    std::fs::set_permissions(&pnpm, std::fs::Permissions::from_mode(0o755)).unwrap();
    repo.commit("init");

    repo.branch("feature");
    repo.write(
        "openspec/changes/autorun-window/proposal.md",
        "## Why\n\nTest.\n",
    );
    repo.write(
        "openspec/changes/autorun-window/specs/auto/spec.md",
        "## ADDED Requirements\n\n### Requirement: Window\nThe system SHALL hold the window.\n\n\
         #### Scenario: AUTO-007 Hold the window\n- **WHEN** x\n- **THEN** y\n",
    );
    repo.write(
        "openspec/changes/autorun-window/tasks.md",
        "- [ ] 1.1 Hold the window (AUTO-007)\n",
    );
    approved::approve(repo.path(), "autorun-window");
    repo
}

fn sj(repo: &Repo, args: &[&str]) -> std::process::Output {
    Command::cargo_bin("sj")
        .unwrap()
        .args(args)
        .arg("--root")
        .arg(repo.path())
        .env(
            "PATH",
            format!(
                "{}:{}",
                repo.path().join("fakebin").display(),
                std::env::var("PATH").unwrap()
            ),
        )
        .output()
        .unwrap()
}

/// Record AUTO-007 red, then green on a later tree, with `test_file` and the tests `names`.
fn prove(repo: &Repo, test_file: &str, names: &[&str]) {
    repo.write("app/src/window.test.ts", test_file);
    let red: Vec<(&str, bool)> = names.iter().map(|n| (*n, true)).collect();
    repo.write("app/report.src.xml", &report(&red));
    repo.commit("red");
    assert_eq!(sj(repo, &["test", "AUTO-007"]).status.code(), Some(1));
    repo.write("app/src/window.ts", "export const open = 2;\n");
    let green: Vec<(&str, bool)> = names.iter().map(|n| (*n, false)).collect();
    repo.write("app/report.src.xml", &report(&green));
    repo.commit("green");
    let out = sj(repo, &["test", "AUTO-007"]);
    assert!(out.status.success(), "{out:?}");
}

fn ledger(repo: &Repo) -> Vec<serde_json::Value> {
    std::fs::read_to_string(repo.path().join(".specjutsu/ledger/runs.jsonl"))
        .unwrap_or_default()
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}

/// The fake runner's calls so far.
fn runner_calls(repo: &Repo) -> Vec<String> {
    std::fs::read_to_string(repo.path().join("app/pnpm.log"))
        .unwrap_or_default()
        .lines()
        .map(String::from)
        .collect()
}

fn stdout(out: &std::process::Output) -> String {
    String::from_utf8_lossy(&out.stdout).into_owned()
}

/// Verify once so AUTO-007's last run is a passing verify run, then check a second verify
/// reuses it: the precondition that makes a missing `cached` line later mean something.
fn verify_until_cached(repo: &Repo) {
    let out = sj(repo, &["verify", "autorun-window"]);
    assert!(out.status.success(), "{out:?}");
    let out = sj(repo, &["verify", "autorun-window"]);
    assert!(stdout(&out).contains(CACHED), "{out:?}");
}

#[test]
fn loop_122_verify_reuses_a_passing_run_on_the_same_tree() {
    let repo = repo();
    prove(&repo, TEST_FILE, &[HOLDS]);
    let out = sj(&repo, &["verify", "autorun-window"]);
    assert!(out.status.success(), "{out:?}");
    let records = ledger(&repo).len();
    let calls = runner_calls(&repo).len();

    let out = sj(&repo, &["verify", "autorun-window"]);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert_eq!(stdout(&out), format!("{CACHED}\nverify: ok\n"));
    assert_eq!(ledger(&repo).len(), records, "no new ledger record");
    assert_eq!(runner_calls(&repo).len(), calls, "no test ran");
}

#[test]
fn loop_123_a_changed_file_runs_the_scenario_again() {
    let repo = repo();
    prove(&repo, TEST_FILE, &[HOLDS]);
    verify_until_cached(&repo);
    let before = ledger(&repo);
    let old_tree = before.last().unwrap()["tree"].clone();
    let calls = runner_calls(&repo).len();

    repo.write("app/src/window.ts", "export const open = 3;\n");
    let out = sj(&repo, &["verify", "autorun-window"]);
    assert!(!stdout(&out).contains("cached"), "{out:?}");
    assert!(runner_calls(&repo).len() > calls, "AUTO-007's test ran");
    let after = ledger(&repo);
    let new: Vec<_> = after[before.len()..]
        .iter()
        .filter(|r| r["ids"].as_array().unwrap().iter().any(|i| i == "AUTO-007"))
        .collect();
    assert_eq!(new.len(), 1, "one new record for AUTO-007: {after:?}");
    assert_ne!(new[0]["tree"], old_tree, "the record has the new tree hash");
}

#[test]
fn loop_124_a_failing_run_is_never_reused() {
    let repo = repo();
    prove(&repo, TEST_FILE, &[HOLDS]);
    verify_until_cached(&repo);
    // The latest run, on the same tree, fails.
    repo.write("app/report.src.xml", &report(&[(HOLDS, true)]));
    assert_eq!(sj(&repo, &["test", "AUTO-007"]).status.code(), Some(1));
    let records = ledger(&repo).len();
    let calls = runner_calls(&repo).len();

    let out = sj(&repo, &["verify", "autorun-window"]);
    assert!(!stdout(&out).contains("cached"), "{out:?}");
    assert!(
        runner_calls(&repo).len() > calls,
        "AUTO-007's test ran again"
    );
    let after = ledger(&repo);
    assert!(
        after[records..].iter().any(|r| r["ids"]
            .as_array()
            .unwrap()
            .iter()
            .any(|i| i == "AUTO-007")),
        "a new record for AUTO-007: {after:?}"
    );
}

#[test]
fn loop_125_a_run_that_missed_a_linked_test_is_not_reused() {
    let repo = repo();
    repo.write(
        "openspec/specs/auto/spec.md",
        "## Requirements\n\n### Requirement: Share\nThe system SHALL share the window.\n\n\
         #### Scenario: AUTO-008 Share the window\n- **WHEN** x\n- **THEN** y\n",
    );
    prove(&repo, TWO_TESTS, &[HOLDS, SHARES]);
    verify_until_cached(&repo);
    // AUTO-008's run on the same tree runs only the test it shares with AUTO-007.
    repo.write("app/report.src.xml", &report(&[(SHARES, false)]));
    let out = sj(&repo, &["test", "AUTO-008"]);
    assert!(out.status.success(), "{out:?}");
    let latest = ledger(&repo);
    assert_eq!(
        latest.last().unwrap()["test"],
        format!("app/src/window.test.ts::{SHARES}")
    );
    let calls = runner_calls(&repo).len();

    repo.write(
        "app/report.src.xml",
        &report(&[(HOLDS, false), (SHARES, false)]),
    );
    let out = sj(&repo, &["verify", "autorun-window"]);
    assert!(!stdout(&out).contains("cached"), "{out:?}");
    let new_calls = &runner_calls(&repo)[calls..];
    assert!(
        new_calls.iter().any(|c| c.contains(HOLDS)),
        "AUTO-007's tests ran: {new_calls:?}"
    );
}

#[test]
fn loop_249_a_scenario_the_ledger_holds_red_is_run_again() {
    const CLAMPS: &str = "auto_007 clamps the window";
    let repo = repo();
    let both = format!(
        "{TEST_FILE}// spec: AUTO-007\n\
         it(\"{CLAMPS}\", () => {{ expect(1 + 1).toBe(2) }})\n"
    );
    prove(&repo, &both, &[HOLDS, CLAMPS]);
    // AUTO-007's ledger holds a `failed` record from `clamps`, which is then deleted.
    repo.write(
        "app/report.src.xml",
        &report(&[(HOLDS, false), (CLAMPS, true)]),
    );
    assert_eq!(sj(&repo, &["test", "AUTO-007"]).status.code(), Some(1));
    repo.write("app/src/window.test.ts", TEST_FILE);
    repo.write("app/report.src.xml", &report(&[(HOLDS, false)]));
    repo.commit("drop clamps");
    // A package run on the current tree: every linked test passes, nothing is run whole.
    let out = sj(&repo, &["test", "app"]);
    assert!(out.status.success(), "{out:?}");
    let records = ledger(&repo);
    let last = records.last().unwrap();
    assert_eq!(last["test"], format!("app/src/window.test.ts::{HOLDS}"));
    assert_eq!(last["result"], "passed", "{records:?}");
    assert_eq!(last["whole"], serde_json::json!([]), "{records:?}");
    assert_eq!(
        records.iter().filter(|r| r["run"] == last["run"]).count(),
        1,
        "{records:?}"
    );
    let before = stdout(&sj(&repo, &["ledger", "AUTO-007"]));
    assert!(before.contains("AUTO-007  latest failed"), "{before}");
    let calls = runner_calls(&repo).len();

    let out = sj(&repo, &["verify", "autorun-window"]);
    assert!(!stdout(&out).contains("cached"), "{out:?}");
    let new_calls = &runner_calls(&repo)[calls..];
    assert!(
        new_calls.iter().any(|c| c.contains(HOLDS)),
        "AUTO-007's tests ran: {new_calls:?}"
    );
    let after = stdout(&sj(&repo, &["ledger", "AUTO-007"]));
    assert!(after.contains("AUTO-007  latest passed"), "{after}");
}

#[test]
fn loop_126_fresh_runs_every_scenario() {
    let repo = repo();
    prove(&repo, TEST_FILE, &[HOLDS]);
    let out = sj(&repo, &["verify", "autorun-window"]);
    assert!(out.status.success(), "{out:?}");

    let out = sj(&repo, &["verify", "autorun-window", "--json"]);
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(json["cached"], serde_json::json!(["AUTO-007"]), "{json}");
    let records = ledger(&repo).len();
    let calls = runner_calls(&repo).len();

    let out = sj(&repo, &["verify", "autorun-window", "--fresh"]);
    assert!(out.status.success(), "{out:?}");
    assert!(!stdout(&out).contains("cached"), "{out:?}");
    assert!(runner_calls(&repo).len() > calls, "AUTO-007's test ran");
    let after = ledger(&repo);
    assert!(
        after[records..].iter().any(|r| r["ids"]
            .as_array()
            .unwrap()
            .iter()
            .any(|i| i == "AUTO-007")),
        "a new record for AUTO-007: {after:?}"
    );
}

/// A JUnit report with one testcase per `(file under app/, name, failed)`, in that order.
fn report_in(cases: &[(&str, &str, bool)]) -> String {
    let mut s = String::from("<testsuites>");
    for (file, name, failed) in cases {
        let body = if *failed {
            "<failure>red</failure>"
        } else {
            ""
        };
        s.push_str(&format!(
            "<testsuite name=\"{file}\"><testcase classname=\"{file}\" name=\"{name}\" time=\"0.1\">{body}</testcase></testsuite>"
        ));
    }
    s.push_str("</testsuites>");
    s
}

/// Record AUTO-007 red, then green on a later tree, with `files` written and the report
/// listing `cases` (`(file under app/, name)`).
fn prove_in(repo: &Repo, files: &[(&str, &str)], cases: &[(&str, &str)]) {
    for (path, body) in files {
        repo.write(path, body);
    }
    let red: Vec<(&str, &str, bool)> = cases.iter().map(|(f, n)| (*f, *n, true)).collect();
    repo.write("app/report.src.xml", &report_in(&red));
    repo.commit("red");
    assert_eq!(sj(repo, &["test", "AUTO-007"]).status.code(), Some(1));
    repo.write("app/src/window.ts", "export const open = 2;\n");
    let green: Vec<(&str, &str, bool)> = cases.iter().map(|(f, n)| (*f, *n, false)).collect();
    repo.write("app/report.src.xml", &report_in(&green));
    repo.commit("green");
    let out = sj(repo, &["test", "AUTO-007"]);
    assert!(out.status.success(), "{out:?}");
}

const WORKS: &str = "works";
const SHARED: &str = "shares";

#[test]
fn loop_125_a_same_named_test_in_another_file_does_not_stand_in() {
    let repo = repo();
    repo.write(
        "openspec/specs/auto/spec.md",
        "## Requirements\n\n### Requirement: Share\nThe system SHALL share the window.\n\n\
         #### Scenario: AUTO-008 Share the window\n- **WHEN** x\n- **THEN** y\n",
    );
    // AUTO-007: `works` in a.test.ts and `shares` in b.test.ts; AUTO-008: `shares` and its
    // own `works` in b.test.ts.
    prove_in(
        &repo,
        &[
            (
                "app/src/a.test.ts",
                "// spec: AUTO-007\nit(\"works\", () => { expect(1 + 1).toBe(2) })\n",
            ),
            (
                "app/src/b.test.ts",
                "// spec: AUTO-007, AUTO-008\nit(\"shares\", () => { expect(1 + 1).toBe(2) })\n\
                 // spec: AUTO-008\nit(\"works\", () => { expect(1 + 1).toBe(2) })\n",
            ),
        ],
        &[("src/a.test.ts", WORKS), ("src/b.test.ts", SHARED)],
    );
    verify_until_cached(&repo);
    // AUTO-008's run on the same tree runs b.test.ts only: AUTO-007's `works` never runs.
    repo.write(
        "app/report.src.xml",
        &report_in(&[
            ("src/b.test.ts", SHARED, false),
            ("src/b.test.ts", WORKS, false),
        ]),
    );
    let out = sj(&repo, &["test", "AUTO-008"]);
    assert!(out.status.success(), "{out:?}");
    let latest = ledger(&repo);
    let run = latest.last().unwrap()["run"].clone();
    let tests: Vec<_> = latest
        .iter()
        .filter(|r| r["run"] == run)
        .map(|r| r["test"].as_str().unwrap().to_string())
        .collect();
    assert!(
        tests.contains(&"app/src/b.test.ts::works".to_string())
            && !tests.contains(&"app/src/a.test.ts::works".to_string()),
        "AUTO-008's run has b.test.ts's works only: {latest:?}"
    );
    let calls = runner_calls(&repo).len();

    repo.write(
        "app/report.src.xml",
        &report_in(&[
            ("src/a.test.ts", WORKS, false),
            ("src/b.test.ts", SHARED, false),
        ]),
    );
    let out = sj(&repo, &["verify", "autorun-window"]);
    assert!(!stdout(&out).contains("cached"), "{out:?}");
    assert!(
        runner_calls(&repo).len() > calls,
        "AUTO-007's tests ran again"
    );
}

#[test]
fn loop_125_a_failing_same_named_test_is_not_hidden() {
    let repo = repo();
    // AUTO-007 is linked to `works` in both a.test.ts and b.test.ts.
    let test = "// spec: AUTO-007\nit(\"works\", () => { expect(1 + 1).toBe(2) })\n";
    let cases = [("src/a.test.ts", WORKS), ("src/b.test.ts", WORKS)];
    prove_in(
        &repo,
        &[("app/src/a.test.ts", test), ("app/src/b.test.ts", test)],
        &cases,
    );
    verify_until_cached(&repo);
    // The latest run, on the same tree: a.test.ts's `works` fails, b.test.ts's passes.
    repo.write(
        "app/report.src.xml",
        &report_in(&[
            ("src/a.test.ts", WORKS, true),
            ("src/b.test.ts", WORKS, false),
        ]),
    );
    assert_eq!(sj(&repo, &["test", "AUTO-007"]).status.code(), Some(1));
    let latest = ledger(&repo);
    let n = latest.len();
    assert_eq!(
        latest[n - 2]["test"],
        "app/src/a.test.ts::works",
        "{latest:?}"
    );
    assert_eq!(latest[n - 2]["result"], "failed", "{latest:?}");
    assert_eq!(
        latest[n - 1]["test"],
        "app/src/b.test.ts::works",
        "{latest:?}"
    );
    assert_eq!(latest[n - 1]["result"], "passed", "{latest:?}");
    let calls = runner_calls(&repo).len();

    let out = sj(&repo, &["verify", "autorun-window"]);
    assert!(!stdout(&out).contains("cached"), "{out:?}");
    assert!(
        runner_calls(&repo).len() > calls,
        "AUTO-007's tests ran again"
    );
    assert!(!out.status.success(), "the failure is reported: {out:?}");
}

/// `works` in tests/a.rs fails while the git-ignored `fail_a` exists, so the tree's hash
/// stays the same either way.
const CARGO_A: &str = "// spec: AUTO-007\n#[test]\nfn works() {\n    \
     assert!(!std::path::Path::new(env!(\"CARGO_MANIFEST_DIR\")).join(\"fail_a\").exists());\n}\n";
const CARGO_B: &str = "// spec: AUTO-008\n#[test]\nfn works() {\n    assert_eq!(1 + 1, 2);\n}\n";

#[test]
fn loop_125_a_same_named_cargo_test_in_another_binary_does_not_stand_in() {
    let repo = Repo::with_lib("");
    repo.write(".gitignore", "target/\nCargo.lock\n.specjutsu/\nfail_a\n");
    repo.commit("ignore");
    repo.branch("feature");
    repo.write(
        "openspec/specs/auto/spec.md",
        "## Requirements\n\n### Requirement: Share\nThe system SHALL share the window.\n\n\
         #### Scenario: AUTO-008 Share the window\n- **WHEN** x\n- **THEN** y\n",
    );
    repo.write(
        "openspec/changes/autorun-window/proposal.md",
        "## Why\n\nTest.\n",
    );
    repo.write(
        "openspec/changes/autorun-window/specs/auto/spec.md",
        "## ADDED Requirements\n\n### Requirement: Window\nThe system SHALL hold the window.\n\n\
         #### Scenario: AUTO-007 Hold the window\n- **WHEN** x\n- **THEN** y\n",
    );
    repo.write(
        "openspec/changes/autorun-window/tasks.md",
        "- [ ] 1.1 Hold the window (AUTO-007)\n",
    );
    // AUTO-007 is linked to `works` in binary a, AUTO-008 to `works` in binary b.
    repo.write("tests/a.rs", CARGO_A);
    repo.write("tests/b.rs", CARGO_B);
    let fail_a = repo.path().join("fail_a");
    std::fs::write(&fail_a, "").unwrap();
    repo.commit("red");
    assert_eq!(sj(&repo, &["test", "AUTO-007"]).status.code(), Some(1));
    repo.write("src/lib.rs", "pub fn open() {}\n");
    std::fs::remove_file(&fail_a).unwrap();
    repo.commit("green");
    let out = sj(&repo, &["test", "AUTO-007"]);
    assert!(out.status.success(), "{out:?}");
    verify_until_cached(&repo);

    // On the same tree, a's `works` fails; then AUTO-008's run passes b's `works` only.
    std::fs::write(&fail_a, "").unwrap();
    assert_eq!(sj(&repo, &["test", "AUTO-007"]).status.code(), Some(1));
    let out = sj(&repo, &["test", "AUTO-008"]);
    assert!(out.status.success(), "{out:?}");

    let out = sj(&repo, &["verify", "autorun-window"]);
    let text = stdout(&out);
    assert!(!text.contains("cached"), "{out:?}");
    assert!(
        text.lines()
            .any(|l| l.contains("failing") && l.contains("AUTO-007")),
        "AUTO-007 re-ran and failed: {out:?}"
    );
    assert!(!out.status.success(), "the failure is reported: {out:?}");
}

#[test]
fn run_052_a_same_named_test_in_another_binary_does_not_record_for_its_scenario() {
    let repo = Repo::with_lib("");
    repo.write(".gitignore", "target/\nCargo.lock\n.specjutsu/\n");
    repo.write(
        "Cargo.toml",
        "[package]\nname = \"app\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[workspace]\n",
    );
    repo.write(
        "openspec/specs/auto/spec.md",
        "## Requirements\n\n### Requirement: Window\nThe system SHALL hold the window.\n\n\
         #### Scenario: AUTO-007 Hold the window\n- **WHEN** x\n- **THEN** y\n\n\
         #### Scenario: AUTO-008 Share the window\n- **WHEN** x\n- **THEN** y\n",
    );
    // Package `app`'s test `works` in tests/a.rs is AUTO-007's; `works` in tests/b.rs is
    // AUTO-008's.
    repo.write(
        "tests/a.rs",
        "// spec: AUTO-007\n#[test]\nfn works() {\n    assert_eq!(1 + 1, 2);\n}\n",
    );
    repo.write("tests/b.rs", CARGO_B);
    repo.commit("tests");

    let out = sj(&repo, &["test", "AUTO-008"]);
    assert!(out.status.success(), "{out:?}");

    let records = ledger(&repo);
    let run = records.last().expect("the run is recorded")["run"].clone();
    let this_run: Vec<_> = records.iter().filter(|r| r["run"] == run).collect();
    let works: Vec<_> = this_run.iter().filter(|r| r["test"] == "works").collect();
    assert_eq!(works.len(), 1, "one record for `works`: {this_run:?}");
    assert_eq!(
        works[0]["ids"],
        serde_json::json!(["AUTO-008"]),
        "{this_run:?}"
    );
    assert!(
        !this_run
            .iter()
            .any(|r| r["ids"].as_array().unwrap().iter().any(|i| i == "AUTO-007")),
        "no record of the run names AUTO-007: {this_run:?}"
    );
}

#[test]
fn loop_130_spec_and_task_edits_keep_a_cached_run() {
    let repo = repo();
    prove(&repo, TEST_FILE, &[HOLDS]);
    verify_until_cached(&repo);
    let records = ledger(&repo).len();
    let calls = runner_calls(&repo).len();

    // Only the change's tasks.md changes: task 1.1's checkbox is ticked.
    repo.write(
        "openspec/changes/autorun-window/tasks.md",
        "- [x] 1.1 Hold the window (AUTO-007)\n- [ ] 1.2 README section (no-scenario: docs)\n",
    );
    let out = sj(&repo, &["verify", "autorun-window"]);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert_eq!(stdout(&out), format!("{CACHED}\nverify: ok\n"));
    assert_eq!(ledger(&repo).len(), records, "no new ledger record");
    assert_eq!(runner_calls(&repo).len(), calls, "no test ran");
}

#[test]
fn loop_130_markdown_outside_the_spec_root_runs_again() {
    let repo = repo();
    prove(&repo, TEST_FILE, &[HOLDS]);
    verify_until_cached(&repo);
    let records = ledger(&repo).len();
    let calls = runner_calls(&repo).len();

    // A Markdown file outside the spec root changes: a new app/README.md.
    repo.write("app/README.md", "# App\n");
    let out = sj(&repo, &["verify", "autorun-window"]);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(!stdout(&out).contains("cached"), "{out:?}");
    assert_eq!(runner_calls(&repo).len(), calls + 1, "the test ran again");
    assert!(ledger(&repo).len() > records, "a new ledger record");
}

#[test]
fn loop_130_spec_edits_keep_the_cache_in_a_subfolder_project() {
    let top = tempfile::tempdir().unwrap();
    let init = std::process::Command::new("git")
        .args(["init", "-q", "-b", "main"])
        .current_dir(top.path())
        .output()
        .unwrap();
    assert!(init.status.success(), "{init:?}");
    let repo = repo_in(top.path());
    prove(&repo, TEST_FILE, &[HOLDS]);
    verify_until_cached(&repo);
    let records = ledger(&repo).len();
    let calls = runner_calls(&repo).len();

    // Only tasks.md under the subfolder's spec root changes: the run is reused.
    repo.write(
        "openspec/changes/autorun-window/tasks.md",
        "- [x] 1.1 Hold the window (AUTO-007)\n- [ ] 1.2 README section (no-scenario: docs)\n",
    );
    let out = sj(&repo, &["verify", "autorun-window"]);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert_eq!(stdout(&out), format!("{CACHED}\nverify: ok\n"));
    assert_eq!(ledger(&repo).len(), records, "no new ledger record");
    assert_eq!(runner_calls(&repo).len(), calls, "no test ran");

    // A Markdown file at the repo's top, outside the project, changes: the test runs again.
    std::fs::write(top.path().join("NOTES.md"), "notes\n").unwrap();
    let out = sj(&repo, &["verify", "autorun-window"]);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(!stdout(&out).contains("cached"), "{out:?}");
    assert_eq!(runner_calls(&repo).len(), calls + 1, "the test ran again");
    assert!(ledger(&repo).len() > records, "a new ledger record");
}

#[test]
fn loop_277_a_sibling_suites_pass_is_not_reused_as_a_tests_own() {
    let repo = Repo {
        dir: tempfile::tempdir().unwrap(),
    };
    repo.git(&["init", "-q", "-b", "main"]);
    repo.write(".gitignore", ".specjutsu/\nrunner.log\n");
    repo.write(
        "specjutsu.toml",
        "schema = 1\nspec_root = \"openspec\"\n\n[[package]]\npath = \".\"\nsources = [\"src/**\"]\n\n\
         [[package.suite]]\nrunner = \"vitest\"\ntests = [\"first/**\"]\n\
         command = \"sh tools/v.sh\"\nenv = { STAGE = \"first\" }\n\n\
         [[package.suite]]\nrunner = \"vitest\"\ntests = [\"second/**\"]\n\
         command = \"sh tools/v.sh\"\nenv = { STAGE = \"second\" }\n",
    );
    // The first suite's command reports the whole package; the second's writes no report.
    repo.write(
        "tools/v.sh",
        r#"echo "$STAGE" >> runner.log
for a in "$@"; do case "$a" in --outputFile.junit=*) out="${a#--outputFile.junit=}" ;; esac; done
[ "$STAGE" = second ] && { echo "second suite crashed"; exit 1; }
f=""; grep -q sent src/chat.ts || f='<failure message="expected sent"/>'
printf '<testsuites><testsuite name="v"><testcase classname="first/a.test.ts" name="CHAT-002 a">%s</testcase><testcase classname="second/b.test.ts" name="CHAT-002 b">%s</testcase></testsuite></testsuites>' "$f" "$f" > "$out"
[ -z "$f" ]
"#,
    );
    repo.write("src/chat.ts", "export const x = 'none';\n");
    repo.commit("init");

    repo.branch("feature");
    repo.write("openspec/changes/chat/proposal.md", "## Why\n\nTest.\n");
    repo.write(
        "openspec/changes/chat/specs/chat/spec.md",
        "## ADDED Requirements\n\n### Requirement: Send\nThe system SHALL send.\n\n\
         #### Scenario: CHAT-002 Send\n- **WHEN** x\n- **THEN** y\n",
    );
    repo.write(
        "openspec/changes/chat/tasks.md",
        "- [ ] 1.1 Send (CHAT-002)\n",
    );
    approved::approve(repo.path(), "chat");
    repo.write(
        "first/a.test.ts",
        "it(\"CHAT-002 a\", () => { expect(1).toBe(1) })\n",
    );
    repo.write(
        "second/b.test.ts",
        "it(\"CHAT-002 b\", () => { expect(1).toBe(1) })\n",
    );
    repo.commit("red");
    assert_eq!(sj(&repo, &["test"]).status.code(), Some(1));
    repo.write("src/chat.ts", "export const x = 'sent';\n");
    repo.commit("green");
    sj(&repo, &["test"]);
    let calls = || std::fs::read_to_string(repo.path().join("runner.log")).unwrap();
    let before = calls();

    let out = sj(&repo, &["verify"]);
    assert!(!stdout(&out).contains("cached CHAT-002"), "{out:?}");
    assert!(
        stdout(&out).lines().any(|l| l == "build-failed CHAT-002"),
        "{out:?}"
    );
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert!(calls().len() > before.len(), "CHAT-002 ran again: {out:?}");
}
