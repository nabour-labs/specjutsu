//! RUN-024 and RUN-025 from specjutsu/changes/fix-vitest-monorepo: a vitest package with no
//! test files, and a test file that fails to load in an unscoped run. RUN-050 and RUN-051
//! from specjutsu/changes/feedback-small-gaps: folded `.each` cases in the summary and JSON.
//!
//! A fake `pnpm` on PATH stands in for vitest 5: it copies a canned JUnit report to the path
//! `sj` asks for, logs its arguments, and exits like vitest does (Unix only).

#![cfg(unix)]

use crate::support;

use assert_cmd::Command;
use support::Repo;

const VITEST_PACKAGE: &str = "[[package]]\npath = \"app\"\nsources = [\"app/src/**\"]\n\n\
    [[package.suite]]\nrunner = \"vitest\"\ntests = [\"app/src/**/*.test.ts\"]\n";

/// A repo with one vitest package whose fake runner writes `report`. With `no_tests`, it
/// exits 1 unless given `--passWithNoTests`, as vitest does when it finds no test files.
fn vitest_repo(report: &str, no_tests: bool) -> Repo {
    let exit = if no_tests {
        "case \" $* \" in *' --passWithNoTests '*) exit 0 ;; esac\n\
         echo 'No test files found, exiting with code 1'\nexit 1\n"
    } else {
        "exit 1\n"
    };
    vitest_repo_exiting(report, exit)
}

/// A repo with one vitest package whose fake runner writes `report`, then runs `exit`.
fn vitest_repo_exiting(report: &str, exit: &str) -> Repo {
    use std::os::unix::fs::PermissionsExt;

    let repo = Repo {
        dir: tempfile::tempdir().unwrap(),
    };
    repo.git(&["init", "-q", "-b", "main"]);
    repo.write("specjutsu.toml", &format!("schema = 1\n\n{VITEST_PACKAGE}"));
    repo.write("pnpm-lock.yaml", "");
    repo.write("app/report.src.xml", report);
    let bin = repo.path().join("fakebin");
    std::fs::create_dir_all(&bin).unwrap();
    let pnpm = bin.join("pnpm");
    std::fs::write(
        &pnpm,
        format!(
            "#!/bin/sh\necho \"$*\" >> ../calls.log\nfor a in \"$@\"; do\n  case \"$a\" in --outputFile.junit=*) cp report.src.xml \"${{a#--outputFile.junit=}}\" ;; esac\ndone\n{exit}"
        ),
    )
    .unwrap();
    std::fs::set_permissions(&pnpm, std::fs::Permissions::from_mode(0o755)).unwrap();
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

fn stdout(o: &std::process::Output) -> String {
    String::from_utf8_lossy(&o.stdout).into_owned()
}

/// RUN-024 (specjutsu/changes/fix-vitest-monorepo).
#[test]
fn run_024_a_vitest_package_with_no_test_files_is_an_empty_pass() {
    let repo = vitest_repo(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" ?>\n\
         <testsuites name=\"vitest tests\" tests=\"0\" failures=\"0\" errors=\"0\" time=\"0\">\n</testsuites>\n",
        true,
    );
    let out = sj(&repo, &["test"]);
    let calls = std::fs::read_to_string(repo.path().join("calls.log")).unwrap();
    assert!(calls.contains(" --passWithNoTests"), "{calls}");
    assert!(
        out.status.success(),
        "{}{}",
        stdout(&out),
        String::from_utf8_lossy(&out.stderr)
    );
}

/// RUN-025 (specjutsu/changes/fix-vitest-monorepo).
#[test]
fn run_025_a_missing_import_records_red_in_an_unscoped_run() {
    let repo = vitest_repo(
        r#"<?xml version="1.0" encoding="UTF-8" ?>
<testsuites name="vitest tests" tests="1" failures="1" errors="0" time="0">
    <testsuite name="src/a.test.ts" tests="1" failures="1" errors="0" skipped="0" time="0">
        <testcase classname="src/a.test.ts" name="src/a.test.ts" time="0">
            <failure message="Cannot find module &apos;./nope&apos; imported from /repo/app/src/a.test.ts" type="Error">
Error: Cannot find module &apos;./nope&apos; imported from /repo/app/src/a.test.ts
 ❯ src/a.test.ts:2:1
            </failure>
        </testcase>
    </testsuite>
</testsuites>
"#,
        false,
    );
    repo.write(
        "app/src/a.test.ts",
        "import { describe, it, expect } from 'vitest'\nimport { add } from './nope'\n\n\
         it('AUTH-001 adds', () => {\n  expect(add(1, 2)).toBe(3)\n})\n",
    );
    repo.add_change("demo", &[("AUTH-001", "adds")]);

    let out = sj(&repo, &["test"]);
    assert_eq!(out.status.code(), Some(1), "{}", stdout(&out));
    let ledger = std::fs::read_to_string(repo.path().join(".specjutsu/ledger/runs.jsonl"))
        .unwrap_or_default();
    let rec = ledger
        .lines()
        .find(|l| l.contains("AUTH-001"))
        .unwrap_or_else(|| panic!("no ledger record for AUTH-001:\n{ledger}"));
    assert!(rec.contains("\"build-failed\""), "{rec}");

    let status = stdout(&sj(&repo, &["status"]));
    assert!(status.contains("red AUTH-001"), "{status}");
}

/// A passing vitest suite: `it.each([1, 2, 3])("RUN-900 adds %i")` reports three cases that
/// fold into one traced test, beside one other passing test: 4 runner cases, 2 tests.
fn folded_each_repo() -> Repo {
    let repo = vitest_repo_exiting(
        r#"<?xml version="1.0" encoding="UTF-8" ?>
<testsuites name="vitest tests" tests="4" failures="0" errors="0" time="0.01">
    <testsuite name="src/add.test.ts" tests="4" failures="0" errors="0" skipped="0" time="0.01">
        <testcase classname="src/add.test.ts" name="RUN-900 adds 1" time="0.001">
        </testcase>
        <testcase classname="src/add.test.ts" name="RUN-900 adds 2" time="0.001">
        </testcase>
        <testcase classname="src/add.test.ts" name="RUN-900 adds 3" time="0.001">
        </testcase>
        <testcase classname="src/add.test.ts" name="RUN-901 subtracts" time="0.001">
        </testcase>
    </testsuite>
</testsuites>
"#,
        "exit 0\n",
    );
    repo.write(
        "app/src/add.test.ts",
        "import { it, expect } from 'vitest'\n\n\
         it.each([1, 2, 3])('RUN-900 adds %i', (n) => {\n  expect(n + 0).toBe(n)\n})\n\n\
         it('RUN-901 subtracts', () => {\n  expect(3 - 1).toBe(2)\n})\n",
    );
    repo.add_change("demo", &[("RUN-900", "adds"), ("RUN-901", "subtracts")]);
    repo
}

/// RUN-050 (specjutsu/changes/feedback-small-gaps).
#[test]
fn run_050_folded_each_cases_are_explained_in_the_summary() {
    let repo = folded_each_repo();
    let out = sj(&repo, &["test"]);
    let text = stdout(&out);
    assert!(
        text.contains(
            "test: pass — 2 passed (4 runner cases: each .each/parametrize test counts once)"
        ),
        "{text}{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

/// RUN-051 (specjutsu/changes/feedback-small-gaps).
#[test]
fn run_051_json_output_carries_the_runner_case_count() {
    let repo = folded_each_repo();
    let out = sj(&repo, &["test", "--json"]);
    let text = stdout(&out);
    let v: serde_json::Value = serde_json::from_str(&text).unwrap_or_else(|e| {
        panic!(
            "not JSON ({e}): {text}{}",
            String::from_utf8_lossy(&out.stderr)
        )
    });
    assert_eq!(v["passed"], 2, "{text}");
    assert_eq!(v["cases"], 4, "{text}");
}

/// RUN-067 (specjutsu/changes/empty-scoped-run).
#[test]
fn run_067_a_skipped_test_is_not_a_pass() {
    let repo = vitest_repo_exiting(
        r#"<?xml version="1.0" encoding="UTF-8" ?>
<testsuites name="vitest tests" tests="1" failures="0" errors="0" time="0">
    <testsuite name="src/a.test.ts" tests="1" failures="0" errors="0" skipped="1" time="0">
        <testcase classname="src/a.test.ts" name="AUTH-001 adds" time="0">
            <skipped/>
        </testcase>
    </testsuite>
</testsuites>
"#,
        "exit 0\n",
    );
    repo.write(
        "app/src/a.test.ts",
        "import { it, expect } from 'vitest'\n\n\
         it.skip('AUTH-001 adds', () => {\n  expect(1 + 2).toBe(3)\n})\n",
    );
    repo.add_change("demo", &[("AUTH-001", "adds")]);

    let out = sj(&repo, &["test", "AUTH-001"]);
    let text = stdout(&out);
    assert_eq!(
        out.status.code(),
        Some(1),
        "{text}{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        text.lines()
            .any(|l| l == "test: fail — 0 passed, 1 ignored"),
        "{text}"
    );
    assert!(
        text.lines()
            .any(|l| l == "no test of AUTH-001 ran in app:vitest"),
        "{text}"
    );
    let ledger = std::fs::read_to_string(repo.path().join(".specjutsu/ledger/runs.jsonl")).unwrap();
    let records: Vec<serde_json::Value> = ledger
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert_eq!(records.len(), 1, "{ledger}");
    assert_eq!(records[0]["ids"], serde_json::json!(["AUTH-001"]));
    assert_eq!(records[0]["result"], "ignored", "{ledger}");
}

/// RUN-069 (specjutsu/changes/empty-scoped-run).
#[test]
fn run_069_a_passing_suite_does_not_cover_one_that_ran_nothing() {
    let repo = vitest_repo_exiting(
        r#"<?xml version="1.0" encoding="UTF-8" ?>
<testsuites name="vitest tests" tests="1" failures="0" errors="0" time="0.01">
    <testsuite name="src/a.test.ts" tests="1" failures="0" errors="0" skipped="0" time="0.01">
        <testcase classname="src/a.test.ts" name="AUTH-001 adds" time="0.001">
        </testcase>
    </testsuite>
</testsuites>
"#,
        "exit 0\n",
    );
    repo.write(
        "specjutsu.toml",
        &format!(
            "schema = 1\n\n{VITEST_PACKAGE}\n{}",
            VITEST_PACKAGE.replace("app", "web")
        ),
    );
    repo.write(
        "web/report.src.xml",
        "<?xml version=\"1.0\" encoding=\"UTF-8\" ?>\n\
         <testsuites name=\"vitest tests\" tests=\"0\" failures=\"0\" errors=\"0\" time=\"0\">\n</testsuites>\n",
    );
    repo.write(
        "app/src/a.test.ts",
        "import { it, expect } from 'vitest'\n\n\
         it('AUTH-001 adds', () => {\n  expect(1 + 2).toBe(3)\n})\n",
    );
    repo.write(
        "web/src/b.test.ts",
        "import { it, expect } from 'vitest'\n\n\
         it('AUTH-001 shows the sum', () => {\n  expect(1 + 2).toBe(3)\n})\n",
    );
    repo.add_change("demo", &[("AUTH-001", "adds")]);

    let out = sj(&repo, &["test", "AUTH-001", "--json"]);
    let text = stdout(&out);
    let v: serde_json::Value = serde_json::from_str(&text).unwrap_or_else(|e| {
        panic!(
            "not JSON ({e}): {text}{}",
            String::from_utf8_lossy(&out.stderr)
        )
    });
    assert_eq!(v["passed"], 1, "{text}");
    assert_eq!(out.status.code(), Some(1), "{text}");
    assert_eq!(v["pass"], false, "{text}");
    assert_eq!(v["not_run"], serde_json::json!(["web:vitest"]), "{text}");
}
