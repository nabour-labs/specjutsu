//! RUN-024 and RUN-025 from specjutsu/changes/fix-vitest-monorepo: a vitest package with no
//! test files, and a test file that fails to load in an unscoped run. RUN-050 and RUN-051
//! from specjutsu/changes/feedback-small-gaps: folded `.each` cases in the summary and JSON.
//! RUN-067..071 and RUN-076 from specjutsu/changes/empty-scoped-run: scenario runs whose
//! tests did not run, or whose runner failed before any test. RUN-073..075, from the same
//! change: Vitest and Jest hooks that throw.
//!
//! Fake `pnpm` and `python3` on PATH stand in for the runners: they copy a canned JUnit report
//! to the path `sj` asks for, log their arguments, and exit like the runner does (Unix only).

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
    runner_repo(VITEST_PACKAGE, report, exit)
}

/// A repo configured with `package` at `app` whose fake runner writes `report`, then runs
/// `exit`.
fn runner_repo(package: &str, report: &str, exit: &str) -> Repo {
    use std::os::unix::fs::PermissionsExt;

    let repo = Repo {
        dir: tempfile::tempdir().unwrap(),
    };
    repo.git(&["init", "-q", "-b", "main"]);
    repo.write("specjutsu.toml", &format!("schema = 1\n\n{package}"));
    repo.write("pnpm-lock.yaml", "");
    repo.write("app/report.src.xml", report);
    let bin = repo.path().join("fakebin");
    std::fs::create_dir_all(&bin).unwrap();
    let script = format!(
        "#!/bin/sh\necho \"$*\" >> ../calls.log\nout=\"${{PLAYWRIGHT_JUNIT_OUTPUT_NAME:-$JEST_JUNIT_OUTPUT_FILE}}\"\n\
         for a in \"$@\"; do\n  case \"$a\" in\n    \
         --outputFile.junit=*) out=\"${{a#--outputFile.junit=}}\" ;;\n    \
         --junitxml=*) out=\"${{a#--junitxml=}}\" ;;\n  esac\ndone\n\
         cp report.src.xml \"$out\"\n{exit}"
    );
    for name in ["pnpm", "python3"] {
        let fake = bin.join(name);
        std::fs::write(&fake, &script).unwrap();
        std::fs::set_permissions(&fake, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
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

/// A JUnit report with no test cases, as a runner writes when it fails before any test.
const NO_CASES_XML: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\" ?>\n\
    <testsuites tests=\"0\" failures=\"0\" errors=\"0\" time=\"0\">\n</testsuites>\n";

const PLAYWRIGHT_PACKAGE: &str = "[[package]]\npath = \"app\"\nsources = [\"app/src/**\"]\n\n\
    [[package.suite]]\nrunner = \"playwright\"\ntests = [\"app/e2e/**/*.spec.ts\"]\n";

const PYTEST_PACKAGE: &str = "[[package]]\npath = \"app\"\nsources = [\"app/src/**\"]\n\n\
    [[package.suite]]\nrunner = \"pytest\"\ntests = [\"app/tests/**/*.py\"]\n";

/// A playwright suite with one test of AUTH-001 whose runner writes a report with no test
/// cases, then runs `exit`.
fn empty_playwright_repo(exit: &str) -> Repo {
    let repo = runner_repo(PLAYWRIGHT_PACKAGE, NO_CASES_XML, exit);
    repo.write(
        "app/e2e/a.spec.ts",
        "import { test } from '@playwright/test'\n\ntest('AUTH-001 adds', async () => {})\n",
    );
    repo.add_change("demo", &[("AUTH-001", "adds")]);
    repo
}

fn ledger_records(repo: &Repo) -> Vec<serde_json::Value> {
    std::fs::read_to_string(repo.path().join(".specjutsu/ledger/runs.jsonl"))
        .unwrap_or_default()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}

/// Asserts that `sj test AUTH-001` printed a build failure, exited 1 and recorded it for
/// AUTH-001; returns its stdout.
fn assert_build_failed(repo: &Repo) -> String {
    let out = sj(repo, &["test", "AUTH-001"]);
    let text = stdout(&out);
    assert_eq!(
        out.status.code(),
        Some(1),
        "{text}{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(
        text.lines().next(),
        Some("test: fail — build failed"),
        "{text}"
    );
    let records = ledger_records(repo);
    assert_eq!(records.len(), 1, "{records:?}");
    assert_eq!(records[0]["ids"], serde_json::json!(["AUTH-001"]));
    assert_eq!(records[0]["result"], "build-failed", "{records:?}");
    text
}

/// RUN-070 (specjutsu/changes/empty-scoped-run).
#[test]
fn run_070_a_global_setup_that_throws_is_red() {
    let repo = vitest_repo_exiting(NO_CASES_XML, "echo 'Error: setup boom' >&2\nexit 1\n");
    repo.write(
        "app/src/a.test.ts",
        "import { it, expect } from 'vitest'\n\n\
         it('AUTH-001 adds', () => {\n  expect(1 + 2).toBe(3)\n})\n",
    );
    repo.add_change("demo", &[("AUTH-001", "adds")]);

    let text = assert_build_failed(&repo);
    assert!(
        text.lines().any(|l| l.trim() == "Error: setup boom"),
        "{text}"
    );
    assert!(!text.contains("no test of"), "{text}");
}

/// RUN-071 (specjutsu/changes/empty-scoped-run).
#[test]
fn run_071_a_runner_that_found_no_test_records_nothing() {
    let playwright = empty_playwright_repo("echo 'Error: No tests found.'\nexit 1\n");
    let pytest = [4, 5].map(|code| {
        let repo = runner_repo(PYTEST_PACKAGE, NO_CASES_XML, &format!("exit {code}\n"));
        repo.write(
            "app/tests/test_a.py",
            "def test_auth_001_adds():\n    assert 1 + 2 == 3\n",
        );
        repo.add_change("demo", &[("AUTH-001", "adds")]);
        (repo, "app:pytest", format!("pytest exit {code}"))
    });
    let playwright = (playwright, "app:playwright", "playwright".to_string());

    for (repo, suite, case) in std::iter::once(playwright).chain(pytest) {
        let out = sj(&repo, &["test", "AUTH-001"]);
        let text = stdout(&out);
        assert_eq!(
            out.status.code(),
            Some(1),
            "{case}: {text}{}",
            String::from_utf8_lossy(&out.stderr)
        );
        let line = format!("no test of AUTH-001 ran in {suite}");
        assert!(text.lines().any(|l| l == line), "{case}: {text}");
        let records = ledger_records(&repo);
        assert!(records.is_empty(), "{case}: {records:?}");
    }
}

/// RUN-076 (specjutsu/changes/empty-scoped-run).
#[test]
fn run_076_a_playwright_file_that_fails_to_load_is_red() {
    let repo = empty_playwright_repo(
        "echo \"Error: Cannot find module './nope'\"\necho 'Error: No tests found.'\nexit 1\n",
    );

    let text = assert_build_failed(&repo);
    assert!(
        text.lines()
            .any(|l| l.contains("Cannot find module './nope'")),
        "{text}"
    );
}

/// Asserts that AUTH-001's only ledger record after the first `from` records is `build-failed`
/// for `test`.
fn assert_only_build_failed(repo: &Repo, from: usize, test: &str) {
    let records = ledger_records(repo);
    let got: Vec<(&str, &str)> = records[from..]
        .iter()
        .filter(|r| r["ids"] == serde_json::json!(["AUTH-001"]))
        .map(|r| (r["test"].as_str().unwrap(), r["result"].as_str().unwrap()))
        .collect();
    assert_eq!(got, [(test, "build-failed")], "{records:?}");
}

/// Asserts that `sj test AUTH-001` exits 1, prints `line` and records only `build-failed` for
/// `test`.
fn assert_hook_red(repo: &Repo, line: &str, test: &str) {
    let out = sj(repo, &["test", "AUTH-001"]);
    let text = stdout(&out);
    assert_eq!(
        out.status.code(),
        Some(1),
        "{text}{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(text.lines().any(|l| l.trim() == line), "{text}");
    assert_only_build_failed(repo, 0, test);
}

/// RUN-073 (specjutsu/changes/empty-scoped-run). Vitest names a file relative to its root: the
/// repository's, as the scenario writes it, or the package's.
#[test]
fn run_073_a_before_all_that_throws_is_red() {
    for file in ["app/src/a.test.ts", "src/a.test.ts"] {
        let repo = vitest_repo_exiting(
            &format!(
                r#"<?xml version="1.0" encoding="UTF-8" ?>
<testsuites name="vitest tests" tests="2" failures="1" errors="0" time="0">
    <testsuite name="{file}" tests="2" failures="1" errors="0" skipped="1" time="0">
        <testcase classname="{file}" name="AUTH-001 adds" time="0">
            <skipped/>
        </testcase>
        <testcase classname="{file}" name="{file}" time="0">
            <failure message="hook boom" type="Error">hook boom</failure>
        </testcase>
    </testsuite>
</testsuites>
"#
            ),
            "exit 1\n",
        );
        repo.write(
            "app/src/a.test.ts",
            "import { it, expect, beforeAll } from 'vitest'\n\n\
             beforeAll(() => {\n  throw new Error('hook boom')\n})\n\n\
             it('AUTH-001 adds', () => {\n  expect(1 + 2).toBe(3)\n})\n",
        );
        repo.add_change("demo", &[("AUTH-001", "adds")]);
        let test = "app/src/a.test.ts::AUTH-001 adds";

        assert_hook_red(&repo, "app/src/a.test.ts: hook boom", test);

        let before = ledger_records(&repo).len();
        sj(&repo, &["test"]);
        assert_only_build_failed(&repo, before, test);
    }
}

/// RUN-074 (specjutsu/changes/empty-scoped-run).
#[test]
fn run_074_an_after_all_of_a_nested_block_that_throws_is_red() {
    let repo = vitest_repo_exiting(
        r#"<?xml version="1.0" encoding="UTF-8" ?>
<testsuites name="vitest tests" tests="2" failures="1" errors="0" time="0.01">
    <testsuite name="src/a.test.ts" tests="2" failures="1" errors="0" skipped="0" time="0.01">
        <testcase classname="src/a.test.ts" name="g &gt; h &gt; AUTH-001 adds" time="0.001">
        </testcase>
        <testcase classname="src/a.test.ts" name="h" time="0">
            <failure message="after boom" type="Error">after boom</failure>
        </testcase>
    </testsuite>
</testsuites>
"#,
        "exit 1\n",
    );
    repo.write(
        "app/src/a.test.ts",
        "import { describe, it, expect, afterAll } from 'vitest'\n\n\
         describe('g', () => {\n  describe('h', () => {\n    \
         afterAll(() => {\n      throw new Error('after boom')\n    })\n\n    \
         it('AUTH-001 adds', () => {\n      expect(1 + 2).toBe(3)\n    })\n  })\n})\n",
    );
    repo.add_change("demo", &[("AUTH-001", "adds")]);

    assert_hook_red(
        &repo,
        "app/src/a.test.ts: after boom",
        "app/src/a.test.ts::g > h > AUTH-001 adds",
    );
}

const JEST_PACKAGE: &str = "[[package]]\npath = \"app\"\nsources = [\"app/src/**\"]\n\n\
    [[package.suite]]\nrunner = \"jest\"\ntests = [\"app/src/**/*.test.ts\"]\n";

/// RUN-075 (specjutsu/changes/empty-scoped-run). The failure text is jest-junit's JSON, whose
/// `\n` is two characters.
#[test]
fn run_075_a_jest_after_all_that_throws_is_red() {
    let repo = runner_repo(
        JEST_PACKAGE,
        r#"<?xml version="1.0" encoding="UTF-8"?>
<testsuites name="jest tests" tests="2" failures="1" errors="0" time="0.01">
    <testsuite name="AUTH-001 adds" errors="0" failures="1" skipped="0" time="0.01" tests="2">
        <testcase classname="" name="AUTH-001 adds" time="0.001" file="src/a.test.ts">
        </testcase>
        <testcase classname="" name="Test execution failure: could be caused by test hooks like &apos;afterAll&apos;." time="0" file="src/a.test.ts">
            <failure>{&quot;message&quot;:&quot;&quot;,&quot;stack&quot;:&quot;Error: after boom\n    at Object.&lt;anonymous&gt;&quot;}</failure>
        </testcase>
    </testsuite>
</testsuites>
"#,
        "exit 1\n",
    );
    repo.write(
        "app/src/a.test.ts",
        "afterAll(() => {\n  throw new Error('after boom')\n})\n\n\
         it('AUTH-001 adds', () => {\n  expect(1 + 2).toBe(3)\n})\n",
    );
    repo.add_change("demo", &[("AUTH-001", "adds")]);

    assert_hook_red(
        &repo,
        "app/src/a.test.ts: Error: after boom",
        "app/src/a.test.ts::AUTH-001 adds",
    );
}

/// A report of one `src/a.test.ts` suite holding `cases`.
fn vitest_report(cases: &str) -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" ?>\n<testsuites name=\"vitest tests\">\n\
         <testsuite name=\"src/a.test.ts\">\n{cases}</testsuite>\n</testsuites>\n"
    )
}

/// A passing case, or with `failure` a failed one, as Vitest writes them.
fn vitest_case(file: &str, name: &str, failure: Option<&str>) -> String {
    let body = failure.map_or(String::new(), |f| {
        format!("<failure message=\"{f}\" type=\"Error\">{f}</failure>")
    });
    let name = name.replace('>', "&gt;");
    format!("<testcase classname=\"{file}\" name=\"{name}\">{body}</testcase>\n")
}

/// A review finding of specjutsu/changes/empty-scoped-run: `sj gate` reads a hook that throws
/// as it did before, as a failure of the file.
#[test]
fn gate_fails_when_a_file_level_hook_throws() {
    let report = vitest_report(&format!(
        "{}{}",
        vitest_case("src/a.test.ts", "AUTH-001 adds", None),
        vitest_case("src/a.test.ts", "src/a.test.ts", Some("boom")),
    ));
    let repo = vitest_repo_exiting(&report, "exit 1\n");
    repo.write(".gitignore", ".specjutsu/\ncalls.log\n");
    repo.write(
        "openspec/specs/auth/spec.md",
        &support::spec_md(&[("AUTH-001", "adds")]),
    );
    repo.write("app/src/a.ts", "export const a = 1\n");
    repo.write(
        "app/src/a.test.ts",
        "afterAll(() => {\n  throw new Error('boom')\n})\n\n\
         it('AUTH-001 adds', () => {})\n",
    );
    repo.commit("base");
    repo.branch("work");
    repo.write("app/src/a.ts", "export const a = 2\n");
    repo.commit("refactor: a\n\nSpecjutsu-Exempt: refactor — tidy");

    let out = sj(&repo, &["gate", "--base", "main"]);
    let text = stdout(&out);
    assert_eq!(
        out.status.code(),
        Some(1),
        "{text}{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        text.lines().any(|l| l == "gate: fail — 1 problem"),
        "{text}"
    );
    assert!(
        text.lines().any(|l| l.ends_with("failing src/a.test.ts")),
        "{text}"
    );
}

/// A review finding of specjutsu/changes/empty-scoped-run: a failing test the scanner doesn't
/// know is not a hook of a `describe.each` block beside it, or of one whose title its name
/// happens to match: a name is a block's only if the report shows tests inside it.
#[test]
fn an_unknown_failing_test_in_a_describe_each_block_is_not_a_hook() {
    let mut wrong = Vec::new();
    // The block's opening, the title the runner gives it, and the failing test's name.
    for (each, block, unknown) in [
        ("describe.each(['x'])('for %s'", "for x", "for x > dyn1"),
        (
            "describe.each([{ n: 'x' }])('for $n'",
            "for x",
            "for x > dyn1",
        ),
        ("describe.each(['x'])('%s'", "x", "dyn1"),
        ("describe.each([{ n: 'x' }])('$n'", "x", "dyn1"),
        ("describe.each(['x'])('for %s'", "for x", "for dyn1"),
        ("describe.each([{ n: 'x' }])('for $n'", "for x", "for dyn1"),
    ] {
        let report = vitest_report(&format!(
            "{}{}",
            vitest_case("src/a.test.ts", &format!("{block} > AUTH-001 adds"), None),
            vitest_case("src/a.test.ts", unknown, Some("boom")),
        ));
        let repo = vitest_repo_exiting(&report, "exit 1\n");
        repo.write(
            "app/src/a.test.ts",
            &format!(
                "{each}, () => {{\n  it('AUTH-001 adds', () => {{}})\n  registerDynamic()\n}})\n\
                 registerDynamic()\n"
            ),
        );
        repo.add_change("demo", &[("AUTH-001", "adds")]);

        let out = sj(&repo, &["test", "AUTH-001"]);
        let records = ledger_records(&repo);
        let got: Vec<&str> = records
            .iter()
            .map(|r| r["result"].as_str().unwrap())
            .collect();
        if out.status.code() != Some(0) || got != ["passed"] {
            wrong.push(format!(
                "{each} beside `{unknown}`: exit {:?}, recorded {got:?}\n{}",
                out.status.code(),
                stdout(&out)
            ));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// A review finding of specjutsu/changes/empty-scoped-run: a hook of `app/a.test.ts`, which
/// Vitest and jest-junit name `a.test.ts`, says nothing about `app/src/sub/a.test.ts`, whether
/// or not the scanner knows a test of `app/a.test.ts`.
#[test]
fn a_hook_is_not_recorded_against_a_file_that_only_ends_with_its_name() {
    let vitest = |cases: [String; 3]| vitest_report(&cases.concat());
    let jest_case = |file: &str, name: &str, body: &str| {
        format!("<testcase classname=\"\" name=\"{name}\" file=\"{file}\">{body}</testcase>\n")
    };
    let file_hook = vitest([
        vitest_case("src/sub/a.test.ts", "AUTH-001 adds", None),
        vitest_case("a.test.ts", "other", None),
        vitest_case("a.test.ts", "a.test.ts", Some("boom")),
    ]);
    let block_hook = vitest([
        vitest_case("src/sub/a.test.ts", "g > AUTH-001 adds", None),
        vitest_case("a.test.ts", "g > other", None),
        vitest_case("a.test.ts", "g", Some("boom")),
    ]);
    let jest_hook = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<testsuites name=\"jest tests\">\n\
         <testsuite name=\"a\">\n{}{}{}</testsuite>\n</testsuites>\n",
        jest_case("src/sub/a.test.ts", "AUTH-001 adds", ""),
        jest_case("a.test.ts", "other", ""),
        jest_case(
            "a.test.ts",
            "Test execution failure: could be caused by test hooks like &apos;afterAll&apos;.",
            "<failure>boom</failure>",
        ),
    );
    let plain = "it('AUTH-001 adds', () => {})\n";
    let grouped = "describe('g', () => {\n  it('AUTH-001 adds', () => {})\n})\n";

    let mut wrong = Vec::new();
    // What `app/a.test.ts` holds, the traced test's source, and the line the run must print.
    for (case, package, report, own, sub, line) in [
        (
            "vitest, a traced test beside the hook",
            VITEST_PACKAGE,
            &file_hook,
            "it('other', () => {})\n",
            plain,
            Some("a.test.ts: boom"),
        ),
        (
            "vitest, only dynamic tests",
            VITEST_PACKAGE,
            &file_hook,
            "registerDynamic()\n",
            plain,
            Some("a.test.ts: boom"),
        ),
        (
            "vitest, a block's hook over only dynamic tests",
            VITEST_PACKAGE,
            &block_hook,
            "describe('g', () => {\n  registerDynamic()\n})\n",
            grouped,
            None,
        ),
        (
            "jest, only dynamic tests",
            JEST_PACKAGE,
            &jest_hook,
            "registerDynamic()\n",
            plain,
            None,
        ),
    ] {
        let repo = runner_repo(
            &package.replace("app/src/**/*.test.ts", "app/**/*.test.ts"),
            report,
            "exit 1\n",
        );
        repo.write("app/a.test.ts", own);
        repo.write("app/src/sub/a.test.ts", sub);
        repo.add_change("demo", &[("AUTH-001", "adds")]);

        let out = sj(&repo, &["test"]);
        let text = stdout(&out);
        let records = ledger_records(&repo);
        let got: Vec<&str> = records
            .iter()
            .filter(|r| r["ids"] == serde_json::json!(["AUTH-001"]))
            .map(|r| r["result"].as_str().unwrap())
            .collect();
        let printed = line.map_or(true, |l| text.lines().any(|x| x.trim().ends_with(l)));
        if out.status.code() != Some(1)
            || !printed
            || text.contains("app/src/sub/a.test.ts: boom")
            || got != ["passed"]
        {
            wrong.push(format!(
                "{case}: exit {:?}, recorded {got:?}\n{text}",
                out.status.code()
            ));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// A review finding of specjutsu/changes/empty-scoped-run: a failing test of `app/a.test.ts`
/// that the scanner doesn't know is not the same-titled test of `app/src/sub/a.test.ts`.
#[test]
fn a_failing_test_is_not_joined_to_a_file_that_only_ends_with_its_name() {
    let vitest = vitest_report(&format!(
        "{}{}",
        vitest_case("src/sub/a.test.ts", "AUTH-001 adds", None),
        vitest_case("a.test.ts", "AUTH-001 adds", Some("boom")),
    ));
    let jest = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<testsuites name=\"jest tests\">\n\
                <testsuite name=\"a\">\n\
                <testcase classname=\"\" name=\"AUTH-001 adds\" file=\"src/sub/a.test.ts\">\
                </testcase>\n\
                <testcase classname=\"\" name=\"AUTH-001 adds\" file=\"a.test.ts\">\
                <failure>boom</failure></testcase>\n\
                </testsuite>\n</testsuites>\n";

    let mut wrong = Vec::new();
    for (case, package, report) in [
        ("vitest", VITEST_PACKAGE, vitest.as_str()),
        ("jest", JEST_PACKAGE, jest),
    ] {
        let repo = runner_repo(
            &package.replace("app/src/**/*.test.ts", "app/**/*.test.ts"),
            report,
            "exit 1\n",
        );
        repo.write("app/a.test.ts", "registerDynamic()\n");
        repo.write("app/src/sub/a.test.ts", "it('AUTH-001 adds', () => {})\n");
        repo.add_change("demo", &[("AUTH-001", "adds")]);

        let out = sj(&repo, &["test"]);
        let records = ledger_records(&repo);
        let got: Vec<&str> = records
            .iter()
            .filter(|r| r["test"] == "app/src/sub/a.test.ts::AUTH-001 adds")
            .map(|r| r["result"].as_str().unwrap())
            .collect();
        if out.status.code() != Some(1) || got != ["passed"] {
            wrong.push(format!(
                "{case}: exit {:?}, recorded {got:?}\n{}",
                out.status.code(),
                stdout(&out)
            ));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// A guard for the findings above: a `describe.each` block's own hook is still recorded.
#[test]
fn a_hook_of_a_describe_each_block_is_still_recorded() {
    // What opens and closes around the hook and the test, the hook's block as the runner
    // names it, and the test as the runner and the scanner name it.
    for (open, close, block, ran, traced) in [
        (
            "describe.each(['x'])('for %s', () => {\n",
            "})\n",
            "for x",
            "for x > AUTH-001 adds",
            "for %s > AUTH-001 adds",
        ),
        (
            "describe.each(['x'])('%s', () => {\n",
            "})\n",
            "x",
            "x > AUTH-001 adds",
            "%s > AUTH-001 adds",
        ),
        (
            "describe.each([{ n: 'x' }])('$n', () => {\n",
            "})\n",
            "x",
            "x > AUTH-001 adds",
            "$n > AUTH-001 adds",
        ),
        (
            "describe('g', () => {\ndescribe.each(['x'])('%s', () => {\n",
            "})\n})\n",
            "x",
            "g > x > AUTH-001 adds",
            "g > %s > AUTH-001 adds",
        ),
        (
            "describe.each(['x'])('%s', () => {\ndescribe('h', () => {\n",
            "})\n})\n",
            "x",
            "x > h > AUTH-001 adds",
            "%s > h > AUTH-001 adds",
        ),
    ] {
        for hook in ["beforeAll", "afterAll"] {
            // A `beforeAll` that throws skips the block's tests; an `afterAll` runs after them.
            let test_case = if hook == "beforeAll" {
                format!(
                    "<testcase classname=\"src/a.test.ts\" name=\"{}\"><skipped/></testcase>\n",
                    ran.replace('>', "&gt;")
                )
            } else {
                vitest_case("src/a.test.ts", ran, None)
            };
            let report = vitest_report(&format!(
                "{test_case}{}",
                vitest_case("src/a.test.ts", block, Some("boom")),
            ));
            let repo = vitest_repo_exiting(&report, "exit 1\n");
            repo.write(
                "app/src/a.test.ts",
                &format!(
                    "{open}{hook}(() => {{\n  throw new Error('boom')\n}})\n\
                     it('AUTH-001 adds', () => {{}})\n{close}"
                ),
            );
            repo.add_change("demo", &[("AUTH-001", "adds")]);

            assert_hook_red(
                &repo,
                "app/src/a.test.ts: boom",
                &format!("app/src/a.test.ts::{traced}"),
            );
        }
    }
}

/// RUN-074 (specjutsu/changes/empty-scoped-run). The block's title holds Vitest's own
/// separator.
#[test]
fn run_074_an_after_all_of_a_block_titled_with_a_separator_is_red() {
    for (outer, name) in [
        (None, "a > b > AUTH-001 adds"),
        (Some("g"), "g > a > b > AUTH-001 adds"),
    ] {
        let report = vitest_report(&format!(
            "{}{}",
            vitest_case("src/a.test.ts", name, None),
            vitest_case("src/a.test.ts", "a > b", Some("boom")),
        ));
        let repo = vitest_repo_exiting(&report, "exit 1\n");
        let block = "describe('a > b', () => {\n  \
                     afterAll(() => {\n    throw new Error('boom')\n  })\n  \
                     it('AUTH-001 adds', () => {})\n})\n";
        repo.write(
            "app/src/a.test.ts",
            &outer.map_or(block.to_string(), |o| {
                format!("describe('{o}', () => {{\n{block}}})\n")
            }),
        );
        repo.add_change("demo", &[("AUTH-001", "adds")]);

        assert_hook_red(
            &repo,
            "app/src/a.test.ts: boom",
            &format!("app/src/a.test.ts::{name}"),
        );
    }
}

/// The results recorded for `test` after the first `from` ledger records.
fn results_of(repo: &Repo, from: usize, test: &str) -> Vec<String> {
    ledger_records(repo)[from..]
        .iter()
        .filter(|r| r["test"] == test)
        .map(|r| r["result"].as_str().unwrap().to_string())
        .collect()
}

/// A review finding of specjutsu/changes/empty-scoped-run: the hook of a block called `other`
/// is not a hook of the `describe.each` beside or around it, although the titles `%s` and `$n`
/// match any name.
#[test]
fn another_blocks_hook_is_not_charged_to_a_describe_each_test() {
    let mut wrong = Vec::new();
    // The `.each` rows and title, the titles the runner gives it and the other block, the other
    // block's full name, and whether that block is inside the `.each` one.
    for (rows, each, ran, other, full, nested) in [
        ("'x'", "%s", "x", "other", "other", false),
        ("'x'", "for %s", "for x", "for other", "for other", false),
        ("'x'", "%s", "x", "other", "x > other", true),
        ("{ n: 'x' }", "$n", "x", "other", "other", false),
        (
            "{ n: 'x' }",
            "for $n",
            "for x",
            "for other",
            "for other",
            false,
        ),
    ] {
        let report = vitest_report(&format!(
            "{}{}{}",
            vitest_case("src/a.test.ts", &format!("{ran} > AUTH-001 adds"), None),
            vitest_case("src/a.test.ts", &format!("{full} > plain"), None),
            vitest_case("src/a.test.ts", other, Some("boom")),
        ));
        let repo = vitest_repo_exiting(&report, "exit 1\n");
        let block = format!(
            "describe('{other}', () => {{\n  afterAll(() => {{\n    throw new Error('boom')\n  \
             }})\n  it('plain', () => {{}})\n}})\n"
        );
        let (inside, beside) = if nested {
            (block.as_str(), "")
        } else {
            ("", block.as_str())
        };
        repo.write(
            "app/src/a.test.ts",
            &format!(
                "describe.each([{rows}])('{each}', () => {{\n  it('AUTH-001 adds', () => {{}})\n\
                 {inside}}})\n{beside}"
            ),
        );
        repo.add_change("demo", &[("AUTH-001", "adds")]);
        let test = format!("app/src/a.test.ts::{each} > AUTH-001 adds");

        for args in [&["test", "AUTH-001"][..], &["test"]] {
            let before = ledger_records(&repo).len();
            let out = sj(&repo, args);
            let got = results_of(&repo, before, &test);
            // The unscoped run still fails, for the hook of `other`.
            let code = if args.len() == 2 { 0 } else { 1 };
            if out.status.code() != Some(code) || got != ["passed"] {
                wrong.push(format!(
                    "`{each}` with `{full}`, sj {args:?}: exit {:?}, recorded {got:?}\n{}",
                    out.status.code(),
                    stdout(&out)
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// A review finding of specjutsu/changes/empty-scoped-run: a runner whose root is inside the
/// suite (Vitest's `root`, Playwright's `testDir`, pytest's `rootdir`) names `a.test.ts` for
/// the suite's `a.test.ts`; a file of that name outside the suite's `tests` globs, in the
/// package or at the repository's root, is not the one it means.
#[test]
fn a_same_named_file_outside_the_suite_does_not_take_its_results() {
    let jest_case = |body: &str| {
        format!(
            "<testcase classname=\"\" name=\"AUTH-001 adds\" file=\"a.test.ts\">{body}</testcase>\n"
        )
    };
    let vitest = |failure| vitest_case("a.test.ts", "AUTH-001 adds", failure);
    let playwright = |failure| vitest_case("a.spec.ts", "AUTH-001 adds", failure);
    let pytest = |failure| vitest_case("test_a", "test_auth_001_adds", failure);
    let file_case = vitest_case("a.test.ts", "a.test.ts", Some("boom"));
    let js = "it('AUTH-001 adds', () => {})\n";
    let py = "def test_auth_001_adds():\n    pass\n";
    // The package, the suite's test file and its source, and the same-named file.
    let vitest_suite = (
        VITEST_PACKAGE,
        "app/src/a.test.ts",
        js,
        "a.test.ts",
        "AUTH-001 adds",
    );
    let jest_suite = (
        JEST_PACKAGE,
        "app/src/a.test.ts",
        js,
        "a.test.ts",
        "AUTH-001 adds",
    );
    let playwright_suite = (
        PLAYWRIGHT_PACKAGE,
        "app/e2e/a.spec.ts",
        js,
        "a.spec.ts",
        "AUTH-001 adds",
    );
    let pytest_suite = (
        PYTEST_PACKAGE,
        "app/tests/test_a.py",
        py,
        "test_a.py",
        "test_auth_001_adds",
    );

    let mut wrong = Vec::new();
    for (case, suite, cases, result) in [
        ("vitest pass", vitest_suite, vitest(None), "passed"),
        ("vitest fail", vitest_suite, vitest(Some("boom")), "failed"),
        (
            "vitest file hook",
            vitest_suite,
            format!("{}{file_case}", vitest(None)),
            "build-failed",
        ),
        (
            "vitest load error",
            vitest_suite,
            file_case.clone(),
            "build-failed",
        ),
        ("jest pass", jest_suite, jest_case(""), "passed"),
        (
            "jest fail",
            jest_suite,
            jest_case("<failure>boom</failure>"),
            "failed",
        ),
        (
            "playwright pass",
            playwright_suite,
            playwright(None),
            "passed",
        ),
        (
            "playwright fail",
            playwright_suite,
            playwright(Some("boom")),
            "failed",
        ),
        ("pytest pass", pytest_suite, pytest(None), "passed"),
        ("pytest fail", pytest_suite, pytest(Some("boom")), "failed"),
    ] {
        let (package, file, source, name, test) = suite;
        for unrelated in [format!("app/{name}"), name.to_string()] {
            let code = i32::from(result != "passed");
            let repo = runner_repo(package, &vitest_report(&cases), &format!("exit {code}\n"));
            repo.write(file, source);
            repo.write(&unrelated, "");
            repo.add_change("demo", &[("AUTH-001", "adds")]);

            let out = sj(&repo, &["test", "AUTH-001"]);
            let got = results_of(&repo, 0, &format!("{file}::{test}"));
            if out.status.code() != Some(code) || got != [result] {
                wrong.push(format!(
                    "{case} beside {unrelated}: exit {:?}, recorded {got:?}\n{}",
                    out.status.code(),
                    stdout(&out)
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// A review finding of specjutsu/changes/empty-scoped-run: pytest's dotted `test_a`, with or
/// without a class after it, names `app/test_a.py`, which exists, so its failure is not the
/// same-named test of `app/sub/test_a.py`.
#[test]
fn a_pytest_case_joins_only_the_module_at_the_reported_path() {
    let mut wrong = Vec::new();
    // The classname's ending, the source of the traced test, and the test's name.
    for (class, source, name) in [
        (
            "",
            "def test_auth_001_adds():\n    pass\n",
            "test_auth_001_adds",
        ),
        (
            ".TestSum",
            "class TestSum:\n    def test_auth_001_adds(self):\n        pass\n",
            "TestSum::test_auth_001_adds",
        ),
    ] {
        let report = vitest_report(&format!(
            "{}{}",
            vitest_case(&format!("sub.test_a{class}"), "test_auth_001_adds", None),
            vitest_case(
                &format!("test_a{class}"),
                "test_auth_001_adds",
                Some("boom")
            ),
        ));
        let repo = runner_repo(
            &PYTEST_PACKAGE.replace("app/tests/**/*.py", "app/**/test_*.py"),
            &report,
            "exit 1\n",
        );
        repo.write("app/test_a.py", "register_dynamic()\n");
        repo.write("app/sub/test_a.py", source);
        repo.add_change("demo", &[("AUTH-001", "adds")]);

        let out = sj(&repo, &["test"]);
        let got = results_of(&repo, 0, &format!("app/sub/test_a.py::{name}"));
        if out.status.code() != Some(1) || got != ["passed"] {
            wrong.push(format!(
                "test_a{class}: exit {:?}, recorded {got:?}\n{}",
                out.status.code(),
                stdout(&out)
            ));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
