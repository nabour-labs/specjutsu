//! GATE-194..197, LOOP-230 (specjutsu/changes/report-unarchived-change): `sj gate --base` reports a
//! change the branch finished but did not archive, and still records its proof when that is its
//! only failure.

use crate::approved;
use crate::support;

use std::path::Path;

use assert_cmd::Command;
use support::Repo;

const PACKAGE: &str = "[[package]]\npath = \".\"\nsources = [\"src/**\"]\n\n\
                       [[package.suite]]\nrunner = \"cargo\"\ntests = [\"tests/**/*.rs\"]\n";

const FIX: &str = "        fix: once the final review approves, run sj spec archive add-login";

const LOGIN_OLD: &str = "pub fn login() -> u16 {\n    0\n}\n";
const LOGIN_NEW: &str = "pub fn login() -> u16 {\n    200\n}\n";

fn sj(root: &Path, args: &[&str]) -> Command {
    let mut c = Command::cargo_bin("sj").unwrap();
    c.args(args).arg("--root").arg(root);
    c.env("SJ_TODAY", "2026-12-19");
    c
}

struct Out {
    code: Option<i32>,
    stdout: String,
    /// stdout then stderr.
    all: String,
}

fn run(root: &Path, args: &[&str]) -> Out {
    let out = sj(root, args).output().unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    let all = format!("{stdout}{}", String::from_utf8_lossy(&out.stderr));
    Out {
        code: out.status.code(),
        stdout,
        all,
    }
}

fn gate(root: &Path) -> Out {
    run(root, &["gate", "--base", "main"])
}

impl Out {
    /// The `fail` lines of the report that are not about `unarchived`: every other rule passing
    /// means there are none.
    fn other_failures(&self) -> Vec<&str> {
        self.stdout
            .lines()
            .filter(|l| l.starts_with("fail") && !l.contains("unarchived"))
            .collect()
    }

    /// Asserts `line` is printed with `FIX` as the very next line.
    fn assert_line_then_fix(&self, line: &str) {
        let lines: Vec<&str> = self.stdout.lines().collect();
        let i = lines
            .iter()
            .position(|l| *l == line)
            .unwrap_or_else(|| panic!("no `{line}` line in:\n{}", self.all));
        assert_eq!(lines.get(i + 1).copied(), Some(FIX), "{}", self.all);
    }
}

/// A change to write: its scenarios (ID, capability), and its `tasks.md` if it has one.
struct Change<'a> {
    name: &'a str,
    scenarios: &'a [&'a str],
    tasks: Option<&'a str>,
    bug: bool,
}

fn write_change(repo: &Repo, c: &Change) {
    let dir = format!("openspec/changes/{}", c.name);
    let kind = if c.bug { "Kind: bug\n\n" } else { "" };
    repo.write(
        &format!("{dir}/proposal.md"),
        &format!(
            "## Why\n\nReason for {}.\n\n{kind}## What Changes\n\n- Something.\n",
            c.name
        ),
    );
    let mut delta = String::from(
        "## ADDED Requirements\n\n### Requirement: Login\nThe system SHALL log users in.\n\n",
    );
    for id in c.scenarios {
        delta.push_str(&format!(
            "#### Scenario: {id} Scenario {id}\n- **WHEN** the user logs in\n- **THEN** the status is 200\n\n"
        ));
    }
    repo.write(&format!("{dir}/specs/{}/spec.md", c.name), &delta);
    if let Some(tasks) = c.tasks {
        repo.write(&format!("{dir}/tasks.md"), tasks);
    }
}

/// The tests for `ids`, each asserting `demo::login()` is 200.
fn tests_for(ids: &[&str]) -> String {
    ids.iter()
        .map(|id| {
            format!(
                "#[test]\nfn {}_logs_in() {{\n    assert_eq!(demo::login(), 200);\n}}\n\n",
                id.to_lowercase().replace('-', "_")
            )
        })
        .collect()
}

/// `main` in `mode` (with `gate_table`, such as `[gate]` lines, after the mode) whose `login`
/// returns 0.
fn main_repo(mode: &str, gate_table: &str, lib: &str) -> Repo {
    let repo = Repo::with_lib(lib);
    repo.write(".gitignore", "target/\nCargo.lock\n.specjutsu/\n");
    repo.write(
        "specjutsu.toml",
        &format!("schema = 1\nmode = \"{mode}\"\n\n{gate_table}{PACKAGE}"),
    );
    repo.commit("config");
    repo
}

/// `main_repo`, then a `feature` branch that adds `changes` (approved) with tests that fail on
/// `main` and the code that makes them pass.
fn feature(mode: &str, gate_table: &str, changes: &[Change]) -> Repo {
    let repo = main_repo(mode, gate_table, LOGIN_OLD);
    repo.branch("feature");
    let mut ids: Vec<&str> = Vec::new();
    for c in changes {
        write_change(&repo, c);
        sj(repo.path(), &["spec", "approve", c.name])
            .assert()
            .success();
        ids.extend(c.scenarios);
    }
    repo.commit("spec: changes");
    repo.write("tests/login.rs", &tests_for(&ids));
    repo.write("src/lib.rs", LOGIN_NEW);
    repo.commit("feat: login");
    repo
}

const TWO_OF_TWO: &str =
    "# Tasks\n\n- [x] 1.1 Redirect (AUTH-005)\n- [x] 1.2 Callback (AUTH-006)\n";

/// The branch of GATE-194: `add-login` added with 2 of 2 tasks checked.
fn finished_login(mode: &str, gate_table: &str) -> Repo {
    feature(
        mode,
        gate_table,
        &[Change {
            name: "add-login",
            scenarios: &["AUTH-005", "AUTH-006"],
            tasks: Some(TWO_OF_TWO),
            bug: false,
        }],
    )
}

const UNARCHIVED: &str = "unarchived add-login (2/2 tasks done)";

#[test]
fn gate_194_a_finished_change_left_open_fails_the_gate() {
    let fail_line = format!("fail    {UNARCHIVED}");
    for mode in ["guided", "strict"] {
        let repo = finished_login(mode, "");
        let out = gate(repo.path());
        assert!(
            out.other_failures().is_empty(),
            "{mode}: another rule fails:\n{}",
            out.all
        );
        out.assert_line_then_fix(&fail_line);
        assert_eq!(out.code, Some(1), "{mode}: {}", out.all);

        sj(repo.path(), &["spec", "archive", "add-login"])
            .assert()
            .success();
        repo.commit("spec: archive add-login");
        let out = gate(repo.path());
        assert!(
            !out.all.lines().any(|l| l.contains("unarchived")),
            "{mode}: mentions `unarchived` once archived:\n{}",
            out.all
        );
        assert_eq!(out.code, Some(0), "{mode}: {}", out.all);
    }
}

#[test]
fn gate_195_advisory_mode_and_the_setting_make_it_a_warning() {
    let warn_line = format!("warn    {UNARCHIVED}");
    for (mode, gate_table) in [
        ("advisory", ""),
        ("strict", "[gate]\nunarchived = \"warn\"\n\n"),
    ] {
        let repo = finished_login(mode, gate_table);
        let out = gate(repo.path());
        assert!(
            out.other_failures().is_empty(),
            "{mode}: another rule fails:\n{}",
            out.all
        );
        out.assert_line_then_fix(&warn_line);
        assert_eq!(out.code, Some(0), "{mode}: {}", out.all);
    }
}

#[test]
fn gate_196_only_the_branch_that_finishes_a_change_is_told_to_archive_it() {
    // `main` holds `old-search` with 2 of 2 checked and `add-login` with 1 of 2, tests passing.
    let repo = main_repo("guided", "", LOGIN_NEW);
    write_change(
        &repo,
        &Change {
            name: "old-search",
            scenarios: &["SRCH-001", "SRCH-002"],
            tasks: Some("# Tasks\n\n- [x] 1.1 Index (SRCH-001)\n- [x] 1.2 Query (SRCH-002)\n"),
            bug: false,
        },
    );
    write_change(
        &repo,
        &Change {
            name: "add-login",
            scenarios: &["AUTH-005", "AUTH-006"],
            tasks: Some(
                "# Tasks\n\n- [x] 1.1 Redirect (AUTH-005)\n- [ ] 1.2 Callback (AUTH-006)\n",
            ),
            bug: false,
        },
    );
    // AUTH-006 counts as waiting because its task is unchecked, though its code is already on
    // `main`, so `[keep]` lets its test pass on base.
    let delta = "openspec/changes/add-login/specs/add-login/spec.md";
    let text = std::fs::read_to_string(repo.path().join(delta)).unwrap();
    assert!(text.contains("AUTH-006 Scenario"), "{text}");
    repo.write(
        delta,
        &text.replace("AUTH-006 Scenario", "AUTH-006 [keep] Scenario"),
    );
    for name in ["old-search", "add-login"] {
        sj(repo.path(), &["spec", "approve", name])
            .assert()
            .success();
    }
    repo.write(
        "tests/login.rs",
        &tests_for(&["AUTH-005", "AUTH-006", "SRCH-001", "SRCH-002"]),
    );
    repo.commit("spec: old-search finished, add-login half done");

    // `feature` checks the last task of `add-login`.
    repo.branch("feature");
    repo.write("openspec/changes/add-login/tasks.md", TWO_OF_TWO);
    repo.commit("chore: close task 1.2");

    let out = gate(repo.path());
    assert!(
        out.other_failures().is_empty(),
        "another rule fails:\n{}",
        out.all
    );
    assert!(
        out.stdout
            .lines()
            .any(|l| l == format!("fail    {UNARCHIVED}")),
        "no `fail    {UNARCHIVED}` line in:\n{}",
        out.all
    );
    assert!(
        !out.all.lines().any(|l| l.contains("old-search")),
        "a line names old-search:\n{}",
        out.all
    );
    assert_eq!(out.code, Some(1), "{}", out.all);
}

#[test]
fn gate_197_a_change_with_an_open_task_or_no_tasks_is_not_finished() {
    const LINE: &str = "fail    unarchived fix-rounding (1/1 tasks done)";
    let repo = feature(
        "guided",
        "",
        &[
            Change {
                name: "add-login",
                scenarios: &["AUTH-005", "AUTH-006"],
                tasks: Some(
                    "# Tasks\n\n- [x] 1.1 Redirect (AUTH-005)\n- [ ] 1.2 Callback (AUTH-006)\n",
                ),
                bug: false,
            },
            Change {
                name: "add-logout",
                scenarios: &["AUTH-007"],
                tasks: None,
                bug: false,
            },
            Change {
                name: "fix-rounding",
                scenarios: &["AUTH-008"],
                tasks: Some("# Tasks\n\n- [x] 1.1 Round half up (AUTH-008)\n"),
                bug: true,
            },
        ],
    );
    assert!(!repo
        .path()
        .join("openspec/changes/add-logout/tasks.md")
        .exists());

    let out = gate(repo.path());
    assert!(
        out.other_failures().is_empty(),
        "another rule fails:\n{}",
        out.all
    );
    let lines: Vec<&str> = out
        .all
        .lines()
        .filter(|l| l.contains("unarchived"))
        .collect();
    assert_eq!(lines, [LINE], "{}", out.all);
}

#[test]
fn loop_230_a_gate_that_fails_only_on_unarchived_still_records_its_proof() {
    fn auth(body: &str) -> String {
        format!("pub fn refresh(ttl: i32) -> bool {{ {body} }}\n")
    }
    // `main`, strict, with `src/auth.rs`.
    let repo = Repo::with_lib("pub mod auth;\n");
    repo.write(".gitignore", "target/\nCargo.lock\n.specjutsu/ledger/\n");
    repo.write(
        "specjutsu.toml",
        &format!("schema = 1\nmode = \"strict\"\n\n{PACKAGE}"),
    );
    repo.write("src/auth.rs", &auth("let _ = ttl; true"));
    repo.commit("chore: auth");

    // The branch adds `add-login` with its only task checked, and AUTH-006's test.
    repo.branch("feature");
    write_change(
        &repo,
        &Change {
            name: "add-login",
            scenarios: &["AUTH-006"],
            tasks: Some("# Tasks\n\n- [x] 1.1 Reject expired tokens (AUTH-006)\n"),
            bug: false,
        },
    );
    approved::approve(repo.path(), "add-login");
    repo.write(
        "tests/auth.rs",
        "#[test]\nfn auth_006_rejects_expired() {\n    assert!(!demo::auth::refresh(0));\n}\n",
    );
    repo.commit("test(AUTH-006): red");

    // AUTH-006 is red only after a first edit of `src/auth.rs`.
    repo.write("src/auth.rs", &auth("ttl >= 0"));
    sj(repo.path(), &["test", "AUTH-006"]).assert().code(1);
    repo.write("src/auth.rs", &auth("ttl > 0"));
    sj(repo.path(), &["test", "AUTH-006"]).assert().success();
    repo.commit("feat(AUTH-006): green");

    let out = gate(repo.path());
    assert!(
        out.other_failures().is_empty(),
        "another rule fails:\n{}",
        out.all
    );
    let fails: Vec<&str> = out
        .stdout
        .lines()
        .filter(|l| l.starts_with("fail"))
        .collect();
    assert_eq!(
        fails,
        ["fail    unarchived add-login (1/1 tasks done)"],
        "{}",
        out.all
    );
    assert_eq!(out.code, Some(1), "{}", out.all);

    let out = run(repo.path(), &["verify", "add-login"]);
    assert!(
        !out.stdout.lines().any(|l| l.starts_with("unproven")),
        "unproven line in:\n{}",
        out.all
    );
    assert_eq!(out.stdout.lines().last(), Some("verify: ok"), "{}", out.all);
    assert_eq!(out.code, Some(0), "{}", out.all);
}
