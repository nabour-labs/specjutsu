//! LEDGER-025 to LEDGER-030 (specjutsu/changes/ids-rebase, ids-rebase-followups): after `sj ids rebase` renumbers a
//! scenario, the ledger reader maps the moved test's earlier records to the new ID, and leaves
//! other tests' records on the old ID. The ledger itself stays append-only.

use crate::gate_id_clash::{forked, math_spec, on_main, MAIN_SPEC};
use crate::support::Repo;

use assert_cmd::Command;

const RUNS: &str = ".specjutsu/ledger/runs.jsonl";

/// One ledger line for `test` linked to `id`.
fn record(run: &str, ts: u64, tree: &str, test: &str, id: &str, result: &str) -> String {
    format!(
        "{{\"v\":1,\"run\":\"{run}\",\"ts\":{ts},\"tree\":\"{tree}\",\"test\":\"{test}\",\"ids\":[\"{id}\"],\"result\":\"{result}\"}}\n"
    )
}

/// The IDS-031 fixture: `feature`'s change `mult` adds MATH-002 Multiplies with the test
/// `math_002_multiplies`; `main` took MATH-002 Subtracts with `math_002_subtracts` after the
/// fork and is merged into `feature`. Leaves `feature` checked out.
fn renumber_fixture() -> Repo {
    let repo = forked();
    repo.add_change("mult", &[("MATH-002", "Multiplies")]);
    repo.write(
        "tests/mult.rs",
        "#[test]\nfn math_002_multiplies() {\n    assert_eq!(2 * 3, 6);\n}\n",
    );
    repo.commit("spec: propose mult");
    on_main(&repo, |r| {
        r.write(
            MAIN_SPEC,
            &math_spec(&[("MATH-001", "Adds"), ("MATH-002", "Subtracts")]),
        );
        r.write(
            "tests/sub.rs",
            "#[test]\nfn math_002_subtracts() {\n    assert_eq!(5 - 3, 2);\n}\n",
        );
    });
    repo.git(&["merge", "-q", "--no-edit", "main"]);
    repo
}

/// `sj ids rebase --base main`, asserting it renumbered MATH-002 to MATH-003.
fn rebase(repo: &Repo) {
    let out = Command::cargo_bin("sj")
        .unwrap()
        .args(["ids", "rebase", "--base", "main", "--root"])
        .arg(repo.path())
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(0), "{stdout}\n{stderr}");
    assert!(
        stdout
            .lines()
            .any(|l| l == "renumbered MATH-002 to MATH-003 (Multiplies)"),
        "{stdout}\n{stderr}"
    );
}

/// `sj ledger <id>` stdout.
fn ledger(repo: &Repo, id: &str) -> String {
    let out = Command::cargo_bin("sj")
        .unwrap()
        .args(["ledger", id, "--root"])
        .arg(repo.path())
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn read_runs(repo: &Repo) -> String {
    std::fs::read_to_string(repo.path().join(RUNS)).unwrap()
}

#[test]
fn ledger_025_red_before_green_survives_a_renumber() {
    let repo = renumber_fixture();
    let before = record("r1", 1, "A", "math_002_multiplies", "MATH-002", "failed")
        + &record("r2", 2, "B", "math_002_multiplies", "MATH-002", "passed");
    repo.write(RUNS, &before);

    rebase(&repo);

    let after = read_runs(&repo);
    assert!(
        after.starts_with(&before),
        "the ledger's earlier records changed:\nbefore:\n{before}\nafter:\n{after}"
    );
    assert_eq!(
        ledger(&repo, "MATH-003"),
        "ledger: 1 scenario, 1 proven red-before-green\nproven  MATH-003  latest passed\n",
        "ledger:\n{after}"
    );
}

#[test]
fn ledger_026_other_tests_records_keep_the_old_id() {
    let repo = renumber_fixture();
    let before = record("r1", 1, "A", "math_002_multiplies", "MATH-002", "failed")
        + &record("r2", 2, "B", "math_002_multiplies", "MATH-002", "passed")
        + &record("r3", 3, "B", "math_002_subtracts", "MATH-002", "failed");
    repo.write(RUNS, &before);

    rebase(&repo);

    let after = read_runs(&repo);
    assert!(
        after.starts_with(&before),
        "the ledger's earlier records changed:\nbefore:\n{before}\nafter:\n{after}"
    );
    // Only `math_002_subtracts`'s failed record is left on MATH-002: open, latest failed.
    assert_eq!(
        ledger(&repo, "MATH-002"),
        "ledger: 1 scenario, 0 proven red-before-green\nopen    MATH-002  latest failed\n",
        "ledger:\n{after}"
    );
    // MATH-003 has the moved test's red then green; carrying over the later failed record
    // would make its latest `failed`.
    assert_eq!(
        ledger(&repo, "MATH-003"),
        "ledger: 1 scenario, 1 proven red-before-green\nproven  MATH-003  latest passed\n",
        "ledger:\n{after}"
    );
}

/// A pytest suite over `tests/**/test_*.py`.
const PY_CONFIG: &str = "schema = 1\n\n[[package]]\npath = \".\"\nsources = [\"src/**\"]\n\n\
                         [[package.suite]]\nrunner = \"pytest\"\ntests = [\"tests/**/test_*.py\"]\n";

/// `feature`'s change `mult` adds MATH-002 Multiplies with the pytest test
/// `tests/test_mult.py::TestMath::test_by_one`; `main` took MATH-002 Subtracts after the fork
/// with a same-named test in another file, `tests/test_sub.py::TestMath::test_by_one`, and is
/// merged into `feature`. Leaves `feature` checked out.
fn same_named_fixture() -> Repo {
    let repo = forked();
    repo.add_change("mult", &[("MATH-002", "Multiplies")]);
    repo.write("specjutsu.toml", PY_CONFIG);
    repo.write(
        "tests/test_mult.py",
        "import pytest\n\n\n@pytest.mark.spec(\"MATH-002\")\nclass TestMath:\n    \
         def test_by_one(self):\n        assert 7 * 1 == 7\n",
    );
    repo.commit("spec: propose mult");
    on_main(&repo, |r| {
        r.write(
            MAIN_SPEC,
            &math_spec(&[("MATH-001", "Adds"), ("MATH-002", "Subtracts")]),
        );
        r.write(
            "tests/test_sub.py",
            "import pytest\n\n\n@pytest.mark.spec(\"MATH-002\")\nclass TestMath:\n    \
             def test_by_one(self):\n        assert 7 - 1 == 6\n",
        );
    });
    repo.git(&["merge", "-q", "--no-edit", "main"]);
    repo
}

#[test]
fn ledger_027_a_same_named_test_in_another_file_keeps_the_old_id() {
    let repo = same_named_fixture();
    let mult = "tests/test_mult.py::TestMath::test_by_one";
    let sub = "tests/test_sub.py::TestMath::test_by_one";
    let before = record("r1", 1, "A", mult, "MATH-002", "failed")
        + &record("r2", 2, "B", sub, "MATH-002", "failed");
    repo.write(RUNS, &before);

    rebase(&repo);

    let after = read_runs(&repo);
    assert!(
        after.starts_with(&before),
        "the ledger's earlier records changed:\nbefore:\n{before}\nafter:\n{after}"
    );
    // The second test's failed record stays on MATH-002.
    assert_eq!(
        ledger(&repo, "MATH-002"),
        "ledger: 1 scenario, 0 proven red-before-green\nopen    MATH-002  latest failed\n",
        "ledger:\n{after}"
    );
    // The `renumbered` record names the moved test, by its file, and not the other.
    let renumbers: Vec<serde_json::Value> = after
        .lines()
        .filter_map(|l| serde_json::from_str::<serde_json::Value>(l).ok())
        .filter(|v| v["kind"] == "renumbered")
        .collect();
    assert_eq!(renumbers.len(), 1, "ledger:\n{after}");
    assert_eq!(renumbers[0]["from"], "MATH-002", "ledger:\n{after}");
    assert_eq!(renumbers[0]["to"], "MATH-003", "ledger:\n{after}");
    assert_eq!(
        renumbers[0]["tests"],
        serde_json::json!([mult]),
        "ledger:\n{after}"
    );
}

/// The IDS-031 fixture with the moved test in `tests/it/mult.rs`, which cargo records under the
/// module path `mult::math_002_multiplies`. Leaves `feature` checked out.
fn cargo_module_fixture() -> Repo {
    cargo_fixture_with(
        "tests/it/mult.rs",
        "#[test]\nfn math_002_multiplies() {\n    assert_eq!(2 * 3, 6);\n}\n",
    )
}

/// The IDS-031 fixture with `mult_rs` as the moved test file `tests/it/mult.rs`. Leaves
/// `feature` checked out.
fn cargo_fixture_with(path: &str, mult_rs: &str) -> Repo {
    let repo = forked();
    repo.add_change("mult", &[("MATH-002", "Multiplies")]);
    repo.write("tests/it/main.rs", "mod mult;\n");
    repo.write(path, mult_rs);
    repo.commit("spec: propose mult");
    on_main(&repo, |r| {
        r.write(
            MAIN_SPEC,
            &math_spec(&[("MATH-001", "Adds"), ("MATH-002", "Subtracts")]),
        );
        r.write(
            "tests/sub.rs",
            "#[test]\nfn math_002_subtracts() {\n    assert_eq!(5 - 3, 2);\n}\n",
        );
    });
    repo.git(&["merge", "-q", "--no-edit", "main"]);
    repo
}

#[test]
fn ledger_028_a_cargo_test_recorded_by_module_path_carries_over() {
    let repo = cargo_module_fixture();
    let before = record(
        "r1",
        1,
        "A",
        "mult::math_002_multiplies",
        "MATH-002",
        "failed",
    );
    repo.write(RUNS, &before);

    rebase(&repo);

    let after = read_runs(&repo);
    assert!(
        after.starts_with(&before),
        "the ledger's earlier records changed:\nbefore:\n{before}\nafter:\n{after}"
    );
    assert!(
        std::fs::read_to_string(repo.path().join("tests/it/mult.rs"))
            .unwrap()
            .contains("fn math_003_multiplies()"),
        "the moved test was not renamed"
    );
    assert_eq!(
        ledger(&repo, "MATH-003"),
        "ledger: 1 scenario, 0 proven red-before-green\nopen    MATH-003  latest failed\n",
        "ledger:\n{after}"
    );
    let old = ledger(&repo, "MATH-002");
    assert!(
        !old.contains("MATH-002  latest failed"),
        "MATH-002 still lists the moved test's failed record:\n{old}\nledger:\n{after}"
    );
}

/// The `renumbered` records in the ledger text `runs`.
fn renumbers(runs: &str) -> Vec<serde_json::Value> {
    runs.lines()
        .filter_map(|l| serde_json::from_str::<serde_json::Value>(l).ok())
        .filter(|v| v["kind"] == "renumbered")
        .collect()
}

#[test]
fn ledger_029_a_same_named_test_in_another_rust_module_keeps_the_old_id() {
    let repo = cargo_module_fixture();
    let before = record(
        "r1",
        1,
        "A",
        "mult::math_002_multiplies",
        "MATH-002",
        "failed",
    ) + &record(
        "r2",
        2,
        "B",
        "sub::math_002_multiplies",
        "MATH-002",
        "failed",
    );
    repo.write(RUNS, &before);

    rebase(&repo);

    let after = read_runs(&repo);
    assert!(
        after.starts_with(&before),
        "the ledger's earlier records changed:\nbefore:\n{before}\nafter:\n{after}"
    );
    assert!(
        std::fs::read_to_string(repo.path().join("tests/it/mult.rs"))
            .unwrap()
            .contains("fn math_003_multiplies()"),
        "the moved test was not renamed"
    );
    // MATH-003 has the first record: open, latest failed.
    assert_eq!(
        ledger(&repo, "MATH-003"),
        "ledger: 1 scenario, 0 proven red-before-green\nopen    MATH-003  latest failed\n",
        "ledger:\n{after}"
    );
    // `sub::math_002_multiplies`'s record stays on MATH-002.
    assert_eq!(
        ledger(&repo, "MATH-002"),
        "ledger: 1 scenario, 0 proven red-before-green\nopen    MATH-002  latest failed\n",
        "ledger:\n{after}"
    );
    let renumbers = renumbers(&after);
    assert_eq!(renumbers.len(), 1, "ledger:\n{after}");
    assert_eq!(renumbers[0]["from"], "MATH-002", "ledger:\n{after}");
    assert_eq!(renumbers[0]["to"], "MATH-003", "ledger:\n{after}");
    assert!(
        !renumbers[0]["tests"]
            .as_array()
            .unwrap()
            .iter()
            .any(|t| t == "sub::math_002_multiplies"),
        "the renumbered record names sub::math_002_multiplies:\n{after}"
    );
}

#[test]
fn ledger_040_a_renumber_keeps_a_run_whole_for_the_new_id() {
    let repo = cargo_module_fixture();
    let failed = record(
        "r1",
        1,
        "A",
        "mult::tests::math_002_multiplies",
        "MATH-002",
        "failed",
    );
    // Whole for MATH-002, so it also replaces the result of the test it didn't run.
    let passed = "{\"v\":1,\"run\":\"r2\",\"ts\":2,\"tree\":\"B\",\
                  \"test\":\"mult::math_002_multiplies\",\"ids\":[\"MATH-002\"],\
                  \"result\":\"passed\",\"whole\":[\"MATH-002\"]}\n";
    repo.write(RUNS, &(failed + passed));

    rebase(&repo);

    let after = read_runs(&repo);
    let out = ledger(&repo, "MATH-003");
    assert!(
        out.contains("MATH-003  latest passed\n"),
        "{out}\nledger:\n{after}"
    );
}

#[test]
fn ledger_030_a_test_in_a_module_inside_the_moved_file_carries_over() {
    let repo = cargo_fixture_with(
        "tests/it/mult.rs",
        "#[cfg(test)]\nmod tests {\n    #[test]\n    fn math_002_multiplies() {\n        \
         assert_eq!(2 * 3, 6);\n    }\n}\n",
    );
    let nested = "mult::tests::math_002_multiplies";
    let before = record("r1", 1, "A", nested, "MATH-002", "failed");
    repo.write(RUNS, &before);

    rebase(&repo);

    let after = read_runs(&repo);
    assert!(
        after.starts_with(&before),
        "the ledger's earlier records changed:\nbefore:\n{before}\nafter:\n{after}"
    );
    assert!(
        std::fs::read_to_string(repo.path().join("tests/it/mult.rs"))
            .unwrap()
            .contains("fn math_003_multiplies()"),
        "the moved test was not renamed"
    );
    assert_eq!(
        ledger(&repo, "MATH-003"),
        "ledger: 1 scenario, 0 proven red-before-green\nopen    MATH-003  latest failed\n",
        "ledger:\n{after}"
    );
    let renumbers = renumbers(&after);
    assert_eq!(renumbers.len(), 1, "ledger:\n{after}");
    assert!(
        renumbers[0]["tests"]
            .as_array()
            .unwrap()
            .iter()
            .any(|t| t == nested),
        "the renumbered record does not name {nested}:\n{after}"
    );
}
