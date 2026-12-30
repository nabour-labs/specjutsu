//! The edit hooks, `sj next` and session-start take the branch's own change
//! (specjutsu/changes/hook-picks-branch-change), and a waiting change's `Files:` line gates an
//! edit on a branch with none (specjutsu/changes/hook-gates-waiting-change).

use assert_cmd::cargo::CommandCargoExt;
use assert_cmd::Command;

use crate::support::Repo;

const AUTH_RS: &str = "src/auth.rs";
const NO_ACTIVE_TASK: &str =
    "specjutsu: no active task gates this edit: no change of this branch has an open task; \
     run `sj next <change>` for another's\n";
const BYPASS: &str = "specjutsu: to commit anyway, git commit --no-verify\n";

/// A cargo package in `mode` with `src/auth.rs` committed on `main`, and no change.
fn repo(mode: &str) -> Repo {
    let repo = Repo::with_lib("pub fn lib() {}\n");
    repo.write(
        "specjutsu.toml",
        &format!(
            "schema = 1\nmode = \"{mode}\"\n\n[[package]]\npath = \".\"\nsources = [\"src/**\"]\n\n\
             [[package.suite]]\nrunner = \"cargo\"\ntests = [\"tests/**\"]\n"
        ),
    );
    repo.write(AUTH_RS, "pub fn auth() {}\n");
    repo.commit("base: project");
    repo
}

/// The open change `name`, adding the scenarios `ids`, with `tasks` as its `tasks.md`.
fn change(repo: &Repo, name: &str, ids: &[&str], tasks: &str) {
    let scenarios: Vec<(&str, &str)> = ids.iter().map(|id| (*id, "Works")).collect();
    repo.add_change(name, &scenarios);
    repo.write(&format!("openspec/changes/{name}/tasks.md"), tasks);
}

/// `sj` in `repo`, isolated from the developer's git config and Claude session.
fn sj(repo: &Repo) -> Command {
    let mut cmd = std::process::Command::cargo_bin("sj").unwrap();
    cmd.current_dir(repo.path())
        .env("GIT_CONFIG_GLOBAL", "/nonexistent/specjutsu-test-gitconfig")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env_remove("CLAUDE_PROJECT_DIR");
    Command::from_std(cmd)
}

/// Exit code, stdout and stderr of a run of `sj` with `args`.
fn run(repo: &Repo, args: &[&str]) -> (Option<i32>, String, String) {
    let out = sj(repo).args(args).output().unwrap();
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

fn check_edit(repo: &Repo, path: &str) -> (Option<i32>, String, String) {
    run(repo, &["hook", "check-edit", path])
}

/// A run that exits `code`, prints nothing on stdout and exactly `stderr` on stderr.
fn says(code: i32, stderr: &str) -> (Option<i32>, String, String) {
    (Some(code), String::new(), stderr.to_string())
}

/// The refusal asking for `id`'s red run on behalf of `change`.
fn refusal(id: &str, change: &str) -> String {
    format!("write a failing test for {id} first (sj test {id}), for change {change}\n")
}

/// Modifies `src/auth.rs` and stages it.
fn stage_auth(repo: &Repo) {
    repo.write(AUTH_RS, "pub fn auth() -> u8 {\n    6\n}\n");
    repo.git(&["add", AUTH_RS]);
}

#[test]
fn adapt_133_the_branchs_own_change_gates_the_edit_not_an_older_one() {
    let repo = repo("guided");
    change(
        &repo,
        "add-api",
        &["AUTH-005"],
        "- [ ] 1.1 Add the API (AUTH-005)\n",
    );
    repo.commit("spec: add-api");
    repo.branch("feature");
    change(
        &repo,
        "fix-token",
        &["AUTH-006"],
        "- [ ] 1.1 Fix the token (AUTH-006)\n",
    );
    repo.commit("spec: fix-token");

    assert_eq!(
        check_edit(&repo, AUTH_RS),
        says(2, &refusal("AUTH-006", "fix-token"))
    );

    stage_auth(&repo);
    repo.write(".git/COMMIT_EDITMSG", "chore: tidy\n");
    assert_eq!(
        run(&repo, &["hook", "git", "commit-msg", ".git/COMMIT_EDITMSG"]),
        says(
            1,
            &format!(
                "specjutsu: {AUTH_RS}: {}{BYPASS}",
                refusal("AUTH-006", "fix-token")
            )
        )
    );

    repo.write(
        ".specjutsu/ledger/runs.jsonl",
        "{\"v\":1,\"run\":\"r\",\"ts\":1,\"tree\":\"t\",\"test\":\"auth.rs::auth_006\",\"ids\":[\"AUTH-006\"],\"result\":\"failed\"}\n",
    );
    assert_eq!(check_edit(&repo, AUTH_RS), says(0, ""));
}

#[test]
fn adapt_134_an_uncommitted_change_belongs_to_the_branch() {
    let repo = repo("guided");
    change(
        &repo,
        "add-api",
        &["AUTH-005"],
        "- [ ] 1.1 Add the API (AUTH-005)\n",
    );
    repo.commit("spec: add-api");
    // A refactor change: a task list and no delta specs.
    repo.write(
        "openspec/changes/tidy-token/tasks.md",
        "- [ ] 1.1 split the parser (no-scenario: refactor)\n",
    );

    assert_eq!(check_edit(&repo, AUTH_RS), says(0, ""));
}

#[test]
fn adapt_135_a_files_line_decides_between_two_of_the_branchs_changes() {
    let repo = repo("guided");
    repo.branch("feature");
    change(
        &repo,
        "add-api",
        &["AUTH-005"],
        "## 1. API\nFiles: src/api/**\n\n- [ ] 1.1 Add the API (AUTH-005)\n",
    );
    change(
        &repo,
        "fix-token",
        &["AUTH-006", "AUTH-007"],
        "## 1. Parse\nFiles: src/parse/**\n\n- [ ] 1.1 Parse the token (AUTH-006)\n\n\
         ## 2. Token\nFiles: src/token/**\n\n- [ ] 2.1 Refresh the token (AUTH-007)\n",
    );
    repo.commit("spec: add-api and fix-token");

    assert_eq!(
        check_edit(&repo, "src/token/refresh.rs"),
        says(2, &refusal("AUTH-006", "fix-token"))
    );
    assert_eq!(
        check_edit(&repo, "src/lib.rs"),
        says(2, &refusal("AUTH-005", "add-api"))
    );
}

#[test]
fn adapt_136_a_branch_with_no_open_change_of_its_own_is_warned_not_gated() {
    let repo = repo("strict");
    change(
        &repo,
        "add-api",
        &["AUTH-005"],
        "## 1. API\nFiles: src/api/**\n\n- [ ] 1.1 Add the API (AUTH-005)\n",
    );
    repo.commit("spec: add-api");
    repo.branch("feature");
    repo.write("README.md", "Notes.\n");
    repo.commit("docs: notes");

    assert_eq!(check_edit(&repo, AUTH_RS), says(0, NO_ACTIVE_TASK));

    stage_auth(&repo);
    assert_eq!(run(&repo, &["hook", "git", "pre-commit"]), says(0, ""));

    change(
        &repo,
        "fix-token",
        &["AUTH-006"],
        "- [x] 1.1 Fix the token (AUTH-006)\n",
    );
    repo.commit("spec: fix-token, done");
    assert_eq!(check_edit(&repo, AUTH_RS), says(0, NO_ACTIVE_TASK));
}

#[test]
fn adapt_137_with_nothing_to_tell_changes_apart_the_first_by_name_gates() {
    let repo = repo("guided");
    change(
        &repo,
        "add-api",
        &["AUTH-005"],
        "- [ ] 1.1 Add the API (AUTH-005)\n",
    );
    change(
        &repo,
        "fix-token",
        &["AUTH-006"],
        "- [ ] 1.1 Fix the token (AUTH-006)\n",
    );
    repo.commit("spec: add-api and fix-token");
    let first_by_name = says(2, &refusal("AUTH-005", "add-api"));

    assert_eq!(check_edit(&repo, AUTH_RS), first_by_name);

    // The same project with no git repository, its `.git` moved aside and then back.
    let aside = tempfile::tempdir().unwrap();
    let (dot_git, kept) = (repo.path().join(".git"), aside.path().join("git"));
    std::fs::rename(&dot_git, &kept).unwrap();
    assert_eq!(check_edit(&repo, AUTH_RS), first_by_name);
    std::fs::rename(&kept, &dot_git).unwrap();

    repo.write("openspec/changes/new-idea/proposal.md", "## Why\n\nIdea.\n");
    assert_eq!(check_edit(&repo, AUTH_RS), says(0, NO_ACTIVE_TASK));
}

/// Stdout of a run of `sj` with `args` that exits 0.
fn stdout_of(repo: &Repo, args: &[&str]) -> String {
    let (code, stdout, stderr) = run(repo, args);
    assert_eq!(code, Some(0), "sj {args:?}: {stderr}");
    stdout
}

#[test]
fn loop_261_next_and_session_start_show_the_branchs_change() {
    let repo = repo("guided");
    change(
        &repo,
        "add-api",
        &["AUTH-005"],
        "- [ ] 1.1 [P] Add the API (AUTH-005)\n",
    );
    repo.commit("spec: add-api");
    repo.branch("feature");
    change(
        &repo,
        "fix-token",
        &["AUTH-006"],
        "- [ ] 1.1 [P] Fix the token (AUTH-006)\n",
    );
    repo.commit("spec: fix-token");
    let fix_token = "change fix-token\ntask 1.1 [P] Fix the token (AUTH-006)\n";

    let next = stdout_of(&repo, &["next"]);
    assert!(next.starts_with(fix_token), "sj next: {next}");

    assert_eq!(
        stdout_of(&repo, &["next", "--parallel"]),
        "batch 1\n  1.1 [P] Fix the token (AUTH-006)\n"
    );

    let brief = stdout_of(&repo, &["next", "--brief", "tests"]);
    assert!(brief.contains(fix_token), "sj next --brief tests: {brief}");

    let start = stdout_of(&repo, &["hook", "claude", "session-start"]);
    assert!(
        start
            .lines()
            .any(|l| l == "active fix-token: next 1.1 [P] Fix the token (AUTH-006)"),
        "session-start: {start}"
    );

    // A branch with a commit and no change of its own still finds the one on `main`.
    repo.git(&["checkout", "-q", "main"]);
    repo.branch("notes");
    repo.write("README.md", "Notes.\n");
    repo.commit("docs: notes");

    let next = stdout_of(&repo, &["next"]);
    assert!(
        next.starts_with("change add-api\ntask 1.1 [P] Add the API (AUTH-005)\n"),
        "sj next: {next}"
    );
    let start = stdout_of(&repo, &["hook", "claude", "session-start"]);
    assert!(
        start
            .lines()
            .any(|l| l == "active add-api: next 1.1 [P] Add the API (AUTH-005)"),
        "session-start: {start}"
    );
}

/// The refusal when `change`'s `Files:` line makes it gate an edit on a branch that never
/// touched it, asking for `id`'s red run.
fn claimed(id: &str, change: &str) -> String {
    format!(
        "write a failing test for {id} first (sj test {id}), for change {change}, whose Files: \
         line covers this file; other work needs its own change (sj spec new)\n"
    )
}

/// A branch `feature` off `main` with one commit that touches no change folder.
fn branch_without_a_change(repo: &Repo) {
    repo.branch("feature");
    repo.write("README.md", "Notes.\n");
    repo.commit("docs: notes");
}

const API_RS: &str = "src/api/auth.rs";
const API_TASKS: &str = "## 1. API\nFiles: src/api/**\n\n- [ ] 1.1 Add the API (AUTH-005)\n";

/// `main` holds the open change `add-api`, which adds AUTH-005; `feature` touches no change.
fn waiting_add_api() -> Repo {
    let repo = repo("guided");
    change(&repo, "add-api", &["AUTH-005"], API_TASKS);
    repo.commit("spec: add-api");
    branch_without_a_change(&repo);
    repo
}

#[test]
fn adapt_140_a_waiting_changes_files_line_gates_another_branchs_edit() {
    let repo = waiting_add_api();
    let reason = claimed("AUTH-005", "add-api");

    assert_eq!(check_edit(&repo, API_RS), says(2, &reason));

    repo.write(API_RS, "pub fn api() {}\n");
    repo.git(&["add", API_RS]);
    assert_eq!(
        run(&repo, &["hook", "git", "pre-commit"]),
        says(1, &format!("specjutsu: {API_RS}: {reason}{BYPASS}"))
    );

    let ledger = ".specjutsu/ledger/runs.jsonl";
    repo.write(
        ledger,
        "{\"v\":1,\"run\":\"r\",\"ts\":1,\"tree\":\"t\",\"test\":\"auth.rs::auth_005\",\"ids\":[\"AUTH-005\"],\"result\":\"failed\"}\n",
    );
    assert_eq!(check_edit(&repo, API_RS), says(0, ""));
    std::fs::remove_file(repo.path().join(ledger)).unwrap();

    // The branch has its own change, with every task done.
    change(
        &repo,
        "fix-token",
        &["AUTH-006"],
        "- [x] 1.1 Fix the token (AUTH-006)\n",
    );
    repo.commit("spec: fix-token, done");
    assert_eq!(check_edit(&repo, API_RS), says(0, NO_ACTIVE_TASK));

    // The branch's only difference under `changes/` is a new folder in `archive/`.
    let repo = waiting_add_api();
    repo.write(
        "openspec/changes/archive/2026-12-29-fix-token/proposal.md",
        "## Why\n\nTest.\n",
    );
    repo.commit("chore: archive fix-token");
    assert_eq!(check_edit(&repo, API_RS), says(0, NO_ACTIVE_TASK));

    // AUTH-005 is a `[keep]` rewording of a scenario already in `specs/`.
    let repo = self::repo("guided");
    let requirement = "### Requirement: Math\nThe system SHALL do math.\n\n";
    repo.write(
        "openspec/specs/math/spec.md",
        &format!(
            "# math Specification\n\n## Purpose\nDo math.\n\n## Requirements\n\n{requirement}\
             #### Scenario: AUTH-005 Works\n- **WHEN** called\n- **THEN** it works\n"
        ),
    );
    repo.write("openspec/changes/add-api/proposal.md", "## Why\n\nTest.\n");
    repo.write(
        "openspec/changes/add-api/specs/math/spec.md",
        &format!(
            "## MODIFIED Requirements\n\n{requirement}\
             #### Scenario: AUTH-005 [keep] Works\n- **WHEN** called\n- **THEN** it still works\n"
        ),
    );
    repo.write("openspec/changes/add-api/tasks.md", API_TASKS);
    repo.commit("spec: add-api rewords AUTH-005");
    branch_without_a_change(&repo);
    assert_eq!(check_edit(&repo, API_RS), says(0, NO_ACTIVE_TASK));
}

#[test]
fn adapt_141_the_first_task_waiting_in_that_file_gates_not_the_changes_first() {
    let repo = repo("guided");
    change(
        &repo,
        "add-api",
        &["AUTH-005", "AUTH-006"],
        "## 1. Parser\nFiles: src/**\n\n- [ ] 1.1 move the parser (no-scenario: refactor)\n\n\
         ## 2. API\nFiles: src/api/**\n\n- [ ] 2.1 Add the API (AUTH-005)\n\n\
         ## 3. Token\nFiles: src/token/**\n\n- [ ] 3.1 Refresh the token (AUTH-006)\n",
    );
    change(
        &repo,
        "fix-token",
        &["AUTH-007"],
        "## 1. Token\nFiles: src/token/**\n\n- [ ] 1.1 Fix the token (AUTH-007)\n",
    );
    repo.commit("spec: add-api and fix-token");
    branch_without_a_change(&repo);

    assert_eq!(
        check_edit(&repo, "src/token/refresh.rs"),
        says(2, &claimed("AUTH-006", "add-api"))
    );
    assert_eq!(check_edit(&repo, "src/lib.rs"), says(0, NO_ACTIVE_TASK));
}
