//! `sj doctor` reports each installed agent's enforcement level
//! (specjutsu/changes/more-adapters).

use std::path::Path;

use assert_cmd::Command;
use predicates::prelude::*;

fn sj(root: &Path) -> Command {
    let mut c = Command::cargo_bin("sj").unwrap();
    c.current_dir(root).env_remove("CLAUDE_PROJECT_DIR");
    c
}

#[test]
fn adapt_020_doctor_shows_how_strongly_each_agent_is_held() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    std::fs::write(
        root.join("specjutsu.toml"),
        "schema = 1\nmode = \"guided\"\n",
    )
    .unwrap();

    sj(root)
        .args(["init", "--agents", "claude,cursor,agents-md"])
        .assert()
        .success();
    sj(root)
        .arg("doctor")
        .assert()
        .stdout(predicate::str::contains("claude: hook\n"))
        .stdout(predicate::str::contains("cursor: hook\n"))
        .stdout(predicate::str::contains("agents-md: instructions\n"));

    // The Cursor hook entry is deleted by hand.
    std::fs::write(
        root.join(".cursor/hooks.json"),
        "{\n  \"version\": 1,\n  \"hooks\": {}\n}\n",
    )
    .unwrap();
    sj(root)
        .arg("doctor")
        .assert()
        .stdout(predicate::str::contains("claude: hook\n"))
        .stdout(predicate::str::contains("cursor: hook missing\n"))
        .stdout(predicate::str::contains("agents-md: instructions\n"));
}

#[test]
fn adapt_050_doctor_names_the_command_that_removes_an_adapter() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    std::fs::write(
        root.join("specjutsu.toml"),
        "schema = 1\nmode = \"guided\"\n",
    )
    .unwrap();
    std::fs::create_dir_all(root.join("specjutsu/specs")).unwrap();
    std::fs::create_dir_all(root.join("specjutsu/changes")).unwrap();
    sj(root)
        .args(["init", "--agents", "claude,antigravity"])
        .assert()
        .success();

    let out = sj(root).arg("doctor").assert().code(0).get_output().clone();
    let stdout = String::from_utf8(out.stdout).unwrap();
    let lines: Vec<&str> = stdout.lines().collect();
    let at = |want: &str| {
        lines
            .iter()
            .position(|l| *l == want)
            .unwrap_or_else(|| panic!("no line {want:?} in:\n{stdout}"))
    };
    let claude = at("claude: hook");
    let antigravity = at("antigravity: hook");
    let hint = at("hint    remove an adapter with sj init --remove-agents <agent>");
    assert!(claude < antigravity && antigravity < hint, "{stdout}");
    assert_eq!(
        lines.iter().filter(|l| l.starts_with("hint")).count(),
        1,
        "{stdout}"
    );
}

#[test]
fn adapt_051_no_hint_without_an_adapter() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    std::fs::write(
        root.join("specjutsu.toml"),
        "schema = 1\nmode = \"guided\"\n",
    )
    .unwrap();

    let out = sj(root).arg("doctor").output().unwrap();
    let stdout = String::from_utf8(out.stdout).unwrap();
    assert!(!stdout.lines().any(|l| l.starts_with("hint")), "{stdout}");
}
