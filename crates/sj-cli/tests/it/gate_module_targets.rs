//! `sj gate` for tests in a module of a test target
//! (specjutsu/changes/module-test-targets).

use crate::approved;
use crate::support;

use assert_cmd::Command;
use support::Repo;

const ADD_BUG: &str = "pub fn add(a: i32, b: i32) -> i32 { a - b }\n";
const ADD_OK: &str = "pub fn add(a: i32, b: i32) -> i32 { a + b }\n";
const AUTH_TEST: &str = "#[test]\nfn auth_004_adds() { assert_eq!(demo::add(2, 2), 4); }\n";

/// Exit code and stdout of `sj gate --base main` in `repo`.
fn gate(repo: &Repo) -> (Option<i32>, String) {
    run_gate(Command::cargo_bin("sj").unwrap(), repo)
}

fn run_gate(mut sj: Command, repo: &Repo) -> (Option<i32>, String) {
    let out = sj
        .arg("gate")
        .arg("--root")
        .arg(repo.path())
        .args(["--base", "main"])
        .output()
        .unwrap();
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
    )
}

/// A branch that adds AUTH-004 with its test in `tests/it/auth.rs` and sets the lib to
/// [`ADD_OK`], over a `main` whose lib is `base_lib`. The change is approved.
fn auth_004(base_lib: &str) -> Repo {
    let repo = Repo::with_lib(base_lib);
    repo.branch("feature");
    repo.add_change("auth", &[("AUTH-004", "Add")]);
    repo.write("src/lib.rs", ADD_OK);
    repo.write("tests/it/main.rs", "mod auth;\n");
    repo.write("tests/it/auth.rs", AUTH_TEST);
    approved::approve(repo.path(), "auth");
    repo.commit("feat(AUTH-004): green");
    repo
}

#[test]
fn gate_124_a_module_test_that_fails_its_assertion_on_base_is_red_assert() {
    let repo = auth_004(ADD_BUG);
    assert_eq!(
        gate(&repo),
        (
            Some(0),
            "gate: pass — 1 scenario proven (1 red:assert)\n".to_string()
        )
    );
}

#[test]
fn gate_125_a_module_test_that_passes_on_base_fails_the_gate() {
    let repo = auth_004(ADD_OK);
    let (code, out) = gate(&repo);
    assert_eq!(code, Some(1), "{out}");
    assert!(
        out.contains("fail    green-on-base AUTH-004 auth_004_adds"),
        "{out}"
    );
}

#[test]
fn gate_126_same_named_tests_in_two_modules_are_judged_separately() {
    let repo = Repo::with_lib(ADD_BUG);
    repo.branch("feature");
    repo.add_change("auth", &[("AUTH-004", "Add"), ("AUTH-005", "Zero")]);
    repo.write("src/lib.rs", ADD_OK);
    repo.write("tests/it/main.rs", "mod a;\nmod b;\n");
    repo.write(
        "tests/it/a.rs",
        "// spec: AUTH-004\n#[test]\nfn works() { assert_eq!(demo::add(2, 2), 4); }\n",
    );
    // 0 + 0 is 0 with the bug too, so this one passes on base.
    repo.write(
        "tests/it/b.rs",
        "// spec: AUTH-005\n#[test]\nfn works() { assert_eq!(demo::add(0, 0), 0); }\n",
    );
    repo.commit("feat(AUTH-004, AUTH-005): green");
    let (code, out) = gate(&repo);
    assert_eq!(code, Some(1), "{out}");
    assert!(
        out.contains("fail    green-on-base AUTH-005 works"),
        "{out}"
    );
    assert!(!out.contains("green-on-base AUTH-004"), "{out}");
}

#[test]
fn gate_127_only_the_tests_under_check_run_on_base() {
    // Outside the repo, so the head checkout and the base checkout append to the same file.
    let outside = tempfile::tempdir().unwrap();
    let marker = outside.path().join("runs");
    let repo = Repo::with_lib(ADD_BUG);
    repo.write("tests/it/main.rs", "mod other;\n");
    repo.write(
        "tests/it/other.rs",
        &format!(
            "#[test]\nfn unchanged() {{\n    use std::io::Write;\n    \
             let mut f = std::fs::OpenOptions::new()\n        \
             .create(true).append(true).open({marker:?}).unwrap();\n    \
             f.write_all(b\"ran\\n\").unwrap();\n}}\n"
        ),
    );
    repo.commit("an unchanged test");
    repo.branch("feature");
    repo.add_change("auth", &[("AUTH-004", "Add")]);
    repo.write("src/lib.rs", ADD_OK);
    repo.write("tests/it/main.rs", "mod auth;\nmod other;\n");
    repo.write("tests/it/auth.rs", AUTH_TEST);
    approved::approve(repo.path(), "auth");
    repo.commit("feat(AUTH-004): green");
    let (code, out) = gate(&repo);
    let runs = std::fs::read_to_string(&marker).unwrap_or_default();
    assert_eq!(
        (code, out.as_str(), runs.as_str()),
        (
            Some(0),
            "gate: pass — 1 scenario proven (1 red:assert)\n",
            "ran\n"
        )
    );
}

#[test]
fn gate_126_a_test_of_another_module_does_not_stand_in_for_one_that_did_not_run() {
    let repo = Repo::with_lib(ADD_BUG);
    repo.branch("feature");
    repo.add_change("auth", &[("AUTH-004", "Add")]);
    repo.write("src/lib.rs", ADD_OK);
    // The feature exists only at head, so the linked `works` is compiled out on base.
    let manifest = std::fs::read_to_string(repo.path().join("Cargo.toml")).unwrap();
    repo.write(
        "Cargo.toml",
        &format!("{manifest}\n[features]\ndefault = [\"new\"]\nnew = []\n"),
    );
    repo.write(
        "tests/it/main.rs",
        "mod b;\n\n// spec: AUTH-004\n#[cfg(feature = \"new\")]\n#[test]\nfn works() { assert!(true); }\n",
    );
    // Unlinked, and fails on base: its result must not be taken for `works` of main.rs.
    repo.write(
        "tests/it/b.rs",
        "#[test]\nfn works() { assert_eq!(demo::add(2, 2), 4); }\n",
    );
    repo.commit("feat(AUTH-004): green");
    let (code, out) = gate(&repo);
    assert_eq!(code, Some(1), "{out}");
    assert!(out.contains("not-run-on-base AUTH-004 works"), "{out}");
}

/// Exit code and stdout of the gate, with `CARGO_TERM_COLOR` set to `color`, over a branch
/// whose AUTH-004 test is in a file that is no test target of its own.
fn gate_with_a_missing_target(color: &str) -> (Option<i32>, String) {
    let repo = Repo::with_lib(ADD_OK);
    let manifest = std::fs::read_to_string(repo.path().join("Cargo.toml")).unwrap();
    repo.write(
        "Cargo.toml",
        &manifest.replace(
            "\n[workspace]\n",
            "autotests = false\n\n[[test]]\nname = \"it\"\npath = \"tests/it.rs\"\n\n[workspace]\n",
        ),
    );
    repo.write("tests/it.rs", "");
    repo.commit("a declared test target");
    repo.branch("feature");
    repo.add_change("auth", &[("AUTH-004", "Add")]);
    // Cargo builds this file only as `mod math` of target `it`: there is no target `math`.
    repo.write("tests/it.rs", "mod math;\n");
    repo.write("tests/math.rs", AUTH_TEST);
    repo.commit("test(AUTH-004): adds");
    let mut sj = Command::cargo_bin("sj").unwrap();
    sj.env("CARGO_TERM_COLOR", color);
    run_gate(sj, &repo)
}

#[test]
fn gate_128_a_test_whose_target_does_not_exist_is_unverifiable() {
    let (code, out) = gate_with_a_missing_target("never");
    let failures: Vec<&str> = out
        .lines()
        .filter_map(|l| l.strip_prefix("fail"))
        .map(str::trim_start)
        .collect();
    assert_eq!(
        (code, failures),
        (
            Some(1),
            vec!["unverifiable AUTH-004 auth_004_adds (no test target `math` on base)"]
        ),
        "{out}"
    );
    assert!(!out.contains("proven ("), "{out}");
}

#[test]
fn gate_128_a_missing_target_is_unverifiable_when_cargo_colours_its_output() {
    let (code, out) = gate_with_a_missing_target("always");
    let failures: Vec<&str> = out
        .lines()
        .filter_map(|l| l.strip_prefix("fail"))
        .map(str::trim_start)
        .collect();
    assert_eq!(
        (code, failures),
        (
            Some(1),
            vec!["unverifiable AUTH-004 auth_004_adds (no test target `math` on base)"]
        ),
        "{out}"
    );
    assert!(!out.contains("proven ("), "{out}");
}

/// [`ADD_OK`] plus a `sub` that a base lib of [`ADD_OK`] does not have.
const ADD_AND_SUB: &str =
    "pub fn add(a: i32, b: i32) -> i32 { a + b }\npub fn sub(a: i32, b: i32) -> i32 { a - b }\n";

/// Exit code, failure lines and whole stdout of the gate, with `CARGO_TERM_COLOR` set to
/// `color`.
fn gate_failures(repo: &Repo, color: &str) -> (Option<i32>, Vec<String>, String) {
    let mut sj = Command::cargo_bin("sj").unwrap();
    sj.env("CARGO_TERM_COLOR", color);
    failures_of(sj, repo)
}

/// [`gate_failures`] for a `sj` with the environment a test needs.
fn failures_of(sj: Command, repo: &Repo) -> (Option<i32>, Vec<String>, String) {
    let (code, out) = run_gate(sj, repo);
    let failures = out
        .lines()
        .filter_map(|l| l.strip_prefix("fail"))
        .map(|l| l.trim_start().to_string())
        .collect();
    (code, failures, out)
}

/// The gate over a branch that adds AUTH-004 in `tests/it/a.rs`, whose test calls a `sub`
/// that base lacks, and AUTH-005 in `tests/it/b.rs`, whose test passes on base.
fn gate_with_a_sibling_compile_error(color: &str) -> (Option<i32>, Vec<String>, String) {
    let repo = Repo::with_lib(ADD_OK);
    repo.branch("feature");
    repo.add_change("auth", &[("AUTH-004", "Sub"), ("AUTH-005", "Add")]);
    repo.write("src/lib.rs", ADD_AND_SUB);
    repo.write("tests/it/main.rs", "mod a;\nmod b;\n");
    repo.write(
        "tests/it/a.rs",
        "#[test]\nfn auth_004_subtracts() { assert_eq!(demo::sub(4, 2), 2); }\n",
    );
    repo.write(
        "tests/it/b.rs",
        "#[test]\nfn auth_005_adds() { assert_eq!(demo::add(2, 2), 4); }\n",
    );
    repo.commit("feat(AUTH-004, AUTH-005): green");
    gate_failures(&repo, color)
}

#[test]
fn gate_129_a_passing_test_is_not_proven_by_a_sibling_modules_compile_error() {
    let (code, failures, out) = gate_with_a_sibling_compile_error("never");
    assert_eq!(
        (code, failures),
        (
            Some(1),
            vec!["green-on-base AUTH-005 auth_005_adds".to_string()]
        ),
        "{out}"
    );
}

#[test]
fn gate_129_a_sibling_modules_compile_error_is_isolated_when_cargo_colours_its_output() {
    let (code, failures, out) = gate_with_a_sibling_compile_error("always");
    assert_eq!(
        (code, failures),
        (
            Some(1),
            vec!["green-on-base AUTH-005 auth_005_adds".to_string()]
        ),
        "{out}"
    );
}

#[test]
fn gate_130_a_shared_helper_that_does_not_compile_on_base_proves_nothing() {
    let repo = Repo::with_lib(ADD_OK);
    repo.write("tests/it/main.rs", "");
    repo.commit("an empty module test target");
    repo.branch("feature");
    repo.add_change("auth", &[("AUTH-004", "Add")]);
    repo.write("src/lib.rs", ADD_AND_SUB);
    repo.write(
        "tests/it/main.rs",
        "mod a;\n\npub fn helper() -> i32 { demo::sub(4, 2) }\n",
    );
    repo.write(
        "tests/it/a.rs",
        "#[test]\nfn auth_004_adds() { assert_eq!(demo::add(2, 2), 4); }\n",
    );
    repo.commit("feat(AUTH-004): green");
    let (code, failures, out) = gate_failures(&repo, "never");
    assert_eq!(
        (code, failures),
        (
            Some(1),
            vec![
                "unverifiable AUTH-004 auth_004_adds (tests/it/main.rs does not compile on base)"
                    .to_string()
            ]
        ),
        "{out}"
    );
    assert!(!out.contains("proven ("), "{out}");
}

#[test]
fn gate_129_a_module_that_only_fails_once_a_sibling_is_emptied_is_unverifiable() {
    let repo = Repo::with_lib(ADD_OK);
    repo.branch("feature");
    repo.add_change("auth", &[("AUTH-004", "Sub"), ("AUTH-005", "Add")]);
    repo.write("src/lib.rs", ADD_AND_SUB);
    repo.write("tests/it/main.rs", "mod a;\nmod b;\n");
    repo.write(
        "tests/it/a.rs",
        "pub fn two() -> i32 { demo::add(1, 1) }\n\n\
         #[test]\nfn auth_004_subtracts() { assert_eq!(demo::sub(4, two()), 2); }\n",
    );
    // No error of its own on base: it stops compiling only when `a` is emptied.
    repo.write(
        "tests/it/b.rs",
        "#[test]\nfn auth_005_adds() { assert_eq!(demo::add(crate::a::two(), 2), 4); }\n",
    );
    repo.commit("feat(AUTH-004, AUTH-005): green");
    let (code, failures, out) = gate_failures(&repo, "never");
    assert_eq!(
        (code, failures),
        (
            Some(1),
            vec![
                "unverifiable AUTH-005 auth_005_adds (tests/it/a.rs does not compile on base)"
                    .to_string()
            ]
        ),
        "{out}"
    );
}

#[test]
fn gate_130_a_helper_module_that_does_not_compile_on_base_proves_nothing() {
    let repo = Repo::with_lib(ADD_OK);
    repo.write("tests/it/main.rs", "");
    repo.commit("an empty module test target");
    repo.branch("feature");
    repo.add_change("auth", &[("AUTH-004", "Add")]);
    repo.write("src/lib.rs", ADD_AND_SUB);
    repo.write("tests/it/main.rs", "mod common;\nmod a;\n");
    repo.write(
        "tests/it/common.rs",
        "pub fn two() -> i32 { demo::add(1, 1) }\npub fn helper() -> i32 { demo::sub(4, 2) }\n",
    );
    repo.write(
        "tests/it/a.rs",
        "#[test]\nfn auth_004_adds() { assert_eq!(demo::add(crate::common::two(), 2), 4); }\n",
    );
    repo.commit("feat(AUTH-004): green");
    let (code, failures, out) = gate_failures(&repo, "never");
    assert_eq!(
        (code, failures),
        (
            Some(1),
            vec![
                "unverifiable AUTH-004 auth_004_adds (tests/it/common.rs does not compile on base)"
                    .to_string()
            ]
        ),
        "{out}"
    );
    assert!(!out.contains("proven ("), "{out}");
}

#[test]
fn gate_129_a_test_in_a_child_of_a_module_that_does_not_compile_on_base_is_unverifiable() {
    let repo = Repo::with_lib(ADD_OK);
    repo.branch("feature");
    repo.add_change("auth", &[("AUTH-004", "Add")]);
    repo.write("src/lib.rs", ADD_AND_SUB);
    repo.write("tests/it/main.rs", "mod a;\n");
    repo.write(
        "tests/it/a.rs",
        "mod inner;\n\npub fn helper() -> i32 { demo::sub(4, 2) }\n",
    );
    repo.write(
        "tests/it/a/inner.rs",
        "#[test]\nfn auth_004_adds() { assert_eq!(demo::add(2, 2), 4); }\n",
    );
    repo.commit("feat(AUTH-004): green");
    let (code, failures, out) = gate_failures(&repo, "never");
    assert_eq!(
        (code, failures),
        (
            Some(1),
            vec![
                "unverifiable AUTH-004 auth_004_adds (tests/it/a.rs does not compile on base)"
                    .to_string()
            ]
        ),
        "{out}"
    );
    assert!(!out.contains("proven ("), "{out}");
}

#[test]
fn gate_131_a_sibling_test_that_crashes_the_binary_on_base_proves_nothing() {
    let repo = Repo::with_lib(ADD_BUG);
    repo.branch("feature");
    repo.add_change("auth", &[("AUTH-004", "Add"), ("AUTH-005", "Zero")]);
    repo.write("src/lib.rs", ADD_OK);
    repo.write("tests/it/main.rs", "mod a;\nmod b;\n");
    repo.write(
        "tests/it/a.rs",
        "#[test]\nfn auth_004_adds() {\n    \
         if demo::add(2, 2) != 4 {\n        std::process::abort();\n    }\n    assert_eq!(demo::add(2, 2), 4);\n}\n",
    );
    // Passes on base, but the abort in `a` ends the binary long before it can report.
    repo.write(
        "tests/it/b.rs",
        "#[test]\nfn auth_005_adds_zero() {\n    \
         std::thread::sleep(std::time::Duration::from_secs(3));\n    \
         assert_eq!(demo::add(0, 0), 0);\n}\n",
    );
    repo.commit("feat(AUTH-004, AUTH-005): green");
    let (code, failures, out) = gate_failures(&repo, "never");
    let auth_005: Vec<&String> = failures.iter().filter(|l| l.contains("AUTH-005")).collect();
    assert_eq!(
        (code, auth_005),
        (
            Some(1),
            vec![
                &"unverifiable AUTH-005 auth_005_adds_zero (test target `it` ended on base before reporting a result)"
                    .to_string()
            ]
        ),
        "{out}"
    );
    assert!(
        !out.lines()
            .any(|l| l.contains("AUTH-005") && l.contains("red:compile")),
        "{out}"
    );
    assert!(!out.contains("proven ("), "{out}");
}

#[test]
fn gate_132_a_module_in_a_folder_named_tests_belongs_to_its_target() {
    let repo = Repo::with_lib(ADD_OK);
    repo.branch("feature");
    repo.add_change("auth", &[("AUTH-004", "Add")]);
    repo.write("tests/it/main.rs", "mod tests {\n    mod math;\n}\n");
    repo.write("tests/it/tests/math.rs", AUTH_TEST);
    repo.commit("test(AUTH-004): adds");
    let (code, failures, out) = gate_failures(&repo, "never");
    assert_eq!(
        (code, failures),
        (
            Some(1),
            vec!["green-on-base AUTH-004 auth_004_adds".to_string()]
        ),
        "{out}"
    );
}

#[test]
fn gate_133_a_declared_name_for_a_module_target_is_the_one_run_on_base() {
    let repo = Repo::with_lib(ADD_BUG);
    let manifest = std::fs::read_to_string(repo.path().join("Cargo.toml")).unwrap();
    repo.write(
        "Cargo.toml",
        &manifest.replace(
            "\n[workspace]\n",
            "autotests = false\n\n[[test]]\nname = \"integration\"\npath = \"tests/it/main.rs\"\n\n[workspace]\n",
        ),
    );
    repo.write("tests/it/main.rs", "");
    repo.commit("a declared module test target");
    repo.branch("feature");
    repo.add_change("auth", &[("AUTH-004", "Add")]);
    repo.write("src/lib.rs", ADD_OK);
    repo.write("tests/it/main.rs", "mod auth;\n");
    repo.write("tests/it/auth.rs", AUTH_TEST);
    approved::approve(repo.path(), "auth");
    repo.commit("feat(AUTH-004): green");
    let (code, _, out) = gate_failures(&repo, "never");
    assert_eq!(
        (code, out.as_str()),
        (Some(0), "gate: pass — 1 scenario proven (1 red:assert)\n")
    );
}

#[test]
fn gate_132_a_module_in_a_folder_named_tests_belongs_to_a_target_declared_without_a_path() {
    let repo = Repo::with_lib(ADD_OK);
    let manifest = std::fs::read_to_string(repo.path().join("Cargo.toml")).unwrap();
    repo.write(
        "Cargo.toml",
        &manifest.replace(
            "\n[workspace]\n",
            "autotests = false\n\n[[test]]\nname = \"it\"\n\n[workspace]\n",
        ),
    );
    repo.write("tests/it/main.rs", "");
    repo.commit("a test target declared without a path");
    repo.branch("feature");
    repo.add_change("auth", &[("AUTH-004", "Add")]);
    repo.write("tests/it/main.rs", "mod tests {\n    mod math;\n}\n");
    repo.write("tests/it/tests/math.rs", AUTH_TEST);
    repo.commit("test(AUTH-004): adds");
    let (code, failures, out) = gate_failures(&repo, "never");
    assert_eq!(
        (code, failures),
        (
            Some(1),
            vec!["green-on-base AUTH-004 auth_004_adds".to_string()]
        ),
        "{out}"
    );
}

#[test]
fn gate_131_a_module_test_in_a_crate_moved_by_the_change_is_not_a_compile_failure() {
    let repo = Repo::with_lib(ADD_OK);
    std::fs::remove_dir_all(repo.path().join("src")).unwrap();
    repo.write(
        "Cargo.toml",
        "[workspace]\nmembers = [\"crates/*\"]\nresolver = \"2\"\n",
    );
    repo.write(
        "crates/a/Cargo.toml",
        "[package]\nname = \"demo\"\nversion = \"0.0.0\"\nedition = \"2021\"\n",
    );
    repo.write("crates/a/src/lib.rs", ADD_OK);
    repo.commit("a workspace with member crates/a");
    repo.branch("feature");
    repo.git(&["mv", "crates/a", "crates/b"]);
    repo.add_change("auth", &[("AUTH-004", "Add")]);
    // Nothing runs on base, where there is no crates/b, and the test passes on the old code.
    repo.write("crates/b/tests/it/main.rs", "mod auth;\n");
    repo.write("crates/b/tests/it/auth.rs", AUTH_TEST);
    repo.commit("feat(AUTH-004): green");
    let (code, failures, out) = gate_failures(&repo, "never");
    assert_eq!(code, Some(1), "{out}");
    assert!(
        failures.contains(&"not-run-on-base AUTH-004 auth_004_adds".to_string()),
        "{out}"
    );
    assert!(!out.contains("proven"), "{out}");
}

// Same-named Cargo tests at head (specjutsu/changes/gate-cargo-same-name).

const TWO_SCENARIOS: &[(&str, &str)] = &[("AUTH-004", "Add"), ("AUTH-005", "Zero")];
const ONE_SCENARIO: &[(&str, &str)] = &[("AUTH-004", "Add")];

/// Holds with [`ADD_OK`] and not with [`ADD_BUG`].
const HOLDS_AT_HEAD: &str = "assert_eq!(demo::add(2, 2), 4);";
/// Holds with neither lib.
const NEVER_HOLDS: &str = "assert_eq!(demo::add(2, 3), 6);";
/// Holds with both libs.
const ALWAYS_HOLDS: &str = "assert_eq!(demo::add(0, 0), 0);";

/// A test named `works`, linked to `id`, whose body is `body`.
fn works(id: &str, body: &str) -> String {
    format!("// spec: {id}\n#[test]\nfn works() {{ {body} }}\n")
}

/// A branch over a `main` whose lib is `base_lib`: it sets the lib to `head_lib`, adds the
/// approved change `auth` with `scenarios`, and writes `files`.
fn auth_change(
    base_lib: &str,
    head_lib: &str,
    scenarios: &[(&str, &str)],
    files: &[(&str, &str)],
) -> Repo {
    let repo = Repo::with_lib(base_lib);
    repo.branch("feature");
    repo.add_change("auth", scenarios);
    repo.write("src/lib.rs", head_lib);
    for (path, content) in files {
        repo.write(path, content);
    }
    approved::approve(repo.path(), "auth");
    repo.commit("feat(auth): green");
    repo
}

/// `sj` with libtest on one thread, so a binary prints its results in name order.
fn sj_on_one_thread() -> Command {
    let mut sj = Command::cargo_bin("sj").unwrap();
    sj.env("RUST_TEST_THREADS", "1");
    sj
}

fn assert_only_auth_005_fails_at_head((code, failures, out): (Option<i32>, Vec<String>, String)) {
    assert_eq!(
        (code, failures),
        (Some(1), vec!["failing AUTH-005 works".to_string()]),
        "{out}"
    );
    assert!(!out.contains("failing AUTH-004"), "{out}");
}

#[test]
fn gate_314_a_passing_test_of_another_target_does_not_hide_a_failing_one() {
    let repo = auth_change(
        ADD_BUG,
        ADD_OK,
        TWO_SCENARIOS,
        &[
            ("tests/a.rs", &works("AUTH-004", HOLDS_AT_HEAD)),
            ("tests/b.rs", &works("AUTH-005", NEVER_HOLDS)),
        ],
    );
    assert_only_auth_005_fails_at_head(gate_failures(&repo, "never"));
}

#[test]
fn gate_314_a_passing_test_of_another_module_does_not_hide_a_failing_one() {
    let repo = auth_change(
        ADD_BUG,
        ADD_OK,
        TWO_SCENARIOS,
        &[
            ("tests/it/main.rs", "mod a;\nmod b;\n"),
            ("tests/it/a.rs", &works("AUTH-004", HOLDS_AT_HEAD)),
            ("tests/it/b.rs", &works("AUTH-005", NEVER_HOLDS)),
        ],
    );
    assert_only_auth_005_fails_at_head(failures_of(sj_on_one_thread(), &repo));
}

/// The GATE-314 change over a workspace of `crates/a` and `crates/b`, with AUTH-004's test in
/// `tests/it.rs` of the first and AUTH-005's in `tests/it.rs` of the second. `env`, when set,
/// is the `env` of each package's `cargo` suite.
fn two_packages(env: Option<&str>) -> Repo {
    let repo = Repo::with_lib("");
    std::fs::remove_dir_all(repo.path().join("src")).unwrap();
    repo.write(
        ".gitignore",
        "target/\nsuite-target/\nCargo.lock\n.specjutsu/\n",
    );
    repo.write(
        "Cargo.toml",
        "[workspace]\nmembers = [\"crates/*\"]\nresolver = \"2\"\n",
    );
    let mut config = String::from("schema = 1\nspec_root = \"openspec\"\n");
    for package in ["a", "b"] {
        repo.write(
            &format!("crates/{package}/Cargo.toml"),
            &format!(
                "[package]\nname = \"demo_{package}\"\nversion = \"0.0.0\"\nedition = \"2021\"\n"
            ),
        );
        repo.write(&format!("crates/{package}/src/lib.rs"), ADD_BUG);
        if let Some(env) = env {
            config.push_str(&format!(
                "\n[[package]]\npath = \"crates/{package}\"\n\
                 sources = [\"crates/{package}/src/**\"]\n\n\
                 [[package.suite]]\nrunner = \"cargo\"\n\
                 tests = [\"crates/{package}/tests/**/*.rs\"]\nenv = {env}\n"
            ));
        }
    }
    if env.is_some() {
        repo.write("specjutsu.toml", &config);
    }
    repo.commit("a workspace of two packages");
    repo.branch("feature");
    repo.add_change("auth", TWO_SCENARIOS);
    for (package, id, body) in [
        ("a", "AUTH-004", HOLDS_AT_HEAD),
        ("b", "AUTH-005", NEVER_HOLDS),
    ] {
        repo.write(&format!("crates/{package}/src/lib.rs"), ADD_OK);
        repo.write(
            &format!("crates/{package}/tests/it.rs"),
            &works(id, &body.replace("demo::", &format!("demo_{package}::"))),
        );
    }
    approved::approve(repo.path(), "auth");
    repo.commit("feat(AUTH-004, AUTH-005): green");
    repo
}

#[test]
fn gate_314_a_passing_test_of_another_package_does_not_hide_a_failing_one() {
    let repo = two_packages(None);
    assert_only_auth_005_fails_at_head(gate_failures(&repo, "never"));
}

#[test]
fn gate_314_a_suite_target_dir_leaves_no_folder_inside_a_package() {
    let repo = two_packages(Some("{ CARGO_TARGET_DIR = \"suite-target\" }"));
    let mut sj = Command::cargo_bin("sj").unwrap();
    sj.env_remove("CARGO_TARGET_DIR");
    let (code, failures, out) = failures_of(sj, &repo);
    // The suite's `env` reached the head run, which built at the project root.
    assert!(repo.path().join("suite-target/debug").is_dir(), "{out}");
    for package in ["crates/a", "crates/b"] {
        assert!(
            !repo.path().join(package).join("suite-target").exists(),
            "{package}: {out}"
        );
    }
    assert_only_auth_005_fails_at_head((code, failures, out));
}

/// The GATE-319 change: AUTH-004's `works` at the root of `tests/a.rs`, AUTH-005's in `mod m`
/// of that file.
fn gate_with_an_inline_module(root: &str, in_m: &str) -> (Option<i32>, Vec<String>, String) {
    let file = format!(
        "{}\nmod m {{\n{}}}\n",
        works("AUTH-004", root),
        works("AUTH-005", in_m)
    );
    let repo = auth_change(ADD_BUG, ADD_OK, TWO_SCENARIOS, &[("tests/a.rs", &file)]);
    failures_of(sj_on_one_thread(), &repo)
}

#[test]
fn gate_319_a_failing_inline_module_test_counts_beside_a_passing_root_test() {
    let (code, failures, out) = gate_with_an_inline_module(HOLDS_AT_HEAD, NEVER_HOLDS);
    assert_eq!(code, Some(1), "{out}");
    assert!(
        failures.contains(&"failing AUTH-005 works".to_string()),
        "{out}"
    );
}

#[test]
fn gate_319_an_inline_module_test_that_passes_on_base_is_green_on_base() {
    let (code, failures, out) = gate_with_an_inline_module(HOLDS_AT_HEAD, ALWAYS_HOLDS);
    assert_eq!(code, Some(1), "{out}");
    assert!(
        failures.contains(&"green-on-base AUTH-005 works".to_string()),
        "{out}"
    );
}

#[test]
fn gate_315_same_named_tests_that_all_pass_at_head_pass_the_gate() {
    let repo = auth_change(
        ADD_BUG,
        ADD_OK,
        TWO_SCENARIOS,
        &[
            ("tests/a.rs", &works("AUTH-004", HOLDS_AT_HEAD)),
            (
                "tests/b.rs",
                &works("AUTH-005", "assert_eq!(demo::add(2, 3), 5);"),
            ),
        ],
    );
    assert_eq!(
        gate(&repo),
        (
            Some(0),
            "gate: pass — 2 scenarios proven (2 red:assert)\n".to_string()
        )
    );
}

#[test]
fn gate_315_same_named_tests_in_two_inline_modules_of_a_file_module_pass_the_gate() {
    let auth = format!(
        "mod small {{\n{}}}\n\nmod large {{\n#[test]\nfn works() {{ assert_eq!(demo::sub(400, 200), 200); }}\n}}\n",
        works("AUTH-004", "assert_eq!(demo::sub(4, 2), 2);")
    );
    let repo = auth_change(
        ADD_OK,
        ADD_AND_SUB,
        ONE_SCENARIO,
        &[
            ("tests/it/main.rs", "mod auth;\n"),
            ("tests/it/auth.rs", &auth),
        ],
    );
    assert_eq!(
        gate(&repo),
        (
            Some(0),
            "gate: pass — 1 scenario proven (1 red:compile)\n".to_string()
        )
    );
}

#[test]
fn gate_315_a_linked_worktree_under_the_root_adds_no_second_run() {
    // Outside the repo, so every run of `works` appends to the same file.
    let outside = tempfile::tempdir().unwrap();
    let marker = outside.path().join("runs");
    let append = format!(
        "use std::io::Write;\n    \
         let mut f = std::fs::OpenOptions::new()\n        \
         .create(true).append(true).open({marker:?}).unwrap();\n    \
         f.write_all(b\"ran\\n\").unwrap();"
    );
    // The assertion comes first, so base, where it fails, writes nothing.
    let a = works("AUTH-004", &format!("{HOLDS_AT_HEAD}\n    {append}"));
    let repo = auth_change(
        ADD_BUG,
        ADD_OK,
        ONE_SCENARIO,
        &[
            (".gitignore", "target/\nCargo.lock\n.claude/worktrees/\n"),
            ("tests/a.rs", &a),
        ],
    );
    repo.git(&["worktree", "add", "-q", ".claude/worktrees/x"]);
    let linked = repo.path().join(".claude/worktrees/x");
    assert_eq!(
        std::fs::read_to_string(linked.join("tests/a.rs")).unwrap(),
        a
    );
    let gitdir = std::fs::read_to_string(linked.join(".git")).unwrap();
    assert!(gitdir.contains(".git/worktrees/x"), "{gitdir}");
    let (code, out) = gate(&repo);
    let runs = std::fs::read_to_string(&marker).unwrap_or_default();
    assert_eq!(
        (code, out.as_str(), runs.as_str()),
        (
            Some(0),
            "gate: pass — 1 scenario proven (1 red:assert)\n",
            "ran\n"
        )
    );
}

/// `source` plus a `mod tests` whose `works`, linked to AUTH-004, asserts that `add` adds.
fn with_unit_test(source: &str) -> String {
    format!(
        "{source}\n#[cfg(test)]\nmod tests {{\n{}}}\n",
        works("AUTH-004", "assert_eq!(super::add(2, 2), 4);")
    )
}

const UNIT_TEST_IS_UNVERIFIABLE: &str =
    "unverifiable AUTH-004 works (inline test; move it to tests/ so it can run on base)";

#[test]
fn gate_316_a_unit_test_inside_src_keeps_its_head_result() {
    let repo = auth_change(ADD_BUG, &with_unit_test(ADD_OK), ONE_SCENARIO, &[]);
    let (code, failures, out) = gate_failures(&repo, "never");
    assert_eq!(
        (code, failures),
        (Some(1), vec![UNIT_TEST_IS_UNVERIFIABLE.to_string()]),
        "{out}"
    );
}

/// The GATE-317 change: AUTH-004's `works` in `tests/a.rs`, which passes, plus `files`, which
/// hold AUTH-005's `works` that does not run at head.
fn gate_with_a_test_that_does_not_run(
    files: &[(&str, &str)],
) -> (Option<i32>, Vec<String>, String) {
    let a = works("AUTH-004", HOLDS_AT_HEAD);
    let mut all = vec![("tests/a.rs", a.as_str())];
    all.extend_from_slice(files);
    let repo = auth_change(ADD_BUG, ADD_OK, TWO_SCENARIOS, &all);
    gate_failures(&repo, "never")
}

fn assert_auth_005_did_not_run((code, failures, out): &(Option<i32>, Vec<String>, String)) {
    assert_eq!(*code, Some(1), "{out}");
    assert!(
        failures.contains(&"not-run AUTH-005 works".to_string()),
        "{out}"
    );
}

#[test]
fn gate_317_a_passing_namesake_does_not_stand_in_for_an_ignored_test() {
    let ignored =
        format!("// spec: AUTH-005\n#[test]\n#[ignore]\nfn works() {{ {HOLDS_AT_HEAD} }}\n");
    let result = gate_with_a_test_that_does_not_run(&[("tests/b.rs", &ignored)]);
    assert_auth_005_did_not_run(&result);
    let out = &result.2;
    assert!(!out.contains("not-run AUTH-004"), "{out}");
}

#[test]
fn gate_317_a_passing_namesake_does_not_stand_in_for_a_target_cargo_does_not_run() {
    let result = gate_with_a_test_that_does_not_run(&[
        (
            "Cargo.toml",
            "[package]\nname = \"demo\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n\
             [features]\nextra = []\n\n[[test]]\nname = \"b\"\npath = \"tests/b.rs\"\n\
             required-features = [\"extra\"]\n\n[workspace]\n",
        ),
        ("tests/b.rs", &works("AUTH-005", HOLDS_AT_HEAD)),
    ]);
    assert_auth_005_did_not_run(&result);
}

#[test]
fn gate_317_a_passing_child_module_test_does_not_stand_in_for_a_compiled_out_one() {
    let main = format!(
        "mod child;\n\n// spec: AUTH-005\n#[cfg(any())]\n#[test]\nfn works() {{ {HOLDS_AT_HEAD} }}\n"
    );
    let child = format!("#[test]\nfn works() {{ {HOLDS_AT_HEAD} }}\n");
    let result = gate_with_a_test_that_does_not_run(&[
        ("tests/it/main.rs", &main),
        ("tests/it/child.rs", &child),
    ]);
    assert_auth_005_did_not_run(&result);
}

/// Write the package `name` in `dir` of `repo`, with a lib that holds [`ADD_BUG`].
fn write_member(repo: &Repo, dir: &str, name: &str) {
    let prefix = if dir.is_empty() {
        String::new()
    } else {
        format!("{dir}/")
    };
    repo.write(
        &format!("{prefix}Cargo.toml"),
        &format!("[package]\nname = \"{name}\"\nversion = \"0.0.0\"\nedition = \"2021\"\n"),
    );
    repo.write(&format!("{prefix}src/lib.rs"), ADD_BUG);
}

/// GATE-317's workspace of `members`: AUTH-005's compiled-out `works` in `crates/b`, the only
/// package `specjutsu.toml` lists, and `unlisted`, a member it doesn't list, whose `tests/a.rs`
/// is `unlisted_test`.
fn with_an_unlisted_member(members: &str, unlisted: &str, unlisted_test: &str) -> Repo {
    with_an_unlisted_member_added_by(members, |repo| {
        write_member(repo, unlisted, "demo_a");
        repo.write(&format!("{unlisted}/tests/a.rs"), unlisted_test);
    })
}

/// [`with_an_unlisted_member`], where `add_unlisted` puts the unlisted member on `main`.
fn with_an_unlisted_member_added_by(members: &str, add_unlisted: impl FnOnce(&Repo)) -> Repo {
    let repo = Repo::with_lib("");
    std::fs::remove_dir_all(repo.path().join("src")).unwrap();
    repo.write(".gitignore", "target/\nCargo.lock\n.specjutsu/\n");
    repo.write(
        "Cargo.toml",
        &format!("[workspace]\nmembers = [{members}]\nresolver = \"2\"\n"),
    );
    // Only `crates/b` is listed: the other member is built and tested, but never scanned.
    repo.write(
        "specjutsu.toml",
        "schema = 1\nspec_root = \"openspec\"\n\n\
         [[package]]\npath = \"crates/b\"\nsources = [\"crates/b/src/**\"]\n\n\
         [[package.suite]]\nrunner = \"cargo\"\ntests = [\"crates/b/tests/**/*.rs\"]\n",
    );
    write_member(&repo, "crates/b", "demo_b");
    add_unlisted(&repo);
    repo.commit("a workspace with a member specjutsu.toml doesn't list");
    repo.branch("feature");
    repo.add_change("auth", &[("AUTH-005", "Zero")]);
    repo.write("crates/b/src/lib.rs", ADD_OK);
    let body = HOLDS_AT_HEAD.replace("demo::", "demo_b::");
    repo.write(
        "crates/b/tests/b.rs",
        &format!("// spec: AUTH-005\n#[cfg(any())]\n#[test]\nfn works() {{ {body} }}\n"),
    );
    approved::approve(repo.path(), "auth");
    repo.commit("feat(AUTH-005): green");
    repo
}

/// The unlisted member's `works`, which passes, over two lines.
fn a_passing_works() -> String {
    let body = ALWAYS_HOLDS.replace("demo::", "demo_a::");
    format!("#[test]\nfn works() {{ {body} }}\n")
}

/// The gate linked AUTH-005 to its test, and reports that the test did not run.
fn assert_the_compiled_out_test_did_not_run(repo: &Repo) {
    let result = gate_failures(repo, "never");
    let out = &result.2;
    assert!(!out.contains("untested AUTH-005"), "{out}");
    assert_auth_005_did_not_run(&result);
}

#[test]
fn gate_317_an_unlisted_members_passing_test_does_not_stand_in_for_a_compiled_out_one() {
    let repo = with_an_unlisted_member("\"crates/*\"", "crates/a", &a_passing_works());
    assert_the_compiled_out_test_did_not_run(&repo);
}

#[test]
fn gate_317_an_unlisted_members_one_line_test_does_not_stand_in_for_a_compiled_out_one() {
    let one_line = "#[test] fn works() {}\n";
    let repo = with_an_unlisted_member("\"crates/*\"", "crates/a", one_line);
    assert_the_compiled_out_test_did_not_run(&repo);
}

#[test]
fn gate_317_an_unlisted_member_in_a_fixtures_folder_does_not_stand_in_for_a_compiled_out_test() {
    let repo = with_an_unlisted_member(
        "\"crates/*\", \"fixtures/a\"",
        "fixtures/a",
        &a_passing_works(),
    );
    assert_the_compiled_out_test_did_not_run(&repo);
}

#[test]
fn gate_317_an_unlisted_submodule_members_passing_test_does_not_stand_in_for_a_compiled_out_one() {
    // The member's own repository, outside the project.
    let library = Repo::with_lib(ADD_BUG);
    write_member(&library, "", "demo_a");
    library.write("tests/a.rs", &a_passing_works());
    library.commit("the member");
    let repo = with_an_unlisted_member_added_by("\"crates/b\", \"vendor/a\"", |repo| {
        let url = library.path().to_str().unwrap();
        let allow = ["-c", "protocol.file.allow=always"];
        repo.git(&[&allow[..], &["submodule", "add", "-q", url, "vendor/a"]].concat());
    });
    // A submodule's `.git` is a file, as a linked worktree's is, but it points into `modules/`.
    let gitdir = std::fs::read_to_string(repo.path().join("vendor/a/.git")).unwrap();
    assert!(gitdir.contains(".git/modules/"), "{gitdir}");
    assert_the_compiled_out_test_did_not_run(&repo);
}

#[test]
fn gate_317_a_file_module_in_an_inline_module_does_not_stand_in_for_a_compiled_out_test() {
    let a = format!(
        "mod outer {{\n    mod inner;\n}}\n\n\
         // spec: AUTH-005\n#[cfg(any())]\n#[test]\nfn works() {{ {HOLDS_AT_HEAD} }}\n"
    );
    let inner = format!("#[test]\nfn works() {{ {HOLDS_AT_HEAD} }}\n");
    // AUTH-004 shows that head built: after a build failure it would not have run either.
    let z = format!("#[test]\nfn auth_004_adds() {{ {HOLDS_AT_HEAD} }}\n");
    let repo = auth_change(
        ADD_BUG,
        ADD_OK,
        TWO_SCENARIOS,
        &[
            ("tests/a.rs", &a),
            ("tests/outer/inner.rs", &inner),
            ("tests/z.rs", &z),
        ],
    );
    let result = gate_failures(&repo, "never");
    assert_auth_005_did_not_run(&result);
    let out = &result.2;
    assert!(!out.contains("untested AUTH-005"), "{out}");
    assert!(!out.contains("not-run AUTH-004"), "{out}");
}

/// GATE-318's THEN: the gate judged AUTH-004, whose unit test base can't run, and took no
/// head result from `tests/z.rs`.
fn assert_the_unit_test_keeps_its_own_result(repo: &Repo) {
    let (_, failures, out) = gate_failures(repo, "never");
    assert!(
        failures.contains(&UNIT_TEST_IS_UNVERIFIABLE.to_string()),
        "{out}"
    );
    assert!(!out.contains("failing AUTH-004"), "{out}");
    assert!(!out.contains("not-run AUTH-004"), "{out}");
}

#[test]
fn gate_318_an_integration_test_does_not_stand_in_for_a_unit_test_of_the_library() {
    let z = format!("#[test]\nfn works() {{ {NEVER_HOLDS} }}\n");
    let repo = auth_change(
        ADD_BUG,
        &with_unit_test(ADD_OK),
        ONE_SCENARIO,
        &[("tests/z.rs", &z)],
    );
    assert_the_unit_test_keeps_its_own_result(&repo);
}

#[test]
fn gate_318_an_integration_test_does_not_stand_in_for_a_unit_test_of_the_binary() {
    const MAIN: &str =
        "fn add(a: i32, b: i32) -> i32 { a + b }\n\nfn main() { println!(\"{}\", add(1, 1)); }\n";
    let repo = Repo::with_lib("");
    std::fs::remove_file(repo.path().join("src/lib.rs")).unwrap();
    repo.write("src/main.rs", MAIN);
    repo.commit("a package with no library");
    repo.branch("feature");
    repo.add_change("auth", ONE_SCENARIO);
    repo.write("src/main.rs", &with_unit_test(MAIN));
    repo.write(
        "tests/z.rs",
        "#[test]\nfn works() { panic!(\"fails at head\"); }\n",
    );
    approved::approve(repo.path(), "auth");
    repo.commit("feat(AUTH-004): green");
    assert_the_unit_test_keeps_its_own_result(&repo);
}

#[test]
fn gate_318_a_file_no_test_target_builds_keeps_the_workspace_runs_result() {
    let repo = Repo::with_lib(ADD_BUG);
    let manifest = std::fs::read_to_string(repo.path().join("Cargo.toml")).unwrap();
    repo.write(
        "Cargo.toml",
        &manifest.replace(
            "\n[workspace]\n",
            "autotests = false\n\n[[test]]\nname = \"it\"\npath = \"tests/it.rs\"\n\n[workspace]\n",
        ),
    );
    repo.write("tests/it.rs", "");
    repo.commit("a declared test target");
    repo.branch("feature");
    repo.add_change("auth", ONE_SCENARIO);
    repo.write("src/lib.rs", ADD_OK);
    // Only `it` is a target: `extra.rs` is built as its module, and is no target of its own.
    repo.write(
        "tests/it.rs",
        &format!(
            "#[path = \"extra.rs\"]\nmod extra;\n\n#[test]\nfn works() {{ {HOLDS_AT_HEAD} }}\n"
        ),
    );
    repo.write("tests/extra.rs", &works("AUTH-004", HOLDS_AT_HEAD));
    approved::approve(repo.path(), "auth");
    repo.commit("feat(AUTH-004): green");
    let (_, failures, out) = gate_failures(&repo, "never");
    // The gate judged AUTH-004: base has no target to run its file in.
    assert!(
        failures
            .contains(&"unverifiable AUTH-004 works (no test target `extra` on base)".to_string()),
        "{out}"
    );
    assert!(!out.contains("failing AUTH-004"), "{out}");
    assert!(!out.contains("not-run AUTH-004"), "{out}");
}

/// The GATE-320 change: `tests/a.rs` has `mod sub;` and `auth_005`, which holds AUTH-005's
/// `works`, and `tests/sub/mod.rs` has a `works` linked to no scenario, whose body is `sub`.
/// libtest prints `sub::works` before `tests::works` and `works` on one thread.
fn with_a_file_module_namesake(auth_005: &str, sub: &str) -> Repo {
    let a = format!("mod sub;\n\n{auth_005}");
    let sub = format!("#[test]\nfn works() {{ {sub} }}\n");
    auth_change(
        ADD_BUG,
        ADD_OK,
        &[("AUTH-005", "Add")],
        &[
            // The gate records its proof only in a ledger git ignores.
            (".gitignore", "target/\nCargo.lock\n.specjutsu/ledger/\n"),
            ("tests/a.rs", &a),
            ("tests/sub/mod.rs", &sub),
        ],
    )
}

#[test]
fn gate_320_a_file_modules_passing_test_does_not_hide_the_target_files_failing_one() {
    let repo = with_a_file_module_namesake(&works("AUTH-005", NEVER_HOLDS), HOLDS_AT_HEAD);
    let (code, failures, out) = failures_of(sj_on_one_thread(), &repo);
    assert_eq!(
        (code, failures),
        (Some(1), vec!["failing AUTH-005 works".to_string()]),
        "{out}"
    );
}

#[test]
fn gate_320_a_file_modules_red_test_does_not_stand_in_for_one_green_on_base() {
    let repo = with_a_file_module_namesake(&works("AUTH-005", ALWAYS_HOLDS), HOLDS_AT_HEAD);
    let (code, failures, out) = failures_of(sj_on_one_thread(), &repo);
    assert_eq!(
        (code, failures),
        (Some(1), vec!["green-on-base AUTH-005 works".to_string()]),
        "{out}"
    );
}

#[test]
fn gate_320_the_ledger_records_the_target_files_test_not_the_file_modules() {
    let repo = with_a_file_module_namesake(&works("AUTH-005", HOLDS_AT_HEAD), ALWAYS_HOLDS);
    let (code, failures, out) = failures_of(sj_on_one_thread(), &repo);
    assert_eq!((code, failures), (Some(0), Vec::<String>::new()), "{out}");
    let ledger = std::fs::read_to_string(repo.path().join(".specjutsu/ledger/runs.jsonl")).unwrap();
    let passed: Vec<serde_json::Value> = ledger
        .lines()
        .map(|l| serde_json::from_str::<serde_json::Value>(l).unwrap())
        .filter(|r| r["result"] == "passed" && r["ids"] == serde_json::json!(["AUTH-005"]))
        .map(|r| r["test"].clone())
        .collect();
    assert_eq!(passed, vec![serde_json::json!("works")], "{ledger}");
}

#[test]
fn gate_320_a_file_modules_test_does_not_hide_a_failing_inline_module_test() {
    let inline = format!("mod tests {{\n{}}}\n", works("AUTH-005", NEVER_HOLDS));
    let repo = with_a_file_module_namesake(&inline, HOLDS_AT_HEAD);
    let (code, failures, out) = failures_of(sj_on_one_thread(), &repo);
    assert_eq!(
        (code, failures),
        (Some(1), vec!["failing AUTH-005 works".to_string()]),
        "{out}"
    );
}
