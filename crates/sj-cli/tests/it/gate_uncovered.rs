//! GATE-265..267, GATE-270 (specjutsu/changes/adoption-fixes): `sj gate --base` reports a scenario
//! of an open change that no task names, though the branch doesn't touch the change.

use crate::support;

use std::path::Path;

use assert_cmd::Command;
use support::Repo;

const PACKAGE: &str = "[[package]]\npath = \".\"\nsources = [\"src/**\"]\n\n\
                       [[package.suite]]\nrunner = \"cargo\"\ntests = [\"tests/**/*.rs\"]\n";

const ONE_NAMED: &str = "- [ ] 1.1 Sign in (AUTH-001)\n";

fn sj(root: &Path, args: &[&str]) -> Command {
    let mut c = Command::cargo_bin("sj").unwrap();
    c.args(args).arg("--root").arg(root);
    c.env("SJ_TODAY", "2026-12-30");
    for name in ["CI", "GITHUB_ACTIONS", "GIT_DIR", "GIT_WORK_TREE"] {
        c.env_remove(name);
    }
    c
}

struct Out {
    code: Option<i32>,
    stdout: String,
    /// stdout then stderr.
    all: String,
}

fn gate(root: &Path) -> Out {
    let out = sj(root, &["gate", "--base", "main"]).output().unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    let all = format!("{stdout}{}", String::from_utf8_lossy(&out.stderr));
    Out {
        code: out.status.code(),
        stdout,
        all,
    }
}

impl Out {
    /// The `fail` lines of the report that are not about `uncovered`: every other rule passing
    /// means there are none.
    fn other_failures(&self) -> Vec<&str> {
        self.stdout
            .lines()
            .filter(|l| l.starts_with("fail") && !l.contains("uncovered"))
            .collect()
    }

    /// Every line of the output containing `uncovered`, sorted.
    fn uncovered_lines(&self) -> Vec<&str> {
        let mut lines: Vec<&str> = self
            .all
            .lines()
            .filter(|l| l.contains("uncovered"))
            .collect();
        lines.sort_unstable();
        lines
    }

    fn has_line(&self, line: &str) -> bool {
        self.stdout.lines().any(|l| l == line)
    }

    /// Asserts `line` is printed with the fix line for `id` in `change` as the very next line.
    fn assert_line_then_fix(&self, line: &str, id: &str, change: &str) {
        let fix =
            format!("        fix: name {id} in a task of specjutsu/changes/{change}/tasks.md");
        let lines: Vec<&str> = self.stdout.lines().collect();
        let i = lines
            .iter()
            .position(|l| *l == line)
            .unwrap_or_else(|| panic!("no `{line}` line in:\n{}", self.all));
        assert_eq!(
            lines.get(i + 1).copied(),
            Some(fix.as_str()),
            "{}",
            self.all
        );
    }
}

/// An open change under `specjutsu/changes/` whose delta adds `ids`, with `tasks.md` if given.
fn write_change(repo: &Repo, name: &str, ids: &[&str], tasks: Option<&str>) {
    let dir = format!("specjutsu/changes/{name}");
    repo.write(
        &format!("{dir}/proposal.md"),
        &format!("## Why\n\nReason for {name}.\n\n## What Changes\n\n- Something.\n"),
    );
    let mut delta = format!(
        "## ADDED Requirements\n\n### Requirement: {name}\nThe system SHALL support {name}.\n\n"
    );
    for id in ids {
        delta.push_str(&format!(
            "#### Scenario: {id} Scenario {id}\n- **WHEN** the user acts\n- **THEN** the status is 200\n\n"
        ));
    }
    repo.write(&format!("{dir}/specs/{name}/spec.md"), &delta);
    if let Some(tasks) = tasks {
        repo.write(&format!("{dir}/tasks.md"), tasks);
    }
}

/// `main` with the config for `mode` (with `gate_table`, such as `[gate]` lines), not yet
/// committed.
fn main_repo(mode: &str, gate_table: &str) -> Repo {
    let repo = Repo::with_lib("");
    repo.write(".gitignore", "target/\nCargo.lock\n.specjutsu/\n");
    repo.write(
        "specjutsu.toml",
        &format!(
            "schema = 1\nspec_root = \"specjutsu\"\nmode = \"{mode}\"\n\n{gate_table}{PACKAGE}"
        ),
    );
    repo
}

/// Commits `main` as it is, then a `feature` branch that changes only `README.md`.
fn feature(repo: &Repo) {
    repo.commit("spec: open changes");
    repo.branch("feature");
    repo.write("README.md", "# Demo\n");
    repo.commit("docs: readme");
}

/// The branch of GATE-265.
fn login_branch(mode: &str, gate_table: &str) -> Repo {
    let repo = main_repo(mode, gate_table);
    write_change(
        &repo,
        "add-login",
        &["AUTH-001", "AUTH-002"],
        Some(ONE_NAMED),
    );
    feature(&repo);
    repo
}

#[test]
fn gate_265_an_unnamed_scenario_of_a_change_on_main_fails_the_gate() {
    let repo = login_branch("guided", "");

    let out = gate(repo.path());
    assert!(
        out.other_failures().is_empty(),
        "another rule fails:\n{}",
        out.all
    );
    out.assert_line_then_fix(
        "fail    uncovered AUTH-002 (add-login)",
        "AUTH-002",
        "add-login",
    );
    assert!(
        !out.all.contains("uncovered AUTH-001"),
        "AUTH-001 is named by task 1.1:\n{}",
        out.all
    );
    assert_eq!(out.code, Some(1), "{}", out.all);

    repo.write(
        "specjutsu/changes/add-login/tasks.md",
        "- [ ] 1.1 Sign in (AUTH-001, AUTH-002)\n",
    );
    repo.commit("spec: name AUTH-002");
    let out = gate(repo.path());
    assert!(
        out.uncovered_lines().is_empty(),
        "mentions `uncovered` once both are named:\n{}",
        out.all
    );
    assert_eq!(out.code, Some(0), "{}", out.all);
}

#[test]
fn gate_266_advisory_mode_and_the_setting_make_uncovered_a_warning() {
    for (mode, gate_table) in [
        ("advisory", ""),
        ("guided", "[gate]\nuncovered = \"warn\"\n\n"),
    ] {
        let repo = login_branch(mode, gate_table);
        let out = gate(repo.path());
        assert!(
            out.other_failures().is_empty(),
            "{mode}: another rule fails:\n{}",
            out.all
        );
        out.assert_line_then_fix(
            "warn    uncovered AUTH-002 (add-login)",
            "AUTH-002",
            "add-login",
        );
        assert_eq!(out.code, Some(0), "{mode}: {}", out.all);
    }
}

#[test]
fn gate_267_only_a_change_with_a_task_is_reported_each_on_its_own_line() {
    const LOGIN: &str = "fail    uncovered AUTH-002 (add-login)";
    const RESET: &str = "fail    uncovered AUTH-004 (add-reset)";
    let repo = main_repo("guided", "");
    write_change(
        &repo,
        "add-login",
        &["AUTH-001", "AUTH-002"],
        Some(ONE_NAMED),
    );
    write_change(&repo, "add-logout", &["AUTH-003"], None);
    write_change(
        &repo,
        "add-search",
        &["SEARCH-001"],
        Some("# Tasks\n\nStill to be planned.\n"),
    );
    write_change(
        &repo,
        "add-reset",
        &["AUTH-004"],
        Some("- [ ] 1.1 Reset (no-scenario: later)\n"),
    );
    feature(&repo);

    let out = gate(repo.path());
    assert!(
        out.other_failures().is_empty(),
        "another rule fails:\n{}",
        out.all
    );
    assert_eq!(out.uncovered_lines(), [LOGIN, RESET], "{}", out.all);
    out.assert_line_then_fix(LOGIN, "AUTH-002", "add-login");
    out.assert_line_then_fix(RESET, "AUTH-004", "add-reset");
    assert_eq!(out.code, Some(1), "{}", out.all);
}

#[test]
fn gate_270_legacy_tasks_and_a_trace_baseline_do_not_excuse_an_uncovered_scenario() {
    let repo = main_repo("guided", "");
    write_change(
        &repo,
        "001-history",
        &["HISTORY-001"],
        Some("- [ ] T001 Ship it\n"),
    );
    repo.write(
        "specjutsu/changes/001-history/legacy-tasks.txt",
        "T001 Ship it\n",
    );
    sj(repo.path(), &["trace", "--write-baseline"])
        .assert()
        .success();
    let baseline = std::fs::read_to_string(repo.path().join("specjutsu/trace-baseline.txt"))
        .expect("`sj trace --write-baseline` writes the baseline");
    assert!(
        baseline.lines().any(|l| l == "gap HISTORY-001"),
        "{baseline}"
    );
    feature(&repo);

    let out = gate(repo.path());
    assert!(
        out.other_failures().is_empty(),
        "another rule fails:\n{}",
        out.all
    );
    assert!(
        out.has_line("fail    uncovered HISTORY-001 (001-history)"),
        "no `fail    uncovered HISTORY-001 (001-history)` line in:\n{}",
        out.all
    );
    assert_eq!(out.code, Some(1), "{}", out.all);
}
