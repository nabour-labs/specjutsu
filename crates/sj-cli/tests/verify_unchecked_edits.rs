//! LOOP-073, LOOP-074, LOOP-075, LOOP-076, LOOP-077, LOOP-078 (specjutsu/changes/edit-hook-silence-notice):
//! `sj verify`, `sj status` and `sj next` notice source files the edit hook never checked,
//! without counting them as problems.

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
    project("", on_main, sources)
}

/// [`repo`] with the project in the folder `dir` (empty, or ending in `/`) of the repository.
fn project(dir: &str, on_main: &[&str], sources: &[&str]) -> Repo {
    project_with(dir, (".claude/settings.json", SETTINGS), on_main, sources)
}

/// [`project`] with `install` (path, content) written on `main` in place of the Claude hook.
fn project_with(dir: &str, install: (&str, &str), on_main: &[&str], sources: &[&str]) -> Repo {
    let repo = Repo::with_lib("");
    let root = repo.path().join(dir);
    let w = |rel: &str, content: &str| repo.write(&format!("{dir}{rel}"), content);
    repo.write(".gitignore", "target/\nCargo.lock\n.specjutsu/\n");
    if !dir.is_empty() {
        w(
            "Cargo.toml",
            "[package]\nname = \"demo\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[workspace]\n",
        );
        w("src/lib.rs", "");
        w("openspec/specs/.gitkeep", "");
    }
    w(install.0, install.1);
    for s in on_main {
        w(s, "pub fn f() {}\n");
    }
    repo.commit("install the claude hook");
    repo.branch("feature");
    w("openspec/changes/add-auth/proposal.md", "## Why\n\nTest.\n");
    w(
        "openspec/changes/add-auth/specs/math/spec.md",
        &support::spec_md(&[("MATH-001", "Sign in")]),
    );
    w(
        "openspec/changes/add-auth/tasks.md",
        "- [ ] 1.1 Sign in (MATH-001)\n",
    );
    w(
        "tests/auth.rs",
        "#[test]\nfn math_001_sign_in() { panic!(\"red\"); }\n",
    );
    repo.commit("red");
    sj(&root, &["test"]).assert().code(1);
    w("tests/auth.rs", "#[test]\nfn math_001_sign_in() {}\n");
    for s in sources {
        w(s, "pub fn f() {}\n");
    }
    repo.commit("green");
    sj(&root, &["test"]).assert().success();
    repo
}

fn verify(root: &Path) -> String {
    let out = sj(root, &["verify"]).assert().success();
    String::from_utf8(out.get_output().stdout.clone()).unwrap()
}

#[test]
fn loop_073_verify_notices_a_source_file_the_hook_never_checked_and_still_passes() {
    let repo = repo(&[], &["src/auth.rs", "src/token.rs"]);
    repo.write(".git/specjutsu/edits", "src/auth.rs\n");

    let out = verify(repo.path());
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

    let out = verify(repo.path());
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
    let repo = repo(&["src/old.rs"], &["src/auth.rs", "src/token.rs"]);
    std::fs::remove_file(repo.path().join("src/old.rs")).unwrap();
    repo.commit("drop old");
    repo.write(".git/specjutsu/edits", "src/auth.rs\n");

    let out = verify(repo.path());
    let notices: Vec<&str> = out.lines().filter(|l| l.starts_with("notice")).collect();
    assert_eq!(
        notices,
        [
            "notice  src/token.rs changed without the edit hook; start the agent in this \
          repository so its hook runs"
        ],
        "{out}"
    );
    assert!(out.ends_with("verify: ok\n"), "{out}");
}

#[test]
fn loop_073_verify_judges_a_project_in_a_subfolder_like_one_at_the_top() {
    let repo = project("pkg/", &[], &["src/token.rs"]);
    // Untracked, and checked by the hook, which writes paths relative to the work tree.
    repo.write("pkg/src/auth.rs", "pub fn f() {}\n");
    repo.write(".git/specjutsu/edits", "pkg/src/auth.rs\n");

    let out = verify(&repo.path().join("pkg"));
    let notices: Vec<&str> = out.lines().filter(|l| l.starts_with("notice")).collect();
    assert_eq!(
        notices,
        [
            "notice  src/token.rs changed without the edit hook; start the agent in this \
          repository so its hook runs"
        ],
        "{out}"
    );
    assert!(out.ends_with("verify: ok\n"), "{out}");
}

fn notices(root: &Path, args: &[&str]) -> Vec<String> {
    let out = sj(root, args).assert().success();
    String::from_utf8(out.get_output().stdout.clone())
        .unwrap()
        .lines()
        .filter(|l| l.starts_with("notice"))
        .map(str::to_string)
        .collect()
}

/// Four source files changed, none of them in a trace that holds `src/z.rs`.
fn four_unchecked() -> Repo {
    let repo = repo(&[], &["src/a.rs", "src/b.rs", "src/c.rs", "src/d.rs"]);
    repo.write(".git/specjutsu/edits", "src/z.rs\n");
    repo
}

#[test]
fn loop_075_status_prints_one_notice_line_with_at_most_three_paths() {
    let repo = four_unchecked();
    assert_eq!(
        notices(repo.path(), &["status"]),
        ["notice: 4 source files changed without the edit hook (src/a.rs, src/b.rs, src/c.rs, …)"]
    );
}

#[test]
fn loop_076_next_prints_the_same_notice_line() {
    let repo = four_unchecked();
    let status = notices(repo.path(), &["status"]);
    assert_eq!(status.len(), 1, "{status:?}");
    assert_eq!(notices(repo.path(), &["next"]), status);
}

#[test]
fn loop_077_no_notice_without_an_installed_pre_edit_hook() {
    let block = sj_adapters::agents_md::block();
    let repo = project_with("", ("AGENTS.md", &block), &[], &["src/token.rs"]);
    assert!(!repo.path().join(".claude").exists());
    assert!(!repo.path().join(".git/specjutsu/edits").exists());

    for args in [&["verify"][..], &["status"], &["next"]] {
        assert_eq!(notices(repo.path(), args), Vec::<String>::new(), "{args:?}");
    }

    // The same tree, once the Claude pre-edit hook is installed as well.
    repo.write(".claude/settings.json", SETTINGS);
    assert_eq!(
        notices(repo.path(), &["status"]),
        ["notice: the edit hook has never run in this work tree"]
    );
}
