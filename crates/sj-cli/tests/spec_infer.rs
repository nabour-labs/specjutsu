//! `sj spec infer` dry run (specjutsu/changes/specs-from-tests).

use std::path::Path;
use std::process::Command as Std;

use assert_cmd::Command;
use predicates::prelude::*;

fn put(root: &Path, rel: &str, content: &str) {
    let p = root.join(rel);
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, content).unwrap();
}

fn git(root: &Path, args: &[&str]) -> String {
    let out = Std::new("git")
        .args(args)
        .current_dir(root)
        .output()
        .unwrap();
    assert!(out.status.success(), "git {args:?}: {out:?}");
    String::from_utf8(out.stdout).unwrap()
}

fn sj(root: &Path, args: &[&str]) -> Command {
    let mut c = Command::cargo_bin("sj").unwrap();
    c.args(["spec", "infer"]).args(args).arg("--root").arg(root);
    c
}

const CONFIG: &str = r#"schema = 1

[[package]]
path = "."
sources = ["src/**"]

[[package.suite]]
runner = "cargo"
tests = ["tests/**/*.rs"]

[[package.suite]]
runner = "vitest"
tests = ["tests/**/*.test.ts"]
"#;

fn project() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    put(dir.path(), "specjutsu.toml", CONFIG);
    dir
}

#[test]
fn spec_048_a_dry_run_lists_the_drafts_and_writes_nothing() {
    let dir = project();
    let r = dir.path();
    put(
        r,
        "tests/refunds.rs",
        "#[test]\nfn refund_under_100_auto_approves() {}\n\
         \n#[test]\nfn refund_over_limit_needs_review() {}\n",
    );
    // Untraced, but outside the target path.
    put(r, "tests/other.rs", "#[test]\nfn other_thing_works() {}\n");
    git(r, &["init", "-q"]);
    git(r, &["add", "."]);
    git(
        r,
        &[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "-c",
            "commit.gpgsign=false",
            "commit",
            "-qm",
            "init",
        ],
    );

    let out = sj(r, &["tests/refunds.rs", "--capability", "refunds"])
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    let stdout = String::from_utf8(out.stdout).unwrap();
    assert_eq!(
        stdout,
        "REFUNDS-001 [keep] Refund under 100 auto approves  (tests/refunds.rs:2)\n\
         REFUNDS-002 [keep] Refund over limit needs review  (tests/refunds.rs:5)\n\
         2 tests drafted\n"
    );
    assert_eq!(git(r, &["status", "--porcelain"]), "");
}

#[test]
fn spec_049_a_target_with_no_untraced_test_is_refused() {
    let dir = project();
    let r = dir.path();
    put(
        r,
        "specjutsu/specs/billing/spec.md",
        "# billing Specification\n\n## Purpose\nCharge customers.\n\n## Requirements\n\n\
         ### Requirement: Charge\nThe system SHALL charge.\n\n\
         #### Scenario: BILL-001 Charge a card\n- **WHEN** a card is charged\n- **THEN** it is billed\n\n\
         #### Scenario: BILL-002 Refund a card\n- **WHEN** a card is refunded\n- **THEN** it is credited\n",
    );
    put(
        r,
        "tests/billing/charges.rs",
        "#[test]\nfn bill_001_charges_a_card() {}\n\n\
         // spec: BILL-002\n#[test]\nfn refunds_a_card() {}\n",
    );
    // Untraced, but outside the target path.
    put(r, "tests/other.rs", "#[test]\nfn other_thing_works() {}\n");
    let before = std::fs::read_to_string(r.join("tests/billing/charges.rs")).unwrap();

    sj(r, &["tests/billing"])
        .assert()
        .code(2)
        .stdout("")
        .stderr(predicate::str::contains(
            "no untraced tests under tests/billing",
        ));
    assert_eq!(
        std::fs::read_to_string(r.join("tests/billing/charges.rs")).unwrap(),
        before
    );
    assert!(!r.join("specjutsu/changes").exists());
}

#[test]
fn spec_056_skipped_tests_are_counted_not_drafted() {
    let dir = project();
    let r = dir.path();
    put(
        r,
        "tests/refunds/refunds.rs",
        "#[test]\nfn refund_under_100_auto_approves() {}\n\
         \n#[test]\n#[ignore]\nfn refund_over_limit_needs_review() {}\n\n\
         // spec: ORD-001\n#[test]\nfn refund_closes_the_order() {}\n",
    );
    put(
        r,
        "specjutsu/specs/orders/spec.md",
        "# orders Specification\n\n## Purpose\nClose orders.\n\n## Requirements\n\n\
         ### Requirement: Close\nThe system SHALL close orders.\n\n\
         #### Scenario: ORD-001 Close an order\n- **WHEN** an order is refunded\n- **THEN** it is closed\n",
    );
    put(
        r,
        "tests/refunds/refunds.test.ts",
        "describe.skip(\"refunds\", () => {\n  it(\"rejects a closed order\", () => {})\n})\n",
    );

    let out = sj(r, &["tests/refunds", "--capability", "refunds"])
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    let stdout = String::from_utf8(out.stdout).unwrap();
    assert_eq!(
        stdout,
        "REFUNDS-001 [keep] Refund under 100 auto approves  (tests/refunds/refunds.rs:2)\n\
         1 test drafted, 1 linked and 2 skipped left out\n"
    );
}

#[test]
fn spec_057_an_existing_capability_keeps_its_prefix_and_numbering() {
    let dir = tempfile::tempdir().unwrap();
    let r = dir.path();
    put(
        r,
        "specjutsu.toml",
        &format!("{CONFIG}\n[ids.prefixes]\nbilling = \"BILL\"\n"),
    );
    put(
        r,
        "specjutsu/specs/billing/spec.md",
        "# billing Specification\n\n## Purpose\nCharge customers.\n\n## Requirements\n\n\
         ### Requirement: Charge\nThe system SHALL charge.\n\n\
         #### Scenario: BILL-014 Charge a card\n- **WHEN** a card is charged\n- **THEN** it is billed\n",
    );
    put(
        r,
        "specjutsu/changes/archive/2026-01-01-refunds/specs/billing/spec.md",
        "## ADDED Requirements\n\n### Requirement: Refund\nThe system SHALL refund.\n\n\
         #### Scenario: BILL-015 Refund a card\n- **WHEN** a card is refunded\n- **THEN** it is credited\n",
    );
    put(r, "tests/invoices.rs", "#[test]\nfn invoice_is_sent() {}\n");

    let out = sj(r, &["tests/invoices.rs", "--capability", "billing"])
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    let stdout = String::from_utf8(out.stdout).unwrap();
    assert!(
        stdout.starts_with("BILL-016 [keep] "),
        "first draft is not BILL-016: {stdout}"
    );
}

#[test]
fn spec_058_the_capability_is_taken_from_the_folder() {
    let dir = tempfile::tempdir().unwrap();
    let r = dir.path();
    put(
        r,
        "specjutsu.toml",
        "schema = 1\n\n[[package]]\npath = \"packages/checkout\"\nsources = [\"packages/checkout/src/**\"]\n\n\
         [[package.suite]]\nrunner = \"vitest\"\ntests = [\"packages/checkout/tests/**/*.test.ts\"]\n",
    );
    put(
        r,
        "packages/checkout/tests/cart.test.ts",
        "describe(\"cart\", () => {\n  it(\"adds an item\", () => {})\n})\n",
    );

    let out = sj(r, &["packages/checkout/tests/cart.test.ts"])
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    let stdout = String::from_utf8(out.stdout).unwrap();
    assert_eq!(
        stdout,
        "CHECKOUT-001 [keep] Adds an item  (packages/checkout/tests/cart.test.ts:2)\n\
         1 test drafted\n"
    );
}

#[test]
fn spec_059_a_colliding_prefix_stops_the_run() {
    let dir = tempfile::tempdir().unwrap();
    let r = dir.path();
    put(
        r,
        "specjutsu.toml",
        &format!("{CONFIG}\n[ids.prefixes]\npayments = \"PAY\"\n"),
    );
    put(
        r,
        "specjutsu/specs/payments/spec.md",
        "# payments Specification\n\n## Purpose\nTake payments.\n\n## Requirements\n\n\
         ### Requirement: Pay\nThe system SHALL take payments.\n\n\
         #### Scenario: PAY-001 Take a payment\n- **WHEN** a card is charged\n- **THEN** it is paid\n",
    );
    put(
        r,
        "tests/pay/runs.rs",
        "#[test]\nfn pay_runs_monthly() {}\n",
    );
    git(r, &["init", "-q"]);
    git(r, &["add", "."]);
    git(
        r,
        &[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "-c",
            "commit.gpgsign=false",
            "commit",
            "-qm",
            "init",
        ],
    );

    sj(r, &["tests/pay", "--capability", "pay"])
        .assert()
        .code(2)
        .stdout("")
        .stderr(predicate::str::contains(
            "capabilities `pay` and `payments` both use prefix PAY",
        ));
    assert_eq!(git(r, &["status", "--porcelain"]), "");
}

fn commit_all(r: &Path) {
    git(r, &["init", "-q"]);
    git(r, &["add", "."]);
    git(
        r,
        &[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "-c",
            "commit.gpgsign=false",
            "commit",
            "-qm",
            "init",
        ],
    );
}

#[test]
fn spec_061_test_folders_are_skipped_and_the_name_is_kebab_cased() {
    let dir = tempfile::tempdir().unwrap();
    let r = dir.path();
    put(
        r,
        "specjutsu.toml",
        "schema = 1\n\n[[package]]\npath = \"packages/CartItems\"\n\
         sources = [\"packages/CartItems/src/**\"]\n\n\
         [[package.suite]]\nrunner = \"vitest\"\n\
         tests = [\"packages/CartItems/Tests/**/*.test.ts\"]\n",
    );
    put(
        r,
        "packages/CartItems/Tests/unit/cart.test.ts",
        "describe(\"cart\", () => {\n  it(\"adds an item\", () => {})\n})\n",
    );

    let out = sj(r, &["packages/CartItems/Tests/unit/cart.test.ts"])
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    let stdout = String::from_utf8(out.stdout).unwrap();
    assert!(
        stdout.starts_with("CARTITEMS-001 [keep] "),
        "first draft is not CARTITEMS-001: {stdout}"
    );
}

#[test]
fn spec_062_tests_in_different_capability_folders_need_capability() {
    let dir = tempfile::tempdir().unwrap();
    let r = dir.path();
    put(
        r,
        "specjutsu.toml",
        "schema = 1\n\n[[package]]\npath = \".\"\nsources = [\"src/**\"]\n\n\
         [[package.suite]]\nrunner = \"vitest\"\n\
         tests = [\"packages/*/tests/**/*.test.ts\"]\n",
    );
    put(
        r,
        "packages/cart/tests/cart.test.ts",
        "it(\"adds an item\", () => {})\n",
    );
    put(
        r,
        "packages/orders/tests/orders.test.ts",
        "it(\"places an order\", () => {})\n",
    );
    commit_all(r);

    sj(r, &["packages/cart", "packages/orders"])
        .assert()
        .code(2)
        .stdout("")
        .stderr(predicate::str::contains(
            "the tests' folders name capabilities cart, orders; pass --capability to pick one",
        ));
    assert_eq!(git(r, &["status", "--porcelain"]), "");
}

#[test]
fn spec_063_a_test_with_no_capability_folder_needs_capability() {
    let dir = project();
    let r = dir.path();
    put(r, "tests/top.rs", "#[test]\nfn top_level_works() {}\n");
    commit_all(r);

    sj(r, &["tests/top.rs"])
        .assert()
        .code(2)
        .stdout("")
        .stderr(predicate::str::contains(
            "tests/top.rs is in no capability folder; pass --capability",
        ));
    assert_eq!(git(r, &["status", "--porcelain"]), "");
}

#[test]
fn spec_064_a_capability_with_no_letters_is_refused() {
    let dir = project();
    let r = dir.path();
    put(r, "tests/x.rs", "#[test]\nfn x_works() {}\n");
    commit_all(r);

    sj(r, &["tests/x.rs", "--capability", "2024"])
        .assert()
        .code(2)
        .stdout("")
        .stderr(predicate::str::contains(
            "capability `2024` has no letters to make a prefix; map it in [ids.prefixes]",
        ));
    assert_eq!(git(r, &["status", "--porcelain"]), "");
}

/// SPEC-048's fixture: two untraced Rust tests in `tests/refunds.rs`, committed.
fn refunds_project() -> tempfile::TempDir {
    let dir = project();
    put(
        dir.path(),
        "tests/refunds.rs",
        "#[test]\nfn refund_under_100_auto_approves() {}\n\
         \n#[test]\nfn refund_over_limit_needs_review() {}\n",
    );
    commit_all(dir.path());
    dir
}

fn write_refunds(r: &Path) -> std::process::Output {
    sj(
        r,
        &["tests/refunds.rs", "--capability", "refunds", "--write"],
    )
    .output()
    .unwrap()
}

fn sj_spec(r: &Path, args: &[&str]) -> Command {
    let mut c = Command::cargo_bin("sj").unwrap();
    c.arg("spec").args(args).arg("--root").arg(r);
    c
}

#[test]
fn spec_050_writing_creates_a_change_that_validates() {
    let dir = refunds_project();
    let r = dir.path();

    let out = write_refunds(r);
    assert!(out.status.success(), "{out:?}");
    let change = r.join("specjutsu/changes/infer-refunds");
    let spec = std::fs::read_to_string(change.join("specs/refunds/spec.md")).unwrap();
    assert_eq!(spec.matches("### Requirement: ").count(), 1, "{spec}");
    assert!(
        spec.contains(
            "### Requirement: Refunds\nThe system SHALL keep the behaviour that tests/refunds.rs tests.\n"
        ),
        "{spec}"
    );
    let scenarios: Vec<&str> = spec
        .lines()
        .filter(|l| l.starts_with("#### Scenario: "))
        .collect();
    assert_eq!(scenarios.len(), 2, "{spec}");
    assert!(
        scenarios[0].starts_with("#### Scenario: REFUNDS-001 [keep] "),
        "{spec}"
    );
    assert!(
        scenarios[1].starts_with("#### Scenario: REFUNDS-002 [keep] "),
        "{spec}"
    );
    let tasks = std::fs::read_to_string(change.join("tasks.md")).unwrap();
    assert!(tasks.contains("(REFUNDS-001..002)"), "{tasks}");
    assert!(change.join("proposal.md").is_file());

    sj_spec(r, &["validate", "infer-refunds"]).assert().code(0);
}

#[test]
fn spec_051_an_existing_change_folder_is_refused() {
    let dir = refunds_project();
    let r = dir.path();
    put(
        r,
        "specjutsu/changes/infer-refunds/proposal.md",
        "## Why\nMine.\n",
    );
    commit_all(r);

    let out = write_refunds(r);
    assert_eq!(out.status.code(), Some(2), "{out:?}");
    let stderr = String::from_utf8(out.stderr).unwrap();
    assert!(
        stderr.contains("change infer-refunds already exists"),
        "{stderr}"
    );
    assert_eq!(
        git(r, &["status", "--porcelain", "--untracked-files=all"]),
        ""
    );
}

#[test]
fn spec_053_check_reports_the_drafted_markers() {
    let dir = project();
    let r = dir.path();
    put(
        r,
        "tests/refunds.rs",
        "#[test]\nfn refund_under_100_auto_approves() {\n    let shop = Shop::new();\n    \
         assert!(shop.refund(50).approved);\n}\n\n\
         #[test]\nfn refund_over_limit_needs_review() {\n    let shop = Shop::new();\n    \
         assert!(!shop.refund(150).approved);\n}\n",
    );
    commit_all(r);
    let out = write_refunds(r);
    assert!(out.status.success(), "{out:?}");

    let out = sj_spec(r, &["check", "infer-refunds"]).output().unwrap();
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    let stdout = String::from_utf8(out.stdout).unwrap();
    let clarify: Vec<&str> = stdout
        .lines()
        .filter(|l| l.starts_with("clarify"))
        .collect();
    assert_eq!(clarify.len(), 2, "{stdout}");
    assert!(clarify[0].contains("tests/refunds.rs:3"), "{stdout}");
    assert!(clarify[1].contains("tests/refunds.rs:10"), "{stdout}");
}

/// The text of a proposal's `### <title>` section, up to the next heading.
fn proposal_section<'a>(proposal: &'a str, title: &str) -> &'a str {
    let start = proposal
        .find(&format!("### {title}\n"))
        .unwrap_or_else(|| panic!("no {title} section: {proposal}"))
        + title.len()
        + 5;
    let rest = &proposal[start..];
    &rest[..rest.find("\n#").unwrap_or(rest.len())]
}

fn requirement_names(spec: &str) -> Vec<&str> {
    spec.lines()
        .filter_map(|l| l.strip_prefix("### Requirement: "))
        .collect()
}

#[test]
fn spec_065_test_files_with_the_same_stem_get_distinct_requirements() {
    let dir = project();
    let r = dir.path();
    put(r, "tests/a/refunds.rs", "#[test]\nfn refund_a_works() {}\n");
    put(r, "tests/b/refunds.rs", "#[test]\nfn refund_b_works() {}\n");
    commit_all(r);

    let out = sj(r, &["tests/a", "tests/b", "--capability", "dup", "--write"])
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    let spec =
        std::fs::read_to_string(r.join("specjutsu/changes/infer-dup/specs/dup/spec.md")).unwrap();
    assert_eq!(
        requirement_names(&spec),
        ["Tests a refunds rs", "Tests b refunds rs"],
        "{spec}"
    );

    sj_spec(r, &["archive", "infer-dup", "--force"])
        .assert()
        .success();

    let dir = tempfile::tempdir().unwrap();
    let r = dir.path();
    put(
        r,
        "specjutsu.toml",
        &CONFIG.replace(
            r#"tests = ["tests/**/*.test.ts"]"#,
            r#"tests = ["tests/**/*.test.ts", "tests/**/*.spec.ts"]"#,
        ),
    );
    put(r, "tests/cart.test.ts", "it('adds an item', () => {})\n");
    put(r, "tests/cart.spec.ts", "it('removes an item', () => {})\n");
    commit_all(r);

    let out = sj(r, &["tests", "--capability", "cart", "--write"])
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    let spec =
        std::fs::read_to_string(r.join("specjutsu/changes/infer-cart/specs/cart/spec.md")).unwrap();
    let mut names = requirement_names(&spec);
    names.sort();
    assert_eq!(
        names,
        ["Tests cart spec ts", "Tests cart test ts"],
        "{spec}"
    );
}

#[test]
fn spec_066_drafts_for_an_existing_capability_modify_it_without_clashing() {
    let dir = project();
    let r = dir.path();
    put(
        r,
        "specjutsu/specs/refunds/spec.md",
        "# refunds Specification\n\n## Purpose\nRefund orders.\n\n## Requirements\n\n\
         ### Requirement: Refunds\nThe system SHALL refund.\n\n\
         #### Scenario: REFUNDS-001 Refund an order\n- **WHEN** an order is refunded\n- **THEN** it is credited\n",
    );
    put(
        r,
        "tests/refunds.rs",
        "#[test]\nfn refund_over_limit_needs_review() {}\n",
    );
    commit_all(r);

    let out = write_refunds(r);
    assert!(out.status.success(), "{out:?}");
    let change = r.join("specjutsu/changes/infer-refunds");
    let spec = std::fs::read_to_string(change.join("specs/refunds/spec.md")).unwrap();
    assert_eq!(requirement_names(&spec), ["Tests refunds rs"], "{spec}");
    assert!(
        spec.contains("#### Scenario: REFUNDS-002 [keep] "),
        "{spec}"
    );
    let proposal = std::fs::read_to_string(change.join("proposal.md")).unwrap();
    assert!(
        proposal_section(&proposal, "Modified Capabilities").contains("`refunds`"),
        "{proposal}"
    );
    assert!(
        !proposal_section(&proposal, "New Capabilities").contains("`refunds`"),
        "{proposal}"
    );

    sj_spec(r, &["archive", "infer-refunds", "--force"])
        .assert()
        .success();
}

#[test]
fn spec_054_tests_gain_a_spec_comment_and_nothing_else() {
    let dir = tempfile::tempdir().unwrap();
    let r = dir.path();
    put(
        r,
        "specjutsu.toml",
        &format!(
            "{CONFIG}\n[[package.suite]]\nrunner = \"pytest\"\ntests = [\"tests/**/test_*.py\"]\n"
        ),
    );
    put(
        r,
        "tests/refunds.rs",
        "#[test]\nfn refund_under_100_auto_approves() {}\n\
         \n#[test]\nfn refund_over_limit_needs_review() {}\n",
    );
    put(
        r,
        "tests/test_refunds.py",
        "import pytest\n\n\nclass TestRefunds:\n    @pytest.mark.slow\n    \
         def test_refund_is_logged(self):\n        pass\n",
    );
    commit_all(r);

    let out = sj(
        r,
        &[
            "tests/refunds.rs",
            "tests/test_refunds.py",
            "--capability",
            "refunds",
            "--write",
        ],
    )
    .output()
    .unwrap();
    assert!(out.status.success(), "{out:?}");
    let stdout = String::from_utf8(out.stdout).unwrap();
    assert!(stdout.contains("REFUNDS-003 [keep] "), "{stdout}");

    assert_eq!(
        std::fs::read_to_string(r.join("tests/refunds.rs")).unwrap(),
        "// spec: REFUNDS-001\n#[test]\nfn refund_under_100_auto_approves() {}\n\n\
         // spec: REFUNDS-002\n#[test]\nfn refund_over_limit_needs_review() {}\n"
    );
    assert_eq!(
        std::fs::read_to_string(r.join("tests/test_refunds.py")).unwrap(),
        "import pytest\n\n\nclass TestRefunds:\n    # spec: REFUNDS-003\n    \
         @pytest.mark.slow\n    def test_refund_is_logged(self):\n        pass\n"
    );
    assert_eq!(
        git(r, &["diff", "--numstat", "--", "tests"]),
        "2\t0\ttests/refunds.rs\n1\t0\ttests/test_refunds.py\n"
    );

    let out = Command::cargo_bin("sj")
        .unwrap()
        .args(["trace", "--json", "--root"])
        .arg(r)
        .output()
        .unwrap();
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    let mapped: Vec<(&str, &str)> = v["mapped"]
        .as_array()
        .unwrap()
        .iter()
        .map(|m| {
            (
                m["id"].as_str().unwrap(),
                m["tests"][0]["file"].as_str().unwrap(),
            )
        })
        .collect();
    assert!(mapped.contains(&("REFUNDS-001", "tests/refunds.rs")), "{v}");
    assert!(
        mapped.contains(&("REFUNDS-003", "tests/test_refunds.py")),
        "{v}"
    );
}

#[test]
fn spec_055_a_second_run_drafts_nothing_new() {
    let dir = refunds_project();
    let r = dir.path();
    let out = write_refunds(r);
    assert!(out.status.success(), "{out:?}");

    sj(r, &["tests/refunds.rs"])
        .assert()
        .code(2)
        .stderr(predicate::str::contains(
            "no untraced tests under tests/refunds.rs",
        ));
}

/// SPEC-054's "nothing else": a CRLF file without a final newline keeps both, and a pytest
/// decorator spanning lines gets the comment above its first line.
#[test]
fn spec_054_line_endings_and_multi_line_decorators_are_kept() {
    let dir = tempfile::tempdir().unwrap();
    let r = dir.path();
    put(
        r,
        "specjutsu.toml",
        &format!(
            "{CONFIG}\n[[package.suite]]\nrunner = \"pytest\"\ntests = [\"tests/**/test_*.py\"]\n"
        ),
    );
    put(
        r,
        "tests/refunds.rs",
        "#[test]\r\n#[should_panic]\r\nfn refund_over_limit_panics() { panic!() }",
    );
    put(
        r,
        "tests/test_refunds.py",
        "@pytest.mark.parametrize(\n    \"amount\",\n    [1, 2],\n)\ndef test_refund(amount):\n    pass\n",
    );
    commit_all(r);

    let out = sj(
        r,
        &[
            "tests/refunds.rs",
            "tests/test_refunds.py",
            "--capability",
            "refunds",
            "--write",
        ],
    )
    .output()
    .unwrap();
    assert!(out.status.success(), "{out:?}");
    assert_eq!(
        std::fs::read_to_string(r.join("tests/refunds.rs")).unwrap(),
        "// spec: REFUNDS-001\r\n#[test]\r\n#[should_panic]\r\nfn refund_over_limit_panics() { panic!() }"
    );
    assert_eq!(
        std::fs::read_to_string(r.join("tests/test_refunds.py")).unwrap(),
        "# spec: REFUNDS-002\n@pytest.mark.parametrize(\n    \"amount\",\n    [1, 2],\n)\n\
         def test_refund(amount):\n    pass\n"
    );
}

/// SPEC-054's "above the first attribute or decorator": comments between attributes or
/// decorators are walked past, inline `mod tests` keep their indentation, and a TS `it` inside
/// a `describe` gets the comment directly above it.
#[test]
fn spec_054_comments_between_attributes_inline_modules_and_ts_tests() {
    let dir = tempfile::tempdir().unwrap();
    let r = dir.path();
    put(
        r,
        "specjutsu.toml",
        &format!(
            "{CONFIG}\n[[package.suite]]\nrunner = \"pytest\"\ntests = [\"tests/**/test_*.py\"]\n"
        ),
    );
    put(
        r,
        "tests/refunds.rs",
        "#[test]\n/// inner doc\n#[should_panic]\nfn split_doc() { panic!() }\n\n\
         #[cfg(test)]\nmod tests {\n    #[test]\n    // why\n    fn inline_refund() {}\n}\n",
    );
    put(
        r,
        "tests/approvals.test.ts",
        "describe('refunds', () => {\n  // a note\n  it('auto-approves', () => {})\n})\n",
    );
    put(
        r,
        "tests/test_refunds.py",
        "@pytest.mark.slow\n# note\n@pytest.mark.parametrize(\"a\", [1])\n\
         def test_note(a):\n    pass\n",
    );
    commit_all(r);

    let out = sj(
        r,
        &[
            "tests/refunds.rs",
            "tests/approvals.test.ts",
            "tests/test_refunds.py",
            "--capability",
            "refunds",
            "--write",
        ],
    )
    .output()
    .unwrap();
    assert!(out.status.success(), "{out:?}");
    let stdout = String::from_utf8(out.stdout).unwrap();
    assert!(
        stdout.starts_with(
            "REFUNDS-001 [keep] Auto-approves  (tests/approvals.test.ts:4)\n\
         REFUNDS-002 [keep] Split doc  (tests/refunds.rs:5)\n\
         REFUNDS-003 [keep] Inline refund  (tests/refunds.rs:12)\n\
         REFUNDS-004 [keep] Note  (tests/test_refunds.py:5)\n"
        ),
        "{stdout}"
    );
    assert_eq!(
        std::fs::read_to_string(r.join("tests/refunds.rs")).unwrap(),
        "// spec: REFUNDS-002\n#[test]\n/// inner doc\n#[should_panic]\nfn split_doc() { panic!() }\n\n\
         #[cfg(test)]\nmod tests {\n    // spec: REFUNDS-003\n    #[test]\n    // why\n    \
         fn inline_refund() {}\n}\n"
    );
    assert_eq!(
        std::fs::read_to_string(r.join("tests/approvals.test.ts")).unwrap(),
        "describe('refunds', () => {\n  // a note\n  // spec: REFUNDS-001\n  \
         it('auto-approves', () => {})\n})\n"
    );
    assert_eq!(
        std::fs::read_to_string(r.join("tests/test_refunds.py")).unwrap(),
        "# spec: REFUNDS-004\n@pytest.mark.slow\n# note\n@pytest.mark.parametrize(\"a\", [1])\n\
         def test_note(a):\n    pass\n"
    );
}

/// SPEC-054: an attribute that shares its line with an item is that item's, not the next
/// test's, so the walk up stops below it. (The scanner does not report `refund_a`, whose
/// attribute and `fn` share a line, as a test.)
#[test]
fn spec_054_attributes_on_an_item_line_are_not_walked_past() {
    let dir = project();
    let r = dir.path();
    put(
        r,
        "tests/refunds.rs",
        "#[test] fn refund_a() {}\n// between\n#[test]\nfn refund_b() {}\n\n\
         #[cfg(test)] mod tests {\n    // c\n    #[test]\n    fn refund_inner() {}\n}\n",
    );
    commit_all(r);

    let out = write_refunds(r);
    assert!(out.status.success(), "{out:?}");
    assert_eq!(
        std::fs::read_to_string(r.join("tests/refunds.rs")).unwrap(),
        "#[test] fn refund_a() {}\n// between\n// spec: REFUNDS-001\n#[test]\nfn refund_b() {}\n\n\
         #[cfg(test)] mod tests {\n    // c\n    // spec: REFUNDS-002\n    #[test]\n    \
         fn refund_inner() {}\n}\n"
    );
}

#[path = "../../sj-core/tests/support/mod.rs"]
mod support;

const REFUNDS_LIB: &str = "pub fn auto_approves(amount: u32) -> bool { amount < 100 }\n";
const REFUNDS_TESTS: &str =
    "#[test]\nfn refund_under_100_auto_approves() { assert!(demo::auto_approves(50)); }\n\
     \n#[test]\nfn refund_over_limit_needs_review() { assert!(!demo::auto_approves(150)); }\n";

/// Replace each drafted WHEN and THEN with concrete text, and drop the review marker line.
fn fill_in(spec: &str) -> String {
    spec.lines()
        .filter(|l| !l.starts_with("- [NEEDS CLARIFICATION:"))
        .map(|l| {
            if l.starts_with("- **WHEN** ") {
                "- **WHEN** a refund is requested".to_string()
            } else if l.starts_with("- **THEN** ") {
                "- **THEN** it is approved or sent for review by amount".to_string()
            } else {
                l.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
        + "\n"
}

#[test]
fn spec_060_the_filled_in_change_passes_the_gate() {
    let repo = support::Repo::with_lib(REFUNDS_LIB);
    repo.write("tests/refunds.rs", REFUNDS_TESTS);
    repo.commit("refunds");
    repo.branch("infer");
    let r = repo.path();

    let out = sj(
        r,
        &["tests/refunds.rs", "--capability", "refunds", "--write"],
    )
    .output()
    .unwrap();
    assert!(out.status.success(), "{out:?}");
    let spec_path = ["openspec", "specjutsu"]
        .iter()
        .map(|root| {
            r.join(root)
                .join("changes/infer-refunds/specs/refunds/spec.md")
        })
        .find(|p| p.is_file())
        .expect("infer-refunds delta");
    let spec = std::fs::read_to_string(&spec_path).unwrap();
    let filled = fill_in(&spec);
    assert!(!filled.contains("NEEDS CLARIFICATION"), "{filled}");
    std::fs::write(&spec_path, filled).unwrap();
    repo.commit("spec(refunds): infer keep scenarios");

    let out = Command::cargo_bin("sj")
        .unwrap()
        .args(["gate", "--base", "main", "--json", "--root"])
        .arg(r)
        .output()
        .unwrap();
    let v: serde_json::Value =
        serde_json::from_slice(&out.stdout).unwrap_or_else(|e| panic!("{e}: {out:?}"));
    assert_eq!(out.status.code(), Some(0), "{v}");
    assert_eq!(v["pass"], true, "{v}");
    for id in ["REFUNDS-001", "REFUNDS-002"] {
        assert!(
            v["proven"]
                .as_array()
                .unwrap()
                .iter()
                .any(|p| p["id"] == id && p["red"] == "green:keep"),
            "{id} not green:keep: {v}"
        );
    }
}

#[test]
fn spec_067_markers_point_at_the_test_after_the_comments_shift_it() {
    let dir = refunds_project();
    let r = dir.path();

    let out = write_refunds(r);
    assert!(out.status.success(), "{out:?}");
    let test = std::fs::read_to_string(r.join("tests/refunds.rs")).unwrap();
    let lines: Vec<&str> = test.lines().collect();
    assert_eq!(lines[2], "fn refund_under_100_auto_approves() {}", "{test}");
    assert_eq!(lines[6], "fn refund_over_limit_needs_review() {}", "{test}");

    let spec =
        std::fs::read_to_string(r.join("specjutsu/changes/infer-refunds/specs/refunds/spec.md"))
            .unwrap();
    for (id, line) in [("REFUNDS-001", 3), ("REFUNDS-002", 7)] {
        let start = spec
            .find(&format!("#### Scenario: {id} "))
            .unwrap_or_else(|| panic!("no {id}: {spec}"));
        let block: Vec<&str> = spec[start..].lines().take(4).collect();
        let at = format!("see tests/refunds.rs:{line}]");
        assert!(block[1].contains(&at), "{id} WHEN should name {at}: {spec}");
        assert!(block[2].contains(&at), "{id} THEN should name {at}: {spec}");
        assert!(
            block[3].contains(&at),
            "{id} review marker should name {at}: {spec}"
        );
    }
    let stdout = String::from_utf8(out.stdout).unwrap();
    assert!(
        stdout.contains("REFUNDS-001 [keep] Refund under 100 auto approves  (tests/refunds.rs:3)"),
        "{stdout}"
    );
    assert!(
        stdout.contains("REFUNDS-002 [keep] Refund over limit needs review  (tests/refunds.rs:7)"),
        "{stdout}"
    );
}

#[test]
fn spec_068_drafted_ids_skip_numbers_tests_already_carry() {
    let dir = project();
    let r = dir.path();
    put(
        r,
        "tests/billing.rs",
        "#[test]\nfn billing_007_named_early() {}\n\n#[test]\nfn counts_invoices() {}\n",
    );
    commit_all(r);

    let out = sj(r, &["tests/billing.rs", "--capability", "billing"])
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    let stdout = String::from_utf8(out.stdout).unwrap();
    assert!(
        stdout.starts_with(
            "BILLING-007 [keep] Billing 007 named early  (tests/billing.rs:2)\n\
             BILLING-008 [keep] Counts invoices  (tests/billing.rs:5)\n"
        ),
        "{stdout}"
    );
}

#[test]
fn spec_069_a_second_run_on_the_same_capability_does_not_clash_with_an_open_change() {
    let dir = project();
    let r = dir.path();
    put(r, "tests/one/cart.rs", "#[test]\nfn adds_an_item() {}\n");
    put(r, "tests/two/cart.rs", "#[test]\nfn removes_an_item() {}\n");
    commit_all(r);

    let out = sj(
        r,
        &[
            "tests/one",
            "--capability",
            "shop",
            "--change",
            "one",
            "--write",
        ],
    )
    .output()
    .unwrap();
    assert!(out.status.success(), "{out:?}");
    let one = std::fs::read_to_string(r.join("specjutsu/changes/one/specs/shop/spec.md")).unwrap();
    assert_eq!(requirement_names(&one), ["Cart"], "{one}");

    let out = sj(
        r,
        &[
            "tests/two",
            "--capability",
            "shop",
            "--change",
            "two",
            "--write",
        ],
    )
    .output()
    .unwrap();
    assert!(out.status.success(), "{out:?}");
    let change = r.join("specjutsu/changes/two");
    let spec = std::fs::read_to_string(change.join("specs/shop/spec.md")).unwrap();
    assert_eq!(requirement_names(&spec), ["Tests two cart rs"], "{spec}");
    let proposal = std::fs::read_to_string(change.join("proposal.md")).unwrap();
    assert!(
        proposal_section(&proposal, "Modified Capabilities").contains("`shop`"),
        "{proposal}"
    );
    assert!(
        !proposal_section(&proposal, "New Capabilities").contains("`shop`"),
        "{proposal}"
    );

    sj_spec(r, &["archive", "one", "--force"])
        .assert()
        .success();
    sj_spec(r, &["archive", "two", "--force"])
        .assert()
        .success();
}

#[test]
fn spec_070_a_capability_that_is_not_kebab_case_is_refused() {
    let dir = project();
    let r = dir.path();
    put(r, "tests/x.rs", "#[test]\nfn x_works() {}\n");
    commit_all(r);

    for (value, extra) in [("../../oops", Some("--write")), ("Billing Stuff", None)] {
        let mut args = vec!["tests/x.rs", "--capability", value];
        args.extend(extra);
        sj(r, &args)
            .assert()
            .code(2)
            .stdout("")
            .stderr(predicate::str::contains(format!(
                "capability `{value}` must be kebab-case"
            )));
        assert_eq!(
            git(r, &["status", "--porcelain", "--untracked-files=all"]),
            "",
            "{value}"
        );
    }
    assert!(!r.join("specjutsu").exists());
}

/// Runs a SPEC-071 case as a dry run and with `--write`: each exits 2 naming `test` and `id`,
/// asks for the test to be renamed, and leaves the tree as committed.
/// Assert that a dry run and `--write` are both refused for a name ID, naming the test
/// and the ID, and that nothing is written.
macro_rules! assert_name_id_refused {
    ($r:expr, $test:expr, $id:expr) => {
        for write in [false, true] {
            let mut args = vec!["tests/billing.rs", "--capability", "billing"];
            if write {
                args.push("--write");
            }
            let out = sj($r, &args).output().unwrap();
            assert_eq!(out.status.code(), Some(2), "{out:?}");
            assert_eq!(String::from_utf8(out.stdout).unwrap(), "");
            let stderr = String::from_utf8(out.stderr).unwrap();
            for part in [$test, $id, "rename the test"] {
                assert!(stderr.contains(part), "stderr should name {part}: {stderr}");
            }
            assert_eq!(
                git($r, &["status", "--porcelain", "--untracked-files=all"]),
                ""
            );
        }
    };
}

#[test]
fn spec_071_a_name_id_that_is_shared_or_was_used_before_is_refused() {
    // Another scanned test, outside the target, carries the same ID.
    let dir = project();
    let r = dir.path();
    put(
        r,
        "tests/billing.rs",
        "#[test]\nfn billing_007_inside() {}\n",
    );
    put(
        r,
        "tests/other.rs",
        "#[test]\nfn billing_007_outside() {}\n",
    );
    commit_all(r);
    assert_name_id_refused!(r, "billing_007_inside", "BILLING-007");

    // Two selected tests carry the same ID.
    let dir = project();
    let r = dir.path();
    put(
        r,
        "tests/billing.rs",
        "#[test]\nfn billing_007_a() {}\n\n#[test]\nfn billing_007_b() {}\n",
    );
    commit_all(r);
    assert_name_id_refused!(r, "billing_007_", "BILLING-007");

    // An archived change once used the ID.
    let dir = project();
    let r = dir.path();
    put(
        r,
        "specjutsu/changes/archive/2026-01-01-billing/specs/billing/spec.md",
        "## ADDED Requirements\n\n### Requirement: Charge\nThe system SHALL charge.\n\n\
         #### Scenario: BILLING-015 Charge a card\n- **WHEN** a card is charged\n- **THEN** it is billed\n",
    );
    put(
        r,
        "tests/billing.rs",
        "#[test]\nfn billing_015_revived() {}\n",
    );
    commit_all(r);
    assert_name_id_refused!(r, "billing_015_revived", "BILLING-015");
}

#[test]
fn spec_083_an_unmapped_capability_keeps_the_prefix_its_ids_use() {
    let dir = project();
    let r = dir.path();
    put(
        r,
        "specjutsu/specs/authoring/spec.md",
        "# authoring Specification\n\n## Purpose\nWrite specs.\n\n## Requirements\n\n\
         ### Requirement: Draft\nThe system SHALL draft scenarios.\n\n\
         #### Scenario: SPEC-012 Draft a scenario\n- **WHEN** a test is untraced\n- **THEN** a scenario is drafted\n",
    );
    put(
        r,
        "tests/authoring.rs",
        "#[test]\nfn drafts_a_scenario() {}\n",
    );

    let out = sj(r, &["tests/authoring.rs", "--capability", "authoring"])
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    let stdout = String::from_utf8(out.stdout).unwrap();
    assert!(
        stdout.starts_with("SPEC-013 [keep] "),
        "first draft is not SPEC-013: {stdout}"
    );
    assert!(!stdout.contains("AUTHORING-001"), "{stdout}");
}

#[test]
fn spec_084_an_inferred_capability_cannot_take_a_reused_prefix() {
    let dir = project();
    let r = dir.path();
    put(
        r,
        "specjutsu/specs/skills/spec.md",
        "# skills Specification\n\n## Purpose\nShip skills.\n\n## Requirements\n\n\
         ### Requirement: Ship\nThe system SHALL ship skills.\n\n\
         #### Scenario: SKILL-001 Ship a skill\n- **WHEN** a skill is shipped\n- **THEN** it is installed\n",
    );
    put(r, "tests/skill.rs", "#[test]\nfn installs_a_skill() {}\n");
    commit_all(r);

    sj(r, &["tests/skill.rs", "--capability", "skill"])
        .assert()
        .code(2)
        .stdout("")
        .stderr(
            predicate::str::contains("`skill`")
                .and(predicate::str::contains("`skills`"))
                .and(predicate::str::contains("SKILL")),
        );
    assert_eq!(
        git(r, &["status", "--porcelain", "--untracked-files=all"]),
        ""
    );
}

#[test]
fn spec_086_group_titles_stay_only_to_tell_tests_apart() {
    let dir = project();
    let r = dir.path();
    put(
        r,
        "tests/cart.test.ts",
        "describe('Cart', () => {\n  it('adds an item', () => {})\n})\n\
         describe('Wishlist', () => {\n  it('adds an item', () => {})\n})\n\
         describe('Cart', () => {\n  it('empties', () => {})\n})\n\
         describe('Identity verification (SPEC 4.11)', () => {\n  it('T08: rejects expired', () => {})\n})\n\
         describe('Compare', () => {\n  it('5 > 3 holds', () => {})\n})\n",
    );

    let out = sj(r, &["tests/cart.test.ts", "--capability", "cart"])
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    let stdout = String::from_utf8(out.stdout).unwrap();
    assert_eq!(
        stdout,
        "CART-001 [keep] Cart adds an item  (tests/cart.test.ts:2)\n\
         CART-002 [keep] Wishlist adds an item  (tests/cart.test.ts:5)\n\
         CART-003 [keep] Empties  (tests/cart.test.ts:8)\n\
         CART-004 [keep] T08: rejects expired  (tests/cart.test.ts:11)\n\
         CART-005 [keep] 5 > 3 holds  (tests/cart.test.ts:14)\n\
         5 tests drafted\n"
    );
}

/// The steps under scenario `id` in a written change's delta: the lines after its heading up
/// to the next blank line.
fn steps(r: &Path, cap: &str, id: &str) -> Vec<String> {
    let spec = std::fs::read_to_string(
        r.join(format!("specjutsu/changes/infer-{cap}/specs/{cap}/spec.md")),
    )
    .unwrap();
    let start = spec
        .find(&format!("#### Scenario: {id} "))
        .unwrap_or_else(|| panic!("no {id}: {spec}"));
    spec[start..]
        .lines()
        .skip(1)
        .take_while(|l| !l.is_empty())
        .map(str::to_string)
        .collect()
}

#[test]
fn spec_088_a_rust_tests_statements_and_assertions_become_when_and_then() {
    let dir = project();
    let r = dir.path();
    put(
        r,
        "tests/refunds.rs",
        "#[test]\nfn refund_under_100_auto_approves() {\n    let shop = Shop::new();\n    \
         let r = shop.refund(50);\n    assert_eq!(r.status, Status::Approved);\n    \
         assert!(r.notified);\n}\n\n\
         #[test]\nfn mixed_checks() {\n    let open = '(';\n    let done = open == '{';\n    \
         assert!(!done && ready());\n    assert!(!done);\n}\n\n\
         #[test]\nfn struct_literal() {\n    let shop = Shop {\n        name: \"x\".into(),\n        \
         limit: 5,\n    };\n    assert!(shop.open());\n}\n\n\
         #[test]\nfn noted() {\n    let x = 1; // note\n    assert_eq!(x, 1);\n}\n",
    );
    commit_all(r);
    let out = write_refunds(r);
    assert!(out.status.success(), "{out:?}");

    assert_eq!(
        steps(r, "refunds", "REFUNDS-001"),
        [
            "- **WHEN** the test runs `let shop = Shop::new()`, then `let r = shop.refund(50)`",
            "- **THEN** `r.status` equals `Status::Approved`, and `r.notified` is true",
            "- [NEEDS CLARIFICATION: confirm the drafted steps — see tests/refunds.rs:3]",
        ]
    );
    // A char literal is not a bracket, and only a single negated operand reads as false.
    assert_eq!(
        steps(r, "refunds", "REFUNDS-002")[..2],
        [
            "- **WHEN** the test runs `let open = '('`, then `let done = open == '{'`",
            "- **THEN** `!done && ready()` is true, and `done` is false",
        ]
    );
    // A struct literal is one statement, not a block.
    assert_eq!(
        steps(r, "refunds", "REFUNDS-003")[0],
        "- **WHEN** the test runs `let shop = Shop { name: \"x\".into(), limit: 5 }`"
    );
    // A trailing comment is not a statement.
    assert_eq!(
        steps(r, "refunds", "REFUNDS-004")[0],
        "- **WHEN** the test runs `let x = 1`"
    );
}

#[test]
fn spec_089_js_expect_chains_become_then_sentences() {
    let dir = project();
    let r = dir.path();
    put(
        r,
        "tests/cart.test.ts",
        "it('totals the cart', () => {\n  const cart = makeCart([10, 32]);\n  \
         expect(total(cart)).toBe(42);\n  expect(cart.items).not.toContain('x');\n  \
         expect(cart.items).toHaveLength(2);\n});\n\
         it('starts with items', () => {\n  const cart = {\n    items: [1, 2],\n  };\n  \
         expect(cart.items).toHaveLength(2);\n});\n",
    );
    commit_all(r);
    let out = sj(
        r,
        &["tests/cart.test.ts", "--capability", "cart", "--write"],
    )
    .output()
    .unwrap();
    assert!(out.status.success(), "{out:?}");

    let steps = steps(r, "cart", "CART-001");
    assert_eq!(
        steps[1],
        "- **THEN** `total(cart)` is `42`, `cart.items` does not contain `'x'`, \
         and `cart.items` has length `2`",
        "{steps:?}"
    );
    // An object literal is one statement, not a block.
    assert_eq!(
        self::steps(r, "cart", "CART-002")[0],
        "- **WHEN** the test runs `const cart = { items: [1, 2] }`"
    );
}

#[test]
fn spec_090_pytest_asserts_and_raises_become_then_sentences() {
    let dir = tempfile::tempdir().unwrap();
    let r = dir.path();
    put(
        r,
        "specjutsu.toml",
        &format!(
            "{CONFIG}\n[[package.suite]]\nrunner = \"pytest\"\ntests = [\"tests/**/test_*.py\"]\n"
        ),
    );
    put(
        r,
        "tests/test_refunds.py",
        "import pytest\n\n\ndef test_partial_refund():\n    order = make_order(100)\n    \
         result = refund(order, 30)\n    assert result == 70\n    assert not order.closed\n    \
         with pytest.raises(ValueError):\n        refund(order, 200)\n\n\n\
         def test_doc():\n    \"\"\"Refunds are partial.\"\"\"\n    order = make_order(1)\n    \
         assert not order.closed and order.paid\n\n\n\
         def test_long_doc():\n    \"\"\"Refunds are\n    partial.\"\"\"\n    order = make_order(1)\n    \
         assert order.paid\n\n\n\
         def test_euro():\n    \"€\" in price\n    assert ok\n\n\n\
         def test_join():\n    \"-\".join(parts)\n    assert ok\n\n\n\
         def test_noqa():  # noqa: D103\n    order = make_order(1)\n    assert order.paid\n\n\n\
         def test_raises_as():\n    order = make_order(1)\n    \
         with pytest.raises(ValueError) as e:\n        refund(order, 5)\n\n\n\
         def test_note():\n    x = 1  # note\n    assert x == 1\n",
    );
    commit_all(r);
    let out = sj(
        r,
        &[
            "tests/test_refunds.py",
            "--capability",
            "refunds",
            "--write",
        ],
    )
    .output()
    .unwrap();
    assert!(out.status.success(), "{out:?}");

    let partial = steps(r, "refunds", "REFUNDS-001");
    assert_eq!(
        partial[..2],
        [
            "- **WHEN** the test runs `order = make_order(100)`, then `result = refund(order, 30)`",
            "- **THEN** `result` equals `70`, `order.closed` is false, and it raises `ValueError`",
        ],
        "{partial:?}"
    );
    // A docstring is not a statement, and `not` over more than one operand is not false.
    assert_eq!(
        steps(r, "refunds", "REFUNDS-002")[..2],
        [
            "- **WHEN** the test runs `order = make_order(1)`",
            "- **THEN** `not order.closed and order.paid` is true",
        ]
    );
    assert_eq!(
        steps(r, "refunds", "REFUNDS-003")[..2],
        [
            "- **WHEN** the test runs `order = make_order(1)`",
            "- **THEN** `order.paid` is true",
        ]
    );
    // A first statement that only starts with a string literal is not a docstring.
    assert_eq!(
        steps(r, "refunds", "REFUNDS-004")[..2],
        [
            "- **WHEN** the test runs `\"€\" in price`",
            "- **THEN** `ok` is true",
        ]
    );
    assert_eq!(
        steps(r, "refunds", "REFUNDS-005")[..2],
        [
            "- **WHEN** the test runs `\"-\".join(parts)`",
            "- **THEN** `ok` is true",
        ]
    );
    // A comment after the declaration does not hide its opening line.
    assert_eq!(
        steps(r, "refunds", "REFUNDS-006")[..2],
        [
            "- **WHEN** the test runs `order = make_order(1)`",
            "- **THEN** `order.paid` is true",
        ]
    );
    // `as <name>` after `pytest.raises(...)` still reads as raising.
    assert_eq!(
        steps(r, "refunds", "REFUNDS-007")[1],
        "- **THEN** it raises `ValueError`"
    );
    // A trailing comment is not part of the statement.
    assert_eq!(
        steps(r, "refunds", "REFUNDS-008")[0],
        "- **WHEN** the test runs `x = 1`"
    );
}

#[test]
fn spec_091_a_step_with_nothing_to_draft_from_keeps_its_marker() {
    let dir = project();
    let r = dir.path();
    put(
        r,
        "tests/refunds.rs",
        "#[test]\nfn keeps_invariants() {\n    check_invariants();\n}\n\n\
         #[test]\nfn is_ready() {\n    assert!(ready());\n}\n",
    );
    commit_all(r);
    let out = write_refunds(r);
    assert!(out.status.success(), "{out:?}");

    assert_eq!(
        steps(r, "refunds", "REFUNDS-001")[..2],
        [
            "- **WHEN** the test runs `check_invariants()`",
            "- **THEN** [NEEDS CLARIFICATION: what the test checks — see tests/refunds.rs:3]",
        ]
    );
    assert_eq!(
        steps(r, "refunds", "REFUNDS-002")[..2],
        [
            "- **WHEN** [NEEDS CLARIFICATION: what the test sets up — see tests/refunds.rs:9]",
            "- **THEN** `ready()` is true",
        ]
    );
    let out = sj_spec(r, &["check", "infer-refunds"]).output().unwrap();
    let stdout = String::from_utf8(out.stdout).unwrap();
    let clarify: Vec<&str> = stdout
        .lines()
        .filter(|l| l.starts_with("clarify"))
        .collect();
    assert_eq!(clarify.len(), 4, "{stdout}");
    for line in [3, 9] {
        let naming = format!("tests/refunds.rs:{line}");
        let n = clarify.iter().filter(|l| l.contains(&naming)).count();
        assert_eq!(n, 2, "expected two clarify lines naming {naming}: {stdout}");
    }
}

#[test]
fn spec_092_the_drafted_proposal_has_no_open_marker() {
    let dir = refunds_project();
    let r = dir.path();
    let out = write_refunds(r);
    assert!(out.status.success(), "{out:?}");

    let proposal =
        std::fs::read_to_string(r.join("specjutsu/changes/infer-refunds/proposal.md")).unwrap();
    assert!(!proposal.contains("NEEDS CLARIFICATION"), "{proposal}");
    let out = sj_spec(r, &["check", "infer-refunds"]).output().unwrap();
    let stdout = String::from_utf8(out.stdout).unwrap();
    assert!(
        !stdout
            .lines()
            .any(|l| l.starts_with("clarify") && l.contains("proposal.md")),
        "{stdout}"
    );
}

#[test]
fn spec_093_long_assertion_lists_are_cut_after_three() {
    let dir = project();
    let r = dir.path();
    put(
        r,
        "tests/refunds.rs",
        "#[test]\nfn counts_up() {\n    let v = vec![0, 1, 2, 3, 4];\n    \
         assert_eq!(v[0], 0);\n    assert_eq!(v[1], 1);\n    assert_eq!(v[2], 2);\n    \
         assert_eq!(v[3], 3);\n    assert_eq!(v[4], 4);\n}\n",
    );
    commit_all(r);
    let out = write_refunds(r);
    assert!(out.status.success(), "{out:?}");

    let steps = steps(r, "refunds", "REFUNDS-001");
    assert_eq!(
        steps[1],
        "- **THEN** `v[0]` equals `0`, `v[1]` equals `1`, `v[2]` equals `2`, and 2 more checks",
        "{steps:?}"
    );
}

#[test]
fn spec_094_a_one_line_test_is_drafted_from_its_own_line() {
    let dir = project();
    let r = dir.path();
    put(
        r,
        "tests/math.test.ts",
        "it('adds', () => expect(add(1, 2)).toBe(3));\n\
         it('subtracts', () => { const r = sub(3, 1); expect(r).toBe(2); });\n",
    );
    put(
        r,
        "tests/ready.rs",
        "#[test]\nfn ready_now() { assert!(ready()); }\n",
    );
    commit_all(r);
    let out = sj(
        r,
        &[
            "tests/math.test.ts",
            "tests/ready.rs",
            "--capability",
            "math",
            "--write",
        ],
    )
    .output()
    .unwrap();
    assert!(out.status.success(), "{out:?}");
    let spec =
        std::fs::read_to_string(r.join("specjutsu/changes/infer-math/specs/math/spec.md")).unwrap();
    let named = |heading: &str| -> Vec<&str> {
        let start = spec
            .find(&format!(" [keep] {heading}\n"))
            .unwrap_or_else(|| panic!("no {heading}: {spec}"));
        spec[start..].lines().skip(1).take(2).collect()
    };

    assert_eq!(named("Adds")[1], "- **THEN** `add(1, 2)` is `3`", "{spec}");
    assert_eq!(
        named("Subtracts"),
        [
            "- **WHEN** the test runs `const r = sub(3, 1)`",
            "- **THEN** `r` is `2`"
        ],
        "{spec}"
    );
    assert_eq!(
        named("Ready now")[1],
        "- **THEN** `ready()` is true",
        "{spec}"
    );
}
