//! GATE-209 to GATE-212 (specjutsu/changes/base-spec-read-errors): a file of the base
//! that git can't read stops the command; one the base doesn't have, or holds in a form that
//! can't be parsed, doesn't.

use std::fs;
use std::process::Output;

use assert_cmd::Command;

use crate::gate_batch_reads::loose_object;
use crate::gate_id_clash::{failures, math_spec, on_main};
use crate::support::{spec_md, Repo};

pub(crate) const LIB: &str = "pub fn add(a: i32, b: i32) -> i32 { a + b }\n";

pub(crate) const TWO_ASSERTIONS: &str = "#[test]\nfn math_001_adds() {\n    \
                              assert_eq!(demo::add(1, 1), 2);\n    \
                              assert_eq!(demo::add(2, 2), 4);\n}\n";

pub(crate) const ONE_ASSERTION: &str = "#[test]\nfn math_001_adds() {\n    \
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
/// The fixture builds in its own `target/`: the gate's run on base sets `CARGO_TARGET_DIR`, and
/// fixtures that share it build over each other.
pub(crate) fn sj(repo: &Repo, args: &[&str]) -> Output {
    Command::cargo_bin("sj")
        .unwrap()
        .args(args)
        .args(["--base", "main", "--root"])
        .arg(repo.path())
        .env("SJ_REGISTRY_CRATES", "http://127.0.0.1:9")
        .env_remove("CARGO_TARGET_DIR")
        .output()
        .unwrap()
}

/// stdout then stderr.
pub(crate) fn text(out: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

/// With the object of `main:<path>` deleted, `sj <args> --base main` exits 2, names `path` on
/// stderr and prints no report line of its command (`audit:`, `gate:`). Restores the object.
pub(crate) fn assert_stops(repo: &Repo, args: &[&str], path: &str) {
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
    let report = format!("{}:", args[0]);
    assert!(
        !String::from_utf8_lossy(&out.stdout)
            .lines()
            .any(|l| l.starts_with(&report)),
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

    assert_stops(&repo, &["audit"], "tests/a.rs");
    assert_stops(&repo, &["audit", "--registry"], "Cargo.toml");
}

/// The entry of `path` in the tree of `rev`.
pub(crate) fn tree_entry(repo: &Repo, rev: &str, path: &str) -> String {
    repo.git(&["ls-tree", rev, "--", path])
}

/// Stages `path` as a submodule at commit `id`. No repository backs it, and its empty folder
/// keeps git from calling it deleted.
pub(crate) fn submodule(repo: &Repo, path: &str, id: &str) {
    fs::create_dir_all(repo.path().join(path)).unwrap();
    repo.git(&[
        "update-index",
        "--add",
        "--cacheinfo",
        &format!("160000,{id},{path}"),
    ]);
}

/// `audit: fail — 1 problem`, and that problem is the line that starts with `problem`.
pub(crate) fn assert_only_audit_problem(out: &Output, problem: &str) {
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
pub(crate) fn only_gate_failure(repo: &Repo, parts: &[&str]) -> serde_json::Value {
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
fn gate_210_an_unreadable_specjutsu_toml_on_the_base_is_an_environment_error() {
    const DRY_RUN: &[&str] = &["ids", "rebase", "--dry-run"];
    let repo = Repo::with_lib(LIB);
    fs::remove_dir_all(repo.path().join("openspec")).unwrap();
    repo.write(".gitignore", "target/\nCargo.lock\n.specjutsu/\n");
    repo.write("specjutsu.toml", &config("myspecs"));
    repo.write(
        "myspecs/specs/math/spec.md",
        &math_spec(&[("MATH-001", "Adds")]),
    );
    repo.commit("main: specs in myspecs");
    repo.branch("feature");
    repo.write("specjutsu.toml", &config("other"));
    fs::rename(repo.path().join("myspecs"), repo.path().join("other")).unwrap();
    repo.write("other/changes/mult/proposal.md", "## Why\n\nTest.\n");
    repo.write(
        "other/changes/mult/specs/math/spec.md",
        &spec_md(&[("MATH-002", "Multiplies")]),
    );
    repo.commit("move the specs and propose mult");
    on_main(&repo, |r| {
        r.write(
            "specjutsu.toml",
            &format!("# Where the specs live.\n{}", config("myspecs")),
        );
        r.write(
            "myspecs/specs/math/spec.md",
            &math_spec(&[("MATH-001", "Adds"), ("MATH-002", "Subtracts")]),
        );
    });

    // With every object present the fixture holds a clash, which a dry run exits 1 on.
    let out = sj(&repo, DRY_RUN);
    let all = text(&out);
    assert_eq!(out.status.code(), Some(1), "{all}");
    assert!(
        all.lines()
            .any(|l| l == "would renumber MATH-002 to MATH-003 (Multiplies)"),
        "{all}"
    );

    // `main`'s file, which differs from the merge-base's, so only the tip's object goes.
    let id = repo.git(&["rev-parse", "main:specjutsu.toml"]);
    fs::remove_file(loose_object(&repo, id.trim())).unwrap();

    for args in [DRY_RUN, &["gate"], &["verify"]] {
        let out = sj(&repo, args);
        let all = text(&out);
        assert_eq!(out.status.code(), Some(2), "{args:?}: {all}");
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(
            stderr.contains("reading ") && stderr.contains(":specjutsu.toml failed"),
            "{args:?}: no read error for specjutsu.toml on stderr:\n{all}"
        );
        assert!(
            !all.lines().any(|l| l.contains("0 clashes")
                || l.starts_with("gate:")
                || l.starts_with("verify:")),
            "{args:?}: {all}"
        );
    }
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
    submodule(&repo, "vendor", OLD);
    repo.commit("main: specs in openspec and a submodule");
    repo.branch("feature");
    repo.write("specjutsu.toml", &config("specs-new"));
    fs::rename(repo.path().join("openspec"), repo.path().join("specs-new")).unwrap();
    repo.write(
        "tests/new.rs",
        "#[test]\nfn runs() {\n    demo::add(1, 1);\n}\n",
    );
    submodule(&repo, "vendor", NEW);
    repo.commit("move the specs, add a test, bump the submodule");
    assert!(tree_entry(&repo, "main", "vendor").starts_with(&format!("160000 commit {OLD}")));
    assert!(tree_entry(&repo, "HEAD", "vendor").starts_with(&format!("160000 commit {NEW}")));

    let audit = sj(&repo, &["audit"]);
    assert_only_audit_problem(&audit, "assertion-free-test tests/new.rs");

    let v = only_gate_failure(&repo, &["assertion-free-test", "tests/new.rs"]);
    assert!(
        v["changes"].as_object().is_none_or(|c| c.is_empty()),
        "a scenario counts as added or changed: {v}"
    );
}

/// Writes `body` to `rel` under a comment with a Latin-1 `é`, which is not UTF-8.
pub(crate) fn write_latin_1(repo: &Repo, rel: &str, body: &str) {
    let mut bytes = b"// caf\xe9\n".to_vec();
    bytes.extend_from_slice(body.as_bytes());
    let path = repo.path().join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, bytes).unwrap();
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
    write_latin_1(&repo, "tests/a.rs", TWO_ASSERTIONS);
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
