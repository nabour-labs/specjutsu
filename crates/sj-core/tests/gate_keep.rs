//! GATE-039..043 (specjutsu/changes/bugfix-changes), GATE-079, GATE-080
//! (specjutsu/changes/archive-by-id): `[keep]` scenarios must pass on base and at head.

mod support;

use std::collections::BTreeMap;
use std::path::PathBuf;

use sj_core::authoring::archive::{self, archive};
use sj_core::ci::render_markdown;
use sj_core::gate::{evaluate, run, Change, GateReport, Input, Options, Red, TestKey};
use sj_core::trace::{Mapped, Report, TestRef};
use sj_runners::cargo::{Outcome, Run, TestResult};
use support::Repo;

fn tref(name: &str) -> TestRef {
    TestRef {
        name: name.into(),
        file: PathBuf::from("tests/pay.rs"),
        line: 1,
        ..TestRef::default()
    }
}

/// The key of the test `tref(name)` of scenario `id`.
fn key(id: &str, name: &str) -> TestKey {
    let file = tref(name).file.to_string_lossy().into_owned();
    (id.into(), file, name.into())
}

fn head(results: &[(&str, Outcome)]) -> Option<Run> {
    Some(Run {
        success: results.iter().all(|(_, o)| *o != Outcome::Failed),
        results: results
            .iter()
            .map(|(p, o)| TestResult {
                path: p.to_string(),
                outcome: *o,
            })
            .collect(),
    })
}

/// PAY-012 added as a keep scenario with one test, `pay_012_small_refunds`.
fn keep_input(base: Red, at_head: Outcome) -> Input {
    let mut i = Input {
        base_branch: "main".into(),
        spec_root: "openspec".into(),
        ..Input::default()
    };
    i.changes.insert("PAY-012".into(), Change::Added);
    i.keep.insert("PAY-012".into());
    i.trace = Report::default();
    i.trace.mapped.push(Mapped {
        id: "PAY-012".into(),
        name: "Refunds under $100 auto-approve".into(),
        tests: vec![tref("pay_012_small_refunds")],
    });
    i.head_run = head(&[("tests::pay_012_small_refunds", at_head)]);
    i.base = BTreeMap::from([(key("PAY-012", "pay_012_small_refunds"), base)]);
    i
}

#[test]
fn gate_039_keep_test_green_on_base_and_head_is_accepted() {
    let r = evaluate(&keep_input(Red::Green, Outcome::Passed));
    assert!(r.pass, "{:?}", r.failures);
    assert_eq!(r.proven.len(), 1);
    assert_eq!(r.proven[0].id, "PAY-012");
    assert_eq!(r.proven[0].red, Red::Keep);
    assert_eq!(r.rows[0].evidence, "green:keep");
}

#[test]
fn gate_039_keep_scenario_end_to_end() {
    let repo = Repo::with_lib("pub fn add(a: i32, b: i32) -> i32 { a + b }\n");
    repo.branch("feature");
    repo.add_change("keep-math", &[("MATH-001", "[keep] Adds numbers")]);
    repo.write(
        "tests/math.rs",
        "#[test]\nfn math_001_adds() { assert_eq!(demo::add(2, 2), 4); }\n",
    );
    repo.commit("test(MATH-001): keep");
    let r = run(&Options {
        root: repo.path().to_path_buf(),
        spec_root: PathBuf::from("openspec"),
        base: "main".into(),
        allow_unverifiable: false,
    })
    .unwrap();
    assert!(r.pass, "{:?}", r.failures);
    assert!(
        r.proven
            .iter()
            .any(|p| p.id == "MATH-001" && p.red == Red::Keep),
        "{:?}",
        r.proven
    );
}

#[test]
fn gate_040_keep_test_red_on_base_fails() {
    let r = evaluate(&keep_input(Red::Assert, Outcome::Passed));
    assert!(!r.pass);
    let f = r
        .failures
        .iter()
        .find(|f| f.starts_with("keep-red-on-base PAY-012 pay_012_small_refunds"))
        .unwrap_or_else(|| panic!("{:?}", r.failures));
    assert!(f.contains("new behaviour"), "{f}");
    assert_eq!(r.rows[0].evidence, "keep-red-on-base");
}

#[test]
fn gate_041_keep_test_failing_at_head_fails() {
    let r = evaluate(&keep_input(Red::Green, Outcome::Failed));
    assert!(!r.pass);
    assert!(
        r.failures
            .iter()
            .any(|f| f == "keep-broken PAY-012 pay_012_small_refunds"),
        "{:?}",
        r.failures
    );
}

#[test]
fn gate_042_keep_scenario_without_a_test_fails() {
    let mut i = keep_input(Red::Green, Outcome::Passed);
    i.trace.mapped.clear();
    let r = evaluate(&i);
    assert!(!r.pass);
    assert!(
        r.failures.iter().any(|f| f == "untested PAY-012"),
        "{:?}",
        r.failures
    );
}

#[test]
fn gate_043_keep_evidence_in_json_and_markdown() {
    let mut i = keep_input(Red::Green, Outcome::Passed);
    i.changes.insert("PAY-013".into(), Change::Added);
    i.trace.mapped.push(Mapped {
        id: "PAY-013".into(),
        name: "Rounds half up".into(),
        tests: vec![tref("pay_013_rounds_half_up")],
    });
    i.head_run = head(&[
        ("tests::pay_012_small_refunds", Outcome::Passed),
        ("tests::pay_013_rounds_half_up", Outcome::Passed),
    ]);
    i.base
        .insert(key("PAY-013", "pay_013_rounds_half_up"), Red::Assert);
    let r = evaluate(&i);
    assert!(r.pass, "{:?}", r.failures);
    let json = serde_json::to_value(&r).unwrap();
    let proven = json["proven"].as_array().unwrap();
    assert!(proven
        .iter()
        .any(|p| p["id"] == "PAY-012" && p["red"] == "green:keep"));
    assert!(proven
        .iter()
        .any(|p| p["id"] == "PAY-013" && p["red"] == "red:assert"));

    let md = render_markdown(&r, "origin/main");
    let kept = md
        .find("**Kept behaviour**")
        .unwrap_or_else(|| panic!("{md}"));
    let table = md.find("| Scenario |").unwrap_or_else(|| panic!("{md}"));
    let kept_section = &md[kept..];
    assert!(kept_section.contains("PAY-012"), "{md}");
    let table_section = &md[table..kept.max(table)];
    assert!(table_section.contains("PAY-013"), "{md}");
    assert!(!table_section.contains("PAY-012"), "{md}");
}

/// The gate's report on a pull request that adds PAY-012 as `[keep]` in a change, archives the
/// change, and leaves `src/lib.rs` as `lib`. With `moved` it also moves `openspec/` to
/// `specjutsu/`. Main already has an archived change that marks PAY-011 `[keep]`.
fn gate_archived_keep(lib: &str, moved: bool) -> GateReport {
    let requirement = |name: &str, scenario: &str| {
        format!(
            "### Requirement: {name}\nThe system SHALL refund.\n\n#### Scenario: {scenario}\n\
             - **WHEN** a refund of $99 is requested\n- **THEN** it is approved\n"
        )
    };
    let delta = |name: &str, scenario: &str| {
        format!("## ADDED Requirements\n\n{}", requirement(name, scenario))
    };
    let repo = Repo::with_lib("pub fn add(a: i32, b: i32) -> i32 { a + b }\n");
    repo.write(
        "openspec/specs/pay/spec.md",
        &format!(
            "# pay Specification\n\n## Purpose\nPay.\n\n## Requirements\n\n{}",
            requirement("Limits", "PAY-011 Limits hold")
        ),
    );
    repo.write(
        "openspec/changes/archive/2026-01-01-limits/specs/pay/spec.md",
        &delta("Limits", "PAY-011 [keep] Limits hold"),
    );
    repo.commit("limits");
    repo.branch("feature");
    let spec_root = if moved { "specjutsu" } else { "openspec" };
    if moved {
        repo.git(&["mv", "openspec", "specjutsu"]);
    }
    repo.write(
        &format!("{spec_root}/changes/refunds/proposal.md"),
        "## Why\n\nTest.\n",
    );
    repo.write(
        &format!("{spec_root}/changes/refunds/specs/pay/spec.md"),
        &delta("Refunds", "PAY-012 [keep] Refunds under $100 auto-approve"),
    );
    let outcome = archive(
        &repo.path().join(spec_root),
        "refunds",
        &archive::Options {
            force: true,
            date: "2026-12-02".into(),
        },
    )
    .unwrap();
    assert!(
        matches!(outcome, archive::Outcome::Archived { .. }),
        "{outcome:?}"
    );
    let spec =
        std::fs::read_to_string(repo.path().join(spec_root).join("specs/pay/spec.md")).unwrap();
    assert!(
        spec.contains("#### Scenario: PAY-012 Refunds under $100 auto-approve\n"),
        "{spec}"
    );
    repo.write("src/lib.rs", lib);
    repo.write(
        "tests/pay.rs",
        "#[test]\nfn pay_012_refunds_under_100_auto_approve() { assert_eq!(demo::add(2, 2), 4); }\n",
    );
    repo.commit("test(PAY-012): keep, archived");
    run(&Options {
        root: repo.path().to_path_buf(),
        spec_root: PathBuf::from(spec_root),
        base: "main".into(),
        allow_unverifiable: false,
    })
    .unwrap()
}

#[test]
fn gate_079_keep_scenario_archived_in_the_same_pull_request_is_proven_as_kept() {
    // Also when the pull request moves the spec root (GATE-044).
    for moved in [false, true] {
        let r = gate_archived_keep("pub fn add(a: i32, b: i32) -> i32 { a + b }\n", moved);
        assert!(r.pass, "moved {moved}: {:?}", r.failures);
        let pay_012 = r.rows.iter().find(|row| row.id == "PAY-012");
        assert_eq!(
            pay_012.map(|row| row.evidence.as_str()),
            Some("green:keep"),
            "moved {moved}: {:?}",
            r.rows
        );
        // Main's archive already marks PAY-011, so that marker isn't read: it is unchanged.
        assert!(
            !r.changes.contains_key("PAY-011"),
            "moved {moved}: {:?}",
            r.changes
        );
    }
}

#[test]
fn gate_080_kept_scenario_archived_in_the_same_pull_request_fails_when_broken() {
    let r = gate_archived_keep("pub fn add(a: i32, b: i32) -> i32 { a - b }\n", false);
    assert!(!r.pass);
    assert!(
        r.failures
            .iter()
            .any(|f| f == "keep-broken PAY-012 pay_012_refunds_under_100_auto_approve"),
        "{:?}",
        r.failures
    );
}

#[test]
fn regression_an_archive_folder_on_main_with_a_non_ascii_name_is_not_new() {
    let scenario = |title: &str| {
        format!(
            "### Requirement: Limits\nThe system SHALL hold limits.\n\n#### Scenario: {title}\n\
             - **WHEN** a refund is requested\n- **THEN** the limit holds\n"
        )
    };
    let repo = Repo::with_lib("pub fn add(a: i32, b: i32) -> i32 { a + b }\n");
    repo.write(
        "openspec/specs/pay/spec.md",
        &format!(
            "# pay Specification\n\n## Purpose\nPay.\n\n## Requirements\n\n{}",
            scenario("PAY-011 Limits hold")
        ),
    );
    // `ø` has no decomposed form, so git and every filesystem agree on its bytes.
    repo.write(
        "openspec/changes/archive/2026-01-01-grænse-ø/specs/pay/spec.md",
        &format!(
            "## ADDED Requirements\n\n{}",
            scenario("PAY-011 [keep] Limits hold")
        ),
    );
    repo.write(
        "tests/pay.rs",
        "#[test]\nfn pay_011_limits_hold() { assert_eq!(demo::add(2, 2), 4); }\n",
    );
    repo.commit("limits");
    repo.branch("feature");
    repo.write(
        "src/lib.rs",
        "pub fn add(a: i32, b: i32) -> i32 { b + a }\n",
    );
    repo.commit("edit");
    let r = run(&Options {
        root: repo.path().to_path_buf(),
        spec_root: PathBuf::from("openspec"),
        base: "main".into(),
        allow_unverifiable: false,
    })
    .unwrap();
    assert!(!r.changes.contains_key("PAY-011"), "{:?}", r.changes);
    assert!(
        r.failures
            .iter()
            .any(|f| f.starts_with("unspecified change")),
        "{:?}",
        r.failures
    );
}
