//! LOOP-055, LOOP-056, LOOP-058 (specjutsu/changes/assumed-contracts): `sj verify` warns about
//! assumed scenarios without counting them as problems.

#[path = "../../sj-core/tests/support/mod.rs"]
mod support;

use std::path::Path;

use assert_cmd::Command;
use support::Repo;

const WARN: &str = "warn    assumed MYOS-003 (contract not confirmed against a real sample)";

fn sj(root: &Path, args: &[&str]) -> Command {
    let mut c = Command::cargo_bin("sj").unwrap();
    c.args(args).arg("--root").arg(root);
    c
}

fn stdout(c: &mut Command) -> String {
    String::from_utf8(c.output().unwrap().stdout).unwrap()
}

/// A repo on `main` whose `.gitignore` keeps the ledger out of the branch, as `sj init` does.
fn repo() -> Repo {
    let repo = Repo::with_lib("");
    repo.write(".gitignore", "target/\nCargo.lock\n.specjutsu/\n");
    repo.commit("ignore the ledger");
    repo
}

/// A delta spec with one requirement under `section` (`ADDED` or `MODIFIED`).
fn delta(section: &str, requirement: &str, heading: &str) -> String {
    format!(
        "## {section} Requirements\n\n### Requirement: {requirement}\nThe system SHALL do it.\n\n\
         #### Scenario: {heading}\n- **WHEN** the feed is read\n- **THEN** it lists items\n"
    )
}

/// A capability spec with one requirement and one scenario.
fn capability(name: &str, requirement: &str, heading: &str) -> String {
    format!(
        "# {name} Specification\n\n## Purpose\n{name}.\n\n## Requirements\n\n\
         ### Requirement: {requirement}\nThe system SHALL do it.\n\n\
         #### Scenario: {heading}\n- **WHEN** the feed is read\n- **THEN** it lists items\n"
    )
}

/// A change folder `openspec/changes/<change>/` with one delta spec for `capability`.
fn change(repo: &Repo, change: &str, capability: &str, spec: &str, task: &str) {
    repo.write(
        &format!("openspec/changes/{change}/proposal.md"),
        "## Why\n\nTest.\n",
    );
    repo.write(
        &format!("openspec/changes/{change}/specs/{capability}/spec.md"),
        spec,
    );
    repo.write(
        &format!("openspec/changes/{change}/tasks.md"),
        &format!("- [ ] 1.1 {task}\n"),
    );
}

/// Write `tests` failing, record a red `sj test` run, then make them pass and record green.
fn prove(repo: &Repo, file: &str, tests: &[&str], body: &str) {
    let write = |body: &str| {
        let src: Vec<String> = tests
            .iter()
            .map(|t| format!("#[test]\nfn {t}() {{ {body} }}\n"))
            .collect();
        repo.write(file, &src.join("\n"));
    };
    write("panic!(\"red\");");
    repo.commit("red");
    sj(repo.path(), &["test"]).assert().code(1);
    write(body);
    repo.commit("green");
    sj(repo.path(), &["test"]).assert().success();
}

#[test]
fn loop_055_verify_warns_about_an_assumed_scenario_and_still_passes() {
    let repo = repo();
    repo.branch("feature");
    // MYOS-001 is declared after MYOS-003, so the sorted output proves the order is by ID.
    let spec = delta(
        "ADDED",
        "Feed",
        "MYOS-003 [assumed] Feed lists items by SKU",
    ) + "\n#### Scenario: MYOS-001 [assumed] Feed has a title\n- **WHEN** the feed is read\n- **THEN** it has a title\n";
    change(
        &repo,
        "add-myos-feed",
        "myos",
        &spec,
        "Feed (MYOS-001, MYOS-003)",
    );
    repo.write("src/lib.rs", "pub fn feed() {}\n");
    prove(
        &repo,
        "tests/feed.rs",
        &[
            "myos_001_feed_has_a_title",
            "myos_003_feed_lists_items_by_sku",
        ],
        "demo::feed();",
    );

    sj(repo.path(), &["verify"])
        .assert()
        .success()
        .stdout(format!(
            "warn    assumed MYOS-001 (contract not confirmed against a real sample)\n{WARN}\nverify: ok\n"
        ));
    let json: serde_json::Value =
        serde_json::from_str(&stdout(&mut sj(repo.path(), &["verify", "--json"]))).unwrap();
    assert_eq!(json["ok"], true, "{json}");
    assert_eq!(
        json["assumed"],
        serde_json::json!(["MYOS-001", "MYOS-003"]),
        "{json}"
    );
}

#[test]
fn loop_056_verify_warns_about_assumed_scenarios_already_archived() {
    let repo = repo();
    repo.write(
        "openspec/specs/myos/spec.md",
        &capability("myos", "Feed", "MYOS-003 [assumed] Feed lists items by SKU"),
    );
    repo.write(
        "tests/feed.rs",
        "#[test]\nfn myos_003_feed_lists_items_by_sku() {}\n",
    );
    repo.commit("myos feed");
    repo.branch("feature");
    change(
        &repo,
        "add-photo-limits",
        "photos",
        &delta("ADDED", "Limits", "PHOT-001 Reject a photo over 10 MB"),
        "Limits (PHOT-001)",
    );
    repo.write("src/lib.rs", "pub fn limit() {}\n");
    prove(
        &repo,
        "tests/photos.rs",
        &["phot_001_reject_a_photo_over_10_mb"],
        "demo::limit();",
    );

    let out = stdout(&mut sj(repo.path(), &["verify", "add-photo-limits"]));
    assert!(out.lines().any(|l| l == WARN), "{out}");
}

#[test]
fn loop_058_confirming_an_assumed_scenario_needs_no_red_run() {
    let repo = repo();
    repo.write(
        "openspec/specs/myos/spec.md",
        &capability("myos", "Feed", "MYOS-003 [assumed] Feed lists items by SKU"),
    );
    repo.write(
        "tests/feed.rs",
        "#[test]\nfn myos_003_feed_lists_items_by_sku() {}\n",
    );
    repo.commit("myos feed");
    repo.branch("feature");

    // Control: while the change's copy keeps the marker, the scenario is still assumed.
    let copy = |heading: &str| {
        change(
            &repo,
            "confirm-myos-feed",
            "myos",
            &delta("MODIFIED", "Feed", heading),
            "Confirm the feed (MYOS-003)",
        );
        repo.commit(heading);
    };
    copy("MYOS-003 [assumed] Feed lists items by SKU");
    sj(repo.path(), &["test"]).assert().success();
    let out = stdout(&mut sj(repo.path(), &["verify"]));
    assert!(out.lines().any(|l| l == WARN), "{out}");

    // The same steps without the marker: confirmed, with only a green run in the ledger.
    copy("MYOS-003 Feed lists items by SKU");
    sj(repo.path(), &["test"]).assert().success();
    let verify = sj(repo.path(), &["verify"]).assert().success();
    let out = String::from_utf8(verify.get_output().stdout.clone()).unwrap();
    assert!(out.contains("verify: ok"), "{out}");
    assert!(!out.contains("unproven MYOS-003"), "{out}");
    assert!(!out.contains("assumed MYOS-003"), "{out}");
}
