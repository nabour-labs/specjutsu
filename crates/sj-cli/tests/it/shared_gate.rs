//! GATE-228 to GATE-240 (specjutsu/changes/shared-specs-read): `sj gate` reads the base shared
//! specs from the submodule commit that the merge base records, a moved pin needs proof of exactly
//! what it brings, and the base run and the test-drift replay can read the shared folder.

use crate::approved::approve;
use crate::base_read_errors::{sj, text, tree_entry};
use crate::gate_id_clash::failures;
use crate::shared_support::{config, mount, move_pin, publish, AUTH_SPEC};
use crate::support::Repo;

const SPEC: &str = "specjutsu/specs/auth/spec.md";
const LISTS_AUTH: &str = "path = \"contract\"\ncapabilities = [\"auth\"]\n";

/// Where the spec repository's open change `x` keeps its copy of `auth`.
const OPEN: &str = "specjutsu/changes/x/specs/auth/spec.md";

/// Code that already does what `AUTH-001` says.
const ACCEPTS: &str = "pub fn accepts(expired: bool) -> bool { !expired }\n";

/// The repo's test of the shared `AUTH-001`.
const AUTH_TEST: &str = "// spec: AUTH-001\n#[test]\nfn auth_001_expired_is_refused() {\n    \
                         assert!(!demo::accepts(true));\n}\n";

/// A repo whose `main` owns `auth` from the submodule `contract` and tests `AUTH-001`, with `lib`
/// as its code. Returns it with the spec repository.
fn sharing_auth(lib: &str) -> (Repo, Repo) {
    let repo = Repo::with_lib(lib);
    let specs = mount(&repo, "contract", &[(SPEC, AUTH_SPEC)]);
    repo.write("specjutsu.toml", &config(LISTS_AUTH));
    repo.write("tests/auth.rs", AUTH_TEST);
    repo.commit("main: share auth and test it");
    (repo, specs)
}

/// The JSON report of `sj gate --base main`, which exited with `code`.
fn gate_report(repo: &Repo, code: i32) -> serde_json::Value {
    let out = sj(repo, &["gate", "--json"]);
    let all = text(&out);
    assert_eq!(out.status.code(), Some(code), "{all}");
    serde_json::from_slice(&out.stdout).unwrap_or_else(|e| panic!("{e}: {all}"))
}

/// Each proven scenario of `report` with its evidence.
fn proven(report: &serde_json::Value) -> Vec<(&str, &str)> {
    report["proven"]
        .as_array()
        .unwrap_or_else(|| panic!("no proven array: {report}"))
        .iter()
        .map(|p| (p["id"].as_str().unwrap(), p["red"].as_str().unwrap()))
        .collect()
}

#[test]
fn gate_228_existing_shared_scenarios_are_not_new() {
    let (repo, _specs) = sharing_auth(&format!(
        "{ACCEPTS}pub fn add(a: i32, b: i32) -> i32 {{ a - b }}\n"
    ));
    repo.branch("feature");
    repo.add_change("math", &[("MATH-001", "Add")]);
    repo.write(
        "src/lib.rs",
        &format!("{ACCEPTS}pub fn add(a: i32, b: i32) -> i32 {{ a + b }}\n"),
    );
    repo.write(
        "tests/add.rs",
        "#[test]\nfn math_001_adds() { assert_eq!(demo::add(2, 2), 4); }\n",
    );
    approve(repo.path(), "math");
    repo.commit("feat(MATH-001): green");

    let report = gate_report(&repo, 0);
    assert_eq!(failures(&report), Vec::<String>::new(), "{report}");
    assert_eq!(proven(&report), [("MATH-001", "red:assert")], "{report}");
}

#[test]
fn gate_233_adopting_shared_specs_needs_no_red_run() {
    // The project declares no package `sources`, so every file the built-in rule doesn't set
    // aside is source.
    let adopted = config(LISTS_AUTH).replace("sources = [\"src/**\"]\n", "");
    assert!(!adopted.contains("sources"), "{adopted}");
    let (before, _) = adopted.split_once("\n[shared]\n").unwrap();

    let repo = Repo::with_lib(ACCEPTS);
    repo.write("specjutsu.toml", before);
    repo.commit("main: the project, without shared specs");
    repo.branch("feature");
    let _specs = mount(&repo, "contract", &[(SPEC, AUTH_SPEC)]);
    repo.write("specjutsu.toml", &adopted);
    repo.write("tests/auth.rs", AUTH_TEST);
    repo.commit("chore: adopt the shared specs");
    assert!(repo.path().join(".gitmodules").is_file());

    let report = gate_report(&repo, 0);
    assert_eq!(failures(&report), Vec::<String>::new(), "{report}");
    assert_eq!(proven(&report), [("AUTH-001", "green:linked")], "{report}");
}

#[test]
fn gate_234_a_missing_base_commit_is_an_environment_error() {
    let (repo, specs) = sharing_auth(ACCEPTS);
    // `main` records a commit of the spec repository that the submodule never fetched. A plain
    // `git commit`: `add -A` would put the checked-out commit back.
    let missing = publish(&specs, &[("notes.md", "Notes.\n")]);
    repo.git(&[
        "update-index",
        "--cacheinfo",
        &format!("160000,{missing},contract"),
    ]);
    repo.git(&["commit", "-q", "-m", "main: move the pin"]);
    assert!(tree_entry(&repo, "main", "contract").starts_with(&format!("160000 commit {missing}")));
    repo.branch("feature");
    repo.commit("chore: the pin the submodule has");
    assert!(!tree_entry(&repo, "HEAD", "contract").contains(&missing));

    let out = sj(&repo, &["gate"]);
    let all = text(&out);
    assert_eq!(out.status.code(), Some(2), "{all}");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains(&missing[..7]), "{all}");
    assert!(stderr.contains("git -C contract fetch"), "{all}");
    assert!(
        !String::from_utf8_lossy(&out.stdout)
            .lines()
            .any(|l| l.starts_with("gate:")),
        "{all}"
    );
}

#[test]
fn gate_238_renaming_the_shared_folder_hides_nothing() {
    let (repo, specs) = sharing_auth(ACCEPTS);
    repo.branch("feature");
    repo.git(&["mv", "contract", "spec-contract"]);
    repo.write(
        "specjutsu.toml",
        &config("path = \"spec-contract\"\ncapabilities = [\"auth\"]\n"),
    );
    let reworded = AUTH_SPEC.replace("it is refused", "it is refused with 401");
    assert_ne!(reworded, AUTH_SPEC);
    move_pin(&repo, "spec-contract", &specs, &[(SPEC, &reworded)]);
    repo.commit("chore: move the shared folder and its pin");

    let report = gate_report(&repo, 1);
    assert_eq!(
        failures(&report),
        ["green-on-base AUTH-001 auth_001_expired_is_refused"],
        "{report}"
    );
}

/// The open change's MODIFIED copy of `AUTH-001`, reworded, with `marker` before its name.
fn open_reword(marker: &str) -> String {
    let copy = AUTH_SPEC
        .replace("## Requirements", "## MODIFIED Requirements")
        .replace("AUTH-001 Expired", &format!("AUTH-001 {marker}Expired"))
        .replace("it is refused", "it is refused with 401");
    assert!(copy.contains("it is refused with 401"), "{copy}");
    copy
}

/// A repo whose `main` owns `auth` from a spec repository that has `AUTH-001` in `specs/` and
/// `copy` in an open change, with code that already does what `AUTH-001` says and no test of it.
fn sharing_an_open_change(copy: &str) -> (Repo, Repo) {
    let repo = Repo::with_lib(ACCEPTS);
    let specs = mount(&repo, "contract", &[(SPEC, AUTH_SPEC), (OPEN, copy)]);
    repo.write("specjutsu.toml", &config(LISTS_AUTH));
    repo.commit("main: share auth");
    (repo, specs)
}

#[test]
fn gate_228_an_open_changes_shared_reword_is_not_new_while_the_pin_stays() {
    let (repo, _specs) = sharing_an_open_change(&open_reword(""));
    repo.write("tests/auth.rs", AUTH_TEST);
    repo.commit("main: test AUTH-001");
    repo.branch("feature");
    repo.write("notes.md", "Notes.\n");
    repo.commit("docs: notes");

    let report = gate_report(&repo, 0);
    assert_eq!(failures(&report), Vec::<String>::new(), "{report}");
    assert_eq!(proven(&report), [], "{report}");
}

#[test]
fn gate_228_the_open_changes_keep_marker_is_the_one_judged() {
    // The first test of a shared scenario that `main` has. The open change's copy is the one
    // judged, so its `[keep]` marker counts.
    let (repo, _specs) = sharing_an_open_change(&open_reword("[keep] "));
    repo.branch("feature");
    repo.write("tests/auth.rs", AUTH_TEST);
    repo.commit("test: cover AUTH-001");

    let report = gate_report(&repo, 0);
    assert_eq!(failures(&report), Vec::<String>::new(), "{report}");
    assert_eq!(proven(&report), [("AUTH-001", "green:keep")], "{report}");
}

#[test]
fn gate_233_adopting_an_open_changes_shared_reword_needs_no_red_run() {
    let adopted = config(LISTS_AUTH);
    let (before, _) = adopted.split_once("\n[shared]\n").unwrap();

    let repo = Repo::with_lib(ACCEPTS);
    repo.write("specjutsu.toml", before);
    repo.commit("main: the project, without shared specs");
    repo.branch("feature");
    let copy = open_reword("");
    let _specs = mount(&repo, "contract", &[(SPEC, AUTH_SPEC), (OPEN, &copy)]);
    repo.write("specjutsu.toml", &adopted);
    repo.write("tests/auth.rs", AUTH_TEST);
    repo.commit("chore: adopt the shared specs");

    let report = gate_report(&repo, 0);
    assert_eq!(failures(&report), Vec::<String>::new(), "{report}");
    assert_eq!(proven(&report), [("AUTH-001", "green:linked")], "{report}");
}

#[test]
fn gate_238_renaming_the_shared_folder_hides_no_reword_in_an_open_change() {
    // As above, with the rewording in an open change and `specs/` still as it was.
    let (repo, specs) = sharing_auth(ACCEPTS);
    repo.branch("feature");
    repo.git(&["mv", "contract", "spec-contract"]);
    repo.write(
        "specjutsu.toml",
        &config("path = \"spec-contract\"\ncapabilities = [\"auth\"]\n"),
    );
    move_pin(&repo, "spec-contract", &specs, &[(OPEN, &open_reword(""))]);
    repo.commit("chore: move the shared folder and its pin");

    let report = gate_report(&repo, 1);
    assert_eq!(
        failures(&report),
        ["green-on-base AUTH-001 auth_001_expired_is_refused"],
        "{report}"
    );
}

/// The open change's copy of `auth`, adding scenario `AUTH-<n>` with `marker` before its name.
fn open_adds(n: u32, marker: &str) -> String {
    format!(
        "## ADDED Requirements\n\n### Requirement: Revocation\nThe system SHALL refuse revoked \
         tokens.\n\n#### Scenario: AUTH-00{n} {marker}Revoked\n- **WHEN** a token is revoked\n\
         - **THEN** it is refused\n"
    )
}

/// A main spec under `specs/billing/` with `BILL-001`.
const BILL_SPEC: &str = "## Requirements\n\n### Requirement: Billing\nThe system SHALL bill.\n\n\
     #### Scenario: BILL-001 Overdue\n- **WHEN** an invoice is overdue\n- **THEN** it is flagged\n";

const BILL: &str = "specjutsu/specs/billing/spec.md";

/// A repo whose `main` owns `auth` and tests `AUTH-001`, on a new branch that moved the pin to a
/// commit with `files`, not yet committed.
fn moved_pin(lib: &str, files: &[(&str, &str)]) -> (Repo, Repo) {
    let (repo, specs) = sharing_auth(lib);
    repo.branch("feature");
    move_pin(&repo, "contract", &specs, files);
    (repo, specs)
}

#[test]
fn gate_229_a_new_pins_new_scenario_needs_a_test() {
    let (repo, _specs) = moved_pin(ACCEPTS, &[(OPEN, &open_adds(2, ""))]);
    repo.commit("chore: move the pin");

    let report = gate_report(&repo, 1);
    assert_eq!(failures(&report), ["untested AUTH-002"], "{report}");
}

#[test]
fn gate_230_a_new_pins_scenario_is_proven_red_on_base() {
    let revoked =
        |accepted: bool| format!("{ACCEPTS}pub fn accepts_revoked() -> bool {{ {accepted} }}\n");
    let (repo, _specs) = moved_pin(&revoked(true), &[(OPEN, &open_adds(2, ""))]);
    repo.write("src/lib.rs", &revoked(false));
    repo.write(
        "tests/revoked.rs",
        "#[test]\nfn auth_002_revoked_is_refused() { assert!(!demo::accepts_revoked()); }\n",
    );
    repo.commit("feat(AUTH-002): green");

    let report = gate_report(&repo, 0);
    assert_eq!(failures(&report), Vec::<String>::new(), "{report}");
    assert_eq!(proven(&report), [("AUTH-002", "red:assert")], "{report}");
}

#[test]
fn gate_231_a_reworded_shared_scenario_needs_a_new_proof() {
    let reworded = AUTH_SPEC.replace("it is refused", "it is refused with 401");
    assert_ne!(reworded, AUTH_SPEC);
    let (repo, _specs) = moved_pin(ACCEPTS, &[(SPEC, &reworded)]);
    repo.commit("chore: move the pin");

    let report = gate_report(&repo, 1);
    assert_eq!(
        failures(&report),
        ["green-on-base AUTH-001 auth_001_expired_is_refused"],
        "{report}"
    );
}

#[test]
fn gate_232_a_pin_move_that_owns_nothing_new_passes() {
    // The project declares no package `sources`, so every file the built-in rule doesn't set
    // aside is source.
    let lists_auth = config(LISTS_AUTH).replace("sources = [\"src/**\"]\n", "");
    let repo = Repo::with_lib(ACCEPTS);
    let specs = mount(&repo, "contract", &[(SPEC, AUTH_SPEC), (BILL, BILL_SPEC)]);
    repo.write("specjutsu.toml", &lists_auth);
    repo.write("tests/auth.rs", AUTH_TEST);
    repo.commit("main: share auth and test it");
    repo.branch("feature");
    let reworded = BILL_SPEC.replace("it is flagged", "it is flagged in red");
    assert_ne!(reworded, BILL_SPEC);
    move_pin(&repo, "contract", &specs, &[(BILL, &reworded)]);
    repo.commit("chore: move the pin");

    let report = gate_report(&repo, 0);
    assert_eq!(failures(&report), Vec::<String>::new(), "{report}");
    assert_eq!(proven(&report), [], "{report}");
}

#[test]
fn gate_235_archiving_a_keep_scenario_in_the_shared_repo_changes_nothing() {
    let open = open_adds(3, "[keep] ");
    let repo = Repo::with_lib(ACCEPTS);
    let specs = mount(&repo, "contract", &[(SPEC, AUTH_SPEC), (OPEN, &open)]);
    repo.write("specjutsu.toml", &config(LISTS_AUTH));
    repo.write("tests/auth.rs", AUTH_TEST);
    repo.commit("main: share auth and test AUTH-001");
    repo.branch("feature");
    // The shared repo archives change `x`: its delta moves to the archive as it is, and `specs/`
    // gets the scenario without the marker.
    std::fs::create_dir_all(specs.path().join("specjutsu/changes/archive")).unwrap();
    specs.git(&[
        "mv",
        "specjutsu/changes/x",
        "specjutsu/changes/archive/2026-12-24-x",
    ]);
    let added = open_adds(3, "");
    let (_, requirement) = added.split_once("## ADDED Requirements\n\n").unwrap();
    let archived = format!("{AUTH_SPEC}\n{requirement}");
    move_pin(&repo, "contract", &specs, &[(SPEC, &archived)]);
    repo.commit("chore: move the pin");

    let report = gate_report(&repo, 0);
    assert_eq!(failures(&report), Vec::<String>::new(), "{report}");
    assert_eq!(proven(&report), [], "{report}");
}

#[test]
fn gate_239_a_new_shared_scenario_without_an_id_fails() {
    let added = format!(
        "{AUTH_SPEC}\n#### Scenario: Revoked\n- **WHEN** a token is revoked\n\
         - **THEN** it is refused\n"
    );
    let line = added
        .lines()
        .position(|l| l == "#### Scenario: Revoked")
        .unwrap()
        + 1;
    let (repo, _specs) = moved_pin(ACCEPTS, &[(SPEC, &added)]);
    repo.commit("chore: move the pin");

    let report = gate_report(&repo, 1);
    assert_eq!(
        failures(&report),
        [format!("unidentified Revoked (contract/{SPEC}:{line})")],
        "{report}"
    );
}

#[test]
fn gate_240_listing_another_capability_makes_nothing_new() {
    let repo = Repo::with_lib(ACCEPTS);
    let _specs = mount(&repo, "contract", &[(SPEC, AUTH_SPEC), (BILL, BILL_SPEC)]);
    repo.write("specjutsu.toml", &config(LISTS_AUTH));
    repo.write("tests/auth.rs", AUTH_TEST);
    repo.commit("main: share auth and test it");
    repo.branch("feature");
    repo.write(
        "specjutsu.toml",
        &config("path = \"contract\"\ncapabilities = [\"auth\", \"billing\"]\n"),
    );
    repo.commit("chore: own billing too");

    let report = gate_report(&repo, 0);
    assert_eq!(failures(&report), Vec::<String>::new(), "{report}");
    assert_eq!(proven(&report), [], "{report}");
}

/// The fixture in the spec repository, which the repo reads as `contract/fixtures/token.json`.
const TOKEN: (&str, &str) = ("fixtures/token.json", "{\"token\": \"revoked\"}\n");

/// Code that does what `AUTH-001` says, and accepts a revoked token when `accepted`.
fn revoked_code(accepted: bool) -> String {
    format!("{ACCEPTS}pub fn accepts_revoked() -> bool {{ {accepted} }}\n")
}

/// The repo's test of the shared `AUTH-002`, which reads the shared fixture into `var`.
fn fixture_test(var: &str) -> String {
    format!(
        "#[test]\nfn auth_002_revoked_is_refused() {{\n    \
         let {var} = std::fs::read_to_string(\"contract/fixtures/token.json\").unwrap();\n    \
         assert!({var}.contains(\"revoked\"));\n    assert!(!demo::accepts_revoked());\n}}\n"
    )
}

#[test]
fn gate_236_the_base_run_can_read_shared_files() {
    // The pin move brings `AUTH-002` and the fixture, and `main`'s code already refuses.
    let (repo, _specs) = moved_pin(&revoked_code(false), &[(OPEN, &open_adds(2, "")), TOKEN]);
    repo.write("tests/revoked.rs", &fixture_test("token"));
    repo.commit("chore: move the pin and test AUTH-002");

    let report = gate_report(&repo, 1);
    assert_eq!(
        failures(&report),
        ["green-on-base AUTH-002 auth_002_revoked_is_refused"],
        "{report}"
    );
}

#[test]
fn gate_237_the_test_drift_replay_can_read_shared_files() {
    let (repo, _specs) = moved_pin(&revoked_code(true), &[(OPEN, &open_adds(2, "")), TOKEN]);
    repo.write("tests/revoked.rs", &fixture_test("token"));
    repo.commit("test(AUTH-002): red");
    repo.write("src/lib.rs", &revoked_code(false));
    repo.commit("feat(AUTH-002): green");
    repo.write("tests/revoked.rs", &fixture_test("fixture"));
    repo.commit("refactor: rename a variable in the AUTH-002 test");

    let out = sj(&repo, &["gate"]);
    let all = text(&out);
    for kind in ["test-edited", "test-weakened", "test-changed"] {
        assert!(!all.contains(kind), "{all}");
    }
    assert_eq!(out.status.code(), Some(0), "{all}");

    // The control: the replay does run this test. With the code broken and the test no longer
    // looking, it reports the test.
    repo.write("src/lib.rs", &revoked_code(true));
    repo.write(
        "tests/revoked.rs",
        "#[test]\nfn auth_002_revoked_is_refused() { assert!(demo::accepts_revoked()); }\n",
    );
    repo.commit("chore: stop looking");
    let all = text(&sj(&repo, &["gate"]));
    assert!(all.contains("test-weakened AUTH-002"), "{all}");
}
