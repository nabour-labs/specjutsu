//! RUN-020 and RUN-021 from specjutsu/changes/slow-tests: slow tests in `sj test`'s output and
//! each test's time in its JSON.
//!
//! A fake `pnpm` on PATH copies a canned JUnit report to the path `sj` asks vitest for, so the
//! runner's times are fixed (Unix only).

#![cfg(unix)]

#[path = "../../sj-core/tests/support/mod.rs"]
mod support;

use assert_cmd::Command;
use support::Repo;

const SPEC: &str = "## Requirements\n\n### Requirement: R\nThe system SHALL work.\n\n\
    #### Scenario: AUTO-007 Hold the window\n- **WHEN** x\n- **THEN** y\n\n\
    #### Scenario: AUTO-008 Open the window\n- **WHEN** x\n- **THEN** y\n\n\
    #### Scenario: FOO-001 Add\n- **WHEN** x\n- **THEN** y\n";

const VITEST_PACKAGE: &str = "[[package]]\npath = \"app\"\nsources = [\"app/src/**\"]\n\n\
    [[package.suite]]\nrunner = \"vitest\"\ntests = [\"app/src/**/*.test.ts\"]\n";

/// Write the vitest package into `repo`: its test file, its JUnit `report` and a fake `pnpm`.
fn add_vitest(repo: &Repo, test_file: &str, report: &str) {
    use std::os::unix::fs::PermissionsExt;

    repo.write("pnpm-lock.yaml", "");
    repo.write("app/src/window.test.ts", test_file);
    repo.write("app/report.src.xml", report);
    let bin = repo.path().join("fakebin");
    std::fs::create_dir_all(&bin).unwrap();
    let pnpm = bin.join("pnpm");
    std::fs::write(
        &pnpm,
        "#!/bin/sh\nfor a in \"$@\"; do\n  case \"$a\" in --outputFile.junit=*) cp report.src.xml \"${a#--outputFile.junit=}\" ;; esac\ndone\n",
    )
    .unwrap();
    std::fs::set_permissions(&pnpm, std::fs::Permissions::from_mode(0o755)).unwrap();
}

/// A repo with only the vitest package and the slow threshold at 5 seconds.
fn vitest_repo(test_file: &str, report: &str) -> Repo {
    let repo = Repo {
        dir: tempfile::tempdir().unwrap(),
    };
    repo.git(&["init", "-q", "-b", "main"]);
    repo.write(
        "specjutsu.toml",
        &format!("schema = 1\n\n[test]\nslow_after = 5\n\n{VITEST_PACKAGE}"),
    );
    repo.write("openspec/specs/auto/spec.md", SPEC);
    add_vitest(&repo, test_file, report);
    repo
}

fn sj_test(repo: &Repo, args: &[&str]) -> std::process::Output {
    Command::cargo_bin("sj")
        .unwrap()
        .arg("test")
        .arg("--root")
        .arg(repo.path())
        .args(args)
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

fn testcase(name: &str, time: &str, body: &str) -> String {
    format!(
        "<testcase classname=\"src/window.test.ts\" name=\"{name}\" time=\"{time}\">{body}</testcase>"
    )
}

fn report(cases: &[String]) -> String {
    format!(
        "<testsuites><testsuite name=\"src/window.test.ts\">{}</testsuite></testsuites>",
        cases.concat()
    )
}

const THREE_TESTS: &str = "// spec: AUTO-007\nit(\"auto_007 holds the window\", () => {})\n\
    // spec: AUTO-008\nit(\"auto_008 opens the window\", () => {})\n\
    it(\"auto_009 closes it\", () => {})\n";

#[test]
fn run_020_tests_over_the_threshold_are_listed_slowest_first_after_the_summary() {
    let repo = vitest_repo(
        THREE_TESTS,
        &report(&[
            testcase("auto_008 opens the window", "6.0", ""),
            testcase("auto_009 closes it", "0.4", ""),
            testcase("auto_007 holds the window", "31.2", ""),
        ]),
    );
    let out = sj_test(&repo, &[]);
    assert!(out.status.success(), "{out:?}");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        "test: pass — 3 passed\n\
         slow    app/src/window.test.ts::auto_007 holds the window (AUTO-007) 31.2s\n\
         slow    app/src/window.test.ts::auto_008 opens the window (AUTO-008) 6.0s\n"
    );
}

#[test]
fn run_020_a_slow_test_without_ids_and_a_slow_failing_test_come_before_the_failures() {
    let repo = vitest_repo(
        THREE_TESTS,
        &report(&[
            testcase(
                "auto_007 holds the window",
                "7.250",
                "<failure message=\"timed out\">timed out</failure>",
            ),
            testcase("auto_008 opens the window", "0.1", ""),
            testcase("auto_009 closes it", "12.0", ""),
        ]),
    );
    let out = sj_test(&repo, &[]);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        stdout.starts_with(
            "test: fail — 1 failed, 2 passed\n\
             slow    app/src/window.test.ts::auto_009 closes it 12.0s\n\
             slow    app/src/window.test.ts::auto_007 holds the window (AUTO-007) 7.3s\n\
             fail    app/src/window.test.ts::auto_007 holds the window  AUTO-007\n"
        ),
        "{stdout}"
    );
}

#[test]
fn run_020_a_test_at_exactly_the_threshold_is_slow() {
    let repo = vitest_repo(
        THREE_TESTS,
        &report(&[
            testcase("auto_007 holds the window", "5.000", ""),
            testcase("auto_008 opens the window", "4.999", ""),
            testcase("auto_009 closes it", "0.4", ""),
        ]),
    );
    let out = sj_test(&repo, &[]);
    assert!(out.status.success(), "{out:?}");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        "test: pass — 3 passed\n\
         slow    app/src/window.test.ts::auto_007 holds the window (AUTO-007) 5.0s\n"
    );
}

#[test]
fn run_021_json_gives_a_vitest_tests_ms_and_none_for_a_cargo_test() {
    let repo = Repo::with_lib("");
    repo.write(
        "specjutsu.toml",
        &format!(
            "schema = 1\n\n[[package]]\npath = \".\"\nsources = [\"src/**\"]\n\n\
             [[package.suite]]\nrunner = \"cargo\"\ntests = [\"tests/**/*.rs\"]\n\n\
             {VITEST_PACKAGE}"
        ),
    );
    repo.write("openspec/specs/auto/spec.md", SPEC);
    repo.write("tests/math.rs", "#[test]\nfn foo_001_adds() {}\n");
    add_vitest(
        &repo,
        "// spec: AUTO-007\nit(\"auto_007 holds the window\", () => {})\n",
        &report(&[testcase("auto_007 holds the window", "0.250", "")]),
    );

    let out = sj_test(&repo, &["--json"]);
    assert!(out.status.success(), "{out:?}");
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    let tests = v["tests"].as_array().unwrap();
    let entry = |id: &str| {
        tests
            .iter()
            .find(|t| t["ids"].as_array().unwrap().iter().any(|i| i == id))
            .unwrap_or_else(|| panic!("no entry for {id}: {v:#}"))
    };
    assert_eq!(entry("AUTO-007")["ms"], 250, "{v:#}");
    assert!(entry("FOO-001").get("ms").is_none(), "{v:#}");
}
