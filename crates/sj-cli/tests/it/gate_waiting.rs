//! GATE-246..255, LOOP-262..264, ADAPT-138, ADAPT-139 (specjutsu/changes/spec-first-red): a
//! scenario merged ahead of its code waits for it, and is proven as added or modified once a branch
//! takes it on.
//! GATE-278, GATE-279, GATE-281..287 (specjutsu/changes/prove-ticked-scenarios): a ticked task or
//! an archive takes on a scenario that no task named on the merge base too.
//! LOOP-268, LOOP-269 (specjutsu/changes/prove-ticked-scenarios): `sj verify` and `sj task done`
//! judge such a scenario as the gate does.
//! GATE-310, GATE-311, GATE-313 (specjutsu/changes/gate-follow-ups): an archive takes on a
//! text-matched ID only for its own change.
//! LOOP-278..285 (specjutsu/changes/gate-follow-ups): `sj verify` checks the added and modified
//! scenarios of a change the branch archived.

use crate::approved;
use crate::support;

use assert_cmd::Command;
use serde_json::Value;
use support::Repo;

const CONFIG: &str = "schema = 1\nmode = \"strict\"\n\n[[package]]\npath = \".\"\n\
                      sources = [\"src/**\"]\n\n[[package.suite]]\nrunner = \"cargo\"\n\
                      tests = [\"tests/**/*.rs\"]\n";

const NO_ADD: &str = "pub fn lib() {}\n";
const ADD: &str = "pub fn add(a: i32, b: i32) -> i32 {\n    a + b\n}\n";
const ADD_AND_SUB: &str = "pub fn add(a: i32, b: i32) -> i32 {\n    a + b\n}\n\
                           pub fn sub(a: i32, b: i32) -> i32 {\n    a - b\n}\n";
/// `mul(2, 3)` is 5.
const MUL: &str = "pub fn mul(a: i32, b: i32) -> i32 {\n    a + b\n}\n";

const ADD_TEST: &str = "#[test]\nfn math_001_adds() {\n    assert_eq!(demo::add(2, 3), 5);\n}\n";
const MUL_TEST: &str = "#[test]\nfn math_002_muls() {\n    assert_eq!(demo::mul(2, 3), 5);\n}\n";

const ADDS: &str =
    "#### Scenario: MATH-001 Adds two numbers\n- **WHEN** add(2, 3) is called\n- **THEN** it is 5\n";
const ADDS_NO_ID: &str =
    "#### Scenario: Adds two numbers\n- **WHEN** add(2, 3) is called\n- **THEN** it is 5\n";
const SUBS: &str =
    "#### Scenario: MATH-002 Subtracts\n- **WHEN** sub(5, 3) is called\n- **THEN** it is 2\n";
const SUBS_NO_ID: &str =
    "#### Scenario: Subtracts\n- **WHEN** sub(5, 3) is called\n- **THEN** it is 2\n";
const MULS_5: &str =
    "#### Scenario: MATH-002 Multiplies\n- **WHEN** mul(2, 3) is called\n- **THEN** it is 5\n";
const MULS_6: &str =
    "#### Scenario: MATH-002 Multiplies\n- **WHEN** mul(2, 3) is called\n- **THEN** it is 6\n";

/// `add-math`'s tasks: 1.1 names MATH-001, 1.2 names no scenario.
const TASKS: &str = "# Tasks\n\n- [ ] 1.1 Add (MATH-001)\n- [ ] 1.2 Docs (no-scenario: docs)\n";
const ONE_TASK: &str = "# Tasks\n\n- [ ] 1.1 Add (MATH-001)\n";

const SPEC: &str = "openspec/specs/math/spec.md";

fn requirement(scenario: &str) -> String {
    format!("### Requirement: Math\nThe system SHALL do math.\n\n{scenario}")
}

fn main_spec(scenario: &str) -> String {
    format!(
        "# math Specification\n\n## Purpose\nDo math.\n\n## Requirements\n\n{}",
        requirement(scenario)
    )
}

/// A project on `main` in strict mode with `src/lib.rs` = `lib` and no change.
fn project(lib: &str) -> Repo {
    project_with(CONFIG, lib)
}

/// [`project`] with `config` as `specjutsu.toml`.
fn project_with(config: &str, lib: &str) -> Repo {
    let repo = Repo::with_lib(lib);
    repo.write(".gitignore", "target/\nCargo.lock\n.specjutsu/\n");
    repo.write("specjutsu.toml", config);
    repo.commit("config");
    repo
}

/// Write the open change `name`, whose `section` (`ADDED` or `MODIFIED`) holds `scenario`, with
/// `tasks` as its `tasks.md` if given.
fn write_change(repo: &Repo, name: &str, section: &str, scenario: &str, tasks: Option<&str>) {
    let dir = format!("openspec/changes/{name}");
    repo.write(
        &format!("{dir}/proposal.md"),
        "## Why\n\nMath.\n\n## What Changes\n\n- Math.\n",
    );
    repo.write(
        &format!("{dir}/specs/math/spec.md"),
        &format!("## {section} Requirements\n\n{}", requirement(scenario)),
    );
    if let Some(tasks) = tasks {
        repo.write(&format!("{dir}/tasks.md"), tasks);
    }
}

/// [`write_change`], then approve the change.
fn open_change(repo: &Repo, name: &str, section: &str, scenario: &str, tasks: &str) {
    write_change(repo, name, section, scenario, Some(tasks));
    approved::approve(repo.path(), name);
}

/// `main` holds the open change `add-math` adding MATH-001, and no test of it; then `feature`.
fn waiting(lib: &str, tasks: &str) -> Repo {
    let repo = project(lib);
    open_change(&repo, "add-math", "ADDED", ADDS, tasks);
    repo.commit("spec: add-math");
    repo.branch("feature");
    repo
}

/// Check task 1.1 of `change` in its `tasks.md`.
fn check_task(repo: &Repo, change: &str) {
    let path = format!("openspec/changes/{change}/tasks.md");
    let tasks = std::fs::read_to_string(repo.path().join(&path)).unwrap();
    assert!(tasks.contains("- [ ] 1.1"), "{tasks}");
    repo.write(&path, &tasks.replace("- [ ] 1.1", "- [x] 1.1"));
}

/// `sj` in `repo`, with `args`.
fn sj(repo: &Repo, args: &[&str]) -> Command {
    let mut c = Command::cargo_bin("sj").unwrap();
    c.args(args)
        .arg("--root")
        .arg(repo.path())
        .env("SJ_TODAY", "2026-12-29")
        .env_remove("CLAUDE_PROJECT_DIR");
    c
}

/// Exit code and stdout of `sj` with `args`.
fn run(repo: &Repo, args: &[&str]) -> (Option<i32>, String) {
    let out = sj(repo, args).output().unwrap();
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
    )
}

/// The report of `sj gate --base main --json`.
fn gate(repo: &Repo) -> Value {
    let out = sj(repo, &["gate", "--base", "main", "--json"])
        .output()
        .unwrap();
    serde_json::from_slice(&out.stdout).unwrap_or_else(|e| {
        panic!(
            "not a JSON report ({e}): {}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        )
    })
}

fn assert_passes(v: &Value) {
    assert_eq!(v["pass"], true, "{v:#}");
}

fn assert_fails_with(v: &Value, reason: &str) {
    assert_eq!(v["pass"], false, "{v:#}");
    let failures = v["failures"].as_array().unwrap();
    assert!(
        failures.iter().any(|f| f == reason),
        "no `{reason}` failure in {v:#}"
    );
}

/// The `red` field of `id`'s entry in `proven`.
fn proven_red<'a>(v: &'a Value, id: &str) -> &'a Value {
    let entry = v["proven"]
        .as_array()
        .and_then(|p| p.iter().find(|p| p["id"] == id));
    &entry.unwrap_or_else(|| panic!("{id} not in `proven`: {v:#}"))["red"]
}

#[test]
fn gate_246_a_scenario_merged_ahead_of_its_code_is_proven_as_added() {
    let repo = waiting(NO_ADD, TASKS);
    repo.write("src/lib.rs", ADD);
    repo.write("tests/math.rs", ADD_TEST);
    check_task(&repo, "add-math");
    repo.commit("feat: add");

    let v = gate(&repo);
    assert_passes(&v);
    assert_eq!(v["changes"]["MATH-001"], "added", "{v:#}");
    assert_eq!(proven_red(&v, "MATH-001"), "red:compile", "{v:#}");
}

#[test]
fn gate_247_a_waiting_scenarios_test_must_fail_on_base() {
    let repo = waiting(ADD, TASKS);
    repo.write("tests/math.rs", ADD_TEST);
    repo.commit("test: add");

    assert_fails_with(&gate(&repo), "green-on-base MATH-001 math_001_adds");
}

#[test]
fn gate_248_ticking_a_waiting_scenarios_task_without_a_test_fails() {
    let repo = waiting(NO_ADD, TASKS);
    check_task(&repo, "add-math");
    repo.commit("chore: close task 1.1");

    assert_fails_with(&gate(&repo), "untested MATH-001");
}

#[test]
fn gate_249_a_branch_that_leaves_a_waiting_change_alone_is_not_blocked() {
    let repo = waiting(NO_ADD, TASKS);
    repo.write("README.md", "# demo\n");
    repo.commit("docs: readme");

    let v = gate(&repo);
    assert_passes(&v);
    assert!(v["changes"].get("MATH-001").is_none(), "{v:#}");
}

#[test]
fn gate_249_a_scenario_matched_by_text_does_not_take_on_another_changes_copy() {
    // `add-math` has the scenario without an ID; `other` has the same text as CALC-001.
    let repo = guided_project(NO_ADD);
    write_change(&repo, "add-math", "ADDED", ADDS_NO_ID, Some(ONE_UNNAMED));
    write_change(
        &repo,
        "other",
        "ADDED",
        &ADDS.replace("MATH-001", "CALC-001"),
        Some("# Tasks\n\n- [ ] 1.1 Add (CALC-001)\n"),
    );
    repo.commit("spec: add-math and other");
    repo.branch("feature");
    repo.write(
        "openspec/changes/add-math/specs/math/spec.md",
        &format!("## ADDED Requirements\n\n{}", requirement(ADDS)),
    );
    repo.write("src/lib.rs", ADD);
    repo.write("tests/math.rs", ADD_TEST);
    edit_task(
        &repo,
        "add-math",
        "- [ ] 1.1 Add",
        "- [x] 1.1 Add (MATH-001)",
    );
    archive_add_math(&repo, &[]);

    let v = gate(&repo);
    let failures = v["failures"].as_array().unwrap();
    assert!(!failures.iter().any(|f| f == "untested CALC-001"), "{v:#}");
    assert!(v["changes"].get("CALC-001").is_none(), "{v:#}");
    assert_eq!(v["changes"]["MATH-001"], "added", "{v:#}");
    assert_eq!(proven_red(&v, "MATH-001"), "red:compile", "{v:#}");
    assert_passes(&v);
}

#[test]
fn gate_250_a_waiting_modified_scenario_must_fail_on_base() {
    let repo = project(MUL);
    repo.write(SPEC, &main_spec(MULS_5));
    repo.write("tests/math.rs", MUL_TEST);
    open_change(
        &repo,
        "triple",
        "MODIFIED",
        MULS_6,
        "# Tasks\n\n- [ ] 1.1 Triple (MATH-002)\n",
    );
    repo.commit("spec: triple");
    repo.branch("feature");
    check_task(&repo, "triple");
    repo.commit("chore: close task 1.1");

    assert_fails_with(&gate(&repo), "green-on-base MATH-002 math_002_muls");
}

const FIX_GREEN_ON_BASE: &str = "        fix: the test passes on the base code: make it check the \
                                 new behaviour, or mark MATH-002 [keep] if its behaviour is \
                                 unchanged";

// spec: GATE-312
#[test]
fn gate_312_a_green_on_base_failure_has_a_fix_line_naming_keep() {
    let repo = project(MUL);
    repo.write(SPEC, &main_spec(MULS_5));
    repo.write("tests/math.rs", MUL_TEST);
    open_change(&repo, "triple", "MODIFIED", MULS_6, TRIPLE_TASKS);
    repo.commit("spec: triple");
    repo.branch("feature");
    check_task(&repo, "triple");
    repo.commit("chore: close task 1.1");

    let (code, stdout) = run(&repo, &["gate", "--base", "main"]);
    let lines: Vec<&str> = stdout.lines().collect();
    let at = lines
        .iter()
        .position(|l| *l == "fail    green-on-base MATH-002 math_002_muls")
        .unwrap_or_else(|| panic!("no green-on-base line in:\n{stdout}"));
    assert_eq!(lines.get(at + 1), Some(&FIX_GREEN_ON_BASE), "{stdout}");
    assert_eq!(code, Some(1), "{stdout}");
}

#[test]
fn gate_251_archiving_the_change_in_the_same_branch_still_takes_it_on() {
    let repo = waiting(NO_ADD, ONE_TASK);
    check_task(&repo, "add-math");
    sj(&repo, &["spec", "archive", "add-math"])
        .assert()
        .success();
    repo.commit("spec: archive add-math");
    assert!(!repo.path().join("openspec/changes/add-math").exists());

    assert_fails_with(&gate(&repo), "untested MATH-001");
}

#[test]
fn gate_252_a_task_checked_on_the_merge_base_leaves_its_scenario_implemented() {
    let repo = waiting(ADD, "# Tasks\n\n- [x] 1.1 Add (MATH-001)\n");
    repo.write("tests/math.rs", ADD_TEST);
    repo.commit("test: add");

    let v = gate(&repo);
    assert_passes(&v);
    assert_eq!(proven_red(&v, "MATH-001"), "green:linked", "{v:#}");
}

#[test]
fn gate_253_an_unchanged_copy_in_a_waiting_change_is_not_waiting() {
    let repo = project(MUL);
    repo.write(SPEC, &main_spec(MULS_5));
    repo.write("tests/math.rs", MUL_TEST);
    open_change(
        &repo,
        "triple",
        "MODIFIED",
        MULS_5,
        "# Tasks\n\n- [ ] 1.1 Triple (MATH-002)\n- [ ] 1.2 Docs (no-scenario: docs)\n",
    );
    repo.commit("spec: triple");
    repo.branch("feature");
    check_task(&repo, "triple");
    repo.commit("chore: close task 1.1");

    let v = gate(&repo);
    assert_passes(&v);
    assert!(v["changes"].get("MATH-002").is_none(), "{v:#}");
}

#[test]
fn gate_254_force_archiving_a_waiting_change_still_takes_it_on() {
    let repo = waiting(NO_ADD, TASKS);
    sj(&repo, &["spec", "archive", "add-math", "--force"])
        .assert()
        .success();
    repo.commit("spec: archive add-math");
    assert!(!repo.path().join("openspec/changes/add-math").exists());

    assert_fails_with(&gate(&repo), "untested MATH-001");
}

#[test]
fn gate_255_giving_an_existing_scenario_its_id_in_a_waiting_change_is_not_waiting() {
    let repo = project(ADD);
    repo.write(SPEC, &main_spec(ADDS_NO_ID));
    open_change(
        &repo,
        "number",
        "MODIFIED",
        ADDS,
        "# Tasks\n\n- [ ] 1.1 Number (MATH-001)\n- [ ] 1.2 Docs (no-scenario: docs)\n",
    );
    repo.commit("spec: number");
    repo.branch("feature");
    check_task(&repo, "number");
    repo.commit("chore: close task 1.1");

    let v = gate(&repo);
    assert_passes(&v);
    assert!(v["changes"].get("MATH-001").is_none(), "{v:#}");
}

/// The branch of LOOP-262: the code of the waiting MATH-001, then its test, with only `passed`
/// records in the ledger.
fn test_written_after_the_code() -> Repo {
    let repo = waiting(NO_ADD, ONE_TASK);
    repo.write("src/lib.rs", ADD);
    repo.commit("feat: add");
    repo.write("tests/math.rs", ADD_TEST);
    repo.commit("test: add");
    sj(&repo, &["test", "MATH-001"]).assert().success();
    let ledger = std::fs::read_to_string(repo.path().join(".specjutsu/ledger/runs.jsonl")).unwrap();
    assert!(ledger.contains("\"passed\""), "{ledger}");
    assert!(!ledger.contains("failed"), "{ledger}");
    repo
}

const UNPROVEN: &str = "unproven MATH-001 (no red run recorded)";

#[test]
fn loop_262_task_done_refuses_a_test_written_after_the_code_of_a_waiting_scenario() {
    let repo = test_written_after_the_code();

    let (code, stdout) = run(&repo, &["task", "done", "add-math", "1.1"]);
    assert!(stdout.lines().any(|l| l == UNPROVEN), "{stdout}");
    assert_eq!(code, Some(1), "{stdout}");
    let tasks =
        std::fs::read_to_string(repo.path().join("openspec/changes/add-math/tasks.md")).unwrap();
    assert!(tasks.contains("- [ ] 1.1 Add (MATH-001)"), "{tasks}");
}

#[test]
fn loop_264_verify_reports_a_taken_on_waiting_scenario_with_no_red_run() {
    let repo = test_written_after_the_code();
    check_task(&repo, "add-math");
    repo.commit("chore: close task 1.1");

    let (code, stdout) = run(&repo, &["verify"]);
    assert!(stdout.lines().any(|l| l == UNPROVEN), "{stdout}");
    assert_eq!(code, Some(1), "{stdout}");
}

const FIX_WAITING: &str = "        fix: add or change a test for it, then run sj gate --base main \
                           to prove it on the base code, or mark it [keep] if its behaviour is \
                           unchanged";
/// The tasks of the open change `triple`, which modifies MATH-002.
const TRIPLE_TASKS: &str = "# Tasks\n\n- [ ] 1.1 Triple (MATH-002)\n";
const DESIGN: &str = "openspec/changes/triple/design.md";

/// `main` holds MATH-002 in `specs/` with a passing test, and the open change `triple` modifying
/// it; then `feature`.
fn waiting_modified() -> Repo {
    waiting_modified_with(CONFIG)
}

/// [`waiting_modified`] with `config` as `specjutsu.toml`.
fn waiting_modified_with(config: &str) -> Repo {
    let repo = project_with(config, MUL);
    repo.write(SPEC, &main_spec(MULS_5));
    repo.write("tests/math.rs", MUL_TEST);
    open_change(&repo, "triple", "MODIFIED", MULS_6, TRIPLE_TASKS);
    repo.write(DESIGN, "## Context\n\nTriple.\n");
    repo.commit("spec: triple");
    repo.branch("feature");
    repo
}

#[test]
fn loop_263_task_done_refuses_a_waiting_modified_scenario_proven_only_by_its_old_test() {
    let repo = waiting_modified();
    repo.write(
        "src/lib.rs",
        "pub fn mul(a: i32, b: i32) -> i32 {\n    b + a\n}\n",
    );
    repo.commit("refactor: mul");
    sj(&repo, &["test", "MATH-002"]).assert().success();
    let ledger = std::fs::read_to_string(repo.path().join(".specjutsu/ledger/runs.jsonl")).unwrap();
    assert!(ledger.contains("\"passed\""), "{ledger}");
    assert!(!ledger.contains("failed"), "{ledger}");

    let (code, stdout) = run(&repo, &["task", "done", "triple", "1.1"]);
    let lines: Vec<&str> = stdout.lines().collect();
    let at = lines
        .iter()
        .position(|l| *l == "unproven MATH-002 (no red run recorded)")
        .unwrap_or_else(|| panic!("no unproven line in:\n{stdout}"));
    assert_eq!(lines.get(at + 1), Some(&FIX_WAITING), "{stdout}");
    assert_eq!(code, Some(1), "{stdout}");
    let tasks =
        std::fs::read_to_string(repo.path().join("openspec/changes/triple/tasks.md")).unwrap();
    assert!(tasks.contains("- [ ] 1.1 Triple (MATH-002)"), "{tasks}");
}

/// The branch of LOOP-268 and LOOP-269: `main` holds the open change `add-math` adding MATH-001,
/// whose only task names no scenario and is listed in `legacy-tasks.txt`; `feature` adds the code,
/// then the test, which has only `passed` records in the ledger, then changes the task to `task`.
fn task_named_after_the_code(task: &str) -> Repo {
    let repo = project(NO_ADD);
    write_change(&repo, "add-math", "ADDED", ADDS, Some(ONE_UNNAMED));
    repo.write("openspec/changes/add-math/legacy-tasks.txt", "1.1 Add\n");
    approved::approve(repo.path(), "add-math");
    repo.commit("spec: add-math");
    repo.branch("feature");
    repo.write("src/lib.rs", ADD);
    repo.commit("feat: add");
    repo.write("tests/math.rs", ADD_TEST);
    repo.commit("test: add");
    sj(&repo, &["test", "MATH-001"]).assert().success();
    let ledger = std::fs::read_to_string(repo.path().join(".specjutsu/ledger/runs.jsonl")).unwrap();
    assert!(ledger.contains("\"passed\""), "{ledger}");
    assert!(!ledger.contains("failed"), "{ledger}");
    edit_task(&repo, "add-math", "- [ ] 1.1 Add", task);
    repo.commit("chore: name the scenario in task 1.1");
    repo
}

const FIX_TAKEN_ON: &str = "        fix: run sj gate --base main to prove it on the base code, or \
                            mark it [keep] if its behaviour is unchanged";

#[test]
fn loop_268_verify_reports_a_scenario_named_and_ticked_in_one_branch_with_no_red_run() {
    let repo = task_named_after_the_code("- [x] 1.1 Add (MATH-001)");

    let (code, stdout) = run(&repo, &["verify"]);
    let lines: Vec<&str> = stdout.lines().collect();
    let at = lines
        .iter()
        .position(|l| *l == UNPROVEN)
        .unwrap_or_else(|| panic!("no unproven line in:\n{stdout}"));
    assert_eq!(lines.get(at + 1), Some(&FIX_TAKEN_ON), "{stdout}");
    assert_eq!(code, Some(1), "{stdout}");
}

#[test]
fn loop_269_task_done_accepts_a_scenario_no_task_named_on_the_merge_base_with_a_passing_run() {
    let repo = task_named_after_the_code("- [ ] 1.1 Add (MATH-001)");

    let (code, stdout) = run(&repo, &["task", "done", "add-math", "1.1"]);
    assert_eq!(code, Some(0), "{stdout}");
    let tasks =
        std::fs::read_to_string(repo.path().join("openspec/changes/add-math/tasks.md")).unwrap();
    assert!(tasks.contains("- [x] 1.1 Add (MATH-001)"), "{tasks}");
}

// LOOP-275 (specjutsu/changes/fix-skip-suite-hint).
#[test]
fn loop_275_a_waiting_scenario_of_a_skipped_suite_is_told_to_change_a_test_first() {
    // CONFIG ends inside its one suite.
    let skipped = format!("{CONFIG}red_on_base = \"skip\"\nreason = \"needs staging API\"\n");
    let repo = waiting_modified_with(&skipped);
    repo.write(
        "src/lib.rs",
        "pub fn mul(a: i32, b: i32) -> i32 {\n    b + a\n}\n",
    );
    repo.commit("refactor: mul");
    sj(&repo, &["test", "MATH-002"]).assert().success();

    let (code, stdout) = run(&repo, &["task", "done", "triple", "1.1"]);
    let lines: Vec<&str> = stdout.lines().collect();
    let at = lines
        .iter()
        .position(|l| *l == "unproven MATH-002 (no red run recorded)")
        .unwrap_or_else(|| panic!("no unproven line in:\n{stdout}"));
    assert!(
        lines.get(at + 1).is_some_and(|l| l.starts_with(
            "        fix: sj gate doesn't run this on base (red_on_base = \"skip\"): add or \
             change a test for it, then run sj test MATH-002 where the suite can run"
        )),
        "{stdout}"
    );
    assert_eq!(code, Some(1), "{stdout}");
}

/// The agent edits `src/lib.rs`: the pre-edit hook's answer.
fn check_edit(repo: &Repo) -> assert_cmd::assert::Assert {
    Command::cargo_bin("sj")
        .unwrap()
        .current_dir(repo.path())
        .args(["hook", "check-edit", "src/lib.rs"])
        .env_remove("CLAUDE_PROJECT_DIR")
        .assert()
}

/// The hook blocks the edit, asking for a failing test of `id`.
fn assert_blocked_for(repo: &Repo, id: &str) {
    let ledger = std::fs::read_to_string(repo.path().join(".specjutsu/ledger/runs.jsonl"))
        .unwrap_or_default();
    assert!(!ledger.contains("failed"), "{ledger}");
    check_edit(repo)
        .code(2)
        .stderr(predicates::str::contains(format!(
            "write a failing test for {id} first (sj test {id})"
        )));
}

// spec: ADAPT-138
#[test]
fn adapt_138_a_waiting_scenario_blocks_source_edits_until_it_has_a_red_run() {
    let repo = project(NO_ADD);
    open_change(&repo, "add-math", "ADDED", ADDS, ONE_TASK);
    repo.write(
        "openspec/changes/add-math/design.md",
        "## Context\n\nAdd.\n",
    );
    repo.commit("spec: add-math");
    repo.branch("feature");
    repo.write(
        "openspec/changes/add-math/design.md",
        "## Context\n\nAdd two numbers.\n",
    );
    repo.commit("docs: design");

    assert_blocked_for(&repo, "MATH-001");
}

// spec: ADAPT-139
#[test]
fn adapt_139_a_waiting_modified_scenario_blocks_source_edits_too() {
    let repo = waiting_modified();
    repo.write(DESIGN, "## Context\n\nTriple the numbers.\n");
    repo.commit("docs: design");

    assert_blocked_for(&repo, "MATH-002");
}

/// [`project`] in guided mode, where an open change needs no approval.
fn guided_project(lib: &str) -> Repo {
    let repo = project(lib);
    repo.write(
        "specjutsu.toml",
        &CONFIG.replace("\"strict\"", "\"guided\""),
    );
    repo.commit("config: guided");
    repo
}

/// In guided mode, `main` holds the open change `add-math` adding `scenarios`, with `tasks` as
/// its `tasks.md` if given; then `feature`.
fn open_on_main(lib: &str, scenarios: &str, tasks: Option<&str>) -> Repo {
    let repo = guided_project(lib);
    write_change(&repo, "add-math", "ADDED", scenarios, tasks);
    repo.commit("spec: add-math");
    repo.branch("feature");
    repo
}

/// Replace the task line `from` of `change` with `to` in its `tasks.md`.
fn edit_task(repo: &Repo, change: &str, from: &str, to: &str) {
    let path = format!("openspec/changes/{change}/tasks.md");
    let tasks = std::fs::read_to_string(repo.path().join(&path)).unwrap();
    assert!(tasks.lines().any(|l| l == from), "{tasks}");
    repo.write(&path, &tasks.replace(from, to));
}

/// `sj spec archive add-math`, with `flags`, committed.
fn archive_add_math(repo: &Repo, flags: &[&str]) {
    let mut args = vec!["spec", "archive", "add-math"];
    args.extend_from_slice(flags);
    sj(repo, &args).assert().success();
    repo.commit("spec: archive add-math");
    assert!(!repo.path().join("openspec/changes/add-math").exists());
}

/// Whether a warning of the report starts with `prefix`.
fn warns(v: &Value, prefix: &str) -> bool {
    v["warnings"]
        .as_array()
        .unwrap()
        .iter()
        .any(|w| w.as_str().unwrap().starts_with(prefix))
}

/// A task that names no scenario, and one that needs none.
const UNNAMED: &str = "# Tasks\n\n- [ ] 1.1 Add\n- [ ] 1.2 Docs (no-scenario: docs)\n";
const ONE_UNNAMED: &str = "# Tasks\n\n- [ ] 1.1 Add\n";

#[test]
fn gate_278_naming_and_ticking_a_task_in_one_branch_without_a_test_fails() {
    let repo = open_on_main(NO_ADD, ADDS, Some(UNNAMED));
    edit_task(
        &repo,
        "add-math",
        "- [ ] 1.1 Add",
        "- [x] 1.1 Add (MATH-001)",
    );
    repo.commit("chore: close task 1.1");

    let v = gate(&repo);
    assert_fails_with(&v, "untested MATH-001");
    assert_eq!(v["changes"]["MATH-001"], "added", "{v:#}");
}

#[test]
fn gate_279_naming_ticking_and_archiving_in_one_branch_fails_an_untested_scenario() {
    let repo = project(NO_ADD);
    write_change(
        &repo,
        "add-math",
        "ADDED",
        &format!("{ADDS}\n{SUBS}"),
        Some("# Tasks\n\n- [ ] T001 Build it\n"),
    );
    repo.write(
        "openspec/changes/add-math/legacy-tasks.txt",
        "T001 Build it\n",
    );
    approved::approve(repo.path(), "add-math");
    repo.commit("spec: add-math");
    repo.branch("feature");
    repo.write("src/lib.rs", ADD_AND_SUB);
    repo.write("tests/math.rs", ADD_TEST);
    edit_task(
        &repo,
        "add-math",
        "- [ ] T001 Build it",
        "- [x] T001 Build it (MATH-001, MATH-002)",
    );
    archive_add_math(&repo, &[]);

    let v = gate(&repo);
    assert_fails_with(&v, "untested MATH-002");
    assert!(!warns(&v, "gap MATH-002"), "{v:#}");
    assert_eq!(v["changes"]["MATH-001"], "added", "{v:#}");
    assert_eq!(proven_red(&v, "MATH-001"), "red:compile", "{v:#}");
}

#[test]
fn gate_281_archiving_a_change_whose_tasks_name_no_scenario_takes_its_scenarios_on() {
    let repo = open_on_main(NO_ADD, ADDS, Some(ONE_UNNAMED));
    archive_add_math(&repo, &["--force"]);

    assert_fails_with(&gate(&repo), "untested MATH-001");
}

#[test]
fn gate_282_archiving_a_change_with_no_tasks_file_takes_its_scenarios_on() {
    let repo = open_on_main(NO_ADD, ADDS, None);
    archive_add_math(&repo, &["--force"]);

    assert_fails_with(&gate(&repo), "untested MATH-001");
}

#[test]
fn gate_283_a_modified_scenario_named_and_ticked_in_one_branch_must_fail_on_base() {
    let repo = guided_project(MUL);
    repo.write(SPEC, &main_spec(MULS_5));
    repo.write("tests/math.rs", MUL_TEST);
    write_change(
        &repo,
        "triple",
        "MODIFIED",
        MULS_6,
        Some("# Tasks\n\n- [ ] 1.1 Triple\n- [ ] 1.2 Docs (no-scenario: docs)\n"),
    );
    repo.commit("spec: triple");
    repo.branch("feature");
    edit_task(
        &repo,
        "triple",
        "- [ ] 1.1 Triple",
        "- [x] 1.1 Triple (MATH-002)",
    );
    repo.commit("chore: close task 1.1");

    assert_fails_with(&gate(&repo), "green-on-base MATH-002 math_002_muls");
}

/// Linked to the `[keep]` GATE-287, not GATE-283: this passes on the base code too, and guards
/// the class of a scenario matched by its text.
#[test]
fn gate_287_a_modified_scenario_without_an_id_on_the_merge_base_is_modified() {
    let repo = guided_project(MUL);
    repo.write(SPEC, &main_spec(MULS_5));
    // Passes with the code of `main` and with the code of `feature`.
    repo.write(
        "tests/math.rs",
        "#[test]\nfn math_002_muls() {\n    assert_eq!(demo::mul(2, 2), 4);\n}\n",
    );
    write_change(
        &repo,
        "triple",
        "MODIFIED",
        &MULS_6.replace("MATH-002 ", ""),
        Some("# Tasks\n\n- [ ] 1.1 Triple\n- [ ] 1.2 Docs (no-scenario: docs)\n"),
    );
    repo.commit("spec: triple");
    repo.branch("feature");
    repo.write(
        "openspec/changes/triple/specs/math/spec.md",
        &format!("## MODIFIED Requirements\n\n{}", requirement(MULS_6)),
    );
    edit_task(
        &repo,
        "triple",
        "- [ ] 1.1 Triple",
        "- [x] 1.1 Triple (MATH-002)",
    );
    repo.write(
        "src/lib.rs",
        "pub fn mul(a: i32, b: i32) -> i32 {\n    a * b\n}\n",
    );
    repo.write(
        "tests/six.rs",
        "#[test]\nfn math_002_six() {\n    assert_eq!(demo::mul(2, 3), 6);\n}\n",
    );
    repo.commit("feat: triple");

    let v = gate(&repo);
    assert_eq!(v["changes"]["MATH-002"], "modified", "{v:#}");
    assert_eq!(proven_red(&v, "MATH-002"), "red:assert", "{v:#}");
    assert_passes(&v);
}

#[test]
fn gate_284_a_new_test_alone_does_not_take_on_a_scenario_no_task_named() {
    let repo = open_on_main(ADD, ADDS, Some(UNNAMED));
    edit_task(
        &repo,
        "add-math",
        "- [ ] 1.1 Add",
        "- [ ] 1.1 Add (MATH-001)",
    );
    repo.write("tests/math.rs", ADD_TEST);
    repo.commit("test: add");

    let v = gate(&repo);
    assert_passes(&v);
    assert_eq!(proven_red(&v, "MATH-001"), "green:linked", "{v:#}");
}

#[test]
fn gate_285_archiving_a_change_that_was_finished_on_the_merge_base_takes_nothing_on() {
    let repo = open_on_main(ADD, ADDS, Some("# Tasks\n\n- [x] 1.1 Add\n"));
    archive_add_math(&repo, &["--force"]);

    let v = gate(&repo);
    assert_passes(&v);
    let warnings = v["warnings"].as_array().unwrap();
    assert!(
        warnings
            .iter()
            .any(|w| w == "gap MATH-001 Adds two numbers"),
        "{v:#}"
    );
    assert!(v["changes"].get("MATH-001").is_none(), "{v:#}");
}

/// The change of GATE-286: two scenarios without an ID, one task, and neither function.
fn unidentified_on_main() -> Repo {
    open_on_main(
        NO_ADD,
        &format!("{ADDS_NO_ID}\n{SUBS_NO_ID}"),
        Some(ONE_UNNAMED),
    )
}

/// Give the scenarios of [`unidentified_on_main`] the IDs MATH-001 and MATH-002, and change its
/// task to `task`.
fn give_ids(repo: &Repo, task: &str) {
    repo.write(
        "openspec/changes/add-math/specs/math/spec.md",
        &format!(
            "## ADDED Requirements\n\n{}",
            requirement(&format!("{ADDS}\n{SUBS}"))
        ),
    );
    edit_task(repo, "add-math", "- [ ] 1.1 Add", task);
}

#[test]
fn gate_286_a_scenario_given_its_id_named_and_ticked_in_one_branch_must_be_proven() {
    let repo = unidentified_on_main();
    give_ids(&repo, "- [x] 1.1 Add (MATH-001, MATH-002)");
    repo.write("src/lib.rs", ADD_AND_SUB);
    repo.write("tests/math.rs", ADD_TEST);
    archive_add_math(&repo, &[]);

    let v = gate(&repo);
    assert_fails_with(&v, "untested MATH-002");
    assert_eq!(v["changes"]["MATH-001"], "added", "{v:#}");
}

#[test]
fn gate_287_giving_the_scenarios_of_an_open_change_their_ids_takes_nothing_on() {
    let repo = unidentified_on_main();
    give_ids(&repo, "- [ ] 1.1 Add (MATH-001, MATH-002)");
    repo.commit("chore: give the scenarios their IDs");

    let v = gate(&repo);
    assert_passes(&v);
    assert!(v["changes"].get("MATH-001").is_none(), "{v:#}");
    assert!(v["changes"].get("MATH-002").is_none(), "{v:#}");
}

/// Linked to the `[keep]` GATE-287: passes on the base code too, and guards "never waiting".
#[test]
fn gate_287_a_scenario_without_an_id_on_the_merge_base_is_never_waiting() {
    // The task on `main` already names the ID the scenario only gets on `feature`.
    let repo = open_on_main(ADD, ADDS_NO_ID, Some(ONE_TASK));
    repo.write(
        "openspec/changes/add-math/specs/math/spec.md",
        &format!("## ADDED Requirements\n\n{}", requirement(ADDS)),
    );
    repo.write("tests/math.rs", ADD_TEST);
    repo.commit("test: add");

    let v = gate(&repo);
    assert_passes(&v);
    assert_eq!(proven_red(&v, "MATH-001"), "green:linked", "{v:#}");
}

/// The branch of GATE-310 before its archive. In guided mode, `main` holds `add-math` and
/// `more-math`, which add the same scenario without an ID. `feature` gives them MATH-001 and
/// MATH-003, checks a task of `add-math` naming MATH-001, names MATH-003 in an unchecked task of
/// `more-math`, and adds `add` and a test of MATH-001.
fn twin_changes() -> Repo {
    let repo = guided_project(NO_ADD);
    for change in ["add-math", "more-math"] {
        write_change(&repo, change, "ADDED", ADDS_NO_ID, Some(ONE_UNNAMED));
    }
    repo.commit("spec: add-math and more-math");
    repo.branch("feature");

    write_change(&repo, "add-math", "ADDED", ADDS, None);
    edit_task(
        &repo,
        "add-math",
        "- [ ] 1.1 Add",
        "- [x] 1.1 Add (MATH-001)",
    );
    let copy = ADDS.replace("MATH-001", "MATH-003");
    write_change(&repo, "more-math", "ADDED", &copy, None);
    edit_task(
        &repo,
        "more-math",
        "- [ ] 1.1 Add",
        "- [ ] 1.1 Add (MATH-003)",
    );
    repo.write("src/lib.rs", ADD);
    repo.write("tests/math.rs", ADD_TEST);
    repo.commit("feat: add");
    repo
}

#[test]
fn gate_310_archiving_one_of_two_changes_with_the_same_scenario_takes_on_only_its_own() {
    let repo = twin_changes();
    archive_add_math(&repo, &[]);

    let v = gate(&repo);
    assert_passes(&v);
    assert_eq!(proven_red(&v, "MATH-001"), "red:compile", "{v:#}");
    let failures = v["failures"].as_array().unwrap();
    assert!(
        !failures
            .iter()
            .any(|f| f.as_str().unwrap().contains("MATH-003")),
        "{v:#}"
    );
}

#[test]
fn gate_311_each_of_two_changes_with_the_same_scenario_is_held_to_its_own_tick() {
    let repo = twin_changes();
    // Before `more-math` has a tick of its own, that of `add-math` must not take on MATH-003.
    let v = gate(&repo);
    let failures = v["failures"].as_array().unwrap();
    assert!(!failures.iter().any(|f| f == "untested MATH-003"), "{v:#}");

    check_task(&repo, "more-math");
    repo.commit("chore: close task 1.1 of more-math");

    let v = gate(&repo);
    assert_fails_with(&v, "untested MATH-003");
    let failures = v["failures"].as_array().unwrap();
    assert!(!failures.iter().any(|f| f == "untested MATH-001"), "{v:#}");
}

#[test]
fn gate_313_a_scenario_given_its_id_after_the_archive_is_still_taken_on() {
    let repo = open_on_main(NO_ADD, ADDS_NO_ID, Some(ONE_UNNAMED));
    check_task(&repo, "add-math");
    archive_add_math(&repo, &["--force"]);
    sj(&repo, &["ids", "--write"]).assert().success();
    repo.commit("chore: give the scenario its ID");

    // MATH-001 is in the specs only: the archived change's copy still has no ID.
    let specs = std::fs::read_to_string(repo.path().join(SPEC)).unwrap();
    assert!(specs.contains("MATH-001 Adds two numbers"), "{specs}");
    let archive = repo.path().join("openspec/changes/archive");
    let archived = std::fs::read_dir(&archive)
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path()
        .join("specs/math/spec.md");
    let archived = std::fs::read_to_string(archived).unwrap();
    assert!(!archived.contains("MATH-001"), "{archived}");

    let v = gate(&repo);
    assert_fails_with(&v, "untested MATH-001");
}

/// `sj` with `args` prints `untested MATH-001` and exits 1.
fn assert_reports_untested(repo: &Repo, args: &[&str]) {
    let out = sj(repo, args).output().unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stdout.lines().any(|l| l == "untested MATH-001"),
        "{stdout}{stderr}"
    );
    assert_eq!(out.status.code(), Some(1), "{stdout}{stderr}");
}

/// `sj verify` prints `verify: ok` and exits 0.
fn assert_verify_ok(repo: &Repo) {
    let (code, stdout) = run(repo, &["verify"]);
    assert!(stdout.lines().any(|l| l == "verify: ok"), "{stdout}");
    assert_eq!(code, Some(0), "{stdout}");
}

/// The branch of LOOP-278 and LOOP-281: `main` holds the open change `add-math` adding MATH-001,
/// with an unchecked task and no test; `feature` checks the task and archives the change.
fn archived_without_a_test() -> Repo {
    let repo = waiting(NO_ADD, ONE_TASK);
    check_task(&repo, "add-math");
    archive_add_math(&repo, &[]);
    repo
}

#[test]
fn loop_278_verify_reports_an_untested_scenario_of_a_change_the_branch_archived() {
    let repo = archived_without_a_test();

    assert_reports_untested(&repo, &["verify"]);
}

#[test]
fn loop_279_verify_asks_for_the_red_run_of_an_archived_changes_scenario() {
    let repo = task_named_after_the_code("- [x] 1.1 Add (MATH-001)");
    archive_add_math(&repo, &["--force"]);

    let (code, stdout) = run(&repo, &["verify"]);
    let lines: Vec<&str> = stdout.lines().collect();
    let at = lines
        .iter()
        .position(|l| *l == UNPROVEN)
        .unwrap_or_else(|| panic!("no unproven line in:\n{stdout}"));
    assert_eq!(lines.get(at + 1), Some(&FIX_TAKEN_ON), "{stdout}");
    assert_eq!(code, Some(1), "{stdout}");
}

// spec: LOOP-280
#[test]
fn loop_280_verify_passes_after_archiving_a_change_finished_on_the_merge_base() {
    let repo = open_on_main(ADD, ADDS, Some("# Tasks\n\n- [x] 1.1 Add\n"));
    archive_add_math(&repo, &["--force"]);

    assert_verify_ok(&repo);
}

#[test]
fn loop_281_verify_accepts_the_name_of_a_change_the_branch_archived() {
    let repo = archived_without_a_test();

    assert_reports_untested(&repo, &["verify", "add-math"]);
}

// spec: LOOP-282
#[test]
fn loop_282_a_change_archived_on_the_merge_base_is_not_a_change_to_verify() {
    let repo = guided_project(ADD);
    write_change(&repo, "add-math", "ADDED", ADDS, Some(ONE_TASK));
    repo.write("tests/math.rs", ADD_TEST);
    check_task(&repo, "add-math");
    repo.commit("feat: add");
    archive_add_math(&repo, &[]);
    repo.branch("feature");

    let out = sj(&repo, &["verify", "add-math"]).output().unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("no open change `add-math`"), "{stderr}");
    assert_eq!(out.status.code(), Some(2), "{stderr}");
}

// spec: LOOP-283
#[test]
fn loop_283_a_kept_scenario_of_an_archived_change_needs_no_red_run() {
    let kept = ADDS.replace("MATH-001", "MATH-001 [keep]");
    let repo = project(ADD);
    open_change(&repo, "add-math", "ADDED", &kept, ONE_TASK);
    repo.commit("spec: add-math");
    repo.branch("feature");
    repo.write("tests/math.rs", ADD_TEST);
    repo.commit("test: add");
    sj(&repo, &["test", "MATH-001"]).assert().success();
    let ledger = std::fs::read_to_string(repo.path().join(".specjutsu/ledger/runs.jsonl")).unwrap();
    assert!(ledger.contains("\"passed\""), "{ledger}");
    assert!(!ledger.contains("failed"), "{ledger}");
    check_task(&repo, "add-math");
    archive_add_math(&repo, &[]);

    assert_verify_ok(&repo);

    // The fixture reaches the keep rule: without `[keep]` this test would need a red run.
    let v = gate(&repo);
    assert_passes(&v);
    assert_eq!(v["changes"]["MATH-001"], "added", "{v:#}");
    assert_eq!(proven_red(&v, "MATH-001"), "green:keep", "{v:#}");
}

#[test]
fn loop_284_verify_checks_a_change_the_branch_created_and_archived() {
    let repo = guided_project(NO_ADD);
    repo.branch("feature");
    write_change(
        &repo,
        "add-math",
        "ADDED",
        ADDS,
        Some("# Tasks\n\n- [x] 1.1 Add (MATH-001)\n"),
    );
    repo.commit("spec: add-math");
    archive_add_math(&repo, &["--force"]);

    assert_reports_untested(&repo, &["verify"]);
}

#[test]
fn loop_285_verify_checks_a_scenario_given_its_id_after_the_archive() {
    let repo = open_on_main(NO_ADD, ADDS_NO_ID, Some(ONE_UNNAMED));
    check_task(&repo, "add-math");
    archive_add_math(&repo, &["--force"]);
    sj(&repo, &["ids", "--write"]).assert().success();
    repo.commit("chore: give the scenario its ID");
    let specs = std::fs::read_to_string(repo.path().join(SPEC)).unwrap();
    assert!(specs.contains("MATH-001 Adds two numbers"), "{specs}");

    assert_reports_untested(&repo, &["verify"]);
}
