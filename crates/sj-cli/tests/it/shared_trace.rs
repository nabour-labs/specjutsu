//! CONF-103, CONF-105 and TRACE-046..049 (specjutsu/changes/shared-specs-read): `sj trace` reads the
//! shared scenarios a repo owns.

use std::process::Output;

use crate::base_read_errors::text;
use crate::shared_support::{config, mount, trace, AUTH_SPEC};
use crate::support::Repo;

const SHARED_AUTH: (&str, &str) = ("specjutsu/specs/auth/spec.md", AUTH_SPEC);
const LISTS_AUTH: &str = "path = \"contract\"\ncapabilities = [\"auth\"]\n";

/// A main spec with one scenario, `id`.
fn spec(capability: &str, id: &str) -> String {
    format!(
        "## Requirements\n\n### Requirement: {capability}\nThe system SHALL do {capability}.\n\n\
         #### Scenario: {id} Case\n- **WHEN** it runs\n- **THEN** it works\n"
    )
}

/// An open change's delta spec adding one scenario, `id`.
fn delta(capability: &str, id: &str) -> String {
    format!(
        "## ADDED Requirements\n\n### Requirement: {capability}\nThe system SHALL do {capability}.\n\n\
         #### Scenario: {id} Case\n- **WHEN** it runs\n- **THEN** it works\n"
    )
}

/// The stdout of a `sj trace` that ran to the end.
fn report(out: &Output) -> String {
    assert_eq!(out.status.code(), Some(0), "{}", text(out));
    String::from_utf8_lossy(&out.stdout).into_owned()
}

/// Whether `stdout` lists scenario `id` as a gap in `file`.
fn has_gap(stdout: &str, id: &str, file: &str) -> bool {
    stdout
        .lines()
        .any(|l| l.starts_with(&format!("gap     {id} ")) && l.contains(&format!("({file}:")))
}

#[test]
fn conf_103_an_openspec_store_layout_is_read() {
    let repo = Repo::with_lib("");
    mount(
        &repo,
        "contract",
        &[("openspec/specs/auth/spec.md", AUTH_SPEC)],
    );
    repo.write("specjutsu.toml", &config(LISTS_AUTH));
    repo.commit("main: share an OpenSpec store");

    let stdout = report(&trace(&repo));
    assert!(
        has_gap(&stdout, "AUTH-001", "contract/openspec/specs/auth/spec.md"),
        "{stdout}"
    );
}

#[test]
fn conf_105_specs_at_the_submodules_root_and_in_open_changes_are_read() {
    let repo = Repo::with_lib("");
    mount(
        &repo,
        "contract",
        &[(
            "changes/add-pay/specs/pay/spec.md",
            &delta("pay", "PAY-001"),
        )],
    );
    repo.write(
        "specjutsu.toml",
        &config("path = \"contract\"\ncapabilities = [\"pay\"]\n"),
    );
    repo.commit("main: share a capability that only an open change has");

    let stdout = report(&trace(&repo));
    assert!(
        has_gap(
            &stdout,
            "PAY-001",
            "contract/changes/add-pay/specs/pay/spec.md"
        ),
        "{stdout}"
    );
}

#[test]
fn trace_046_only_owned_shared_scenarios_are_gaps() {
    // `auth` is in an open change that is itself named `specs`: its capability is still `auth`.
    let auth = "specjutsu/changes/specs/specs/auth/spec.md";
    let repo = Repo::with_lib("");
    mount(
        &repo,
        "contract",
        &[
            (auth, &delta("auth", "AUTH-001")),
            (
                "specjutsu/specs/billing/spec.md",
                &spec("billing", "BILL-001"),
            ),
        ],
    );
    repo.write("specjutsu.toml", &config(LISTS_AUTH));
    repo.commit("main: own auth only");

    let out = trace(&repo);
    let stdout = report(&out);
    assert!(
        has_gap(&stdout, "AUTH-001", &format!("contract/{auth}")),
        "{stdout}"
    );
    let all = text(&out);
    assert!(!all.contains("BILL-001"), "{all}");
}

#[test]
fn trace_047_a_test_of_a_shared_scenario_the_repo_doesnt_own_is_not_an_orphan() {
    let repo = Repo::with_lib("");
    mount(
        &repo,
        "contract",
        &[
            SHARED_AUTH,
            (
                "specjutsu/specs/billing/spec.md",
                &spec("billing", "BILL-001"),
            ),
        ],
    );
    repo.write("specjutsu.toml", &config(LISTS_AUTH));
    // A test's name can only be an orphan when the specs in play use its prefix, so the repo has
    // a BILL scenario of its own. A `spec:` comment is checked whatever the prefix.
    repo.write(
        "openspec/specs/invoice/spec.md",
        &spec("invoice", "BILL-002"),
    );
    repo.write(
        "tests/billing.rs",
        "#[test]\nfn bill_001_charges_once() {}\n\n\
         // spec: BILL-001\n#[test]\nfn charges_are_recorded() {}\n",
    );
    repo.commit("main: tests of billing, which contract owns elsewhere");

    let stdout = report(&trace(&repo));
    assert!(stdout.contains(" 0 orphans,"), "{stdout}");
    assert!(
        !stdout.lines().any(|l| l.starts_with("orphan ")),
        "{stdout}"
    );
}

#[test]
fn trace_048_a_submodule_that_isnt_checked_out_stops_the_run() {
    let origin = Repo::with_lib("");
    mount(&origin, "contract", &[SHARED_AUTH]);
    origin.write("specjutsu.toml", &config(LISTS_AUTH));
    origin.commit("main: share auth");

    // A clone without `--recurse-submodules` leaves `contract` never initialised.
    let clone = Repo {
        dir: tempfile::tempdir().unwrap(),
    };
    clone.git(&["clone", "-q", origin.path().to_str().unwrap(), "."]);
    assert!(!clone.path().join("contract/.git").exists());

    let out = trace(&clone);
    let all = text(&out);
    assert_eq!(out.status.code(), Some(2), "{all}");
    assert!(
        all.contains("git submodule update --init contract"),
        "{all}"
    );
}

#[test]
fn trace_049_tests_inside_the_shared_folder_are_not_the_repos_tests() {
    let repo = Repo::with_lib("");
    mount(
        &repo,
        "contract",
        &[
            SHARED_AUTH,
            ("tests/a.rs", "#[test]\nfn auth_001_expired() {}\n"),
        ],
    );
    // Test globs that reach into `contract/`, as `sj init`'s do.
    let toml = config(LISTS_AUTH).replace("tests/**/*.rs", "**/*.rs");
    repo.write("specjutsu.toml", &toml);
    repo.commit("main: the shared repo has tests of its own");

    let stdout = report(&trace(&repo));
    assert!(
        has_gap(&stdout, "AUTH-001", "contract/specjutsu/specs/auth/spec.md"),
        "{stdout}"
    );
    assert!(stdout.starts_with("trace: 0 mapped,"), "{stdout}");
}
