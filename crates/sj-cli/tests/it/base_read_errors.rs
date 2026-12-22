//! GATE-209, GATE-211 and GATE-212 (specjutsu/changes/base-spec-read-errors): a file of the base
//! that git can't read stops the command; one the base doesn't have, or holds in a form that
//! can't be parsed, doesn't.

use std::fs;
use std::process::Output;

use assert_cmd::Command;

use crate::gate_batch_reads::loose_object;
use crate::gate_id_clash::{failures, math_spec};
use crate::support::Repo;

const LIB: &str = "pub fn add(a: i32, b: i32) -> i32 { a + b }\n";

const TWO_ASSERTIONS: &str = "#[test]\nfn math_001_adds() {\n    \
                              assert_eq!(demo::add(1, 1), 2);\n    \
                              assert_eq!(demo::add(2, 2), 4);\n}\n";

const ONE_ASSERTION: &str = "#[test]\nfn math_001_adds() {\n    \
                             assert_eq!(demo::add(1, 1), 2);\n}\n";

/// A head `specjutsu.toml` with a cargo suite and the spec root `root`.
fn config(root: &str) -> String {
    format!(
        "schema = 1\nspec_root = \"{root}\"\n\n[[package]]\npath = \".\"\n\
         sources = [\"src/**\"]\n\n[[package.suite]]\nrunner = \"cargo\"\n\
         tests = [\"tests/**/*.rs\"]\n"
    )
}

/// `sj <args> --base main` on `repo`, with a registry address that uses no network.
fn sj(repo: &Repo, args: &[&str]) -> Output {
    Command::cargo_bin("sj")
        .unwrap()
        .args(args)
        .args(["--base", "main", "--root"])
        .arg(repo.path())
        .env("SJ_REGISTRY_CRATES", "http://127.0.0.1:9")
        .output()
        .unwrap()
}

/// stdout then stderr.
fn text(out: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

/// With the object of `main:<path>` deleted, `sj <args> --base main` exits 2, names `path` on
/// stderr and prints no `audit:` line. Restores the object.
fn assert_audit_stops(repo: &Repo, args: &[&str], path: &str) {
    let id = repo.git(&["rev-parse", &format!("main:{path}")]);
    let object = loose_object(repo, id.trim());
    let content = fs::read(&object).unwrap();
    fs::remove_file(&object).unwrap();

    let out = sj(repo, args);
    fs::write(&object, content).unwrap();

    let all = text(&out);
    assert_eq!(out.status.code(), Some(2), "{path}: {all}");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains(path), "no `{path}` on stderr:\n{all}");
    assert!(
        !String::from_utf8_lossy(&out.stdout)
            .lines()
            .any(|l| l.starts_with("audit:")),
        "{path}: {all}"
    );
}

#[test]
fn gate_209_the_audit_stops_at_a_base_file_it_cant_read() {
    let repo = Repo::with_lib(LIB);
    repo.write("tests/a.rs", TWO_ASSERTIONS);
    repo.commit("main: tests");
    repo.branch("feature");
    repo.write("tests/a.rs", ONE_ASSERTION);
    let manifest = fs::read_to_string(repo.path().join("Cargo.toml")).unwrap();
    repo.write(
        "Cargo.toml",
        &format!("{manifest}\n[dependencies]\nserde = \"1\"\n"),
    );
    repo.commit("cut an assertion and add a dependency");

    assert_audit_stops(&repo, &["audit"], "tests/a.rs");
    assert_audit_stops(&repo, &["audit", "--registry"], "Cargo.toml");
}

/// The entry of `vendor` in the tree of `rev`.
fn vendor_entry(repo: &Repo, rev: &str) -> String {
    repo.git(&["ls-tree", rev, "--", "vendor"])
}

/// Stages `vendor` as a submodule at commit `id`. No repository backs it, and its empty folder
/// keeps git from calling it deleted.
fn submodule(repo: &Repo, id: &str) {
    fs::create_dir_all(repo.path().join("vendor")).unwrap();
    repo.git(&[
        "update-index",
        "--add",
        "--cacheinfo",
        &format!("160000,{id},vendor"),
    ]);
}

/// `audit: fail — 1 problem`, and that problem is the line that starts with `problem`.
fn assert_only_audit_problem(out: &Output, problem: &str) {
    let all = text(out);
    assert_eq!(out.status.code(), Some(1), "{all}");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert_eq!(
        stdout.lines().next(),
        Some("audit: fail — 1 problem"),
        "{all}"
    );
    let fails: Vec<&str> = stdout.lines().filter(|l| l.starts_with("fail ")).collect();
    assert_eq!(fails.len(), 1, "{all}");
    assert!(fails[0].contains(problem), "no `{problem}` in:\n{all}");
}

/// The report of `sj gate --base main --json`, which exits 1 with one failure holding every one
/// of `parts`.
fn only_gate_failure(repo: &Repo, parts: &[&str]) -> serde_json::Value {
    let out = sj(repo, &["gate", "--json"]);
    let all = text(&out);
    assert_eq!(out.status.code(), Some(1), "{all}");
    let v: serde_json::Value =
        serde_json::from_slice(&out.stdout).unwrap_or_else(|e| panic!("{e}: {all}"));
    let failures = failures(&v);
    assert_eq!(failures.len(), 1, "{all}");
    for part in parts {
        assert!(failures[0].contains(part), "no `{part}` in:\n{all}");
    }
    v
}

#[test]
fn gate_211_files_the_base_doesnt_have_are_not_errors() {
    const OLD: &str = "1111111111111111111111111111111111111111";
    const NEW: &str = "2222222222222222222222222222222222222222";
    let repo = Repo::with_lib(LIB);
    repo.write(".gitignore", "target/\nCargo.lock\n.specjutsu/\n");
    repo.write(
        "openspec/specs/math/spec.md",
        &math_spec(&[("MATH-001", "Adds")]),
    );
    repo.write("tests/a.rs", TWO_ASSERTIONS);
    submodule(&repo, OLD);
    repo.commit("main: specs in openspec and a submodule");
    repo.branch("feature");
    repo.write("specjutsu.toml", &config("specs-new"));
    fs::rename(repo.path().join("openspec"), repo.path().join("specs-new")).unwrap();
    repo.write(
        "tests/new.rs",
        "#[test]\nfn runs() {\n    demo::add(1, 1);\n}\n",
    );
    submodule(&repo, NEW);
    repo.commit("move the specs, add a test, bump the submodule");
    assert!(vendor_entry(&repo, "main").starts_with(&format!("160000 commit {OLD}")));
    assert!(vendor_entry(&repo, "HEAD").starts_with(&format!("160000 commit {NEW}")));

    let audit = sj(&repo, &["audit"]);
    assert_only_audit_problem(&audit, "assertion-free-test tests/new.rs");

    let v = only_gate_failure(&repo, &["assertion-free-test", "tests/new.rs"]);
    assert!(
        v["changes"].as_object().is_none_or(|c| c.is_empty()),
        "a scenario counts as added or changed: {v}"
    );
}

#[test]
fn gate_212_a_base_file_that_isnt_utf_8_or_valid_toml_is_still_read() {
    let repo = Repo::with_lib(LIB);
    fs::remove_dir_all(repo.path().join("openspec")).unwrap();
    repo.write(".gitignore", "target/\nCargo.lock\n.specjutsu/\n");
    repo.write("specjutsu.toml", "schema = \n");
    repo.write(
        "specjutsu/specs/math/spec.md",
        &math_spec(&[("MATH-001", "Adds")]),
    );
    fs::create_dir_all(repo.path().join("tests")).unwrap();
    // A Latin-1 `é`, which is not UTF-8.
    let mut latin_1 = b"// caf\xe9\n".to_vec();
    latin_1.extend_from_slice(TWO_ASSERTIONS.as_bytes());
    fs::write(repo.path().join("tests/a.rs"), latin_1).unwrap();
    repo.commit("main: a Latin-1 test file and a broken config");
    repo.branch("feature");
    repo.write("tests/a.rs", ONE_ASSERTION);
    repo.write("specjutsu.toml", &config("other"));
    fs::rename(repo.path().join("specjutsu"), repo.path().join("other")).unwrap();
    repo.commit("repair the config, move the specs, cut an assertion");

    let audit = sj(&repo, &["audit"]);
    assert_only_audit_problem(&audit, "weakened-test tests/a.rs");
    assert!(
        text(&audit).contains("(2 → 1 assertions)"),
        "{}",
        text(&audit)
    );

    only_gate_failure(&repo, &["weakened-test", "tests/a.rs", "2 → 1 assertions"]);
}
