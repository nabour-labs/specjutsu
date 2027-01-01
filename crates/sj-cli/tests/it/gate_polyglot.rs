//! GATE-026, GATE-030..035 and GATE-038 (polyglot-gate) and GATE-046..047
//! (fix-base-run-no-report) and GATE-056..062 (gate-pilot-fixes) CLI scenarios: the gate across
//! suites.
//!
//! A fake `pnpm` on PATH stands in for vitest and Playwright (Unix only). Its vitest run fails
//! without a report unless `pnpm install` ran in the package first, fails to load the test file
//! when the test imports `refreshToken` and `src/auth.ts` has none, and otherwise passes only
//! when `src/auth.ts` holds the fix (`rejectExpired`).

use crate::support;

use std::path::{Path, PathBuf};

use assert_cmd::Command;
use predicates::prelude::*;
use support::Repo;

const BASE_SPEC: &str =
    "## Requirements\n\n### Requirement: Auth\nThe system SHALL authenticate.\n\n\
    #### Scenario: AUTH-001 Accepts a valid token\n- **WHEN** x\n- **THEN** y\n";

const AUTH_004: &str =
    "\n#### Scenario: AUTH-004 Rejects an expired token\n- **WHEN** x\n- **THEN** y\n";

const CHAT_002: &str = "\n#### Scenario: CHAT-002 Sends a message\n- **WHEN** x\n- **THEN** y\n";

const CONFIG: &str = r#"schema = 1

[[package]]
path = "apps/api"
sources = ["apps/api/src/**"]

[[package.suite]]
runner = "vitest"
tests = ["apps/api/src/**/*.test.ts"]
setup = "pnpm install --frozen-lockfile"

[[package]]
path = "apps/app"
sources = ["apps/app/src/**"]

[[package.suite]]
runner = "playwright"
tests = ["apps/app/e2e/**"]
red_on_base = "skip"
reason = "needs staging API"
"#;

const BUGGY: &str = "export const check = (t) => true\n";
const FIXED: &str = "export const check = (t) => rejectExpired(t)\n";

fn write(root: &Path, rel: &str, content: &str) {
    let p = root.join(rel);
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, content).unwrap();
}

/// A repository on `main` with the config, a buggy `auth.ts` and installed head dependencies,
/// switched to branch `feature`.
fn repo() -> Repo {
    repo_with(CONFIG, BUGGY, false)
}

/// Like `repo`, with the given config and base `auth.ts`. With `deps_on_base`, the installed
/// marker is committed, so a base worktree has dependencies without `setup`.
fn repo_with(config: &str, auth: &str, deps_on_base: bool) -> Repo {
    let repo = Repo {
        dir: tempfile::tempdir().unwrap(),
    };
    repo.git(&["init", "-q", "-b", "main"]);
    let r = repo.path();
    write(r, "specjutsu.toml", config);
    if !deps_on_base {
        write(r, ".gitignore", "node_modules/\n");
    }
    write(r, "pnpm-lock.yaml", "");
    write(r, "openspec/specs/auth/spec.md", BASE_SPEC);
    write(r, "apps/api/src/auth.ts", auth);
    write(r, "apps/app/src/chat.ts", "export const send = () => {}\n");
    // The head checkout has its dependencies; a base worktree only gets them from `setup`.
    write(r, "apps/api/node_modules/.installed", "");
    repo.commit("base");
    repo.branch("feature");
    repo
}

fn add_auth_004(repo: &Repo, test: &str, source: &str) {
    let r = repo.path();
    write(
        r,
        "openspec/specs/auth/spec.md",
        &format!("{BASE_SPEC}{AUTH_004}"),
    );
    write(r, "apps/api/src/auth.test.ts", test);
    write(r, "apps/api/src/auth.ts", source);
    repo.commit("AUTH-004");
}

const TEST: &str = "import { check } from './auth'\n\
    it(\"AUTH-004 rejects expired token\", () => { expect(check('old')).toBe(false) })\n";

#[cfg(unix)]
fn fake_bin(dir: &Path) {
    use std::os::unix::fs::PermissionsExt;
    let pnpm = r#"#!/bin/sh
echo "$1 $2 $PWD" >> "$FAKE_LOG"
if [ "$1" = install ]; then
  if [ -n "$FAKE_SETUP_FAIL" ]; then
    echo " ERR_PNPM_OUTDATED_LOCKFILE  Cannot install with frozen-lockfile" >&2
    exit 1
  fi
  mkdir -p node_modules && touch node_modules/.installed
  exit 0
fi
if [ "$2" = playwright ]; then
  printf '<testsuites><testsuite name="e2e"><testcase classname="e2e/chat.spec.ts" name="sends a message"/></testsuite></testsuites>' > "$PLAYWRIGHT_JUNIT_OUTPUT_NAME"
  exit 0
fi
out=""
for a in "$@"; do
  case "$a" in --outputFile.junit=*) out="${a#--outputFile.junit=}" ;; esac
done
[ -f node_modules/.installed ] || { echo "Error: Cannot find module 'vitest'" >&2; exit 1; }
[ -f src/auth.test.ts ] || { echo "No test files found" >&2; exit 1; }
case_='<testcase classname="src/auth.test.ts" name="AUTH-004 rejects expired token"'
if grep -q refreshToken src/auth.test.ts && ! grep -q refreshToken src/auth.ts; then
  body='<testcase classname="src/auth.test.ts" name="src/auth.test.ts"><failure message="SyntaxError: The requested module does not provide an export named refreshToken"/></testcase>'
  code=1
elif grep -q rejectExpired src/auth.ts; then
  body="$case_/>"
  code=0
else
  body="$case_><failure message=\"expected false, got true\"/></testcase>"
  code=1
fi
printf '<testsuites><testsuite name="vitest">%s</testsuite></testsuites>' "$body" > "$out"
exit $code
"#;
    let p = dir.join("pnpm");
    std::fs::write(&p, pnpm).unwrap();
    std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
}

/// `sj gate --base main` with the fake `pnpm` first on PATH; returns the command and its log.
#[cfg(unix)]
fn gate(repo: &Repo, bin: &tempfile::TempDir) -> (Command, PathBuf) {
    fake_bin(bin.path());
    let log = bin.path().join("calls.log");
    let path = format!(
        "{}:{}",
        bin.path().display(),
        std::env::var("PATH").unwrap_or_default()
    );
    let mut cmd = Command::cargo_bin("sj").unwrap();
    cmd.args(["gate", "--base", "main", "--root"])
        .arg(repo.path())
        .env("PATH", path)
        .env("FAKE_LOG", &log);
    (cmd, log)
}

#[cfg(unix)]
fn calls(log: &Path) -> Vec<String> {
    std::fs::read_to_string(log)
        .unwrap_or_default()
        .lines()
        .map(String::from)
        .collect()
}

#[cfg(unix)]
#[test]
fn gate_030_a_co_located_test_is_overlaid_without_its_source_file() {
    let repo = repo();
    add_auth_004(&repo, TEST, FIXED);
    let bin = tempfile::tempdir().unwrap();
    let (mut cmd, _) = gate(&repo, &bin);
    cmd.assert().success().stdout(predicate::str::starts_with(
        "gate: pass — 1 scenario proven (1 red:assert)\n",
    ));
    // The head checkout is untouched.
    assert_eq!(
        std::fs::read_to_string(repo.path().join("apps/api/src/auth.ts")).unwrap(),
        FIXED
    );
}

#[cfg(unix)]
#[test]
fn gate_031_base_dependencies_are_installed_before_the_base_run() {
    let repo = repo();
    add_auth_004(&repo, TEST, FIXED);
    let bin = tempfile::tempdir().unwrap();
    let (mut cmd, log) = gate(&repo, &bin);
    cmd.assert().success();
    let calls = calls(&log);
    let installs: Vec<usize> = (0..calls.len())
        .filter(|&i| calls[i].starts_with("install --frozen-lockfile"))
        .collect();
    assert_eq!(installs.len(), 1, "{calls:#?}");
    let install_dir = calls[installs[0]].rsplit(' ').next().unwrap();
    assert!(install_dir.ends_with("/apps/api"), "{calls:#?}");
    // The base vitest run comes after the install, in the same directory.
    assert!(
        calls[installs[0] + 1..]
            .iter()
            .any(|c| c.starts_with("exec vitest") && c.ends_with(install_dir)),
        "{calls:#?}"
    );
}

#[cfg(unix)]
#[test]
fn gate_032_a_failing_base_setup_is_an_environment_error() {
    let repo = repo();
    add_auth_004(&repo, TEST, FIXED);
    let bin = tempfile::tempdir().unwrap();
    let (mut cmd, _) = gate(&repo, &bin);
    cmd.env("FAKE_SETUP_FAIL", "1")
        .assert()
        .code(2)
        .stderr(predicate::str::contains("pnpm install --frozen-lockfile"))
        .stderr(predicate::str::contains("ERR_PNPM_OUTDATED_LOCKFILE"));
}

#[cfg(unix)]
#[test]
fn gate_033_a_missing_symbol_on_base_is_red_compile() {
    let repo = repo();
    add_auth_004(
        &repo,
        "import { refreshToken } from './auth'\n\
         it(\"AUTH-004 rejects expired token\", () => { expect(refreshToken('old')).toBe(null) })\n",
        "export const refreshToken = (t) => rejectExpired(t)\n",
    );
    let bin = tempfile::tempdir().unwrap();
    let (mut cmd, _) = gate(&repo, &bin);
    cmd.assert().success().stdout(predicate::str::starts_with(
        "gate: pass — 1 scenario proven (1 red:compile)\n",
    ));
}

#[cfg(unix)]
#[test]
fn gate_034_an_e2e_suite_that_skips_red_on_base_is_unverifiable() {
    let repo = repo();
    let r = repo.path();
    write(
        r,
        "openspec/specs/auth/spec.md",
        &format!("{BASE_SPEC}{CHAT_002}"),
    );
    write(
        r,
        "apps/app/e2e/chat.spec.ts",
        "import { test, expect } from '@playwright/test'\n\n// spec: CHAT-002\ntest(\"sends a message\", async ({ page }) => {\n  await expect(page.getByText(\"sent\")).toBeVisible()\n})\n",
    );
    repo.commit("CHAT-002");
    let line = "unverifiable CHAT-002 sends a message (needs staging API)";

    let bin = tempfile::tempdir().unwrap();
    let (mut cmd, log) = gate(&repo, &bin);
    cmd.assert()
        .code(1)
        .stdout(predicate::str::contains(format!("fail    {line}")));
    let (mut cmd, _) = gate(&repo, &bin);
    cmd.arg("--allow-unverifiable")
        .assert()
        .success()
        .stdout(predicate::str::contains(format!("warn    {line}")));
    // Nothing ran on base: no install, and Playwright only at head.
    let calls = calls(&log);
    assert!(
        !calls.iter().any(|c| c.starts_with("install")),
        "{calls:#?}"
    );
    assert!(
        calls.iter().any(|c| c.starts_with("exec playwright")),
        "{calls:#?}"
    );
}

#[test]
fn gate_035_only_files_matching_a_package_s_sources_need_a_scenario() {
    let repo = Repo {
        dir: tempfile::tempdir().unwrap(),
    };
    repo.git(&["init", "-q", "-b", "main"]);
    let r = repo.path();
    write(
        r,
        "specjutsu.toml",
        "schema = 1\n\n[[package]]\npath = \"backend\"\nsources = [\"backend/src/**/*.py\"]\n\n\
         [[package.suite]]\nrunner = \"pytest\"\ntests = [\"backend/tests/**\"]\n",
    );
    write(r, "openspec/specs/auth/spec.md", BASE_SPEC);
    write(r, "backend/src/diff.py", "A = 1\n");
    write(r, "backend/notebooks/explore.py", "B = 1\n");
    repo.commit("base");
    repo.branch("feature");
    write(r, "backend/src/diff.py", "A = 2\n");
    write(r, "backend/notebooks/explore.py", "B = 2\n");
    repo.commit("change");

    Command::cargo_bin("sj")
        .unwrap()
        .args(["gate", "--base", "main", "--root"])
        .arg(r)
        .assert()
        .code(1)
        .stdout(predicate::str::contains(
            "fail    unspecified change: backend/src/diff.py\n",
        ));
}

#[test]
fn gate_038_files_on_the_non_source_list_pass_without_an_exemption() {
    let repo = Repo {
        dir: tempfile::tempdir().unwrap(),
    };
    repo.git(&["init", "-q", "-b", "main"]);
    let r = repo.path();
    write(
        r,
        "specjutsu.toml",
        "schema = 1\nnon_source = [\"infra/**\"]\n\n[[package]]\npath = \"backend\"\n\
         sources = [\"backend/src/**\"]\n\n[[package.suite]]\nrunner = \"pytest\"\ntests = []\n",
    );
    write(r, "openspec/specs/auth/spec.md", BASE_SPEC);
    write(r, "infra/main.tf", "a = 1\n");
    repo.commit("base");
    repo.branch("feature");
    write(r, "infra/main.tf", "a = 2\n");
    repo.commit("change");

    Command::cargo_bin("sj")
        .unwrap()
        .args(["gate", "--base", "main", "--root"])
        .arg(r)
        .assert()
        .success()
        .stdout(predicate::str::starts_with(
            "gate: pass — no changed scenarios to prove\n",
        ));
}

/// CONFIG without the vitest suite's `setup`.
fn config_without_setup() -> String {
    CONFIG.replace("setup = \"pnpm install --frozen-lockfile\"\n", "")
}

#[cfg(unix)]
#[test]
fn gate_046_a_base_run_without_installed_dependencies_exits_2() {
    // Base already rejects expired tokens, so the test would pass there: it must not count as red.
    let repo = repo_with(&config_without_setup(), FIXED, false);
    add_auth_004(&repo, TEST, &format!("{FIXED}// tidy\n"));
    let bin = tempfile::tempdir().unwrap();
    let (mut cmd, _) = gate(&repo, &bin);
    cmd.assert()
        .code(2)
        .stdout(predicate::str::contains("red:compile").not())
        .stderr(predicate::str::contains("apps/api:vitest"))
        .stderr(predicate::str::contains("Cannot find module 'vitest'"))
        .stderr(predicate::str::contains("setup"));
}

#[cfg(unix)]
#[test]
fn gate_047_keep_a_base_report_with_a_failed_test_file_is_still_red_compile() {
    let repo = repo_with(&config_without_setup(), BUGGY, true);
    add_auth_004(
        &repo,
        "import { refreshToken } from './auth'\n\
         it(\"AUTH-004 rejects expired token\", () => { expect(refreshToken('old')).toBe(null) })\n",
        "export const refreshToken = (t) => rejectExpired(t)\n",
    );
    let bin = tempfile::tempdir().unwrap();
    let (mut cmd, _) = gate(&repo, &bin);
    cmd.assert().success().stdout(predicate::str::starts_with(
        "gate: pass — 1 scenario proven (1 red:compile)\n",
    ));
}

/// Writes `script` as a fake `pnpm` in `dir`.
#[cfg(unix)]
fn write_pnpm(dir: &Path, script: &str) {
    use std::os::unix::fs::PermissionsExt;
    let p = dir.join("pnpm");
    std::fs::write(&p, script).unwrap();
    std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
}

/// A fake `pnpm` whose vitest run fails to load `src/users.test.ts` while
/// `src/testing/admin.ts` is missing, fails STAFF-073's assertion while `src/users.ts` lists no
/// admin role (base), and otherwise passes it (head).
#[cfg(unix)]
const PNPM_ADMIN: &str = r#"#!/bin/sh
out=""
for a in "$@"; do
  case "$a" in --outputFile.junit=*) out="${a#--outputFile.junit=}" ;; esac
done
case_='<testcase classname="src/users.test.ts" name="STAFF-073 lists admins"'
if [ ! -f src/testing/admin.ts ]; then
  body='<testcase classname="src/users.test.ts" name="src/users.test.ts"><failure message="Failed to load url ./testing/admin"/></testcase>'
  code=1
elif grep -q "'admin'" src/users.ts; then
  body="$case_/>"
  code=0
else
  body="$case_><failure message=\"AssertionError: expected [] to include 'admin'\"/></testcase>"
  code=1
fi
printf '<testsuites><testsuite name="vitest">%s</testsuite></testsuites>' "$body" > "$out"
exit $code
"#;

/// A fake `pnpm` whose vitest run fails to load `src/usage.test.ts` while `src/usage.ts` is
/// missing, and otherwise passes USAGE-001.
#[cfg(unix)]
const PNPM_USAGE: &str = r#"#!/bin/sh
out=""
for a in "$@"; do
  case "$a" in --outputFile.junit=*) out="${a#--outputFile.junit=}" ;; esac
done
if [ -f src/usage.ts ]; then
  body='<testcase classname="src/usage.test.ts" name="USAGE-001 counts requests"/>'
  code=0
else
  body='<testcase classname="src/usage.test.ts" name="src/usage.test.ts"><failure message="Failed to load url ./usage (resolved id: ./usage) in src/usage.test.ts. Does the file exist?"/></testcase>'
  code=1
fi
printf '<testsuites><testsuite name="vitest">%s</testsuite></testsuites>' "$body" > "$out"
exit $code
"#;

/// `sj gate --base main <args>` with `pnpm_script` as the fake `pnpm`.
#[cfg(unix)]
fn gate_output(repo: &Repo, pnpm_script: &str, args: &[&str]) -> std::process::Output {
    let bin = tempfile::tempdir().unwrap();
    write_pnpm(bin.path(), pnpm_script);
    let path = format!(
        "{}:{}",
        bin.path().display(),
        std::env::var("PATH").unwrap_or_default()
    );
    Command::cargo_bin("sj")
        .unwrap()
        .args(["gate", "--base", "main"])
        .args(args)
        .arg("--root")
        .arg(repo.path())
        .env("PATH", path)
        .output()
        .unwrap()
}

/// `sj gate --base main --json` with `pnpm_script` as the fake `pnpm`: exit code and report.
#[cfg(unix)]
fn gate_json(repo: &Repo, pnpm_script: &str) -> (Option<i32>, serde_json::Value) {
    let out = gate_output(repo, pnpm_script, &["--json"]);
    let report = serde_json::from_slice(&out.stdout).unwrap_or_else(|e| panic!("{e}: {out:?}"));
    (out.status.code(), report)
}

/// The report's `failures` reasons.
#[cfg(unix)]
fn failures(report: &serde_json::Value) -> Vec<&str> {
    report["failures"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|f| f.as_str())
        .collect()
}

/// Whether the report's `proven` lists `id` with red kind `red`.
#[cfg(unix)]
fn proven_as(report: &serde_json::Value, id: &str, red: &str) -> bool {
    report["proven"]
        .as_array()
        .unwrap()
        .iter()
        .any(|p| p["id"] == id && p["red"] == red)
}

/// GATE-056's change, on a repository built with `config`: base has `apps/api/src/users.ts`
/// with no admin role; the change adds the role, `apps/api/src/testing/admin.ts` and
/// `apps/api/src/users.test.ts`, whose STAFF-073 test imports `./testing/admin`.
#[cfg(unix)]
fn staff_073_repo(config: &str) -> Repo {
    let repo = repo_with(config, BUGGY, true);
    let r = repo.path();
    repo.git(&["checkout", "-q", "main"]);
    write(r, "apps/api/src/users.ts", "export const roles = []\n");
    repo.commit("users");
    repo.git(&["checkout", "-q", "-B", "feature"]);
    write(
        r,
        "openspec/specs/staff/spec.md",
        "## Requirements\n\n### Requirement: Staff\nThe system SHALL list staff.\n\n\
         #### Scenario: STAFF-073 Lists admins\n- **WHEN** x\n- **THEN** y\n",
    );
    write(
        r,
        "apps/api/src/users.ts",
        "export const roles = ['admin']\n",
    );
    write(
        r,
        "apps/api/src/testing/admin.ts",
        "export const admin = { role: 'admin' }\n",
    );
    write(
        r,
        "apps/api/src/users.test.ts",
        "import { admin } from './testing/admin'\nimport { roles } from './users'\n\
         it(\"STAFF-073 lists admins\", () => { expect(roles).toContain(admin.role) })\n",
    );
    repo.commit("STAFF-073");
    repo
}

#[cfg(unix)]
#[test]
fn gate_056_a_helper_the_change_added_but_did_not_overlay_fails_the_gate() {
    let repo = staff_073_repo(&config_without_setup());
    let (code, report) = gate_json(&repo, PNPM_ADMIN);
    assert_eq!(code, Some(1), "{report:#}");
    let failures = failures(&report);
    assert!(
        failures.contains(
            &"not-overlaid STAFF-073 lists admins (apps/api/src/testing/admin.ts; add it to the suite's support globs)"
        ),
        "{failures:#?}"
    );
    assert!(
        !proven_as(&report, "STAFF-073", "red:compile"),
        "{report:#}"
    );
}

#[cfg(unix)]
#[test]
fn gate_057_keep_an_overlaid_helper_lets_the_test_fail_on_an_assertion() {
    let tests = "tests = [\"apps/api/src/**/*.test.ts\"]\n";
    let config = config_without_setup().replacen(
        tests,
        &format!("{tests}support = [\"apps/api/src/testing/**\"]\n"),
        1,
    );
    assert!(config.contains("support = [\"apps/api/src/testing/**\"]"));
    let repo = staff_073_repo(&config);
    let (_, report) = gate_json(&repo, PNPM_ADMIN);
    assert!(proven_as(&report, "STAFF-073", "red:assert"), "{report:#}");
    let failures = failures(&report);
    assert!(
        !failures.iter().any(|f| f.starts_with("not-overlaid")),
        "{failures:#?}"
    );
}

#[cfg(unix)]
#[test]
fn gate_058_keep_a_new_source_module_missing_on_base_is_still_red_compile() {
    let repo = repo_with(&config_without_setup(), BUGGY, true);
    let r = repo.path();
    write(
        r,
        "openspec/specs/usage/spec.md",
        "## Requirements\n\n### Requirement: Usage\nThe system SHALL count usage.\n\n\
         #### Scenario: USAGE-001 Counts requests\n- **WHEN** x\n- **THEN** y\n",
    );
    write(r, "apps/api/src/usage.ts", "export const count = () => 1\n");
    write(
        r,
        "apps/api/src/usage.test.ts",
        "import { count } from './usage'\n\
         it(\"USAGE-001 counts requests\", () => { expect(count()).toBe(1) })\n",
    );
    repo.commit("USAGE-001");
    let (_, report) = gate_json(&repo, PNPM_USAGE);
    assert!(proven_as(&report, "USAGE-001", "red:compile"), "{report:#}");
    let failures = failures(&report);
    assert!(
        !failures.iter().any(|f| f.starts_with("not-overlaid")),
        "{failures:#?}"
    );
}

#[cfg(unix)]
#[test]
fn gate_061_an_assert_suite_rejects_a_compile_red() {
    let tests = "tests = [\"apps/api/src/**/*.test.ts\"]\n";
    let config =
        config_without_setup().replacen(tests, &format!("{tests}red_on_base = \"assert\"\n"), 1);
    assert!(config.contains("red_on_base = \"assert\""));
    let repo = repo_with(&config, BUGGY, true);
    add_auth_004(
        &repo,
        "import { refreshToken } from './auth'\n\
         it(\"AUTH-004 rejects expired token\", () => { expect(refreshToken('old')).toBe(null) })\n",
        "export const refreshToken = (t) => rejectExpired(t)\n",
    );
    let bin = tempfile::tempdir().unwrap();
    let (mut cmd, _) = gate(&repo, &bin);
    let out = cmd.arg("--json").output().unwrap();
    let report: serde_json::Value =
        serde_json::from_slice(&out.stdout).unwrap_or_else(|e| panic!("{e}: {out:?}"));
    assert_eq!(out.status.code(), Some(1), "{report:#}");
    let failures = failures(&report);
    assert!(
        failures.contains(
            &"compile-red AUTH-004 rejects expired token (suite requires an assertion failure on base)"
        ),
        "{failures:#?}"
    );
    let proven = report["proven"].as_array().unwrap();
    assert!(!proven.iter().any(|p| p["id"] == "AUTH-004"), "{report:#}");
}

#[cfg(unix)]
#[test]
fn gate_061_an_assert_suite_still_proves_an_assertion_failure_red_assert() {
    let tests = "tests = [\"apps/api/src/**/*.test.ts\"]\n";
    let config =
        config_without_setup().replacen(tests, &format!("{tests}red_on_base = \"assert\"\n"), 1);
    let repo = repo_with(&config, BUGGY, true);
    add_auth_004(&repo, TEST, FIXED);
    let bin = tempfile::tempdir().unwrap();
    let (mut cmd, _) = gate(&repo, &bin);
    let out = cmd.arg("--json").output().unwrap();
    let report: serde_json::Value =
        serde_json::from_slice(&out.stdout).unwrap_or_else(|e| panic!("{e}: {out:?}"));
    assert!(proven_as(&report, "AUTH-004", "red:assert"), "{report:#}");
}

/// A fake `pnpm` whose vitest run passes STAFF-063 whatever the code: the behaviour exists on
/// base already.
#[cfg(unix)]
const PNPM_STAFF_063: &str = r#"#!/bin/sh
out=""
for a in "$@"; do
  case "$a" in --outputFile.junit=*) out="${a#--outputFile.junit=}" ;; esac
done
printf '<testsuites><testsuite name="vitest"><testcase classname="src/users.test.ts" name="STAFF-063 lists admins"/></testsuite></testsuites>' > "$out"
exit 0
"#;

/// GATE-059's change: base has STAFF-063 with no test and `apps/api/src/users.ts` listing the
/// admin role; the change adds `apps/api/src/users.test.ts`, a test for STAFF-063.
#[cfg(unix)]
fn staff_063_repo() -> Repo {
    let repo = repo_with(&config_without_setup(), BUGGY, true);
    let r = repo.path();
    repo.git(&["checkout", "-q", "main"]);
    write(
        r,
        "openspec/specs/staff/spec.md",
        "## Requirements\n\n### Requirement: Staff\nThe system SHALL list staff.\n\n\
         #### Scenario: STAFF-063 Lists admins\n- **WHEN** x\n- **THEN** y\n",
    );
    write(
        r,
        "apps/api/src/users.ts",
        "export const roles = ['admin']\n",
    );
    repo.commit("STAFF-063 spec");
    repo.git(&["checkout", "-q", "-B", "feature"]);
    write(
        r,
        "apps/api/src/users.test.ts",
        "import { roles } from './users'\n\
         it(\"STAFF-063 lists admins\", () => { expect(roles).toContain('admin') })\n",
    );
    repo.commit("test(STAFF-063)");
    repo
}

#[cfg(unix)]
#[test]
fn gate_059_a_test_linked_to_existing_behaviour_passes_the_gate() {
    let repo = staff_063_repo();
    let (code, report) = gate_json(&repo, PNPM_STAFF_063);
    assert_eq!(code, Some(0), "{report:#}");
    assert_eq!(report["pass"], true, "{report:#}");
    assert_eq!(
        report["summary"], "gate: pass — 1 scenario proven (1 green:linked)",
        "{report:#}"
    );
    assert_eq!(
        report["proven"],
        serde_json::json!([{ "id": "STAFF-063", "red": "green:linked", "property": false }]),
        "{report:#}"
    );
}

#[cfg(unix)]
#[test]
fn gate_059_markdown_lists_linked_behaviour_apart_from_the_table() {
    let repo = staff_063_repo();
    let out = gate_output(&repo, PNPM_STAFF_063, &["--format", "markdown"]);
    let md = String::from_utf8(out.stdout).unwrap();
    assert!(
        md.contains(
            "\n**Linked existing behaviour**\n\n- STAFF-063 green:linked (`STAFF-063 lists admins`)\n"
        ),
        "{md}"
    );
    assert!(!md.contains("| STAFF-063"), "{md}");
}

#[cfg(unix)]
#[test]
fn gate_060_a_linked_scenario_does_not_cover_a_source_change() {
    let repo = staff_063_repo();
    write(
        repo.path(),
        "apps/api/src/users.ts",
        "export const roles = ['admin', 'owner']\n",
    );
    repo.commit("users");
    let (code, report) = gate_json(&repo, PNPM_STAFF_063);
    assert_eq!(code, Some(1), "{report:#}");
    assert_eq!(
        failures(&report),
        vec!["unspecified change: apps/api/src/users.ts"],
        "{report:#}"
    );
    assert!(
        proven_as(&report, "STAFF-063", "green:linked"),
        "{report:#}"
    );
}

/// A fake `pnpm` like `PNPM_STAFF_063`, except that STAFF-063's test fails while
/// `src/users.ts` lists the owner role (head).
#[cfg(unix)]
const PNPM_STAFF_063_FAILS_AT_HEAD: &str = r#"#!/bin/sh
out=""
for a in "$@"; do
  case "$a" in --outputFile.junit=*) out="${a#--outputFile.junit=}" ;; esac
done
case_='<testcase classname="src/users.test.ts" name="STAFF-063 lists admins"'
if grep -q owner src/users.ts; then
  body="$case_><failure message=\"AssertionError: expected only admin\"/></testcase>"
  code=1
else
  body="$case_/>"
  code=0
fi
printf '<testsuites><testsuite name="vitest">%s</testsuite></testsuites>' "$body" > "$out"
exit $code
"#;

#[cfg(unix)]
#[test]
fn gate_060_a_linked_scenario_failing_at_head_still_does_not_cover_a_source_change() {
    let repo = staff_063_repo();
    write(
        repo.path(),
        "apps/api/src/users.ts",
        "export const roles = ['admin', 'owner']\n",
    );
    repo.commit("users");
    let (code, report) = gate_json(&repo, PNPM_STAFF_063_FAILS_AT_HEAD);
    assert_eq!(code, Some(1), "{report:#}");
    let failures = failures(&report);
    assert!(
        failures.contains(&"failing STAFF-063 lists admins"),
        "{failures:#?}"
    );
    assert!(
        failures.contains(&"unspecified change: apps/api/src/users.ts"),
        "{failures:#?}"
    );
}

/// A fake `pnpm` whose vitest run fails to load `src/staff.test.ts` while
/// `src/testing/index.ts` has no `makeAdmin` export (base), and otherwise passes STAFF-074.
#[cfg(unix)]
const PNPM_MAKE_ADMIN: &str = r#"#!/bin/sh
out=""
for a in "$@"; do
  case "$a" in --outputFile.junit=*) out="${a#--outputFile.junit=}" ;; esac
done
if grep -q makeAdmin src/testing/index.ts; then
  body='<testcase classname="src/staff.test.ts" name="STAFF-074 makes an admin"/>'
  code=0
else
  body="<testcase classname=\"src/staff.test.ts\" name=\"src/staff.test.ts\"><failure message=\"SyntaxError: The requested module './testing/index.ts' does not provide an export named 'makeAdmin'\"/></testcase>"
  code=1
fi
printf '<testsuites><testsuite name="vitest">%s</testsuite></testsuites>' "$body" > "$out"
exit $code
"#;

#[cfg(unix)]
#[test]
fn gate_062_a_helper_the_change_modified_but_did_not_overlay_fails_the_gate() {
    let repo = repo_with(&config_without_setup(), BUGGY, true);
    let r = repo.path();
    repo.git(&["checkout", "-q", "main"]);
    write(
        r,
        "apps/api/src/testing/index.ts",
        "export const user = { role: 'user' }\n",
    );
    repo.commit("testing helpers");
    repo.git(&["checkout", "-q", "-B", "feature"]);
    write(
        r,
        "openspec/specs/staff/spec.md",
        "## Requirements\n\n### Requirement: Staff\nThe system SHALL make staff.\n\n\
         #### Scenario: STAFF-074 Makes an admin\n- **WHEN** x\n- **THEN** y\n",
    );
    write(
        r,
        "apps/api/src/testing/index.ts",
        "export const user = { role: 'user' }\n\
         export const makeAdmin = () => ({ role: 'admin' })\n",
    );
    write(
        r,
        "apps/api/src/staff.test.ts",
        "import { makeAdmin } from './testing/index.ts'\n\
         it(\"STAFF-074 makes an admin\", () => { expect(makeAdmin().role).toBe('admin') })\n",
    );
    repo.commit("STAFF-074");
    let (code, report) = gate_json(&repo, PNPM_MAKE_ADMIN);
    assert_eq!(code, Some(1), "{report:#}");
    let failures = failures(&report);
    assert!(
        failures.contains(
            &"not-overlaid STAFF-074 makes an admin (apps/api/src/testing/index.ts; add it to the suite's support globs)"
        ),
        "{failures:#?}"
    );
}

/// A fake `pnpm` for skipped suites: Playwright passes `sends a message`; vitest passes
/// `refreshes` when `src/auth.test.ts` exists and `sends a message` when `src/chat.test.ts` does.
#[cfg(unix)]
const PNPM_SKIPPED: &str = r#"#!/bin/sh
[ "$1" = install ] && exit 0
if [ "$2" = playwright ]; then
  printf '<testsuites><testsuite name="e2e"><testcase classname="e2e/chat.spec.ts" name="sends a message"/></testsuite></testsuites>' > "$PLAYWRIGHT_JUNIT_OUTPUT_NAME"
  exit 0
fi
out=""
for a in "$@"; do
  case "$a" in --outputFile.junit=*) out="${a#--outputFile.junit=}" ;; esac
done
body=""
[ -f src/auth.test.ts ] && body='<testcase classname="src/auth.test.ts" name="refreshes"/>'
[ -f src/chat.test.ts ] && body="$body<testcase classname=\"src/chat.test.ts\" name=\"sends a message\"/>"
printf '<testsuites><testsuite name="vitest">%s</testsuite></testsuites>' "$body" > "$out"
exit 0
"#;

/// A fake `pnpm` whose Playwright run fails `sends a message`.
#[cfg(unix)]
const PNPM_CHAT_FAILS: &str = r#"#!/bin/sh
printf '<testsuites><testsuite name="e2e"><testcase classname="e2e/chat.spec.ts" name="sends a message"><failure message="expected sent to be visible"/></testcase></testsuite></testsuites>' > "$PLAYWRIGHT_JUNIT_OUTPUT_NAME"
exit 1
"#;

#[cfg(unix)]
const CHAT_SPEC_TS: &str = "import { test, expect } from '@playwright/test'\n\n// spec: CHAT-002\ntest(\"sends a message\", async ({ page }) => {\n  await expect(page.getByText(\"sent\")).toBeVisible()\n})\n";

#[cfg(unix)]
const CHAT_LINE: &str = "unverifiable CHAT-002 sends a message (needs staging API)";

/// CONFIG with `allow_unverifiable = true` on the skipped Playwright suite.
fn accepting_config() -> String {
    let reason = "reason = \"needs staging API\"\n";
    let config = CONFIG.replace(reason, &format!("{reason}allow_unverifiable = true\n"));
    assert!(config.contains("allow_unverifiable = true"));
    config
}

#[cfg(unix)]
/// Adds CHAT-002 with its only test in the Playwright suite, and commits.
fn add_chat_002(repo: &Repo) {
    let r = repo.path();
    write(
        r,
        "openspec/specs/auth/spec.md",
        &format!("{BASE_SPEC}{CHAT_002}"),
    );
    write(r, "apps/app/e2e/chat.spec.ts", CHAT_SPEC_TS);
    repo.commit("CHAT-002");
}

/// `sj gate --base main` with `pnpm_script` as the fake `pnpm`: exit code and stdout.
#[cfg(unix)]
fn gate_text(repo: &Repo, pnpm_script: &str) -> (Option<i32>, String) {
    let out = gate_output(repo, pnpm_script, &[]);
    (out.status.code(), String::from_utf8(out.stdout).unwrap())
}

#[cfg(unix)]
#[test]
fn gate_256_an_accepting_suite_s_tests_are_warnings() {
    let repo = repo_with(&accepting_config(), BUGGY, false);
    add_chat_002(&repo);
    let (code, out) = gate_text(&repo, PNPM_SKIPPED);
    assert_eq!(code, Some(0), "{out}");
    assert!(out.starts_with("gate: pass"), "{out}");
    assert!(out.contains(&format!("warn    {CHAT_LINE}")), "{out}");
}

#[cfg(unix)]
#[test]
fn gate_257_an_accepted_test_still_has_to_pass_at_head() {
    let repo = repo_with(&accepting_config(), BUGGY, false);
    add_chat_002(&repo);
    let (code, out) = gate_text(&repo, PNPM_CHAT_FAILS);
    assert_eq!(code, Some(1), "{out}");
    assert!(
        out.contains("fail    failing CHAT-002 sends a message"),
        "{out}"
    );
    assert!(out.contains(&format!("warn    {CHAT_LINE}")), "{out}");
    assert!(!out.contains(&format!("fail    {CHAT_LINE}")), "{out}");
}

#[cfg(unix)]
/// The skipped Vitest suite of `apps/api`, which does not accept.
const API_SKIPPED: &str = "\n[[package]]\npath = \"apps/api\"\nsources = [\"apps/api/src/**\"]\n\n\
    [[package.suite]]\nrunner = \"vitest\"\ntests = [\"apps/api/src/**/*.test.ts\"]\n\
    red_on_base = \"skip\"\nreason = \"needs staging database\"\n";

#[cfg(unix)]
/// The skipped Playwright suite of `apps/app`, which accepts.
const APP_ACCEPTING: &str =
    "\n[[package]]\npath = \"apps/app\"\nsources = [\"apps/app/src/**\"]\n\n\
    [[package.suite]]\nrunner = \"playwright\"\ntests = [\"apps/app/e2e/**\"]\n\
    red_on_base = \"skip\"\nreason = \"needs staging API\"\nallow_unverifiable = true\n";

#[cfg(unix)]
#[test]
fn gate_258_accepting_is_per_suite() {
    let auth_line = "unverifiable AUTH-004 refreshes (needs staging database)";
    // Which package the config lists first must not decide.
    for packages in [[API_SKIPPED, APP_ACCEPTING], [APP_ACCEPTING, API_SKIPPED]] {
        let config = format!("schema = 1\n{}", packages.concat());
        let repo = repo_with(&config, BUGGY, false);
        let r = repo.path();
        write(
            r,
            "openspec/specs/auth/spec.md",
            &format!("{BASE_SPEC}{AUTH_004}{CHAT_002}"),
        );
        write(r, "apps/app/e2e/chat.spec.ts", CHAT_SPEC_TS);
        write(
            r,
            "apps/api/src/auth.test.ts",
            "// spec: AUTH-004\nit(\"refreshes\", () => { expect(1).toBe(1) })\n",
        );
        repo.commit("AUTH-004, CHAT-002");

        let (code, out) = gate_text(&repo, PNPM_SKIPPED);
        assert_eq!(code, Some(1), "{out}");
        assert!(out.contains(&format!("fail    {auth_line}")), "{out}");
        assert!(out.contains(&format!("warn    {CHAT_LINE}")), "{out}");
        assert!(!out.contains(&format!("fail    {CHAT_LINE}")), "{out}");

        // The same test name in the suite that does not accept: the line is a failure.
        write(
            r,
            "apps/api/src/chat.test.ts",
            "// spec: CHAT-002\nit(\"sends a message\", () => { expect(1).toBe(1) })\n",
        );
        repo.commit("CHAT-002 in apps/api");
        let (code, out) = gate_text(&repo, PNPM_SKIPPED);
        assert_eq!(code, Some(1), "{out}");
        assert!(
            out.contains("fail    unverifiable CHAT-002 sends a message ("),
            "{out}"
        );
        assert!(
            !out.contains("warn    unverifiable CHAT-002 sends a message"),
            "{out}"
        );
        assert!(out.contains(&format!("fail    {auth_line}")), "{out}");
    }
}

#[cfg(unix)]
#[test]
fn gate_263_removing_a_test_glob_keeps_the_setting() {
    let globs = "tests = [\"apps/app/e2e/**\"]\n";
    let base = accepting_config().replace(
        globs,
        "tests = [\"apps/app/e2e/**\", \"apps/app/smoke/**\"]\n",
    );
    assert!(base.contains("apps/app/smoke/**"));
    let repo = repo_with(&base, BUGGY, false);
    write(repo.path(), "specjutsu.toml", &accepting_config());
    add_chat_002(&repo);
    let (code, out) = gate_text(&repo, PNPM_SKIPPED);
    assert_eq!(code, Some(0), "{out}");
    assert!(out.starts_with("gate: pass"), "{out}");
    assert!(out.contains(&format!("warn    {CHAT_LINE}")), "{out}");
    assert!(!out.contains("allow-unverifiable-added"), "{out}");
}

const ADDED_LINE: &str = "allow-unverifiable-added apps/app:playwright";

#[cfg(unix)]
#[test]
fn gate_259_a_change_can_t_turn_the_setting_on_for_itself() {
    let repo = repo();
    write(repo.path(), "specjutsu.toml", &accepting_config());
    add_chat_002(&repo);

    let (code, out) = gate_text(&repo, PNPM_SKIPPED);
    assert_eq!(code, Some(1), "{out}");
    assert!(out.contains(&format!("fail    {ADDED_LINE}\n")), "{out}");
    assert!(out.contains(&format!("fail    {CHAT_LINE}\n")), "{out}");

    let allowed = gate_output(&repo, PNPM_SKIPPED, &["--allow-unverifiable"]);
    let out = String::from_utf8(allowed.stdout).unwrap();
    assert_eq!(allowed.status.code(), Some(1), "{out}");
    assert!(out.contains(&format!("fail    {ADDED_LINE}\n")), "{out}");
    assert!(out.contains(&format!("warn    {CHAT_LINE}\n")), "{out}");
    assert!(!out.contains(&format!("fail    {CHAT_LINE}")), "{out}");
}

#[cfg(unix)]
#[test]
fn gate_260_a_config_exemption_honours_a_new_setting() {
    let repo = repo();
    write(repo.path(), "specjutsu.toml", &accepting_config());
    add_chat_002(&repo);
    repo.commit("config\n\nSpecjutsu-Exempt: config — browser tests need staging");

    let (code, out) = gate_text(&repo, PNPM_SKIPPED);
    assert_eq!(code, Some(0), "{out}");
    assert!(out.starts_with("gate: pass"), "{out}");
    assert!(out.contains(&format!("warn    {ADDED_LINE}\n")), "{out}");
    assert!(out.contains(&format!("warn    {CHAT_LINE}\n")), "{out}");
    assert!(!out.contains("fail    "), "{out}");
}

#[cfg(unix)]
#[test]
fn gate_261_adding_a_test_glob_to_an_accepting_suite_is_new() {
    let repo = repo_with(&accepting_config(), BUGGY, false);
    let head = accepting_config().replace(
        "tests = [\"apps/app/e2e/**\"]\n",
        "tests = [\"apps/app/e2e/**\", \"apps/app/smoke/**\"]\n",
    );
    assert!(head.contains("apps/app/smoke/**"));
    write(repo.path(), "specjutsu.toml", &head);
    repo.commit("smoke tests");

    let (code, out) = gate_text(&repo, PNPM_SKIPPED);
    assert_eq!(code, Some(1), "{out}");
    assert!(out.contains(&format!("fail    {ADDED_LINE}\n")), "{out}");
}

#[cfg(unix)]
#[test]
fn gate_262_a_second_suite_of_the_same_runner_is_new_too() {
    let repo = repo_with(&accepting_config(), BUGGY, false);
    // CONFIG ends inside `apps/app`, so the appended suite is that package's second.
    let head = format!(
        "{}\n[[package.suite]]\nrunner = \"playwright\"\ntests = [\"apps/app/smoke/**\"]\n",
        accepting_config()
    );
    write(repo.path(), "specjutsu.toml", &head);
    repo.commit("second playwright suite");

    let (code, out) = gate_text(&repo, PNPM_SKIPPED);
    assert_eq!(code, Some(1), "{out}");
    assert!(out.contains(&format!("fail    {ADDED_LINE}\n")), "{out}");
}

#[cfg(unix)]
#[test]
fn gate_264_a_base_config_sj_can_t_read_honours_nothing() {
    let unreadable = CONFIG.replace("red_on_base = \"skip\"", "red_on_base = \"sometimes\"");
    assert!(unreadable.contains("red_on_base = \"sometimes\""));
    for base in [Some(unreadable.as_str()), None] {
        let repo = repo_with(base.unwrap_or(CONFIG), BUGGY, false);
        if base.is_none() {
            repo.git(&["checkout", "-q", "main"]);
            repo.git(&["rm", "-q", "specjutsu.toml"]);
            repo.commit("no config");
            repo.git(&["checkout", "-q", "-B", "feature"]);
        }
        write(repo.path(), "specjutsu.toml", &accepting_config());
        repo.commit("allow_unverifiable");

        // A configuration error would exit 2.
        let (code, out) = gate_text(&repo, PNPM_SKIPPED);
        assert_eq!(code, Some(1), "base config {base:?}: {out}");
        assert!(
            out.contains(&format!("fail    {ADDED_LINE}\n")),
            "base config {base:?}: {out}"
        );
    }
}

/// Turns `allow_unverifiable` on for the skipped Playwright suite of `apps/app` on branch
/// `feature`, commits it with `message` and runs `sj verify`. No change is open, so no suite runs.
fn verify_after_accepting(message: &str) -> std::process::Output {
    let repo = repo();
    write(repo.path(), "specjutsu.toml", &accepting_config());
    repo.commit(message);
    Command::cargo_bin("sj")
        .unwrap()
        .args(["verify", "--root"])
        .arg(repo.path())
        .output()
        .unwrap()
}

#[test]
fn loop_265_a_setting_added_without_an_exemption_is_a_verify_problem() {
    let out = verify_after_accepting("allow_unverifiable");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert_eq!(out.status.code(), Some(1), "{stdout}");
    assert!(
        stdout.contains(&format!("verify: 1 problem\n{ADDED_LINE}\n")),
        "{stdout}"
    );
}

#[test]
fn loop_266_a_config_exemption_makes_the_added_setting_a_warning() {
    let out = verify_after_accepting(
        "allow_unverifiable\n\nSpecjutsu-Exempt: config — browser tests need staging",
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(0), "{stdout}{stderr}");
    assert!(stdout.ends_with("verify: ok\n"), "{stdout}{stderr}");
    let warning = format!("warn    {ADDED_LINE}\n");
    assert!(
        stdout.contains(&warning) || stderr.contains(&warning),
        "{stdout}{stderr}"
    );
}

// GATE-271..275 and GATE-277 (unverifiable-not-keep): an accepted unverifiable test is no
// evidence.

/// Adds CHAT-002, `[keep]` or not, with its only test in the Playwright suite, and commits.
#[cfg(unix)]
fn add_chat_002_marked(repo: &Repo, keep: bool) {
    let chat = if keep {
        CHAT_002.replace("CHAT-002 ", "CHAT-002 [keep] ")
    } else {
        CHAT_002.to_string()
    };
    let r = repo.path();
    write(
        r,
        "openspec/specs/auth/spec.md",
        &format!("{BASE_SPEC}{chat}"),
    );
    write(r, "apps/app/e2e/chat.spec.ts", CHAT_SPEC_TS);
    repo.commit("CHAT-002");
}

/// The IDs the report's `proven` lists.
#[cfg(unix)]
fn proven_ids(report: &serde_json::Value) -> Vec<&str> {
    report["proven"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["id"].as_str().unwrap())
        .collect()
}

/// The markdown table rows of scenario `id`.
#[cfg(unix)]
fn table_rows<'a>(md: &'a str, id: &str) -> Vec<&'a str> {
    let start = format!("| {id} |");
    md.lines().filter(|l| l.starts_with(&start)).collect()
}

#[cfg(unix)]
const NONE_PROVEN_ONE_UNVERIFIABLE: &str = "gate: pass — no scenario proven; 1 unverifiable";

#[cfg(unix)]
#[test]
fn gate_271_an_accepted_keep_test_of_a_skipped_suite_is_not_green_keep() {
    for keep in [true, false] {
        let repo = repo_with(&accepting_config(), BUGGY, false);
        add_chat_002_marked(&repo, keep);

        let (code, out) = gate_text(&repo, PNPM_SKIPPED);
        assert_eq!(code, Some(0), "keep = {keep}: {out}");
        assert_eq!(
            out.lines().next(),
            Some(NONE_PROVEN_ONE_UNVERIFIABLE),
            "keep = {keep}: {out}"
        );
        assert!(
            out.contains(&format!("warn    {CHAT_LINE}")),
            "keep = {keep}: {out}"
        );

        let (code, report) = gate_json(&repo, PNPM_SKIPPED);
        assert_eq!(code, Some(0), "keep = {keep}: {report:#}");
        assert!(
            !proven_ids(&report).contains(&"CHAT-002"),
            "keep = {keep}: {report:#}"
        );
    }
}

/// Two tests for `id`: one in the Vitest suite, which the fake `pnpm` passes on base and at
/// head, and one in the skipped Playwright suite.
#[cfg(unix)]
fn add_two_tests_for(repo: &Repo, id: &str) {
    let r = repo.path();
    write(
        r,
        "apps/api/src/auth.test.ts",
        &format!("// spec: {id}\nit(\"refreshes\", () => {{ expect(1).toBe(1) }})\n"),
    );
    write(
        r,
        "apps/app/e2e/chat.spec.ts",
        &CHAT_SPEC_TS.replace("CHAT-002", id),
    );
    repo.commit("tests");
}

#[cfg(unix)]
#[test]
fn gate_272_one_unverifiable_test_is_enough_to_lose_green_keep() {
    let repo = repo();
    write(
        repo.path(),
        "openspec/specs/auth/spec.md",
        &format!(
            "{BASE_SPEC}\n#### Scenario: PAY-012 [keep] Keeps the total\n\
             - **WHEN** x\n- **THEN** y\n"
        ),
    );
    add_two_tests_for(&repo, "PAY-012");
    let flag = "--allow-unverifiable";

    let out = gate_output(&repo, PNPM_SKIPPED, &[flag, "--json"]);
    let report: serde_json::Value =
        serde_json::from_slice(&out.stdout).unwrap_or_else(|e| panic!("{e}: {out:?}"));
    assert_eq!(out.status.code(), Some(0), "{report:#}");
    assert_eq!(report["pass"], true, "{report:#}");
    assert!(!proven_ids(&report).contains(&"PAY-012"), "{report:#}");
    assert_eq!(
        report["summary"], NONE_PROVEN_ONE_UNVERIFIABLE,
        "{report:#}"
    );

    let out = gate_output(&repo, PNPM_SKIPPED, &[flag, "--format", "markdown"]);
    let md = String::from_utf8(out.stdout).unwrap();
    let rows = table_rows(&md, "PAY-012");
    assert_eq!(rows.len(), 1, "{md}");
    assert!(rows[0].starts_with("| PAY-012 | unverifiable |"), "{md}");
}

#[cfg(unix)]
#[test]
fn gate_273_an_accepted_unverifiable_test_is_not_green_linked() {
    let repo = repo_with(&accepting_config(), BUGGY, false);
    repo.git(&["checkout", "-q", "main"]);
    write(
        repo.path(),
        "openspec/specs/staff/spec.md",
        "## Requirements\n\n### Requirement: Staff\nThe system SHALL list staff.\n\n\
         #### Scenario: STAFF-063 Lists admins\n- **WHEN** x\n- **THEN** y\n",
    );
    repo.commit("STAFF-063 spec");
    repo.git(&["checkout", "-q", "-B", "feature"]);
    add_two_tests_for(&repo, "STAFF-063");

    let (code, report) = gate_json(&repo, PNPM_SKIPPED);
    assert_eq!(code, Some(0), "{report:#}");
    assert_eq!(report["pass"], true, "{report:#}");
    assert!(!proven_ids(&report).contains(&"STAFF-063"), "{report:#}");

    let out = gate_output(&repo, PNPM_SKIPPED, &["--format", "markdown"]);
    let md = String::from_utf8(out.stdout).unwrap();
    let rows = table_rows(&md, "STAFF-063");
    assert_eq!(rows.len(), 1, "{md}");
    assert!(rows[0].starts_with("| STAFF-063 | unverifiable |"), "{md}");
    assert!(!md.contains("green:linked"), "{md}");
}

#[cfg(unix)]
#[test]
fn gate_274_the_pr_comment_does_not_list_an_unverifiable_keep_scenario_as_kept() {
    for keep in [true, false] {
        let repo = repo_with(&accepting_config(), BUGGY, false);
        add_chat_002_marked(&repo, keep);

        let out = gate_output(&repo, PNPM_SKIPPED, &["--format", "markdown"]);
        let code = out.status.code();
        let md = String::from_utf8(out.stdout).unwrap();
        assert_eq!(code, Some(0), "keep = {keep}: {md}");
        // Evidence `unverifiable`, and an empty fix column.
        assert_eq!(
            table_rows(&md, "CHAT-002"),
            vec!["| CHAT-002 | unverifiable | `sends a message` |  |"],
            "keep = {keep}: {md}"
        );
        assert!(!md.contains("Kept behaviour"), "keep = {keep}: {md}");
        assert!(!md.contains("green (exempt)"), "keep = {keep}: {md}");
    }
}

/// Writes AUTH-004's Vitest test, which fails its assertion on base, and the fix.
#[cfg(unix)]
fn write_red_auth_004(repo: &Repo) {
    write(repo.path(), "apps/api/src/auth.test.ts", TEST);
    write(repo.path(), "apps/api/src/auth.ts", FIXED);
}

#[cfg(unix)]
#[test]
fn gate_275_a_red_test_still_proves_a_scenario_with_an_unverifiable_one() {
    let repo = repo_with(&accepting_config(), BUGGY, false);
    write(
        repo.path(),
        "openspec/specs/auth/spec.md",
        &format!("{BASE_SPEC}{AUTH_004}"),
    );
    write_red_auth_004(&repo);
    write(
        repo.path(),
        "apps/app/e2e/chat.spec.ts",
        &CHAT_SPEC_TS.replace("CHAT-002", "AUTH-004"),
    );
    repo.commit("AUTH-004");

    let bin = tempfile::tempdir().unwrap();
    let (mut cmd, _) = gate(&repo, &bin);
    cmd.assert()
        .success()
        .stdout(predicate::str::starts_with(
            "gate: pass — 1 scenario proven (1 red:assert)\n",
        ))
        .stdout(predicate::str::contains(
            "warn    unverifiable AUTH-004 sends a message (needs staging API)",
        ));
}

#[cfg(unix)]
#[test]
fn gate_277_the_pass_line_counts_proven_and_unverifiable_scenarios_together() {
    let repo = repo_with(&accepting_config(), BUGGY, false);
    write(
        repo.path(),
        "openspec/specs/auth/spec.md",
        &format!("{BASE_SPEC}{AUTH_004}{CHAT_002}"),
    );
    write_red_auth_004(&repo);
    write(repo.path(), "apps/app/e2e/chat.spec.ts", CHAT_SPEC_TS);
    repo.commit("AUTH-004, CHAT-002");

    let bin = tempfile::tempdir().unwrap();
    let (mut cmd, _) = gate(&repo, &bin);
    cmd.assert().success().stdout(predicate::str::starts_with(
        "gate: pass — 1 scenario proven (1 red:assert); 1 unverifiable\n",
    ));
}

// GATE-304..309 (gate-skipped-unverifiable): same-named tests of one scenario each have their
// own base result.

/// A fake `pnpm` whose Playwright run passes `sends a message`, and whose vitest run reports
/// each `it("<name>", ...)` line of the package's `src/*.test.ts` files: it passes when the
/// source beside the file (`x.ts` for `x.test.ts`) holds the line's `toContain('<text>')`, and
/// otherwise fails its assertion.
#[cfg(unix)]
const PNPM_EACH_TEST: &str = r#"#!/bin/sh
[ "$1" = install ] && exit 0
if [ "$2" = playwright ]; then
  printf '<testsuites><testsuite name="e2e"><testcase classname="e2e/chat.spec.ts" name="sends a message"/></testsuite></testsuites>' > "$PLAYWRIGHT_JUNIT_OUTPUT_NAME"
  exit 0
fi
out=""
for a in "$@"; do
  case "$a" in --outputFile.junit=*) out="${a#--outputFile.junit=}" ;; esac
done
body=""
code=0
for f in src/*.test.ts; do
  [ -f "$f" ] || continue
  while IFS= read -r line; do
    case "$line" in 'it("'*) ;; *) continue ;; esac
    name=${line#it(\"}
    name=${name%%\"*}
    want=${line#*toContain(\'}
    want=${want%%\'*}
    case_="<testcase classname=\"$f\" name=\"$name\""
    if grep -qF -- "$want" "${f%.test.ts}.ts"; then
      body="$body$case_/>"
    else
      body="$body$case_><failure message=\"AssertionError: expected source to contain $want\"/></testcase>"
      code=1
    fi
  done < "$f"
done
printf '<testsuites><testsuite name="vitest">%s</testsuite></testsuites>' "$body" > "$out"
exit $code
"#;

/// Two running Vitest suites, `apps/api` listed first.
#[cfg(unix)]
const TWO_VITEST: &str = "schema = 1\n\
    \n[[package]]\npath = \"apps/api\"\nsources = [\"apps/api/src/**\"]\n\n\
    [[package.suite]]\nrunner = \"vitest\"\ntests = [\"apps/api/src/**/*.test.ts\"]\n\
    \n[[package]]\npath = \"apps/app\"\nsources = [\"apps/app/src/**\"]\n\n\
    [[package.suite]]\nrunner = \"vitest\"\ntests = [\"apps/app/src/**/*.test.ts\"]\n";

#[cfg(unix)]
const API_CHAT: &str = "apps/api/src/chat.ts";
#[cfg(unix)]
const APP_CHAT: &str = "apps/app/src/chat.ts";
#[cfg(unix)]
const API_CHAT_TEST: &str = "apps/api/src/chat.test.ts";
#[cfg(unix)]
const APP_CHAT_TEST: &str = "apps/app/src/chat.test.ts";

/// A `chat.ts` whose `send` returns `result`.
#[cfg(unix)]
fn send_returns(result: &str) -> String {
    format!("export const send = () => '{result}'\n")
}

/// CHAT-002's Vitest test `sends a message`, which expects `send` to return `want`.
#[cfg(unix)]
fn sends_a_message(want: &str) -> String {
    format!(
        "import {{ send }} from './chat'\n\n// spec: CHAT-002\n\
         it(\"sends a message\", () => {{ expect(send()).toContain('{want}') }})\n"
    )
}

/// A repository built with `config`, with `files` committed on `main`, on branch `feature`.
#[cfg(unix)]
fn repo_on_base(config: &str, files: &[(&str, &str)]) -> Repo {
    let repo = repo_with(config, BUGGY, false);
    repo.git(&["checkout", "-q", "main"]);
    for (path, content) in files {
        write(repo.path(), path, content);
    }
    repo.commit("base files");
    repo.git(&["checkout", "-q", "-B", "feature"]);
    repo
}

/// Adds scenario CHAT-002 to the specs.
#[cfg(unix)]
fn add_chat_002_spec(repo: &Repo) {
    write(
        repo.path(),
        "openspec/specs/auth/spec.md",
        &format!("{BASE_SPEC}{CHAT_002}"),
    );
}

/// The two Vitest suites, whose `send` returns `api` and `app` on base and `sent` at head,
/// after a change that adds CHAT-002 with a test `sends a message` in each.
#[cfg(unix)]
fn two_vitest_chat(api: &str, app: &str) -> Repo {
    let repo = repo_on_base(
        TWO_VITEST,
        &[
            (API_CHAT, &send_returns(api)),
            (APP_CHAT, &send_returns(app)),
        ],
    );
    add_chat_002_spec(&repo);
    for path in [API_CHAT, APP_CHAT] {
        write(repo.path(), path, &send_returns("sent"));
    }
    for path in [API_CHAT_TEST, APP_CHAT_TEST] {
        write(repo.path(), path, &sends_a_message("sent"));
    }
    repo.commit("CHAT-002");
    repo
}

/// How many lines of `out` are exactly `line`.
#[cfg(unix)]
fn count(out: &str, line: &str) -> usize {
    out.lines().filter(|l| *l == line).count()
}

#[cfg(unix)]
#[test]
fn gate_304_a_running_suite_s_result_doesn_t_replace_a_skipped_test_s() {
    // `send` returns `base` in the Vitest suite on the merge base, whose config is `config`.
    let chat = |config: &str, base: &str| {
        let repo = repo_on_base(config, &[(API_CHAT, &send_returns(base))]);
        add_chat_002_spec(&repo);
        write(repo.path(), API_CHAT, &send_returns("sent"));
        write(repo.path(), API_CHAT_TEST, &sends_a_message("sent"));
        write(repo.path(), "apps/app/e2e/chat.spec.ts", CHAT_SPEC_TS);
        repo.commit("CHAT-002");
        gate_text(&repo, PNPM_EACH_TEST)
    };
    let fail = format!("fail    {CHAT_LINE}");

    // The Vitest test fails its assertion on base.
    let (code, out) = chat(CONFIG, "");
    assert_eq!(code, Some(1), "{out}");
    assert_eq!(count(&out, &fail), 1, "{out}");

    // It passes on base instead: a line for each test.
    let (code, out) = chat(CONFIG, "sent");
    assert_eq!(code, Some(1), "{out}");
    assert_eq!(
        count(&out, "fail    green-on-base CHAT-002 sends a message"),
        1,
        "{out}"
    );
    assert_eq!(count(&out, &fail), 1, "{out}");

    // It fails on base, and the merge base's Playwright suite accepts.
    let (code, out) = chat(&accepting_config(), "");
    assert_eq!(code, Some(0), "{out}");
    assert_eq!(
        out.lines().next(),
        Some("gate: pass — 1 scenario proven (1 red:assert)"),
        "{out}"
    );
    assert_eq!(count(&out, &format!("warn    {CHAT_LINE}")), 1, "{out}");
}

#[cfg(unix)]
#[test]
fn gate_305_keep_same_named_tests_that_all_fail_on_base_prove_the_scenario() {
    let repo = two_vitest_chat("", "");
    let (code, out) = gate_text(&repo, PNPM_EACH_TEST);
    assert_eq!(code, Some(0), "{out}");
    assert_eq!(
        out.lines().next(),
        Some("gate: pass — 1 scenario proven (1 red:assert)"),
        "{out}"
    );
}

#[cfg(unix)]
#[test]
fn gate_306_a_same_named_passing_test_doesn_t_hide_a_weakened_one() {
    let repo = repo_on_base(
        TWO_VITEST,
        &[(API_CHAT, &send_returns("")), (APP_CHAT, &send_returns(""))],
    );
    add_chat_002_spec(&repo);
    for path in [API_CHAT_TEST, APP_CHAT_TEST] {
        write(repo.path(), path, &sends_a_message("sent"));
    }
    repo.commit("test(CHAT-002): red");
    // `apps/api` now queues: its committed test fails on this code, the weakened one passes.
    write(repo.path(), API_CHAT, &send_returns("queued"));
    write(repo.path(), APP_CHAT, &send_returns("sent"));
    repo.commit("feat(CHAT-002): green");
    write(repo.path(), API_CHAT_TEST, &sends_a_message("queued"));
    repo.commit("chore: expect a queued message");

    let (code, out) = gate_text(&repo, PNPM_EACH_TEST);
    assert_eq!(code, Some(1), "{out}");
    let weakened = out
        .lines()
        .filter(|l| l.starts_with("fail    test-weakened CHAT-002 sends a message"))
        .count();
    assert_eq!(weakened, 1, "{out}");
}

#[cfg(unix)]
#[test]
fn gate_307_a_new_test_isn_t_untouched_because_a_same_named_one_is() {
    const AUTH_005: &str =
        "\n#### Scenario: AUTH-005 Refreshes a token\n- **WHEN** x\n- **THEN** y\n";
    const API: &str = "apps/api/src/auth.ts";
    const APP: &str = "apps/app/src/auth.ts";
    const API_TEST: &str = "apps/api/src/auth.test.ts";
    // AUTH-005's test `name`, which expects `refresh` to return `want`.
    let test = |name: &str, want: &str| {
        format!(
            "// spec: AUTH-005\nit(\"{name}\", () => {{ expect(refresh()).toContain('{want}') }})\n"
        )
    };
    let import = "import { refresh } from './auth'\n\n";
    let unedited = format!("{import}{}", test("refreshes", "token"));
    let returns = |result: &str| format!("export const refresh = () => '{result}'\n");
    // The change rewords AUTH-005, writes `api_test` as `apps/api`'s tests and adds another
    // `refreshes` to `apps/app`, which expects `app_wants`.
    let reworded = |api_test: &str, app_wants: &str| {
        let repo = repo_on_base(
            TWO_VITEST,
            &[
                (
                    "openspec/specs/auth/spec.md",
                    &format!("{BASE_SPEC}{AUTH_005}"),
                ),
                (API, &returns("token")),
                (APP, &returns("session")),
                (API_TEST, &unedited),
            ],
        );
        let spec = format!(
            "{BASE_SPEC}{}",
            AUTH_005.replace("**THEN** y", "**THEN** y, unless it has expired")
        );
        write(repo.path(), "openspec/specs/auth/spec.md", &spec);
        write(repo.path(), API, &returns("token, rejected"));
        write(repo.path(), APP, &returns("session, renewed"));
        write(repo.path(), API_TEST, api_test);
        write(
            repo.path(),
            "apps/app/src/auth.test.ts",
            &format!("{import}{}", test("refreshes", app_wants)),
        );
        repo.commit("AUTH-005");
        gate_text(&repo, PNPM_EACH_TEST)
    };
    let green = "green-on-base AUTH-005 refreshes";

    // `rejects expired` is the red test; `apps/app`'s `refreshes` passes on base.
    let api_test = format!("{unedited}\n{}", test("rejects expired", "rejected"));
    let (code, out) = reworded(&api_test, "session");
    assert_eq!(code, Some(1), "{out}");
    assert_eq!(count(&out, &format!("fail    {green}")), 1, "{out}");
    let untouched = format!("info    {green} (untouched; AUTH-005 is proven by rejects expired)");
    assert_eq!(count(&out, &untouched), 1, "{out}");

    // The only red test is `apps/app`'s new `refreshes`.
    let (code, out) = reworded(&unedited, "renewed");
    assert_eq!(code, Some(0), "{out}");
    assert_eq!(
        out.lines().next(),
        Some("gate: pass — 1 scenario proven (1 red:assert)"),
        "{out}"
    );
    let untouched = format!("info    {green} (untouched; AUTH-005 is proven by refreshes)");
    assert_eq!(count(&out, &untouched), 1, "{out}");
}

#[cfg(unix)]
#[test]
fn gate_308_a_running_suite_s_green_result_isn_t_replaced_by_another_s_red_one() {
    let repo = two_vitest_chat("sent", "");
    let (code, out) = gate_text(&repo, PNPM_EACH_TEST);
    assert_eq!(code, Some(1), "{out}");
    assert_eq!(
        count(&out, "fail    green-on-base CHAT-002 sends a message"),
        1,
        "{out}"
    );
}

#[test]
fn gate_309_a_running_cargo_test_doesn_t_replace_a_skipped_one_s_line() {
    const BUGGY_ADD: &str = "pub fn add(a: i32, b: i32) -> i32 { a - b }\n";
    const ADD: &str = "pub fn add(a: i32, b: i32) -> i32 { a + b }\n";
    let repo = Repo::with_lib("");
    let r = repo.path();
    std::fs::remove_file(r.join("src/lib.rs")).unwrap();
    repo.write(
        "Cargo.toml",
        "[workspace]\nmembers = [\"alpha\", \"beta\"]\nresolver = \"2\"\n",
    );
    let mut config = "schema = 1\n".to_string();
    for (name, red_on_base) in [
        (
            "alpha",
            "red_on_base = \"skip\"\nreason = \"needs staging\"\n",
        ),
        ("beta", ""),
    ] {
        repo.write(
            &format!("{name}/Cargo.toml"),
            &format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n"),
        );
        repo.write(&format!("{name}/src/lib.rs"), BUGGY_ADD);
        config.push_str(&format!(
            "\n[[package]]\npath = \"{name}\"\nsources = [\"{name}/src/**\"]\n\n\
             [[package.suite]]\nrunner = \"cargo\"\ntests = [\"{name}/tests/**\"]\n{red_on_base}"
        ));
    }
    repo.write("specjutsu.toml", &config);
    repo.commit("two packages");
    repo.branch("feature");
    repo.add_change("math", &[("MATH-001", "Add")]);
    for name in ["alpha", "beta"] {
        repo.write(&format!("{name}/src/lib.rs"), ADD);
        repo.write(
            &format!("{name}/tests/add.rs"),
            &format!("#[test]\nfn math_001_adds() {{ assert_eq!({name}::add(2, 2), 4); }}\n"),
        );
    }
    repo.commit("MATH-001");

    let out = Command::cargo_bin("sj")
        .unwrap()
        .args(["gate", "--base", "main", "--root"])
        .arg(r)
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(1), "{stdout}{stderr}");
    assert!(
        stdout.contains("fail    unverifiable MATH-001 math_001_adds (needs staging)\n"),
        "{stdout}{stderr}"
    );
}

/// A fake `pnpm` whose Playwright run passes `chat_002_inline` and `chat_002_no_target`.
#[cfg(unix)]
const PNPM_NAMED_AS_CARGO: &str = r#"#!/bin/sh
printf '<testsuites><testsuite name="e2e"><testcase classname="e2e/chat.spec.ts" name="chat_002_inline"/><testcase classname="e2e/chat.spec.ts" name="chat_002_no_target"/></testsuite></testsuites>' > "$PLAYWRIGHT_JUNIT_OUTPUT_NAME"
exit 0
"#;

/// An accepting skipped suite's tests share their names with two `cargo` tests of a running
/// suite that can't run on base: an inline one, and one whose test target is missing there.
#[cfg(unix)]
#[test]
fn gate_304_an_unverifiable_cargo_test_doesn_t_stop_a_same_named_skipped_one_being_accepted() {
    let repo = Repo::with_lib("");
    let manifest = std::fs::read_to_string(repo.path().join("Cargo.toml")).unwrap();
    repo.write(
        "Cargo.toml",
        &manifest.replace(
            "\n[workspace]\n",
            "autotests = false\n\n[[test]]\nname = \"it\"\npath = \"tests/it.rs\"\n\n[workspace]\n",
        ),
    );
    repo.write("tests/it.rs", "");
    repo.write("pnpm-lock.yaml", "");
    repo.write(
        "specjutsu.toml",
        &format!(
            "schema = 1\n\n[[package]]\npath = \".\"\nsources = [\"src/**\"]\n\n\
             [[package.suite]]\nrunner = \"cargo\"\ntests = [\"**/*.rs\"]\n{APP_ACCEPTING}"
        ),
    );
    repo.commit("a running cargo suite and an accepting Playwright suite");
    repo.branch("feature");
    repo.add_change("chat", &[("CHAT-002", "Sends a message")]);
    repo.write(
        "src/lib.rs",
        "#[test]\nfn chat_002_inline() { assert_eq!(1 + 1, 2); }\n",
    );
    // Cargo builds this file only as `mod math` of target `it`: there is no target `math`.
    repo.write("tests/it.rs", "mod math;\n");
    repo.write(
        "tests/math.rs",
        "#[test]\nfn chat_002_no_target() { assert_eq!(1 + 1, 2); }\n",
    );
    repo.write(
        "apps/app/e2e/chat.spec.ts",
        &["chat_002_inline", "chat_002_no_target"]
            .map(|name| {
                format!("// spec: CHAT-002\ntest(\"{name}\", async ({{ page }}) => {{ await expect(page).toBeTruthy() }})\n")
            })
            .concat(),
    );
    repo.commit("CHAT-002");

    let (code, out) = gate_text(&repo, PNPM_NAMED_AS_CARGO);
    assert_eq!(code, Some(1), "{out}");
    for (name, why) in [
        (
            "chat_002_inline",
            "inline test; move it to tests/ so it can run on base",
        ),
        ("chat_002_no_target", "no test target `math` on base"),
    ] {
        let line = format!("unverifiable CHAT-002 {name}");
        // The `cargo` test's own line fails the gate, and the skipped test's is a warning.
        assert_eq!(count(&out, &format!("fail    {line} ({why})")), 1, "{out}");
        assert_eq!(
            count(&out, &format!("warn    {line} (needs staging API)")),
            1,
            "{out}"
        );
    }
}
