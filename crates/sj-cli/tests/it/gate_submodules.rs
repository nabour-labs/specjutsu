//! GATE-213 and GATE-215 (specjutsu/changes/gate-skips-submodules): a submodule that a suite's
//! `tests` glob matches is no file of the base, and a real test file next to one still has to be
//! read.

use crate::base_read_errors::{assert_stops, sj, submodule, text, tree_entry};
use crate::gate_id_clash::{math_spec, on_main, MAIN_SPEC};
use crate::support::Repo;

/// The commit the submodule names, which the repository doesn't have.
const VENDOR: &str = "1111111111111111111111111111111111111111";

const CONFIG: &str = "schema = 1\nspec_root = \"openspec\"\n\n[[package]]\npath = \".\"\n\
                      sources = [\"src/**\"]\n\n[[package.suite]]\nrunner = \"vitest\"\n\
                      tests = [\"tests/**\"]\n";

/// A repo whose `main` has a vitest suite over `tests/**`, a submodule at `tests/vendor` and what
/// `fill` writes, on a branch `feature` that only adds `notes.md`.
fn notes_branch(fill: impl FnOnce(&Repo)) -> Repo {
    let repo = Repo::with_lib("pub fn add(a: i32, b: i32) -> i32 { a + b }\n");
    repo.write(".gitignore", "target/\nCargo.lock\n.specjutsu/\n");
    repo.write("specjutsu.toml", CONFIG);
    repo.write(MAIN_SPEC, &math_spec(&[("MATH-001", "Adds")]));
    fill(&repo);
    submodule(&repo, "tests/vendor", VENDOR);
    repo.commit("main: the project and a submodule");
    repo.branch("feature");
    repo.write("notes.md", "Notes.\n");
    repo.commit("docs: notes");
    let entry = format!("160000 commit {VENDOR}");
    assert!(tree_entry(&repo, "main", "tests/vendor").starts_with(&entry));
    assert!(tree_entry(&repo, "HEAD", "tests/vendor").starts_with(&entry));
    repo
}

#[test]
fn gate_213_a_submodule_that_a_suites_tests_glob_matches_is_skipped() {
    let repo = notes_branch(|_| {});

    let gate = sj(&repo, &["gate"]);
    assert_eq!(gate.status.code(), Some(0), "{}", text(&gate));

    repo.add_change("mult", &[("MATH-002", "Multiplies")]);
    repo.commit("spec: propose mult");
    on_main(&repo, |r| {
        r.write(
            MAIN_SPEC,
            &math_spec(&[("MATH-001", "Adds"), ("MATH-002", "Subtracts")]),
        )
    });

    let rebase = sj(&repo, &["ids", "rebase", "--dry-run"]);
    let all = text(&rebase);
    assert_eq!(rebase.status.code(), Some(1), "{all}");
    assert!(
        String::from_utf8_lossy(&rebase.stdout)
            .lines()
            .any(|l| l == "would renumber MATH-002 to MATH-003 (Multiplies)"),
        "{all}"
    );
}

#[test]
fn gate_215_an_unreadable_test_file_next_to_a_submodule_still_stops_the_gate() {
    let repo = notes_branch(|r| {
        r.write(
            "tests/a.test.ts",
            "test('adds', () => {\n  expect(1 + 1).toBe(2)\n})\n",
        )
    });

    assert_stops(&repo, &["gate"], "tests/a.test.ts");
}
