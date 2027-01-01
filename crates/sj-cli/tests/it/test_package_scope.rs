//! RUN-102..110 (specjutsu/changes/cargo-package-scope): a package scope of `sj test` runs that
//! package's Cargo members.
//!
//! Every test of a fixture member appends the member's folder to `FAKE_LOG` (`root` for the root
//! member), so the log names the members whose tests ran.

use std::path::Path;

use assert_cmd::Command;
#[cfg(unix)]
use predicates::prelude::*;

use crate::support::Repo;

/// `sj test <args>`, the fixture tests and fakes logging to `log`.
fn sj_test(repo: &Repo, log: &Path, args: &[&str]) -> assert_cmd::assert::Assert {
    let mut cmd = Command::cargo_bin("sj").unwrap();
    for name in ["CI", "GITHUB_ACTIONS", "CARGO_TARGET_DIR"] {
        cmd.env_remove(name);
    }
    cmd.arg("test")
        .args(args)
        .arg("--root")
        .arg(repo.path())
        .env("FAKE_LOG", log)
        .assert()
}

/// The lines of `log`, sorted.
fn ran(log: &Path) -> Vec<String> {
    let mut lines: Vec<String> = std::fs::read_to_string(log)
        .unwrap_or_default()
        .lines()
        .map(String::from)
        .collect();
    lines.sort();
    lines
}

/// A `[[package]]` at `path` with one suite per runner in `runners`, in order.
fn package(path: &str, runners: &[&str]) -> String {
    let under = if path == "." {
        String::new()
    } else {
        format!("{path}/")
    };
    let mut toml = format!("\n[[package]]\npath = \"{path}\"\nsources = [\"{under}src/**\"]\n");
    for runner in runners {
        let tests = match *runner {
            "cargo" => "tests/*.rs",
            _ => "src/**/*.test.ts",
        };
        toml.push_str(&format!(
            "\n[[package.suite]]\nrunner = \"{runner}\"\ntests = [\"{under}{tests}\"]\n"
        ));
    }
    toml
}

/// The source of a member's one test, which passes and logs `label`.
fn logging_test(label: &str) -> String {
    format!(
        r#"use std::io::Write;

#[test]
fn answers() {{
    if let Ok(log) = std::env::var("FAKE_LOG") {{
        let mut file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(log)
            .unwrap();
        writeln!(file, "{label}").unwrap();
    }}
}}
"#
    )
}

/// A member at `dir` named `name`, with the `[dependencies]` lines `deps` and one passing test.
fn add_member(repo: &Repo, dir: &str, name: &str, deps: &str) {
    repo.write(
        &format!("{dir}/Cargo.toml"),
        &format!(
            "[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n\
             [dependencies]\n{deps}"
        ),
    );
    repo.write(&format!("{dir}/src/lib.rs"), "");
    repo.write(&format!("{dir}/tests/t.rs"), &logging_test(dir));
}

/// A Cargo workspace listing `members`, with the `packages` of `specjutsu.toml`. With a `root`
/// member, the repo's own `demo` crate stays as a member too, with one passing test.
fn workspace(root: bool, members: &[&str], packages: &str) -> Repo {
    let repo = Repo::with_lib("");
    let listed: Vec<String> = members.iter().map(|m| format!("\"{m}\"")).collect();
    let mut manifest = format!(
        "[workspace]\nmembers = [{}]\nresolver = \"2\"\n",
        listed.join(", ")
    );
    if root {
        manifest
            .push_str("\n[package]\nname = \"demo\"\nversion = \"0.1.0\"\nedition = \"2021\"\n");
        repo.write("tests/t.rs", &logging_test("root"));
    } else {
        std::fs::remove_file(repo.path().join("src/lib.rs")).unwrap();
    }
    repo.write("Cargo.toml", &manifest);
    repo.write(
        "specjutsu.toml",
        &format!("schema = 1\nspec_root = \"openspec\"\n{packages}"),
    );
    repo
}

/// The project of RUN-102: members `crates/x` and `crates/y` (which depends on `crates/x`), each a
/// package with a `cargo` suite, plus the packages of `others`.
fn x_and_y(others: &str) -> Repo {
    let repo = workspace(
        false,
        &["crates/x", "crates/y"],
        &format!(
            "{}{}{others}",
            package("crates/x", &["cargo"]),
            package("crates/y", &["cargo"])
        ),
    );
    add_member(&repo, "crates/x", "x", "");
    add_member(&repo, "crates/y", "y", "x = { path = \"../x\" }\n");
    repo
}

/// The project of RUN-102, with its `vitest` suite.
fn x_and_y_beside_vitest() -> Repo {
    let repo = x_and_y(&package("web", &["vitest"]));
    repo.write("web/src/.gitkeep", "");
    repo
}

/// Runs `sj test <scope> --json`, which exits 0, and returns `passed`, the names in `suites` and
/// the members whose tests ran.
fn json_run(repo: &Repo, scope: &str) -> (u64, Vec<String>, Vec<String>) {
    let out = tempfile::tempdir().unwrap();
    let log = out.path().join("calls.log");
    let assert = sj_test(repo, &log, &[scope, "--json"]).success();
    let report: serde_json::Value = serde_json::from_slice(&assert.get_output().stdout).unwrap();
    let suites = report["suites"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["name"].as_str().unwrap().to_string())
        .collect();
    (report["passed"].as_u64().unwrap(), suites, ran(&log))
}

/// What `json_run` returns when only `member`'s one test ran, as `member:cargo`.
fn only(member: &str) -> (u64, Vec<String>, Vec<String>) {
    (1, vec![format!("{member}:cargo")], vec![member.to_string()])
}

#[test]
fn run_102_a_package_path_runs_only_its_members_beside_another_runner() {
    let repo = x_and_y_beside_vitest();

    assert_eq!(json_run(&repo, "crates/x"), only("crates/x"));
}

#[test]
fn run_103_a_package_path_runs_its_members_in_a_cargo_only_project() {
    let repo = x_and_y("");

    assert_eq!(json_run(&repo, "crates/y"), only("crates/y"));
}

#[test]
fn run_104_a_cargo_suite_scope_runs_only_that_packages_members() {
    let repo = x_and_y_beside_vitest();

    assert_eq!(json_run(&repo, "crates/y:cargo"), only("crates/y"));
}

#[test]
fn run_105_the_root_package_leaves_out_members_of_another_package() {
    let repo = workspace(
        true,
        &["x"],
        &format!("{}{}", package(".", &["cargo"]), package("x", &["cargo"])),
    );
    add_member(&repo, "x", "x", "");
    let out = tempfile::tempdir().unwrap();
    let log = out.path().join("calls.log");

    sj_test(&repo, &log, &["."])
        .success()
        .stdout("test: pass — 1 passed\n");

    assert_eq!(ran(&log), ["root"]);
}

/// The fake `vitest` of RUN-106 logs that it ran and writes an empty report.
#[cfg(unix)]
#[test]
fn run_106_a_package_that_holds_no_member_is_an_error() {
    let tools = package("tools", &["vitest", "cargo"]).replace(
        "runner = \"vitest\"\n",
        "runner = \"vitest\"\ncommand = \"sh vitest.sh\"\n",
    );
    let repo = workspace(
        false,
        &["x"],
        &format!("{}{tools}", package("x", &["cargo"])),
    );
    add_member(&repo, "x", "x", "");
    repo.write(
        "tools/vitest.sh",
        r#"for a in "$@"; do
  case "$a" in --outputFile.junit=*) out="${a#--outputFile.junit=}" ;; esac
done
echo vitest >> "$FAKE_LOG"
printf '<testsuites></testsuites>' > "$out"
"#,
    );
    repo.write("tools/src/.gitkeep", "");
    let out = tempfile::tempdir().unwrap();
    let log = out.path().join("calls.log");

    sj_test(&repo, &log, &["tools"])
        .code(2)
        .stderr(predicate::str::contains("tools").and(predicate::str::contains("no Cargo member")));

    assert_eq!(ran(&log), Vec::<String>::new(), "a suite ran");
}

#[test]
fn run_107_a_cargo_suite_scope_narrows_a_cargo_only_project() {
    let repo = x_and_y("");

    assert_eq!(json_run(&repo, "crates/y:cargo"), only("crates/y"));
}

#[test]
fn run_108_a_package_runs_every_member_in_it() {
    let repo = workspace(
        false,
        &["crates/a", "crates/b", "other"],
        &package("crates", &["cargo"]),
    );
    add_member(&repo, "crates/a", "a", "");
    add_member(&repo, "crates/b", "b", "");
    add_member(&repo, "other", "other", "");
    let out = tempfile::tempdir().unwrap();
    let log = out.path().join("calls.log");

    sj_test(&repo, &log, &["crates"])
        .success()
        .stdout("test: pass — 2 passed\n");

    assert_eq!(ran(&log), ["crates/a", "crates/b"]);
}

#[test]
fn run_109_a_package_without_a_cargo_suite_owns_no_member() {
    let repo = workspace(
        true,
        &["web/native", "x"],
        &format!(
            "{}{}{}",
            package(".", &["cargo"]),
            package("web", &["vitest"]),
            package("x", &["cargo"])
        ),
    );
    add_member(&repo, "web/native", "native", "");
    add_member(&repo, "x", "x", "");
    let out = tempfile::tempdir().unwrap();
    let log = out.path().join("calls.log");

    sj_test(&repo, &log, &["."])
        .success()
        .stdout("test: pass — 2 passed\n");

    assert_eq!(ran(&log), ["root", "web/native"]);
}

#[test]
fn run_110_an_unknown_suite_scope_is_an_error_in_a_cargo_only_project() {
    let repo = x_and_y("");
    let out = tempfile::tempdir().unwrap();
    let log = out.path().join("calls.log");

    for scope in ["nope:cargo", "crates/x:vitest"] {
        sj_test(&repo, &log, &[scope]).code(2);

        assert_eq!(ran(&log), Vec::<String>::new(), "`{scope}` ran a test");
    }
}

#[test]
fn a_member_name_that_is_also_a_package_with_no_suites_runs_that_member() {
    let repo = workspace(
        false,
        &["core", "app"],
        &format!("{}{}", package(".", &["cargo"]), package("core", &[])),
    );
    add_member(&repo, "core", "core", "");
    add_member(&repo, "app", "app", "");
    let out = tempfile::tempdir().unwrap();
    let log = out.path().join("calls.log");

    sj_test(&repo, &log, &["core"])
        .success()
        .stdout("test: pass — 1 passed\n");

    assert_eq!(ran(&log), ["core"]);
}
