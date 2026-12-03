//! LOOP-060, LOOP-061 and LOOP-062 from specjutsu/changes/slow-tests: `sj verify` warns about a scenario
//! whose test's latest ledger record is over the slow threshold, without counting it as a
//! problem.
//!
//! A fake `pnpm` on PATH copies a canned JUnit report to the path `sj` asks vitest for, so the
//! runner's times are fixed (Unix only).

#![cfg(unix)]

#[path = "../../sj-core/tests/support/mod.rs"]
mod support;

use assert_cmd::Command;
use support::Repo;

// The ledger names a vitest test by its file and name, as `sj test` prints it (RUN-020).
const SLOW: &str =
    "warn    slow AUTO-007 app/src/window.test.ts::auto_007 holds the window 31.2s (over 5s)";

const TEST_FILE: &str = "// spec: AUTO-007\nit(\"auto_007 holds the window\", () => {})\n";

fn report(time: &str, body: &str) -> String {
    report_named("auto_007 holds the window", time, body)
}

fn report_named(name: &str, time: &str, body: &str) -> String {
    format!(
        "<testsuites><testsuite name=\"src/window.test.ts\">\
         <testcase classname=\"src/window.test.ts\" name=\"{name}\" \
         time=\"{time}\">{body}</testcase></testsuite></testsuites>"
    )
}

/// A repo on `main` with a vitest package and the slow threshold at 5 seconds, then a
/// `feature` branch whose change `autorun-window` adds AUTO-007, not yet tested.
fn repo() -> Repo {
    use std::os::unix::fs::PermissionsExt;

    let repo = Repo {
        dir: tempfile::tempdir().unwrap(),
    };
    repo.git(&["init", "-q", "-b", "main"]);
    repo.write(".gitignore", ".specjutsu/\nfakebin/\napp/report.src.xml\n");
    repo.write(
        "specjutsu.toml",
        "schema = 1\n\n[test]\nslow_after = 5\n\n[[package]]\npath = \"app\"\n\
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
        "#!/bin/sh\nfor a in \"$@\"; do\n  case \"$a\" in --outputFile.junit=*) cp report.src.xml \"${a#--outputFile.junit=}\" ;; esac\ndone\n",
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

/// Record AUTO-007 red, then green on a later tree with the runner reporting `time` seconds.
fn prove(repo: &Repo, time: &str) {
    repo.write("app/src/window.test.ts", TEST_FILE);
    repo.write(
        "app/report.src.xml",
        &report("0.1", "<failure>red</failure>"),
    );
    repo.commit("red");
    assert_eq!(sj(repo, &["test", "AUTO-007"]).status.code(), Some(1));
    repo.write("app/src/window.ts", "export const open = 2;\n");
    repo.write("app/report.src.xml", &report(time, ""));
    repo.commit("green");
    let out = sj(repo, &["test", "AUTO-007"]);
    assert!(out.status.success(), "{out:?}");
}

#[test]
fn loop_060_verify_warns_about_a_slow_scenario_and_still_passes() {
    let repo = repo();
    prove(&repo, "31.204");

    let out = sj(&repo, &["verify", "autorun-window"]);
    assert!(out.status.success(), "{out:?}");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        format!("{SLOW}\nverify: ok\n")
    );

    let out = sj(&repo, &["verify", "autorun-window", "--json"]);
    assert!(out.status.success(), "{out:?}");
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(json["ok"], true, "{json}");
    assert_eq!(
        json["slow"],
        serde_json::json!([{
            "id": "AUTO-007",
            "test": "app/src/window.test.ts::auto_007 holds the window",
            "ms": 31204
        }]),
        "{json}"
    );
}

#[test]
fn loop_061_only_the_latest_record_counts() {
    let repo = repo();
    prove(&repo, "31.204");
    // The earlier record is slow, so the missing line below is down to the latest one.
    let out = sj(&repo, &["verify", "autorun-window"]);
    assert!(
        String::from_utf8_lossy(&out.stdout).contains(SLOW),
        "{out:?}"
    );
    repo.write("app/report.src.xml", &report("0.120", ""));

    let out = sj(&repo, &["verify", "autorun-window"]);
    assert!(out.status.success(), "{out:?}");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(!stdout.contains("slow"), "{stdout}");
    assert_eq!(stdout, "verify: ok\n");
}

#[test]
fn loop_062_a_renamed_slow_test_stops_warning() {
    let repo = repo();
    prove(&repo, "31.204");
    // The old name's latest record is slow, so the missing line below is down to the rename.
    let out = sj(&repo, &["verify", "autorun-window"]);
    assert!(
        String::from_utf8_lossy(&out.stdout).contains(SLOW),
        "{out:?}"
    );
    repo.write(
        "app/src/window.test.ts",
        "// spec: AUTO-007\nit(\"auto_007 keeps the window open\", () => {})\n",
    );
    repo.write(
        "app/report.src.xml",
        &report_named("auto_007 keeps the window open", "0.12", ""),
    );

    let out = sj(&repo, &["verify", "autorun-window"]);
    assert!(out.status.success(), "{out:?}");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert_eq!(stdout, "verify: ok\n");
}
