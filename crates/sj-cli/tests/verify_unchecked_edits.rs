//! LOOP-073, LOOP-074 (specjutsu/changes/edit-hook-silence-notice): `sj verify` notices source
//! files the edit hook never checked, without counting them as problems.

#[path = "../../sj-core/tests/support/mod.rs"]
mod support;

use std::path::Path;

use assert_cmd::Command;
use support::Repo;

const SETTINGS: &str = r#"{
  "hooks": {
    "PreToolUse": [
      {
        "matcher": "Edit|Write",
        "hooks": [{ "type": "command", "command": "sj hook claude pre-edit" }]
      }
    ]
  }
}
"#;

fn sj(root: &Path, args: &[&str]) -> Command {
    let mut c = Command::cargo_bin("sj").unwrap();
    c.args(args).arg("--root").arg(root);
    c
}

/// A repo on `main` with the Claude pre-edit hook installed and `on_main` written, then a
/// `feature` branch whose one scenario is proven red then green, its source change being
/// `sources`.
fn repo(on_main: &[&str], sources: &[&str]) -> Repo {
    let repo = Repo::with_lib("");
    repo.write(".gitignore", "target/\nCargo.lock\n.specjutsu/\n");
    repo.write(".claude/settings.json", SETTINGS);
    for s in on_main {
        repo.write(s, "pub fn f() {}\n");
    }
    repo.commit("install the claude hook");
    repo.branch("feature");
    repo.add_change("add-auth", &[("MATH-001", "Sign in")]);
    repo.write(
        "openspec/changes/add-auth/tasks.md",
        "- [ ] 1.1 Sign in (MATH-001)\n",
    );
    repo.write(
        "tests/auth.rs",
        "#[test]\nfn math_001_sign_in() { panic!(\"red\"); }\n",
    );
    repo.commit("red");
    sj(repo.path(), &["test"]).assert().code(1);
    repo.write("tests/auth.rs", "#[test]\nfn math_001_sign_in() {}\n");
    for s in sources {
        repo.write(s, "pub fn f() {}\n");
    }
    repo.commit("green");
    sj(repo.path(), &["test"]).assert().success();
    repo
}

fn verify(repo: &Repo) -> String {
    let out = sj(repo.path(), &["verify"]).assert().success();
    String::from_utf8(out.get_output().stdout.clone()).unwrap()
}

#[test]
fn loop_073_verify_notices_a_source_file_the_hook_never_checked_and_still_passes() {
    let repo = repo(&[], &["src/auth.rs", "src/token.rs"]);
    repo.write(".git/specjutsu/edits", "src/auth.rs\n");

    let out = verify(&repo);
    assert!(
        out.ends_with(
            "notice  src/token.rs changed without the edit hook; start the agent in this \
             repository so its hook runs\nverify: ok\n"
        ),
        "{out}"
    );
    assert!(!out.contains("src/auth.rs"), "{out}");
}

#[test]
fn loop_074_verify_says_when_the_edit_hook_has_never_run() {
    let repo = repo(&[], &["src/auth.rs"]);

    let out = verify(&repo);
    let notices: Vec<&str> = out.lines().filter(|l| l.starts_with("notice")).collect();
    assert_eq!(
        notices,
        [
            "notice  the edit hook has never run in this work tree; start the agent in this \
          repository so its hook runs"
        ],
        "{out}"
    );
}

#[test]
fn loop_078_a_deleted_source_file_is_not_reported() {
    let repo = repo(&["src/old.rs"], &["src/auth.rs"]);
    std::fs::remove_file(repo.path().join("src/old.rs")).unwrap();
    repo.commit("drop old");
    repo.write(".git/specjutsu/edits", "src/auth.rs\n");

    let out = verify(&repo);
    assert!(!out.lines().any(|l| l.starts_with("notice")), "{out}");
    assert!(out.ends_with("verify: ok\n"), "{out}");
}
