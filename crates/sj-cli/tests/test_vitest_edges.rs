//! RUN-024 and RUN-025 from specjutsu/changes/fix-vitest-monorepo: a vitest package with no
//! test files, and a test file that fails to load in an unscoped run.
//!
//! A fake `pnpm` on PATH stands in for vitest 5: it copies a canned JUnit report to the path
//! `sj` asks for, logs its arguments, and exits like vitest does (Unix only).

#![cfg(unix)]

#[path = "../../sj-core/tests/support/mod.rs"]
mod support;

use assert_cmd::Command;
use support::Repo;

const VITEST_PACKAGE: &str = "[[package]]\npath = \"app\"\nsources = [\"app/src/**\"]\n\n\
    [[package.suite]]\nrunner = \"vitest\"\ntests = [\"app/src/**/*.test.ts\"]\n";

/// A repo with one vitest package whose fake runner writes `report`. With `no_tests`, it
/// exits 1 unless given `--passWithNoTests`, as vitest does when it finds no test files.
fn vitest_repo(report: &str, no_tests: bool) -> Repo {
    use std::os::unix::fs::PermissionsExt;

    let repo = Repo {
        dir: tempfile::tempdir().unwrap(),
    };
    repo.git(&["init", "-q", "-b", "main"]);
    repo.write("specjutsu.toml", &format!("schema = 1\n\n{VITEST_PACKAGE}"));
    repo.write("pnpm-lock.yaml", "");
    repo.write("app/report.src.xml", report);
    let exit = if no_tests {
        "case \" $* \" in *' --passWithNoTests '*) exit 0 ;; esac\n\
         echo 'No test files found, exiting with code 1'\nexit 1\n"
    } else {
        "exit 1\n"
    };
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
