//! GATE-216 and GATE-217 (specjutsu/changes/audit-head-not-utf-8): a branch's test file that
//! isn't UTF-8 is compared like any other; only a deleted one has its tests removed.

use std::fs;

use crate::base_read_errors::{
    assert_only_audit_problem, only_gate_failure, sj, text, write_latin_1, LIB, ONE_ASSERTION,
    TWO_ASSERTIONS,
};
use crate::gate_id_clash::math_spec;
use crate::support::Repo;

/// A repo with a branch `feature` off a `main` whose `tests/a.rs` is `tests`.
fn branch_off(tests: &str) -> Repo {
    let repo = Repo::with_lib(LIB);
    repo.write(".gitignore", "target/\nCargo.lock\n.specjutsu/\n");
    repo.write(
        "openspec/specs/math/spec.md",
        &math_spec(&[("MATH-001", "Adds")]),
    );
    repo.write("tests/a.rs", tests);
    repo.commit("main: tests");
    repo.branch("feature");
    repo
}

#[test]
fn gate_216_a_branchs_test_file_that_isnt_utf_8_is_still_compared() {
    let repo = branch_off(TWO_ASSERTIONS);
    write_latin_1(&repo, "tests/a.rs", TWO_ASSERTIONS);
    repo.commit("add a Latin-1 comment");

    let audit = sj(&repo, &["audit"]);
    assert_eq!(audit.status.code(), Some(0), "{}", text(&audit));
    assert!(
        String::from_utf8_lossy(&audit.stdout)
            .lines()
            .any(|l| l == "audit: clean"),
        "{}",
        text(&audit)
    );

    write_latin_1(&repo, "tests/a.rs", ONE_ASSERTION);
    repo.commit("cut an assertion");

    let audit = sj(&repo, &["audit"]);
    assert_only_audit_problem(&audit, "weakened-test tests/a.rs");
    assert!(
        text(&audit).contains("(2 → 1 assertions)"),
        "{}",
        text(&audit)
    );

    only_gate_failure(&repo, &["weakened-test", "tests/a.rs", "2 → 1 assertions"]);
}

#[test]
fn gate_217_a_deleted_test_file_is_still_reported() {
    let repo = branch_off(ONE_ASSERTION);
    fs::remove_file(repo.path().join("tests/a.rs")).unwrap();
    repo.commit("delete the test file");

    let audit = sj(&repo, &["audit"]);
    assert_eq!(audit.status.code(), Some(1), "{}", text(&audit));
    assert_only_audit_problem(&audit, "removed-test tests/a.rs › math_001_adds");

    only_gate_failure(&repo, &["removed-test", "tests/a.rs", "math_001_adds"]);
}
