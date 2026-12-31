//! LOOP-060..063 (specjutsu/changes/reworded-scenario-proof): `sj verify` and `sj task done`
//! accept the red-on-base proof `sj gate --base` records, and say how to get it.
//! LOOP-270..274 (specjutsu/changes/fix-skip-suite-hint): a scenario the gate can't prove for a
//! skipped suite is sent to `sj test` instead. A fake `pnpm` stands in for Playwright (Unix only).

use crate::approved;
use crate::support;

use assert_cmd::Command;
use predicates::prelude::*;
use support::Repo;

const TASKS: &str = "- [ ] 1.1 Reject expired tokens (AUTH-006)\n";

fn sj(repo: &Repo, args: &[&str]) -> Command {
    let mut c = Command::cargo_bin("sj").unwrap();
    c.args(args).arg("--root").arg(repo.path());
    c
}

const CARGO_SUITE: &str = "[[package.suite]]\nrunner = \"cargo\"\ntests = [\"tests/**/*.rs\"]\n";
/// Added to a suite: the gate doesn't run it on base.
const SKIPPED: &str = "red_on_base = \"skip\"\nreason = \"needs staging API\"\n";

/// `main` in strict mode, with the ledger ignored as `sj init` writes it and the old `refresh`.
fn strict_main() -> Repo {
    strict_main_with(CARGO_SUITE)
}

fn config(suites: &str) -> String {
    format!(
        "schema = 1\nmode = \"strict\"\n\n[[package]]\npath = \".\"\nsources = [\"src/**\"]\n\n{suites}"
    )
}

/// [`strict_main`] with the given `[[package.suite]]` tables.
fn strict_main_with(suites: &str) -> Repo {
    let repo = Repo::with_lib("pub fn refresh(ttl: i32) -> bool { let _ = ttl; true }\n");
    repo.write(".gitignore", "target/\nCargo.lock\n.specjutsu/ledger/\n");
    repo.write("specjutsu.toml", &config(suites));
    repo.commit("chore: strict mode");
    repo
}

/// Commits code and a passing test for AUTH-006, with no red run recorded.
fn add_auth_006(repo: &Repo) {
    repo.add_change("auth", &[("AUTH-006", "Rejects expired tokens")]);
    repo.write("openspec/changes/auth/tasks.md", TASKS);
    approved::approve(repo.path(), "auth");
    repo.write(
        "src/lib.rs",
        "pub fn refresh(ttl: i32) -> bool { ttl > 0 }\n",
    );
    repo.write(
        "tests/auth.rs",
        "#[test]\nfn auth_006_rejects_expired() {\n    assert!(!demo::refresh(0));\n}\n",
    );
    repo.commit("chore(AUTH-006): reject expired tokens");
}

/// The branch of LOOP-060: AUTH-006 added on `feature` off strict `main`, with no red run.
fn branch_of_loop_060() -> Repo {
    let repo = strict_main();
    repo.branch("feature");
    add_auth_006(&repo);
    repo
}

#[test]
fn loop_060_scenario_added_after_its_code_passes_verify_once_the_gate_proved_it() {
    let repo = branch_of_loop_060();

    sj(&repo, &["gate", "--base", "main"])
        .assert()
        .success()
        .stdout(predicate::str::starts_with(
            "gate: pass — 1 scenario proven (1 red:assert)\n",
        ));

    sj(&repo, &["verify", "--fresh"])
        .assert()
        .success()
        .stdout("verify: ok\n");
    sj(&repo, &["task", "done", "auth", "1.1"])
        .assert()
        .success()
        .stdout(predicate::str::contains("task: done 1.1"));
    assert_eq!(
        std::fs::read_to_string(repo.path().join("openspec/changes/auth/tasks.md")).unwrap(),
        "- [x] 1.1 Reject expired tokens (AUTH-006)\n"
    );
}

#[test]
fn loop_061_verify_says_how_to_fix_an_unproven_scenario() {
    let repo = branch_of_loop_060();

    let out = sj(&repo, &["verify"])
        .assert()
        .code(1)
        .get_output()
        .stdout
        .clone();
    let out = String::from_utf8(out).unwrap();
    let lines: Vec<&str> = out.lines().collect();
    let at = lines
        .iter()
        .position(|l| *l == "unproven AUTH-006 (no red run recorded)")
        .unwrap_or_else(|| panic!("no unproven line in:\n{out}"));
    assert!(
        lines
            .get(at + 1)
            .is_some_and(|l| l.starts_with("        fix: run sj gate --base main")),
        "no fix line after the unproven line in:\n{out}"
    );

    let out = sj(&repo, &["verify", "--json"])
        .assert()
        .code(1)
        .get_output()
        .stdout
        .clone();
    let json: serde_json::Value = serde_json::from_slice(&out).unwrap();
    let problem = json["problems"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["kind"] == "unproven" && p["id"] == "AUTH-006")
        .unwrap_or_else(|| panic!("no unproven AUTH-006 problem in {json}"));
    assert!(
        problem["hint"]
            .as_str()
            .is_some_and(|h| h.starts_with("run sj gate --base main")),
        "hint: {}",
        problem["hint"]
    );
}

#[test]
fn loop_062_strict_task_done_says_how_to_fix_an_unproven_scenario() {
    let repo = branch_of_loop_060();
    // The branch of LOOP-061: `sj verify` has run, recording AUTH-006's test as passed.
    sj(&repo, &["verify"]).assert().code(1);

    let out = sj(&repo, &["task", "done", "auth", "1.1"])
        .assert()
        .code(1)
        .get_output()
        .stdout
        .clone();
    let out = String::from_utf8(out).unwrap();
    let lines: Vec<&str> = out.lines().collect();
    let at = lines
        .iter()
        .position(|l| *l == "unproven AUTH-006 (no red run recorded)")
        .unwrap_or_else(|| panic!("no unproven line in:\n{out}"));
    assert!(
        lines
            .get(at + 1)
            .is_some_and(|l| l.starts_with("        fix: run sj gate --base main")),
        "no fix line after the unproven line in:\n{out}"
    );
}

#[test]
fn loop_063_no_fix_line_when_there_is_nothing_to_compare_against() {
    // The change is committed on `main` itself; verify records only a passed run for AUTH-006.
    let repo = strict_main();
    add_auth_006(&repo);

    let out = sj(&repo, &["verify"])
        .assert()
        .code(1)
        .get_output()
        .stdout
        .clone();
    let out = String::from_utf8(out).unwrap();
    assert!(
        out.lines()
            .any(|l| l == "unproven AUTH-006 (no red run recorded)"),
        "no unproven line in:\n{out}"
    );
    assert!(!out.contains("fix: run sj gate"), "fix line in:\n{out}");
}

const UNPROVEN: &str = "unproven AUTH-006 (no red run recorded)";

/// The exit code and stdout of `cmd`.
fn output(mut cmd: Command) -> (Option<i32>, String) {
    let out = cmd.output().unwrap();
    (out.status.code(), String::from_utf8(out.stdout).unwrap())
}

/// The line printed under [`UNPROVEN`] in `out`.
fn line_under_unproven(out: &str) -> &str {
    let mut lines = out.lines();
    assert!(
        lines.any(|l| l == UNPROVEN),
        "no unproven AUTH-006 line in:\n{out}"
    );
    lines
        .next()
        .unwrap_or_else(|| panic!("nothing under the unproven line in:\n{out}"))
}

#[test]
fn loop_270_a_skipped_suites_scenario_is_sent_to_sj_test() {
    const HINT: &str = "sj gate doesn't run this on base (red_on_base = \"skip\"): run sj test \
                        AUTH-006 where the suite can run, once without your source change for a red \
                        run and once with it, or mark it [keep] if its behaviour is unchanged";
    let fix = format!("        fix: {HINT}");
    let repo = strict_main_with(&format!("{CARGO_SUITE}{SKIPPED}"));
    repo.branch("feature");
    add_auth_006(&repo);

    let (code, out) = output(sj(&repo, &["verify"]));
    assert_eq!(line_under_unproven(&out), fix, "{out}");
    assert!(!out.contains("run sj gate"), "{out}");
    assert_eq!(code, Some(1), "{out}");

    let (code, out) = output(sj(&repo, &["verify", "--json"]));
    let json: serde_json::Value =
        serde_json::from_str(&out).unwrap_or_else(|e| panic!("{e} in:\n{out}"));
    let problem = json["problems"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["kind"] == "unproven" && p["id"] == "AUTH-006")
        .unwrap_or_else(|| panic!("no unproven AUTH-006 problem in {json}"));
    assert_eq!(problem["hint"], HINT, "{out}");
    assert_eq!(code, Some(1), "{out}");

    let (code, out) = output(sj(&repo, &["task", "done", "auth", "1.1"]));
    assert_eq!(line_under_unproven(&out), fix, "{out}");
    assert!(!out.contains("run sj gate"), "{out}");
    assert_eq!(code, Some(1), "{out}");
}

/// A Playwright suite the gate doesn't run on base, which doesn't accept unverifiable.
#[cfg(unix)]
fn playwright_suite() -> String {
    format!("\n[[package.suite]]\nrunner = \"playwright\"\ntests = [\"e2e/**\"]\n{SKIPPED}")
}

/// Added to [`playwright_suite`].
#[cfg(unix)]
const ACCEPTS: &str = "allow_unverifiable = true\n";

/// The branch of LOOP-060 with `suites` configured on `main`, where AUTH-006 also has a Playwright
/// test. Without `cargo_test`, that is its only test.
#[cfg(unix)]
fn branch_with_e2e_test(suites: &str, cargo_test: bool) -> Repo {
    let repo = strict_main_with(suites);
    repo.write("pnpm-lock.yaml", "");
    repo.commit("chore: pnpm");
    repo.branch("feature");
    repo.write(
        "e2e/auth.spec.ts",
        "import { test, expect } from '@playwright/test'\n\n// spec: AUTH-006\n\
         test(\"rejects an expired token\", async () => { expect(0).toBe(0) })\n",
    );
    add_auth_006(&repo);
    if !cargo_test {
        std::fs::remove_file(repo.path().join("tests/auth.rs")).unwrap();
        repo.commit("chore: browser test only");
    }
    repo
}

/// `sj verify` with a fake `pnpm`, first on PATH, whose Playwright run passes AUTH-006's test.
/// Returns stdout, once every test of AUTH-006 has run and passed.
#[cfg(unix)]
fn verify_with_playwright(repo: &Repo, cargo_test: bool) -> String {
    use std::os::unix::fs::PermissionsExt;
    let bin = tempfile::tempdir().unwrap();
    let pnpm = bin.path().join("pnpm");
    std::fs::write(
        &pnpm,
        r#"#!/bin/sh
printf '<testsuites><testsuite name="e2e/auth.spec.ts"><testcase classname="e2e/auth.spec.ts" name="rejects an expired token"/></testsuite></testsuites>' > "$PLAYWRIGHT_JUNIT_OUTPUT_NAME"
"#,
    )
    .unwrap();
    std::fs::set_permissions(&pnpm, std::fs::Permissions::from_mode(0o755)).unwrap();
    let path = format!(
        "{}:{}",
        bin.path().display(),
        std::env::var("PATH").unwrap_or_default()
    );
    let mut cmd = sj(repo, &["verify"]);
    cmd.env("PATH", path);
    let (code, out) = output(cmd);
    assert_eq!(code, Some(1), "{out}");

    let ledger = std::fs::read_to_string(repo.path().join(".specjutsu/ledger/runs.jsonl")).unwrap();
    assert!(ledger.contains("rejects an expired token"), "{ledger}");
    assert_eq!(
        ledger.contains("auth_006_rejects_expired"),
        cargo_test,
        "{ledger}"
    );
    assert!(!ledger.contains("\"result\":\"failed\""), "{ledger}");
    out
}

#[cfg(unix)]
#[test]
fn loop_271_one_skipped_test_is_enough_when_its_suite_doesnt_accept_unverifiable() {
    let repo = branch_with_e2e_test(&format!("{CARGO_SUITE}{}", playwright_suite()), true);

    let out = verify_with_playwright(&repo, true);
    assert!(
        line_under_unproven(&out).contains("run sj test AUTH-006"),
        "{out}"
    );
}

// spec: LOOP-272
#[cfg(unix)]
#[test]
fn loop_272_an_accepted_skipped_test_leaves_the_gate_hint() {
    let suites = format!("{CARGO_SUITE}{}{ACCEPTS}", playwright_suite());
    let repo = branch_with_e2e_test(&suites, true);

    let out = verify_with_playwright(&repo, true);
    assert!(
        line_under_unproven(&out).starts_with("        fix: run sj gate --base main"),
        "{out}"
    );
}

#[cfg(unix)]
#[test]
fn loop_273_a_scenario_whose_every_test_is_accepted_unverifiable_is_sent_to_sj_test() {
    let suites = format!("{CARGO_SUITE}{}{ACCEPTS}", playwright_suite());
    let repo = branch_with_e2e_test(&suites, false);

    let out = verify_with_playwright(&repo, false);
    assert!(
        line_under_unproven(&out).contains("run sj test AUTH-006"),
        "{out}"
    );
}

#[cfg(unix)]
#[test]
fn loop_274_a_setting_the_gate_doesnt_honour_doesnt_count() {
    let suites = format!("{CARGO_SUITE}{}", playwright_suite());
    let repo = branch_with_e2e_test(&suites, true);
    // No `Specjutsu-Exempt: config` in the message.
    repo.write("specjutsu.toml", &config(&format!("{suites}{ACCEPTS}")));
    repo.commit("chore: accept unverifiable");

    let out = verify_with_playwright(&repo, true);
    assert!(
        out.lines()
            .any(|l| l.starts_with("allow-unverifiable-added ")),
        "{out}"
    );
    assert!(
        line_under_unproven(&out).contains("run sj test AUTH-006"),
        "{out}"
    );
}
