//! GATE-076..078 (specjutsu/changes/assumed-contracts, archive-by-id): which scenario markers change a fingerprint.

#[path = "../../sj-core/tests/support/mod.rs"]
mod support;

use assert_cmd::Command;
use support::Repo;

/// A spec file whose one scenario has the heading `title` and fixed steps.
fn spec(title: &str) -> String {
    format!(
        "# shop Specification\n\n## Purpose\nShop.\n\n## Requirements\n\n\
         ### Requirement: Shop\nThe system SHALL sell things.\n\n\
         #### Scenario: {title}\n- **WHEN** the feed is read\n- **THEN** it lists items\n"
    )
}

/// `sj gate --base main --json` on a repo whose scenario heading goes from `base` to `head`.
fn gate(base: &str, head: &str) -> serde_json::Value {
    let repo = Repo::with_lib("pub fn add(a: i32, b: i32) -> i32 { a + b }\n");
    repo.write("openspec/specs/shop/spec.md", &spec(base));
    repo.commit("spec");
    repo.branch("feature");
    repo.write("openspec/specs/shop/spec.md", &spec(head));
    repo.commit("spec: change heading");
    gate_json(&repo)
}

/// `sj gate --base main --json` on `repo`.
fn gate_json(repo: &Repo) -> serde_json::Value {
    let out = Command::cargo_bin("sj")
        .unwrap()
        .args(["gate", "--base", "main", "--json", "--root"])
        .arg(repo.path())
        .output()
        .unwrap();
    serde_json::from_slice(&out.stdout)
        .unwrap_or_else(|e| panic!("{e}: {}", String::from_utf8_lossy(&out.stdout)))
}

#[test]
fn gate_076_dropping_the_assumed_marker_leaves_a_scenario_unchanged() {
    // MYOS-003 has a test that passes on base and at head: were it classified `modified`, the
    // gate would ask for a red-on-base run and fail `green-on-base MYOS-003`. MYOS-004 sits in
    // the same file and is genuinely modified, which proves the file is parsed at head.
    const STEPS: &str = "- **WHEN** the feed is read\n- **THEN** it lists items\n";
    let file = |myos_003: &str, myos_004: &str| {
        format!(
            "# shop Specification\n\n## Purpose\nShop.\n\n## Requirements\n\n\
             ### Requirement: Shop\nThe system SHALL sell things.\n\n\
             #### Scenario: {myos_003}\n{STEPS}\n#### Scenario: {myos_004}\n{STEPS}"
        )
    };
    let repo = Repo::with_lib("pub fn add(a: i32, b: i32) -> i32 { a - b }\n");
    repo.write(
        "openspec/specs/shop/spec.md",
        &file(
            "MYOS-003 [assumed] Feed lists items by SKU",
            "MYOS-004 Feed adds prices",
        ),
    );
    repo.write(
        "tests/feed.rs",
        "#[test]\nfn myos_003_feed_lists_items_by_sku() { assert_eq!(1 + 1, 2); }\n",
    );
    repo.commit("spec");
    repo.branch("feature");
    repo.write(
        "openspec/specs/shop/spec.md",
        &file(
            "MYOS-003 Feed lists items by SKU",
            "MYOS-004 Feed adds prices together",
        ),
    );
    repo.write(
        "src/lib.rs",
        "pub fn add(a: i32, b: i32) -> i32 { a + b }\n",
    );
    repo.write(
        "tests/prices.rs",
        "#[test]\nfn myos_004_feed_adds_prices() { assert_eq!(demo::add(2, 2), 4); }\n",
    );
    repo.commit("spec: drop [assumed], fix prices");
    let v = gate_json(&repo);

    assert_eq!(v["changes"]["MYOS-004"], "modified", "{v}");
    // `changes` lists every scenario that is not `unchanged`.
    assert!(v["changes"].get("MYOS-003").is_none(), "{v}");
    let failures = v["failures"].as_array().unwrap();
    assert!(
        !failures
            .iter()
            .any(|f| f.as_str().unwrap().contains("MYOS-003")),
        "{v}"
    );
    assert_eq!(v["pass"], true, "{v}");
}

#[test]
fn gate_077_adding_a_keep_marker_still_modifies_a_scenario() {
    let v = gate(
        "PAY-012 Refunds under $100 auto-approve",
        "PAY-012 [keep] Refunds under $100 auto-approve",
    );
    assert_eq!(v["changes"]["PAY-012"], "modified", "{v}");
}

#[test]
fn gate_078_dropping_the_keep_marker_leaves_a_scenario_unchanged() {
    // As in GATE-076: PAY-012's test passes on base, so a `modified` PAY-012 would fail
    // `green-on-base PAY-012`, and the modified PAY-013 proves the file is parsed at head.
    const STEPS: &str = "- **WHEN** a refund of $99 is requested\n- **THEN** it is approved\n";
    let file = |pay_012: &str, pay_013: &str| {
        format!(
            "# pay Specification\n\n## Purpose\nPay.\n\n## Requirements\n\n\
             ### Requirement: Refunds\nThe system SHALL refund.\n\n\
             #### Scenario: {pay_012}\n{STEPS}\n#### Scenario: {pay_013}\n{STEPS}"
        )
    };
    let repo = Repo::with_lib("pub fn add(a: i32, b: i32) -> i32 { a - b }\n");
    repo.write(
        "openspec/specs/pay/spec.md",
        &file(
            "PAY-012 [keep] Refunds under $100 auto-approve",
            "PAY-013 Refunds are added",
        ),
    );
    repo.write(
        "tests/refunds.rs",
        "#[test]\nfn pay_012_refunds_under_100_auto_approve() { assert_eq!(1 + 1, 2); }\n",
    );
    repo.commit("spec");
    repo.branch("feature");
    repo.write(
        "openspec/specs/pay/spec.md",
        &file(
            "PAY-012 Refunds under $100 auto-approve",
            "PAY-013 Refunds are added together",
        ),
    );
    repo.write(
        "src/lib.rs",
        "pub fn add(a: i32, b: i32) -> i32 { a + b }\n",
    );
    repo.write(
        "tests/totals.rs",
        "#[test]\nfn pay_013_refunds_are_added() { assert_eq!(demo::add(2, 2), 4); }\n",
    );
    repo.commit("spec: drop [keep], fix totals");
    let v = gate_json(&repo);

    assert_eq!(v["changes"]["PAY-013"], "modified", "{v}");
    // `changes` lists every scenario that is not `unchanged`.
    assert!(v["changes"].get("PAY-012").is_none(), "{v}");
    let failures = v["failures"].as_array().unwrap();
    assert!(
        !failures
            .iter()
            .any(|f| f.as_str().unwrap().contains("PAY-012")),
        "{v}"
    );
    assert_eq!(v["pass"], true, "{v}");
}
