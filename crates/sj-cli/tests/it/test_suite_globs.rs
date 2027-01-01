//! RUN-093..097 (specjutsu/changes/suite-by-globs): `sj test` with several suites of one runner
//! in a package. RUN-098..101 (specjutsu/changes/one-cargo-run): one `sj test` runs Cargo once.
//!
//! A shell script committed under `tools/` stands in for Vitest or Playwright (Unix only). Each
//! suite's `command` runs it, and it logs one line per run to `FAKE_LOG`.

#![cfg_attr(not(unix), allow(dead_code))]

use assert_cmd::Command;
use predicates::prelude::*;

use crate::support::Repo;

/// `sj test <args>`, the fakes logging to `log`.
fn sj_test(repo: &Repo, log: &std::path::Path, args: &[&str]) -> assert_cmd::assert::Assert {
    let mut cmd = Command::cargo_bin("sj").unwrap();
    for name in ["CI", "GITHUB_ACTIONS", "CARGO_TARGET_DIR", "STAGE"] {
        cmd.env_remove(name);
    }
    cmd.arg("test")
        .args(args)
        .arg("--root")
        .arg(repo.path())
        .env("FAKE_LOG", log)
        .assert()
}

fn log_lines(log: &std::path::Path) -> Vec<String> {
    std::fs::read_to_string(log)
        .unwrap_or_default()
        .lines()
        .map(String::from)
        .collect()
}

/// A repo without Cargo, with the scenario CHAT-002 and `apps/app` holding `suites`.
#[cfg(unix)]
fn app(suites: &str) -> Repo {
    let repo = Repo {
        dir: tempfile::tempdir().unwrap(),
    };
    repo.git(&["init", "-q", "-b", "main"]);
    repo.write(
        "specjutsu.toml",
        &format!(
            "schema = 1\nspec_root = \"openspec\"\n\n[[package]]\npath = \"apps/app\"\n\
             sources = [\"apps/app/src/**\"]\n{suites}"
        ),
    );
    repo.write(
        "openspec/specs/chat/spec.md",
        "## Requirements\n\n### Requirement: R\nThe system SHALL send.\n\n\
         #### Scenario: CHAT-002 Send a message\n- **WHEN** x\n- **THEN** y\n",
    );
    repo
}

/// A suite of `runner` for `tests`, plus the lines of `extra`.
fn suite(runner: &str, tests: &str, extra: &str) -> String {
    format!("\n[[package.suite]]\nrunner = \"{runner}\"\ntests = [\"{tests}\"]\n{extra}")
}

/// Two `vitest` suites, `first/` and `second/`, both run by `tools/vitest.sh`, each with its own
/// `STAGE`. CHAT-002's only test is in the second.
#[cfg(unix)]
fn two_vitest_suites(script: &str) -> Repo {
    let own = |stage: &str| {
        format!("command = \"sh ../../tools/vitest.sh\"\nenv = {{ STAGE = \"{stage}\" }}\n")
    };
    let repo = app(&format!(
        "{}{}",
        suite("vitest", "apps/app/first/**", &own("first")),
        suite("vitest", "apps/app/second/**", &own("second")),
    ));
    repo.write("tools/vitest.sh", script);
    repo.write("apps/app/first/other.test.ts", "it(\"other\", () => {})\n");
    repo.write(
        "apps/app/second/send.test.ts",
        "it(\"CHAT-002 sends\", () => {})\n",
    );
    repo
}

#[cfg(unix)]
#[test]
fn run_093_a_scenario_run_uses_each_tests_own_suite() {
    let repo = two_vitest_suites(
        r#"for a in "$@"; do
  case "$a" in --outputFile.junit=*) out="${a#--outputFile.junit=}" ;; esac
done
echo "${STAGE:-none} $*" >> "$FAKE_LOG"
printf '<testsuites><testsuite name="vitest"><testcase classname="second/send.test.ts" name="CHAT-002 sends"/></testsuite></testsuites>' > "$out"
"#,
    );
    let out = tempfile::tempdir().unwrap();
    let log = out.path().join("calls.log");

    let assert = sj_test(&repo, &log, &["CHAT-002"]);

    // One run, with the second suite's env: the first suite doesn't run.
    let calls = log_lines(&log);
    assert_eq!(calls.len(), 1, "{calls:#?}");
    assert!(
        calls[0].starts_with("second run ")
            && calls[0].ends_with(" second/send.test.ts -t CHAT-002 sends"),
        "{calls:#?}"
    );
    assert.success().stdout("test: pass — 1 passed\n");
}

#[cfg(unix)]
#[test]
fn run_094_a_suite_scope_runs_every_suite_of_the_runner() {
    let own = |tag: &str| format!("command = \"sh ../../tools/pw.sh {tag}\"\n");
    let repo = app(&format!(
        "{}{}",
        suite("playwright", "apps/app/first/**", &own("first")),
        suite("playwright", "apps/app/second/**", &own("second")),
    ));
    repo.write(
        "tools/pw.sh",
        r#"tag="$1"
shift
echo "$tag $*" >> "$FAKE_LOG"
printf '<testsuites><testsuite name="e2e"><testcase classname="%s/chat.spec.ts" name="%s passes"/></testsuite></testsuites>' "$tag" "$tag" > "$PLAYWRIGHT_JUNIT_OUTPUT_NAME"
"#,
    );
    for tag in ["first", "second"] {
        repo.write(
            &format!("apps/app/{tag}/chat.spec.ts"),
            &format!("test(\"{tag} passes\", async () => {{}})\n"),
        );
    }
    let out = tempfile::tempdir().unwrap();
    let log = out.path().join("calls.log");

    let assert = sj_test(&repo, &log, &["apps/app:playwright"]);

    let mut calls = log_lines(&log);
    calls.sort();
    assert_eq!(
        calls,
        [
            "first test --reporter=junit",
            "second test --reporter=junit"
        ]
    );
    assert.success().stdout("test: pass — 2 passed\n");
}

/// A Cargo package with two `cargo` suites, one passing test in each, in a project that also has
/// a `vitest` suite.
fn two_cargo_suites() -> Repo {
    let repo = Repo::with_lib("pub fn answer() -> i32 { 2 }\n");
    repo.write(
        "specjutsu.toml",
        &format!(
            "schema = 1\nspec_root = \"openspec\"\n\n[[package]]\npath = \".\"\n\
             sources = [\"src/**\"]\n{}{}\n[[package]]\npath = \"web\"\n\
             sources = [\"web/src/**\"]\n{}",
            suite("cargo", "tests/unit*.rs", ""),
            suite("cargo", "tests/live*.rs", ""),
            suite("vitest", "web/src/**/*.test.ts", ""),
        ),
    );
    repo.write(
        "openspec/specs/math/spec.md",
        "## Requirements\n\n### Requirement: Math\nThe system SHALL do math.\n\n\
         #### Scenario: MATH-001 Answer\n- **WHEN** x\n- **THEN** y\n",
    );
    repo.write(
        "tests/unit.rs",
        "#[test]\nfn math_001_answers_in_a_unit_test() {\n    assert_eq!(demo::answer(), 2);\n}\n",
    );
    repo.write(
        "tests/live.rs",
        "#[test]\nfn math_001_answers_in_a_live_test() {\n    assert_eq!(demo::answer(), 2);\n}\n",
    );
    repo
}

#[test]
fn run_095_two_cargo_suites_of_a_package_run_cargo_once_for_a_scenario() {
    let repo = two_cargo_suites();
    let out = tempfile::tempdir().unwrap();

    sj_test(&repo, &out.path().join("calls.log"), &["MATH-001"])
        .success()
        .stdout(predicate::str::starts_with("test: pass — 2 passed\n"));
}

#[test]
fn run_096_a_cargo_suite_scope_runs_cargo_once() {
    let repo = two_cargo_suites();
    let out = tempfile::tempdir().unwrap();

    sj_test(&repo, &out.path().join("calls.log"), &[".:cargo"])
        .success()
        .stdout(predicate::str::starts_with("test: pass — 2 passed\n"));
}

#[cfg(unix)]
#[test]
fn run_097_a_sibling_suites_run_gives_a_tests_result_no_scenario_id() {
    // Both commands report the whole package; CHAT-002's test passes only with the second
    // suite's `STAGE`.
    let repo = two_vitest_suites(
        r#"for a in "$@"; do
  case "$a" in --outputFile.junit=*) out="${a#--outputFile.junit=}" ;; esac
done
failure='<failure message="expected sent"/>'
code=1
if [ "$STAGE" = second ]; then failure=""; code=0; fi
printf '<testsuites><testsuite name="vitest"><testcase classname="first/other.test.ts" name="other"/><testcase classname="second/send.test.ts" name="CHAT-002 sends">%s</testcase></testsuite></testsuites>' "$failure" > "$out"
exit $code
"#,
    );
    let out = tempfile::tempdir().unwrap();

    let assert = sj_test(&repo, &out.path().join("calls.log"), &["--json"]).code(1);

    let report: serde_json::Value = serde_json::from_slice(&assert.get_output().stdout).unwrap();
    let mut results: Vec<(&str, Vec<&str>)> = report["tests"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|t| {
            let path = t["path"].as_str().unwrap();
            path.ends_with("second/send.test.ts::CHAT-002 sends")
        })
        .map(|t| {
            let ids = t["ids"].as_array().unwrap();
            (
                t["result"].as_str().unwrap(),
                ids.iter().map(|i| i.as_str().unwrap()).collect(),
            )
        })
        .collect();
    results.sort();
    assert_eq!(
        results,
        [("failed", vec![]), ("passed", vec!["CHAT-002"])],
        "{report:#}"
    );
}

/// A `vitest` command for a suite with no test files: it writes an empty report.
#[cfg(unix)]
const NO_TESTS: &str = r#"for a in "$@"; do
  case "$a" in --outputFile.junit=*) out="${a#--outputFile.junit=}" ;; esac
done
printf '<testsuites></testsuites>' > "$out"
"#;

/// The `web` package of a project: a `vitest` suite with no test files, run by `NO_TESTS`.
#[cfg(unix)]
fn add_empty_vitest_suite(repo: &Repo) {
    let toml = std::fs::read_to_string(repo.path().join("specjutsu.toml")).unwrap();
    repo.write(
        "specjutsu.toml",
        &toml.replace(
            "tests = [\"web/src/**/*.test.ts\"]\n",
            "tests = [\"web/src/**/*.test.ts\"]\ncommand = \"sh ../tools/vitest.sh\"\n",
        ),
    );
    repo.write("tools/vitest.sh", NO_TESTS);
    repo.write("web/src/.gitkeep", "");
}

#[cfg(unix)]
#[test]
fn run_098_two_cargo_suites_of_a_package_run_cargo_once_with_no_scope_or_the_package() {
    let repo = two_cargo_suites();
    add_empty_vitest_suite(&repo);
    let out = tempfile::tempdir().unwrap();

    for args in [&[][..], &["."][..]] {
        sj_test(&repo, &out.path().join("calls.log"), args)
            .success()
            .stdout(predicate::str::starts_with("test: pass — 2 passed\n"));
    }
}

/// A Cargo workspace of members `x` and `y`, neither depending on the other, each a package with
/// a `cargo` suite holding one passing test of MATH-001, in a project that also has a `vitest`
/// suite with no test files. Committed on `main`.
#[cfg(unix)]
fn cargo_suites_of_two_packages() -> Repo {
    let repo = Repo::with_lib("");
    std::fs::remove_file(repo.path().join("src/lib.rs")).unwrap();
    repo.write(
        "Cargo.toml",
        "[workspace]\nmembers = [\"x\", \"y\"]\nresolver = \"2\"\n",
    );
    let package = |path: &str, sources: &str, runner: &str, tests: &str| {
        format!(
            "\n[[package]]\npath = \"{path}\"\nsources = [\"{sources}\"]\n{}",
            suite(runner, tests, "")
        )
    };
    repo.write(
        "specjutsu.toml",
        &format!(
            "schema = 1\nspec_root = \"openspec\"\n{}{}{}",
            package("x", "x/src/**", "cargo", "x/tests/*.rs"),
            package("y", "y/src/**", "cargo", "y/tests/*.rs"),
            package("web", "web/src/**", "vitest", "web/src/**/*.test.ts"),
        ),
    );
    add_empty_vitest_suite(&repo);
    repo.write(
        "openspec/specs/math/spec.md",
        "## Requirements\n\n### Requirement: Math\nThe system SHALL do math.\n\n\
         #### Scenario: MATH-001 Answer\n- **WHEN** x\n- **THEN** y\n",
    );
    for name in ["x", "y"] {
        repo.write(
            &format!("{name}/Cargo.toml"),
            &format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n"),
        );
        repo.write(
            &format!("{name}/src/lib.rs"),
            "pub fn answer() -> i32 { 2 }\n",
        );
        repo.write(
            &format!("{name}/tests/t.rs"),
            &format!(
                "#[test]\nfn math_001_answers_in_{name}() {{\n    \
                 assert_eq!({name}::answer(), 2);\n}}\n"
            ),
        );
    }
    repo.commit("two members");
    repo
}

/// Runs `sj test <args> --json`, which passes, and returns `passed` and the names in `suites`
/// that are `cargo` suites.
#[cfg(unix)]
fn passed_and_cargo_suites(repo: &Repo, args: &[&str]) -> (u64, Vec<String>) {
    let out = tempfile::tempdir().unwrap();
    let args = [args, &["--json"]].concat();
    let assert = sj_test(repo, &out.path().join("calls.log"), &args).success();
    let report: serde_json::Value = serde_json::from_slice(&assert.get_output().stdout).unwrap();
    let cargo = report["suites"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["name"].as_str().unwrap())
        .filter(|name| name.ends_with(":cargo"))
        .map(String::from)
        .collect();
    (report["passed"].as_u64().unwrap(), cargo)
}

#[cfg(unix)]
#[test]
fn run_099_cargo_suites_of_two_packages_run_cargo_once() {
    let repo = cargo_suites_of_two_packages();

    assert_eq!(
        passed_and_cargo_suites(&repo, &[]),
        (2, vec!["x:cargo".to_string()])
    );
}

#[cfg(unix)]
#[test]
fn run_100_a_scenario_with_tests_in_two_packages_runs_cargo_once() {
    let repo = cargo_suites_of_two_packages();

    assert_eq!(
        passed_and_cargo_suites(&repo, &["MATH-001"]),
        (2, vec!["x:cargo".to_string()])
    );
}

#[cfg(unix)]
#[test]
fn run_101_an_affected_run_runs_cargo_once() {
    let repo = cargo_suites_of_two_packages();
    repo.branch("feature");
    // Only `y/src/lib.rs` changed since the merge-base.
    repo.write(
        "y/src/lib.rs",
        "pub fn answer() -> i32 { 2 }\npub fn other() {}\n",
    );

    assert_eq!(
        passed_and_cargo_suites(&repo, &["--affected"]),
        (1, vec!["x:cargo".to_string()])
    );
}
