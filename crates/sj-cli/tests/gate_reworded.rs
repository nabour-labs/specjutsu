//! GATE-081..088 (specjutsu/changes/reworded-scenario-proof): an untouched test of a
//! modified scenario that passes on base is accepted beside a red one, and every other test
//! that passes on base still fails the gate.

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

const REFRESHES: &str = "#[test]\nfn auth_005_refreshes() {\n    assert!(demo::refresh(10));\n}\n";
const REJECTS: &str =
    "\n#[test]\nfn auth_005_rejects_expired() {\n    assert!(!demo::refresh(0));\n}\n";

/// A repo whose base has AUTH-005 and its test `auth_005_refreshes`, on a branch `reword`
/// that rewords AUTH-005 and rewrites `refresh`, with `tests` as `tests/auth.rs`.
fn reworded(tests: &str) -> Repo {
    change(
        (OLD_SPEC, &[("tests/auth.rs", REFRESHES)]),
        (NEW_SPEC, &[("tests/auth.rs", tests)]),
    )
}

/// A repo whose base has `src/lib.rs` = `REFRESH_OLD`, the spec `base.0` and the files
/// `base.1`, on a branch `reword` whose change has the delta spec `head.0`, with
/// `src/lib.rs` = `REFRESH_NEW` and the files `head.1`, written after it.
fn change(base: (&str, &[(&str, &str)]), head: (&str, &[(&str, &str)])) -> Repo {
    let repo = Repo::with_lib(REFRESH_OLD);
    repo.write("openspec/specs/auth/spec.md", base.0);
    for (path, content) in base.1 {
        repo.write(path, content);
    }
    repo.commit("feat(AUTH-005): refresh");
    repo.branch("reword");
    repo.write("openspec/changes/reword/proposal.md", "## Why\n\nTest.\n");
    repo.write("openspec/changes/reword/specs/auth/spec.md", head.0);
    repo.write("src/lib.rs", REFRESH_NEW);
    for (path, content) in head.1 {
        repo.write(path, content);
    }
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

#[test]
fn gate_083_edited_test_that_passes_on_base_still_fails() {
    let edited = REFRESHES.replace(
        "    assert!(demo::refresh(10));\n",
        "    assert!(demo::refresh(10));\n    assert!(demo::refresh(5));\n",
    );
    let repo = reworded(&format!("{edited}{REJECTS}"));
    gate(&repo)
        .assert()
        .failure()
        .stdout(predicate::str::contains(
            "fail    green-on-base AUTH-005 auth_005_refreshes\n",
        ));
}

#[test]
fn gate_084_modified_scenario_whose_tests_all_pass_on_base_fails() {
    let tests = format!(
        "{REFRESHES}\n#[test]\nfn auth_005_refreshes_a_long_lived_token() {{\n    assert!(demo::refresh(3600));\n}}\n"
    );
    let repo = change(
        (OLD_SPEC, &[("tests/auth.rs", &tests)]),
        (NEW_SPEC, &[("tests/auth.rs", &tests)]),
    );
    gate(&repo)
        .assert()
        .failure()
        .stdout(predicate::str::contains(
            "fail    green-on-base AUTH-005 auth_005_refreshes\n",
        ))
        .stdout(predicate::str::contains(
            "fail    green-on-base AUTH-005 auth_005_refreshes_a_long_lived_token\n",
        ));
}

#[test]
fn gate_085_untouched_test_red_on_base_does_not_excuse_another() {
    let keeps = "#[test]\nfn auth_005_keeps_a_valid_token() {\n    assert!(demo::refresh(1));\n}\n";
    // Unlinked, and calling a function base lacks, so the whole file fails to compile there.
    let added = "\n#[test]\nfn negative_ttl_is_expired() {\n    assert!(demo::expired(-1));\n}\n";
    let repo = change(
        (
            OLD_SPEC,
            &[("tests/auth.rs", REFRESHES), ("tests/valid.rs", keeps)],
        ),
        (
            NEW_SPEC,
            &[
                ("tests/auth.rs", REFRESHES),
                ("tests/valid.rs", &format!("{keeps}{added}")),
                (
                    "src/lib.rs",
                    &format!("{REFRESH_NEW}pub fn expired(ttl: i32) -> bool {{ ttl <= 0 }}\n"),
                ),
            ],
        ),
    );
    gate(&repo)
        .assert()
        .failure()
        .stdout(predicate::str::contains(
            "fail    green-on-base AUTH-005 auth_005_refreshes\n",
        ))
        .stdout(
            predicate::str::contains("green-on-base AUTH-005 auth_005_keeps_a_valid_token").not(),
        );
}

#[test]
fn gate_086_added_scenario_needs_every_test_red() {
    let added = "## ADDED Requirements\n\n### Requirement: Expiry\nThe system SHALL reject expired tokens.\n\n\
                 #### Scenario: AUTH-006 Rejects an expired token\n- **WHEN** an expired token is refreshed\n- **THEN** it is rejected\n";
    let tests = "#[test]\nfn auth_006_rejects_an_expired_token() {\n    assert!(!demo::refresh(0));\n}\n\n\
                 #[test]\nfn auth_006_accepts_a_valid_token() {\n    assert!(demo::refresh(10));\n}\n";
    let repo = change(
        (OLD_SPEC, &[("tests/auth.rs", REFRESHES)]),
        (added, &[("tests/expiry.rs", tests)]),
    );
    gate(&repo)
        .assert()
        .failure()
        .stdout(predicate::str::contains(
            "fail    green-on-base AUTH-006 auth_006_accepts_a_valid_token\n",
        ))
        .stdout(
            predicate::str::contains("green-on-base AUTH-006 auth_006_rejects_an_expired_token")
                .not(),
        );
}

#[test]
fn gate_087_test_newly_linked_to_a_modified_scenario_is_not_untouched() {
    let base_spec = format!(
        "{OLD_SPEC}\n### Requirement: Accept\nThe system SHALL accept valid tokens.\n\n\
         #### Scenario: AUTH-001 Accepts a valid token\n- **WHEN** a valid token is used\n- **THEN** it is accepted\n"
    );
    let tokens = |ids: &str| {
        format!("// spec: {ids}\n#[test]\nfn refreshes_tokens() {{\n    assert!(demo::refresh(30));\n}}\n")
    };
    let repo = change(
        (
            &base_spec,
            &[
                ("tests/auth.rs", REFRESHES),
                ("tests/tokens.rs", &tokens("AUTH-001")),
            ],
        ),
        (
            NEW_SPEC,
            &[
                ("tests/auth.rs", &format!("{REFRESHES}{REJECTS}")),
                ("tests/tokens.rs", &tokens("AUTH-001, AUTH-005")),
            ],
        ),
    );
    gate(&repo)
        .assert()
        .failure()
        .stdout(predicate::str::contains(
            "fail    green-on-base AUTH-005 refreshes_tokens\n",
        ));
}

/// A stand-in pytest (Unix only): it writes `pass.xml` from its own folder as the JUnit report
/// asked for (`--junitxml=`) and passes when `src/auth.py` rejects expired tokens, and
/// otherwise writes `fail.xml` and fails.
#[cfg(unix)]
const FAKE_PYTEST: &str = r#"#!/bin/sh
here=$(dirname "$0")
out=""
for a in "$@"; do
  case "$a" in --junitxml=*) out="${a#--junitxml=}" ;; esac
done
mkdir -p "$(dirname "$out")"
if grep -q "ttl > 0" src/auth.py; then cp "$here/pass.xml" "$out"; exit 0; fi
cp "$here/fail.xml" "$out"
exit 1
"#;

#[cfg(unix)]
#[test]
fn gate_088_changed_parameters_above_a_test_are_an_edit() {
    use std::os::unix::fs::PermissionsExt;
    let bin = tempfile::tempdir().unwrap();
    let run = bin.path().join("pytest.sh");
    std::fs::write(&run, FAKE_PYTEST).unwrap();
    std::fs::set_permissions(&run, std::fs::Permissions::from_mode(0o755)).unwrap();
    let case = |name: &str, failure: &str| {
        format!("<testcase classname=\"tests.test_auth\" name=\"{name}\">{failure}</testcase>")
    };
    let report = |rejects: &str| {
        format!(
            "<testsuites><testsuite name=\"pytest\">{}{}{}</testsuite></testsuites>",
            case("test_auth_005_refreshes[10]", ""),
            case("test_auth_005_refreshes[20]", ""),
            case("test_auth_005_rejects_expired", rejects),
        )
    };
    std::fs::write(
        bin.path().join("fail.xml"),
        report("<failure message=\"assert not True\"/>"),
    )
    .unwrap();
    std::fs::write(bin.path().join("pass.xml"), report("")).unwrap();

    let refreshes = |values: &str| {
        format!(
            "import pytest\nfrom src.auth import refresh\n\n\n\
             @pytest.mark.parametrize(\"ttl\", [{values}])\n\
             def test_auth_005_refreshes(ttl):\n    assert refresh(ttl)\n"
        )
    };
    let repo = Repo {
        dir: tempfile::tempdir().unwrap(),
    };
    repo.git(&["init", "-q", "-b", "main"]);
    repo.write(
        "specjutsu.toml",
        &format!(
            "schema = 1\n\n[[package]]\npath = \"svc\"\nsources = [\"svc/src/**\"]\n\n\
             [[package.suite]]\nrunner = \"pytest\"\ntests = [\"svc/tests/**\"]\n\
             command = '{}'\n",
            run.display()
        ),
    );
    repo.write("openspec/specs/auth/spec.md", OLD_SPEC);
    repo.write("svc/src/auth.py", "def refresh(ttl):\n    return True\n");
    repo.write("svc/tests/test_auth.py", &refreshes("10"));
    repo.commit("feat(AUTH-005): refresh");
    repo.branch("reword");
    repo.write("openspec/changes/reword/proposal.md", "## Why\n\nTest.\n");
    repo.write("openspec/changes/reword/specs/auth/spec.md", NEW_SPEC);
    repo.write("svc/src/auth.py", "def refresh(ttl):\n    return ttl > 0\n");
    repo.write(
        "svc/tests/test_auth.py",
        &format!(
            "{}\n\ndef test_auth_005_rejects_expired():\n    assert not refresh(0)\n",
            refreshes("10, 20")
        ),
    );
    repo.commit("feat(AUTH-005): reject expired tokens");

    gate(&repo)
        .assert()
        .failure()
        .stdout(predicate::str::contains(
            "fail    green-on-base AUTH-005 test_auth_005_refreshes\n",
        ));
}
