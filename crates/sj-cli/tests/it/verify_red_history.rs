//! LOOP-233..236 (specjutsu/changes/red-history-before-push): `sj verify` reports an unpushed
//! `feat` commit that names a scenario with no earlier `test(<ID>): red` commit.

use crate::support;

use std::path::Path;

use assert_cmd::Command;
use support::Repo;

const PACKAGE: &str = "[[package]]\npath = \".\"\nsources = [\"src/**\"]\n\n\
                       [[package.suite]]\nrunner = \"cargo\"\ntests = [\"tests/**/*.rs\"]\n";

const FIX: &str = "        fix: before you push, reword it to name only IDs with an earlier \
                   test(<ID>): red commit, or as refactor(<ID>): … for [keep] scenarios alone";

fn sj(root: &Path, args: &[&str]) -> Command {
    let mut c = Command::cargo_bin("sj").unwrap();
    c.args(args).arg("--root").arg(root);
    c.env("SJ_TODAY", "2026-12-22");
    c
}

struct Out {
    code: Option<i32>,
    stdout: String,
    /// stdout then stderr.
    all: String,
}

impl Out {
    fn has_line(&self, line: &str) -> bool {
        self.stdout.lines().any(|l| l == line)
    }

    /// The line `line` and the one after it, which must be the fix line.
    fn assert_followed_by_fix(&self, line: &str) {
        let lines: Vec<&str> = self.stdout.lines().collect();
        let at = lines
            .iter()
            .position(|l| *l == line)
            .unwrap_or_else(|| panic!("no `{line}` line on stdout:\n{}", self.all));
        assert_eq!(lines.get(at + 1).copied(), Some(FIX), "{}", self.all);
    }

    /// The lines that mention `no-red-commit`, sorted.
    fn no_red_lines(&self) -> Vec<&str> {
        let mut lines: Vec<&str> = self
            .all
            .lines()
            .filter(|l| l.contains("no-red-commit"))
            .collect();
        lines.sort_unstable();
        lines
    }
}

fn verify(root: &Path, extra: &[&str]) -> Out {
    let mut args = vec!["verify"];
    args.extend_from_slice(extra);
    let out = sj(root, &args).output().unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    let all = format!("{stdout}{}", String::from_utf8_lossy(&out.stderr));
    Out {
        code: out.status.code(),
        stdout,
        all,
    }
}

fn json(out: &Out) -> serde_json::Value {
    serde_json::from_str(&out.stdout).unwrap_or_else(|e| panic!("{e}: {}", out.all))
}

fn head_hash(repo: &Repo) -> String {
    repo.git(&["log", "-1", "--format=%h"]).trim().to_string()
}

/// Commit `subject` and return the commit's short hash.
fn commit(repo: &Repo, subject: &str) -> String {
    repo.commit(subject);
    head_hash(repo)
}

/// Record `HEAD` as pushed to `origin/<branch>`.
fn pushed(repo: &Repo, branch: &str) {
    repo.git(&[
        "update-ref",
        &format!("refs/remotes/origin/{branch}"),
        "HEAD",
    ]);
}

/// A repo on `main` in `mode`, with `lib` as its library.
fn main_repo(mode: &str, lib: &str) -> Repo {
    let repo = Repo::with_lib(lib);
    repo.write(".gitignore", "target/\nCargo.lock\n.specjutsu/\n");
    repo.write(
        "specjutsu.toml",
        &format!("schema = 1\nmode = \"{mode}\"\n\n{PACKAGE}"),
    );
    repo.commit("config");
    repo
}

/// A `file://` URL for `path`: git ignores `--depth` when it clones a plain local path. On
/// Windows the path gets forward slashes and a slash before its drive letter.
fn file_url(path: &Path) -> String {
    let path = path.to_str().unwrap().replace('\\', "/");
    format!("file:///{}", path.trim_start_matches('/'))
}

/// A clone of `origin` that holds only its last commit.
fn shallow_clone(origin: &Repo) -> Repo {
    let clone = Repo {
        dir: tempfile::tempdir().unwrap(),
    };
    origin.git(&[
        "clone",
        "-q",
        "--depth",
        "1",
        &file_url(origin.path()),
        clone.path().to_str().unwrap(),
    ]);
    clone
}

/// `main_repo` in mode `guided` whose capability spec `auth` holds AUTH-005..007.
fn auth_specs_repo() -> Repo {
    let repo = main_repo("guided", "");
    let mut spec = String::from(
        "# auth Specification\n\n## Purpose\n\nLogin.\n\n## Requirements\n\n\
         ### Requirement: Login\nThe system SHALL log users in.\n\n",
    );
    for id in ["AUTH-005", "AUTH-006", "AUTH-007"] {
        spec.push_str(&format!(
            "#### Scenario: {id} Scenario {id}\n- **WHEN** the user logs in\n\
             - **THEN** the status is 200\n\n"
        ));
    }
    repo.write("openspec/specs/auth/spec.md", &spec);
    repo.commit("specs");
    repo
}

const LIB_OLD: &str = "pub fn login() -> u16 {\n    0\n}\n\npub fn logout() -> u16 {\n    204\n}\n";
const LIB_NEW: &str =
    "pub fn login() -> u16 {\n    200\n}\n\npub fn logout() -> u16 {\n    204\n}\n";

const BOTH_GREEN: &str = "feat(AUTH-005, AUTH-006): green";

/// A `feature` branch whose two unpushed commits are `test(AUTH-005): red` and then
/// `feat(AUTH-005, AUTH-006): green`, with AUTH-006 marked `[keep]`, both proven and the change
/// approved. Returns the repo and the green commit's short hash.
fn kept_without_a_red_commit(mode: &str) -> (Repo, String) {
    let repo = main_repo(mode, LIB_OLD);
    repo.branch("feature");
    repo.write(
        "openspec/changes/add-login/proposal.md",
        "## Why\n\nLogin.\n\n## What Changes\n\n- Log users in.\n",
    );
    repo.write(
        "openspec/changes/add-login/specs/auth/spec.md",
        "## ADDED Requirements\n\n### Requirement: Login\nThe system SHALL log users in.\n\n\
         #### Scenario: AUTH-005 Log in\n- **WHEN** the user logs in\n\
         - **THEN** the status is 200\n\n\
         #### Scenario: AUTH-006 [keep] Log out\n- **WHEN** the user logs out\n\
         - **THEN** the status is 204\n\n",
    );
    repo.write(
        "openspec/changes/add-login/tasks.md",
        "# Tasks\n\n- [ ] 1.1 Log in (AUTH-005, AUTH-006)\n",
    );
    sj(repo.path(), &["spec", "approve", "add-login"])
        .assert()
        .success();
    repo.write(
        "tests/login.rs",
        "#[test]\nfn auth_005_logs_in() {\n    assert_eq!(demo::login(), 200);\n}\n\n\
         #[test]\nfn auth_006_logs_out() {\n    assert_eq!(demo::logout(), 204);\n}\n",
    );
    repo.commit("test(AUTH-005): red");
    sj(repo.path(), &["test"]).assert().code(1);
    repo.write("src/lib.rs", LIB_NEW);
    let green = commit(&repo, BOTH_GREEN);
    sj(repo.path(), &["test"]).assert().success();
    (repo, green)
}

#[test]
fn loop_233_an_unpushed_feat_commit_with_no_red_commit_fails_verify() {
    // guided: a problem.
    let (repo, hash) = kept_without_a_red_commit("guided");
    let line = format!("no-red-commit AUTH-006 ({hash} {BOTH_GREEN})");

    let out = verify(repo.path(), &[]);
    out.assert_followed_by_fix(&line);
    assert!(out.has_line("verify: 1 problem"), "{}", out.all);
    assert_eq!(out.code, Some(1), "{}", out.all);

    let out = verify(repo.path(), &["--json"]);
    let report = json(&out);
    assert_eq!(out.code, Some(1), "{}", out.all);
    assert_eq!(report["problems"][0]["kind"], "no-red-commit", "{report}");
    assert_eq!(
        report["problems"][0]["ids"],
        serde_json::json!(["AUTH-006"]),
        "{report}"
    );
    assert!(report.get("history_warnings").is_none(), "{report}");

    // Once amended, the commit names only the ID that has a red commit.
    repo.git(&["commit", "-q", "--amend", "-m", "feat(AUTH-005): green"]);
    let out = verify(repo.path(), &[]);
    assert!(out.has_line("verify: ok"), "{}", out.all);
    assert!(out.no_red_lines().is_empty(), "{}", out.all);
    assert_eq!(out.code, Some(0), "{}", out.all);

    // advisory: a warning.
    let (repo, hash) = kept_without_a_red_commit("advisory");
    let line = format!("no-red-commit AUTH-006 ({hash} {BOTH_GREEN})");

    let out = verify(repo.path(), &[]);
    out.assert_followed_by_fix(&format!("warn    {line}"));
    assert!(out.has_line("verify: ok"), "{}", out.all);
    assert_eq!(out.code, Some(0), "{}", out.all);

    let out = verify(repo.path(), &["--json"]);
    let report = json(&out);
    assert_eq!(out.code, Some(0), "{}", out.all);
    assert_eq!(
        report["history_warnings"][0]["kind"], "no-red-commit",
        "{report}"
    );
    assert_eq!(
        report["history_warnings"][0]["ids"],
        serde_json::json!(["AUTH-006"]),
        "{report}"
    );
}

#[test]
fn loop_234_only_unpushed_commits_that_name_a_scenario_prefix_are_judged() {
    let repo = auth_specs_repo();
    repo.commit("feat(AUTH-005): green");
    pushed(&repo, "main");
    repo.branch("feature");
    repo.commit("feat(AUTH-006): green");
    pushed(&repo, "spec/login");
    repo.commit("fix(AUTH-005): trim");
    repo.commit("feat(JIRA-123): banner");
    let seven = commit(&repo, "feat(AUTH-007): green");
    let unknown = commit(&repo, "feat(AUTH-999): green");

    let out = verify(repo.path(), &[]);
    assert_eq!(
        out.no_red_lines(),
        [
            format!("no-red-commit AUTH-007 ({seven} feat(AUTH-007): green)"),
            format!("no-red-commit AUTH-999 ({unknown} feat(AUTH-999): green)"),
        ],
        "{}",
        out.all
    );
}

#[test]
fn loop_235_a_red_commit_counts_wherever_it_comes_earlier_in_the_history() {
    let repo = auth_specs_repo();
    repo.branch("feature");
    repo.commit("test(AUTH-005..006): red");
    pushed(&repo, "spec/login");
    repo.commit("feat(AUTH-005): green");
    let range = commit(&repo, "feat(AUTH-006..007): green");
    repo.commit("test(AUTH-007): red");

    let out = verify(repo.path(), &[]);
    assert_eq!(
        out.no_red_lines(),
        [format!(
            "no-red-commit AUTH-007 ({range} feat(AUTH-006..007): green)"
        )],
        "{}",
        out.all
    );
}

#[test]
fn loop_236_a_shallow_clone_gets_a_note_instead() {
    let origin = auth_specs_repo();
    origin.commit("test(AUTH-005): red");
    origin.commit("docs: describe login");
    let repo = shallow_clone(&origin);
    // The clone is cut above the origin's red commit.
    assert_eq!(
        repo.git(&["rev-parse", "--is-shallow-repository"]).trim(),
        "true"
    );
    assert_eq!(
        repo.git(&["log", "--format=%s"]).trim(),
        "docs: describe login"
    );
    repo.branch("feature");
    repo.commit("feat(AUTH-005): green");
    repo.commit("test(AUTH-006): red");
    repo.commit("feat(AUTH-006): green");

    let out = verify(repo.path(), &[]);
    let note = "note: shallow clone: no red commit in reach for AUTH-005; \
                run git fetch --unshallow to check it";
    let stderr = &out.all[out.stdout.len()..];
    assert!(stderr.lines().any(|l| l == note), "{}", out.all);
    assert!(out.no_red_lines().is_empty(), "{}", out.all);
    assert!(out.has_line("verify: ok"), "{}", out.all);
    assert_eq!(out.code, Some(0), "{}", out.all);
}

#[test]
fn folders_named_like_the_base_branch_and_head_do_not_abort_verify() {
    let repo = auth_specs_repo();
    // Git can read `main` and `HEAD` as either a revision or one of these paths.
    repo.write("main/notes.txt", "notes\n");
    repo.write("HEAD/notes.txt", "notes\n");
    repo.commit("folders");
    repo.branch("feature");
    let hash = commit(&repo, "feat(AUTH-005): green");

    // The commit has no red commit, so both reads of the history run.
    let out = verify(repo.path(), &[]);
    assert_eq!(
        out.no_red_lines(),
        [format!(
            "no-red-commit AUTH-005 ({hash} feat(AUTH-005): green)"
        )],
        "{}",
        out.all
    );
    assert_eq!(out.code, Some(1), "{}", out.all);
}
