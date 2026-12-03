//! LEDGER-016 and LEDGER-017 from specjutsu/changes/slow-tests: a test's time on its ledger
//! record, when the runner reports one.

#[path = "../../sj-core/tests/support/mod.rs"]
mod support;

use assert_cmd::Command;
use support::Repo;

fn ledger_lines(repo: &Repo) -> Vec<serde_json::Value> {
    std::fs::read_to_string(repo.path().join(".specjutsu/ledger/runs.jsonl"))
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}

fn record_for<'a>(lines: &'a [serde_json::Value], id: &str) -> &'a serde_json::Value {
    lines
        .iter()
        .find(|r| r["ids"].as_array().unwrap().iter().any(|i| i == id))
        .unwrap_or_else(|| panic!("no record for {id}: {lines:#?}"))
}

/// A vitest project whose fake `pnpm exec vitest` copies `report.src.xml` to the JUnit path.
#[cfg(unix)]
fn vitest_repo(report: &str) -> Repo {
    use std::os::unix::fs::PermissionsExt;

    let repo = Repo {
        dir: tempfile::tempdir().unwrap(),
    };
    repo.git(&["init", "-q", "-b", "main"]);
    repo.write(
        "specjutsu.toml",
        "schema = 1\n\n[[package]]\npath = \"app\"\nsources = [\"app/src/**\"]\n\n\
         [[package.suite]]\nrunner = \"vitest\"\ntests = [\"app/src/**/*.test.ts\"]\n",
    );
    repo.write(
        "openspec/specs/auto/spec.md",
        "## Requirements\n\n### Requirement: R\nThe system SHALL work.\n\n\
         #### Scenario: AUTO-007 Hold the window\n- **WHEN** x\n- **THEN** y\n",
    );
    repo.write("pnpm-lock.yaml", "");
    repo.write(
        "app/src/window.test.ts",
        "// spec: AUTO-007\nit(\"auto_007 holds the window\", () => {})\n",
    );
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
    repo
}

#[cfg(unix)]
#[test]
fn ledger_016_a_junit_tests_time_is_recorded_in_whole_milliseconds() {
    let repo = vitest_repo(
        "<testsuites><testsuite name=\"src/window.test.ts\">\
         <testcase classname=\"src/window.test.ts\" name=\"auto_007 holds the window\" time=\"31.204\"></testcase>\
         </testsuite></testsuites>",
    );
    let out = Command::cargo_bin("sj")
        .unwrap()
        .arg("test")
        .arg("--root")
        .arg(repo.path())
        .env(
            "PATH",
            format!("{}:/usr/bin:/bin", repo.path().join("fakebin").display()),
        )
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");

    let lines = ledger_lines(&repo);
    let r = record_for(&lines, "AUTO-007");
    assert_eq!(
        r["test"], "app/src/window.test.ts::auto_007 holds the window",
        "{r:#}"
    );
    assert_eq!(r["ms"], 31204, "{r:#}");
}

#[test]
fn ledger_017_a_cargo_test_has_no_time_and_old_records_still_load() {
    let repo = Repo::with_lib("pub fn one() -> u32 { 1 }\n");
    repo.write(
        "openspec/specs/foo/spec.md",
        "## Requirements\n\n### Requirement: R\nThe system SHALL work.\n\n\
         #### Scenario: FOO-001 An old scenario\n- **WHEN** x\n- **THEN** y\n\n\
         #### Scenario: FOO-002 A new scenario\n- **WHEN** x\n- **THEN** y\n",
    );
    repo.write(
        "tests/foo.rs",
        "#[test]\nfn foo_002_works() {\n    assert_eq!(demo::one(), 1);\n}\n",
    );
    // A record written before this change: no `ms` field.
    let old = r#"{"v":1,"run":"1-1","ts":1,"tree":"0000","test":"foo_001_old","ids":["FOO-001"],"result":"failed"}"#;
    repo.write(".specjutsu/ledger/runs.jsonl", &format!("{old}\n"));

    let sj = |args: &[&str]| {
        Command::cargo_bin("sj")
            .unwrap()
            .arg(args[0])
            .arg("--root")
            .arg(repo.path())
            .args(&args[1..])
            .output()
            .unwrap()
    };
    let out = sj(&["test", "FOO-002"]);
    assert!(out.status.success(), "{out:?}");

    let lines = ledger_lines(&repo);
    let new = record_for(&lines, "FOO-002");
    assert_eq!(new["result"], "passed", "{new:#}");
    assert!(new.get("ms").is_none(), "{new:#}");

    let out = sj(&["ledger", "--json"]);
    assert!(out.status.success(), "{out:?}");
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    let scenarios = v["scenarios"].as_array().unwrap();
    for (id, latest) in [("FOO-001", "failed"), ("FOO-002", "passed")] {
        let s = scenarios
            .iter()
            .find(|s| s["id"] == id)
            .unwrap_or_else(|| panic!("{id} missing: {v:#}"));
        assert_eq!(s["latest"], latest, "{v:#}");
    }
    assert!(
        String::from_utf8_lossy(&out.stderr).is_empty(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}
