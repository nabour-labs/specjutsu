//! IDS-064 to IDS-070 (specjutsu/changes/shared-specs-read): an ID is unique across the local and
//! the shared specs. A local scenario that reuses a shared ID fails the gate, every command that
//! numbers scenarios numbers after the shared IDs, and none writes under the shared folder.

use std::process::Output;

use assert_cmd::Command;

use crate::base_read_errors::{sj, text};
use crate::gate_id_clash::failures;
use crate::shared_support::{config, mount, move_pin, trace};
use crate::support::Repo;

const LISTS_AUTH: &str = "path = \"contract\"\ncapabilities = [\"auth\"]\n";

/// The shared `auth`, which the repo owns, and a capability another repo owns, in the spec
/// repository.
const SHARED_AUTH: &str = "specjutsu/specs/auth/spec.md";
const SHARED_BILLING: &str = "specjutsu/specs/billing/spec.md";

/// A main spec with the given scenarios, each an `(id, name)`; an empty id leaves it without one.
fn spec(scenarios: &[(&str, &str)]) -> String {
    let mut out = String::from("## Requirements\n\n### Requirement: R\nThe system SHALL do it.\n");
    for (id, name) in scenarios {
        let heading = format!("{id} {name}");
        out.push_str(&format!(
            "\n#### Scenario: {}\n- **WHEN** {name} is asked\n- **THEN** it works\n",
            heading.trim()
        ));
    }
    out
}

/// A change's delta that adds the given scenarios.
fn delta(scenarios: &[(&str, &str)]) -> String {
    spec(scenarios).replace("## Requirements", "## ADDED Requirements")
}

/// A repo whose `main` owns `auth` from the submodule `contract`, which holds `shared`, and has
/// `files` of its own. Returns it with the spec repository.
fn sharing(shared: &[(&str, &str)], files: &[(&str, &str)]) -> (Repo, Repo) {
    let repo = Repo::with_lib("");
    let specs = mount(&repo, "contract", shared);
    repo.write("specjutsu.toml", &config(LISTS_AUTH));
    for (rel, content) in files {
        repo.write(rel, content);
    }
    repo.commit("main: share auth");
    (repo, specs)
}

fn read(repo: &Repo, rel: &str) -> String {
    std::fs::read_to_string(repo.path().join(rel)).unwrap()
}

/// `sj <args>` on `repo`.
fn run(repo: &Repo, args: &[&str]) -> Output {
    Command::cargo_bin("sj")
        .unwrap()
        .args(args)
        .arg("--root")
        .arg(repo.path())
        .output()
        .unwrap()
}

/// The stdout of `sj <args>` on `repo`, which succeeded.
fn stdout(repo: &Repo, args: &[&str]) -> String {
    let out = run(repo, args);
    assert!(out.status.success(), "sj {args:?}: {}", text(&out));
    String::from_utf8(out.stdout).unwrap()
}

/// Each of `files`, given relative to the spec repository, is in `contract` as it was committed,
/// and nothing else there changed either.
fn assert_contract_unchanged(repo: &Repo, files: &[(&str, &str)]) {
    for (rel, content) in files {
        assert_eq!(&read(repo, &format!("contract/{rel}")), content, "{rel}");
    }
    assert_eq!(
        repo.git(&[
            "-C",
            "contract",
            "status",
            "--porcelain",
            "--untracked-files=all"
        ]),
        ""
    );
}

/// The JSON report of `sj gate --base main`, which failed.
fn failed_gate(repo: &Repo) -> serde_json::Value {
    let out = sj(repo, &["gate", "--json"]);
    let all = text(&out);
    assert_eq!(out.status.code(), Some(1), "{all}");
    serde_json::from_slice(&out.stdout).unwrap_or_else(|e| panic!("{e}: {all}"))
}

/// The one `duplicate-id <id>` failure of `report`.
fn duplicate(report: &serde_json::Value, id: &str) -> String {
    let prefix = format!("duplicate-id {id} (");
    let found: Vec<String> = failures(report)
        .into_iter()
        .filter(|f| f.starts_with(&prefix))
        .collect();
    assert_eq!(found.len(), 1, "want one `{prefix}...` line in {report}");
    found[0].clone()
}

/// `<file>:<line>` of the heading of scenario `id` in `rel`.
fn at(repo: &Repo, rel: &str, id: &str) -> String {
    let prefix = format!("#### Scenario: {id} ");
    let content = read(repo, rel);
    let line = content
        .lines()
        .position(|l| l.starts_with(&prefix))
        .unwrap_or_else(|| panic!("no heading for {id} in:\n{content}"))
        + 1;
    format!("{rel}:{line}")
}

#[test]
fn ids_064_a_local_scenario_that_reuses_a_shared_id_fails_the_gate() {
    let (repo, _specs) = sharing(
        &[
            (SHARED_AUTH, &spec(&[("AUTH-001", "Expired")])),
            (SHARED_BILLING, &spec(&[("BILL-001", "Charge")])),
        ],
        &[],
    );
    repo.branch("feature");
    let local = "openspec/changes/refund/specs/refunds/spec.md";
    repo.write(local, &delta(&[("BILL-001", "Refund")]));
    repo.commit("spec: propose refund");

    let report = failed_gate(&repo);
    let line = duplicate(&report, "BILL-001");
    for file in [
        at(&repo, local, "BILL-001"),
        at(&repo, &format!("contract/{SHARED_BILLING}"), "BILL-001"),
    ] {
        assert!(line.contains(&file), "no `{file}` in `{line}`");
    }
}

#[test]
fn ids_065_numbering_skips_shared_ids_and_leaves_their_files_alone() {
    let auth = spec(&[("AUTH-007", "Locked"), ("", "Unnumbered")]);
    let shared = [(SHARED_AUTH, auth.as_str())];
    let local = "openspec/changes/sso/specs/auth/spec.md";
    let delta = delta(&[("", "Single sign-on")]);
    let (repo, _specs) = sharing(&shared, &[(local, &delta)]);

    stdout(&repo, &["ids", "--write"]);

    assert_eq!(
        read(&repo, local),
        delta.replace(
            "Scenario: Single sign-on",
            "Scenario: AUTH-008 Single sign-on"
        )
    );
    assert_contract_unchanged(&repo, &shared);
}

#[test]
fn ids_066_a_moved_pin_that_takes_a_local_id_fails() {
    let before = spec(&[("AUTH-001", "Expired")]);
    let local = "openspec/specs/auth/spec.md";
    let (repo, specs) = sharing(
        &[(SHARED_AUTH, &before)],
        &[(local, &spec(&[("AUTH-002", "Logout")]))],
    );
    repo.branch("feature");
    let after = spec(&[("AUTH-001", "Expired"), ("AUTH-002", "Locked")]);
    move_pin(&repo, "contract", &specs, &[(SHARED_AUTH, &after)]);
    repo.commit("chore: move the pin");

    let report = failed_gate(&repo);
    let line = duplicate(&report, "AUTH-002");
    for file in [
        at(&repo, local, "AUTH-002"),
        at(&repo, &format!("contract/{SHARED_AUTH}"), "AUTH-002"),
    ] {
        assert!(line.contains(&file), "no `{file}` in `{line}`");
    }
    let hint = report["fixes"][&line]["hint"]
        .as_str()
        .unwrap_or_else(|| panic!("no fix for `{line}`: {report}"));
    assert!(
        hint.contains("give the local scenario another ID"),
        "{hint}"
    );
}

#[test]
fn ids_067_rebase_renumbers_the_local_copy_past_shared_ids() {
    // `AUTH-003` is in a capability another repo owns: its number is taken all the same.
    let auth = spec(&[("AUTH-001", "Expired"), ("AUTH-002", "Locked")]);
    let billing = spec(&[("AUTH-003", "Payer")]);
    let shared = [
        (SHARED_AUTH, auth.as_str()),
        (SHARED_BILLING, billing.as_str()),
    ];
    let (repo, _specs) = sharing(&shared, &[]);
    repo.branch("feature");
    let local = "openspec/changes/logout/specs/auth/spec.md";
    let added = delta(&[("AUTH-002", "Logout")]);
    repo.write(local, &added);
    let test = "// spec: AUTH-002\n#[test]\nfn auth_002_logout_ends_the_session() {}\n";
    repo.write("tests/logout.rs", test);
    repo.commit("spec: propose logout");

    let out = sj(&repo, &["ids", "rebase"]);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out));

    assert_eq!(read(&repo, local), added.replace("AUTH-002", "AUTH-004"));
    assert_eq!(
        read(&repo, "tests/logout.rs"),
        test.replace("AUTH-002", "AUTH-004")
            .replace("auth_002", "auth_004")
    );
    assert_contract_unchanged(&repo, &shared);
}

#[test]
fn ids_067_rebase_leaves_the_base_proof_of_a_shared_scenario_alone() {
    let auth = spec(&[
        ("AUTH-001", "Expired"),
        ("AUTH-002", "Locked"),
        ("AUTH-003", "Payer"),
    ]);
    let shared = [(SHARED_AUTH, auth.as_str())];
    let proof = "// spec: AUTH-002\n#[test]\nfn auth_002_locked_shared_proof() {}\n";
    let (repo, _specs) = sharing(&shared, &[("tests/locked.rs", proof)]);
    repo.branch("feature");
    let local = "openspec/changes/logout/specs/auth/spec.md";
    let added = delta(&[("AUTH-002", "Logout")]);
    repo.write(local, &added);
    let test = "// spec: AUTH-002\n#[test]\nfn auth_002_logout_ends_the_session() {}\n";
    repo.write("tests/logout.rs", test);
    repo.commit("spec: propose logout");

    let out = sj(&repo, &["ids", "rebase"]);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out));

    assert_eq!(read(&repo, "tests/locked.rs"), proof, "{}", text(&out));
    assert_eq!(read(&repo, local), added.replace("AUTH-002", "AUTH-004"));
    assert_eq!(
        read(&repo, "tests/logout.rs"),
        test.replace("AUTH-002", "AUTH-004")
            .replace("auth_002", "auth_004")
    );
    let gaps = text(&trace(&repo));
    assert!(gaps.contains("gap     AUTH-001 "), "{gaps}");
    assert!(!gaps.contains("gap     AUTH-002 "), "{gaps}");
    assert_contract_unchanged(&repo, &shared);
}

/// The shared scenarios a base test can belong to are not only those in `specs/` of a capability
/// the repo owns: a shared open change's and another repo's capability's are shared too.
#[test]
fn ids_067_rebase_leaves_base_tests_of_pending_and_unowned_shared_scenarios_alone() {
    let auth = spec(&[("AUTH-001", "Expired")]);
    let pending = delta(&[("AUTH-002", "Locked")]);
    let billing = spec(&[("BILL-001", "Charge")]);
    let shared = [
        (SHARED_AUTH, auth.as_str()),
        (
            "specjutsu/changes/lock/specs/auth/spec.md",
            pending.as_str(),
        ),
        (SHARED_BILLING, billing.as_str()),
    ];
    let locked = "#[test]\nfn auth_002_locked_shared_proof() {}\n";
    let charged = "#[test]\nfn bill_001_charge_shared_proof() {}\n";
    let (repo, _specs) = sharing(
        &shared,
        &[("tests/locked.rs", locked), ("tests/charge.rs", charged)],
    );
    repo.branch("feature");
    let logout = "openspec/changes/logout/specs/auth/spec.md";
    let logged_out = delta(&[("AUTH-002", "Logout")]);
    repo.write(logout, &logged_out);
    let refund = "openspec/changes/refund/specs/refunds/spec.md";
    let refunded = delta(&[("BILL-001", "Refund")]);
    repo.write(refund, &refunded);
    repo.commit("spec: propose logout and refund");

    let out = sj(&repo, &["ids", "rebase"]);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out));

    assert_eq!(read(&repo, "tests/locked.rs"), locked, "{}", text(&out));
    assert_eq!(read(&repo, "tests/charge.rs"), charged, "{}", text(&out));
    assert_eq!(
        read(&repo, logout),
        logged_out.replace("AUTH-002", "AUTH-003")
    );
    assert_eq!(
        read(&repo, refund),
        refunded.replace("BILL-001", "BILL-002")
    );
    assert_contract_unchanged(&repo, &shared);
}

#[test]
fn ids_068_reserve_skips_shared_ids() {
    // `AUTH-007` is in a capability another repo owns: its number is taken all the same.
    let auth = spec(&[("AUTH-001", "Expired")]);
    let billing = spec(&[("AUTH-007", "Payer")]);
    let shared = [
        (SHARED_AUTH, auth.as_str()),
        (SHARED_BILLING, billing.as_str()),
    ];
    let (repo, _specs) = sharing(&shared, &[]);

    assert_eq!(
        stdout(&repo, &["ids", "reserve", "new-change", "AUTH", "2"]),
        "reserved AUTH-008..009 for new-change\n"
    );
    assert_contract_unchanged(&repo, &shared);
}

#[test]
fn ids_069_the_next_free_id_comes_after_the_shared_ones() {
    let (repo, _specs) = sharing(
        &[(SHARED_AUTH, &spec(&[("AUTH-007", "Locked")]))],
        &[(
            "openspec/specs/auth/spec.md",
            &spec(&[("AUTH-001", "Login")]),
        )],
    );

    let new = stdout(&repo, &["spec", "new", "x"]);
    assert_eq!(new, "created openspec/changes/x\nnext AUTH-008\n");

    let instructions = stdout(&repo, &["instructions", "x"]);
    let next: Vec<&str> = instructions
        .lines()
        .filter(|l| l.starts_with("next AUTH-"))
        .collect();
    assert_eq!(next, ["next AUTH-008"], "{instructions}");
}

#[test]
fn ids_070_drafts_from_tests_skip_shared_ids() {
    let (repo, _specs) = sharing(
        &[(SHARED_AUTH, &spec(&[("AUTH-007", "Locked")]))],
        &[(
            "tests/login.rs",
            "#[test]\nfn login_is_remembered_for_a_day() {}\n",
        )],
    );

    let out = stdout(
        &repo,
        &["spec", "infer", "tests/login.rs", "--capability", "auth"],
    );

    assert!(out.starts_with("AUTH-008 [keep] "), "{out}");
}
