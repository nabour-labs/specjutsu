//! GATE-081, GATE-082 (specjutsu/changes/reworded-scenario-proof): an untouched test of a
//! modified scenario that passes on base is accepted beside a red one.

#[path = "../../sj-core/tests/support/mod.rs"]
mod support;

use assert_cmd::Command;
use predicates::prelude::*;
use support::Repo;

const REFRESH_OLD: &str = "pub fn refresh(ttl: i32) -> bool { let _ = ttl; true }\n";
const REFRESH_NEW: &str = "pub fn refresh(ttl: i32) -> bool { ttl > 0 }\n";

const OLD_SPEC: &str = "## Requirements\n\n### Requirement: Refresh\nThe system SHALL refresh tokens.\n\n\
                        #### Scenario: AUTH-005 Refreshes a token\n- **WHEN** a token is refreshed\n- **THEN** a new token is issued\n";

const NEW_SPEC: &str = "## MODIFIED Requirements\n\n### Requirement: Refresh\nThe system SHALL refresh tokens.\n\n\
                        #### Scenario: AUTH-005 Refreshes a token\n- **WHEN** a token is refreshed\n- **THEN** a new token is issued, unless the token has expired\n";

const REFRESHES: &str =
    "#[test]\nfn auth_005_refreshes() {\n    assert!(demo::refresh(10));\n}\n";
const REJECTS: &str =
    "\n#[test]\nfn auth_005_rejects_expired() {\n    assert!(!demo::refresh(0));\n}\n";

/// A repo whose base has AUTH-005 and its test `auth_005_refreshes`, on a branch `reword`
/// that rewords AUTH-005 and rewrites `refresh`, with `tests` as `tests/auth.rs`.
fn reworded(tests: &str) -> Repo {
    let repo = Repo::with_lib(REFRESH_OLD);
    repo.write("openspec/specs/auth/spec.md", OLD_SPEC);
    repo.write("tests/auth.rs", REFRESHES);
    repo.commit("feat(AUTH-005): refresh");
    repo.branch("reword");
    repo.write("openspec/changes/reword/proposal.md", "## Why\n\nTest.\n");
    repo.write("openspec/changes/reword/specs/auth/spec.md", NEW_SPEC);
    repo.write("src/lib.rs", REFRESH_NEW);
    repo.write("tests/auth.rs", tests);
    repo.commit("feat(AUTH-005): reject expired tokens");
    repo
}

fn gate(repo: &Repo) -> Command {
    let mut c = Command::cargo_bin("sj").unwrap();
    c.arg("gate")
        .arg("--root")
        .arg(repo.path())
        .args(["--base", "main"]);
    c
}

#[test]
fn gate_081_untouched_green_test_is_accepted_beside_a_red_one() {
    let repo = reworded(&format!("{REFRESHES}{REJECTS}"));
    gate(&repo)
        .assert()
        .success()
        .stdout(predicate::str::starts_with(
            "gate: pass — 1 scenario proven (1 red:assert)\n",
        ))
        .stdout(predicate::str::contains(
            "info    green-on-base AUTH-005 auth_005_refreshes (untouched; AUTH-005 is proven by auth_005_rejects_expired)\n",
        ));
}

#[test]
fn gate_082_renamed_test_with_the_same_body_is_untouched() {
    let renamed = REFRESHES.replace("auth_005_refreshes", "auth_005_refreshes_valid_tokens");
    let repo = reworded(&format!("{renamed}{REJECTS}"));
    gate(&repo)
        .assert()
        .success()
        .stdout(predicate::str::starts_with(
            "gate: pass — 1 scenario proven (1 red:assert)\n",
        ));
}
