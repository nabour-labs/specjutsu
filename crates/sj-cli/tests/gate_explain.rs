//! GATE-090..092, CI-015, CI-016, CI-018 and LOOP-073 from
//! specjutsu/changes/explain-gate-failures: a failed gate says how to fix it.

#[path = "../../sj-core/tests/support/mod.rs"]
mod support;

use std::path::Path;

use assert_cmd::Command;
use predicates::prelude::*;
use support::Repo;

const KINDS: &str = "kinds: refactor, docs, config, chore, spike";
const TRAILER: &str = "Specjutsu-Exempt: <kind> — <why>";

fn sj(dir: &Path) -> Command {
    let mut c = Command::cargo_bin("sj").unwrap();
    c.current_dir(dir);
    c
}

/// A branch that edits `src/lib.rs` with no scenario and no exemption.
fn unspecified_repo() -> Repo {
    let repo = Repo::with_lib("");
    repo.branch("feature");
    repo.write("src/lib.rs", "pub fn sneaky() {}\n");
    repo.commit("no spec");
    repo
}

fn stdout(c: &mut Command) -> String {
    String::from_utf8(c.output().unwrap().stdout).unwrap()
}

/// The line after the first line equal to `line`.
fn line_after<'a>(text: &'a str, line: &str) -> &'a str {
    let mut lines = text.lines();
    lines
        .by_ref()
        .find(|l| *l == line)
        .unwrap_or_else(|| panic!("no line {line:?} in:\n{text}"));
    lines.next().unwrap_or_default()
}

#[test]
fn gate_090_an_unspecified_change_shows_how_to_exempt_it() {
    let repo = unspecified_repo();
    let out = stdout(sj(repo.path()).args(["gate", "--base", "main"]));
    let fix = line_after(&out, "fail    unspecified change: src/lib.rs");
    assert!(fix.starts_with("        fix: "), "{out}");
    assert!(fix.contains(TRAILER), "{fix}");
    assert!(fix.contains(KINDS), "{fix}");
}

#[test]
fn gate_091_an_unknown_exemption_kind_lists_the_valid_kinds() {
    let repo = Repo::with_lib("");
    repo.branch("feature");
    repo.write("src/lib.rs", "pub fn sneaky() {}\n");
    repo.commit("hurry\n\nSpecjutsu-Exempt: hotfix — urgent");
    sj(repo.path())
        .args(["gate", "--base", "main"])
        .assert()
        .code(1)
        .stdout(predicate::str::contains(
            "fail    unknown exemption `hotfix` (kinds: refactor, docs, config, chore, spike)\n",
        ));
}

#[test]
fn gate_092_the_gates_help_lists_the_exemption_kinds() {
    let out = stdout(Command::cargo_bin("sj").unwrap().args(["gate", "--help"]));
    for kind in ["refactor", "docs", "config", "chore", "spike"] {
        assert!(out.contains(kind), "{kind} missing:\n{out}");
    }
    assert!(out.contains("Specjutsu-Exempt: <kind> — <reason>"), "{out}");
}

#[test]
fn loop_073_verify_shows_the_exemption_hint() {
    let repo = unspecified_repo();
    let out = stdout(sj(repo.path()).arg("verify"));
    let fix = line_after(&out, "unspecified change: src/lib.rs");
    assert!(fix.starts_with("        fix: "), "{out}");
    assert!(fix.contains(TRAILER), "{fix}");
    assert!(fix.contains(KINDS), "{fix}");
}

#[test]
fn ci_015_the_gate_writes_one_error_annotation_per_failure() {
    let repo = unspecified_repo();
    let notes = repo.path().join("notes.txt");
    sj(repo.path())
        .args(["gate", "--base", "main", "--annotations"])
        .arg(&notes)
        .assert()
        .code(1);
    let text = std::fs::read_to_string(&notes).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 1, "{text}");
    assert!(
        lines[0]
            .starts_with("::error title=specjutsu gate::unspecified change: src/lib.rs%0Afix: "),
        "{text}"
    );
    assert!(lines[0].contains("Specjutsu-Exempt"), "{text}");
}

#[test]
fn ci_015_a_passing_gate_writes_no_annotations() {
    let repo = Repo::with_lib("");
    repo.branch("feature");
    repo.write("README.md", "docs\n");
    repo.commit("docs");
    let notes = repo.path().join("notes.txt");
    sj(repo.path())
        .args(["gate", "--base", "main", "--annotations"])
        .arg(&notes)
        .assert()
        .success();
    assert_eq!(std::fs::read_to_string(&notes).unwrap(), "");
}

fn git(dir: &Path, args: &[&str]) {
    let out = std::process::Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .env("GIT_AUTHOR_NAME", "t")
        .env("GIT_AUTHOR_EMAIL", "t@example.com")
        .env("GIT_COMMITTER_NAME", "t")
        .env("GIT_COMMITTER_EMAIL", "t@example.com")
        .output()
        .unwrap();
    assert!(out.status.success(), "git {args:?}");
}

#[test]
fn ci_016_the_audit_writes_one_error_annotation_per_failure() {
    let dir = tempfile::tempdir().unwrap();
    let repo = dir.path();
    let test = "it(\"checkout\", () => {\n  expect(pay()).toBe(true)\n})\n";
    std::fs::create_dir_all(repo.join("src")).unwrap();
    std::fs::write(repo.join("src/cart.test.ts"), test).unwrap();
    git(repo, &["init", "-q", "-b", "main"]);
    git(repo, &["add", "-A"]);
    git(repo, &["commit", "-qm", "init"]);
    git(repo, &["checkout", "-qb", "feature"]);
    std::fs::write(
        repo.join("src/cart.test.ts"),
        test.replacen("it(", "it.only(", 1),
    )
    .unwrap();
    git(repo, &["commit", "-qam", "focus"]);
    let notes = dir.path().join("notes.txt");
    sj(repo)
        .args(["audit", "--base", "main", "--annotations"])
        .arg(&notes)
        .assert()
        .code(1);
    let text = std::fs::read_to_string(&notes).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 1, "{text}");
    assert!(
        lines[0].starts_with("::error title=specjutsu audit::"),
        "{text}"
    );
    assert!(lines[0].contains("focused-test"), "{text}");
    assert!(lines[0].contains("remove .only"), "{text}");
}

#[test]
fn ci_018_other_problems_in_the_comment_show_their_fix() {
    let repo = unspecified_repo();
    let out = stdout(sj(repo.path()).args(["gate", "--base", "main", "--format", "markdown"]));
    let section = out
        .split("**Other problems**")
        .nth(1)
        .unwrap_or_else(|| panic!("no Other problems:\n{out}"));
    let mut lines = section
        .lines()
        .skip_while(|l| !l.contains("unspecified change: src/lib.rs"));
    let item = lines.next().unwrap_or_default();
    let next = lines.next().unwrap_or_default();
    assert!(
        item.contains("Specjutsu-Exempt") || next.contains("Specjutsu-Exempt"),
        "{out}"
    );
}
