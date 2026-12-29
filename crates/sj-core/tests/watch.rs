//! `sj watch` core: lines from successive ledger and tasks.md states
//! (specjutsu/changes/watch-feed).

mod support;

use std::path::Path;

use sj_core::agent_loop::watch::{Line, WatchState};
use sj_core::authoring::Change;
use sj_core::ledger::{self, LedgerResult, Record};

fn put(root: &Path, rel: &str, content: &str) {
    let p = root.join(rel);
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, content).unwrap();
}

fn change(root: &Path) -> Change {
    let dir = root.join("specjutsu/changes/add-oauth-login");
    std::fs::create_dir_all(&dir).unwrap();
    Change {
        name: "add-oauth-login".to_string(),
        dir,
    }
}

fn record(ts: u64, result: LedgerResult) -> Record {
    Record {
        v: ledger::FORMAT,
        run: format!("{ts}-1"),
        ts,
        tree: "abc".to_string(),
        test: "auth_005_refresh".to_string(),
        ids: vec!["AUTH-005".to_string()],
        result,
        counterexample: None,
        ms: None,
        base: None,
        whole: None,
    }
}

fn texts(state: &mut WatchState) -> Vec<String> {
    state
        .poll()
        .unwrap()
        .iter()
        .map(|l| l.to_string())
        .collect()
}

/// One run's records on one tree: each `(test, ids, result)`, with the run's `whole` list.
fn run_of(ts: u64, whole: Option<&[&str]>, tests: &[(&str, &[&str], LedgerResult)]) -> Vec<Record> {
    let owned = |ids: &[&str]| ids.iter().map(|i| i.to_string()).collect::<Vec<_>>();
    tests
        .iter()
        .map(|&(test, ids, result)| Record {
            test: test.to_string(),
            ids: owned(ids),
            whole: whole.map(owned),
            ..record(ts, result)
        })
        .collect()
}

#[test]
fn loop_253_a_run_with_a_failing_and_a_passing_test_prints_one_failed_line() {
    use LedgerResult::{Failed, Passed};
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let ids: &[&str] = &["AUTH-005"];
    ledger::append(root, &run_of(1, None, &[("auth_005_refresh", ids, Passed)])).unwrap();
    let mut state = WatchState::new(root, &root.join("specjutsu"), change(root));
    assert!(texts(&mut state).is_empty(), "first poll is a baseline");

    let run = run_of(
        2,
        None,
        &[
            ("auth_005_rejects_expired", ids, Failed),
            ("auth_005_refresh", ids, Passed),
        ],
    );
    ledger::append(root, &run).unwrap();
    assert_eq!(texts(&mut state), ["test AUTH-005 failed (was passed)"]);
}

#[test]
fn loop_254_a_run_that_skips_the_failing_test_keeps_it_failed() {
    use LedgerResult::{Failed, Passed};
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let ids: &[&str] = &["AUTH-005"];
    let both = run_of(
        1,
        None,
        &[
            ("auth_005_rejects_expired", ids, Failed),
            ("auth_005_refresh", ids, Passed),
        ],
    );
    ledger::append(root, &both).unwrap();
    let mut state = WatchState::new(root, &root.join("specjutsu"), change(root));
    assert!(texts(&mut state).is_empty(), "first poll is a baseline");

    let passing = [("auth_005_refresh", ids, Passed)];
    ledger::append(root, &run_of(2, Some(&[]), &passing)).unwrap();
    assert_eq!(texts(&mut state), ["test AUTH-005 failed"]);

    ledger::append(root, &run_of(3, Some(ids), &passing)).unwrap();
    assert_eq!(texts(&mut state), ["test AUTH-005 passed (was failed)"]);
}

#[test]
fn loop_255_scenarios_of_the_same_records_share_a_line() {
    use LedgerResult::{Failed, Passed};
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let shared = ("auth_shared", &["AUTH-005", "AUTH-006"][..], Passed);
    let mut state = WatchState::new(root, &root.join("specjutsu"), change(root));
    assert!(texts(&mut state).is_empty(), "first poll is a baseline");

    ledger::append(root, &run_of(1, None, &[shared])).unwrap();
    assert_eq!(texts(&mut state), ["test AUTH-005, AUTH-006 passed"]);

    let alone = ("auth_005_rejects_expired", &["AUTH-005"][..], Failed);
    ledger::append(root, &run_of(2, None, &[alone, shared])).unwrap();
    assert_eq!(
        texts(&mut state),
        ["test AUTH-005 failed (was passed)", "test AUTH-006 passed"]
    );

    ledger::append(root, &run_of(3, Some(&[]), &[shared])).unwrap();
    assert_eq!(
        texts(&mut state),
        ["test AUTH-005 failed", "test AUTH-006 passed"]
    );

    ledger::append(root, &run_of(4, None, &[shared])).unwrap();
    assert_eq!(
        texts(&mut state),
        ["test AUTH-005 passed (was failed)", "test AUTH-006 passed"]
    );
}

#[test]
fn loop_258_a_shorter_ledger_starts_the_history_again() {
    use LedgerResult::{Failed, Passed};
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let ids: &[&str] = &["AUTH-005"];
    let failing = [("auth_005_rejects_expired", ids, Failed)];
    ledger::append(root, &run_of(1, None, &failing)).unwrap();
    ledger::append(root, &run_of(2, None, &failing)).unwrap();
    let len = || std::fs::metadata(ledger::path(root)).unwrap().len();
    let long = len();
    let mut state = WatchState::new(root, &root.join("specjutsu"), change(root));
    assert!(texts(&mut state).is_empty(), "first poll is a baseline");

    std::fs::remove_file(ledger::path(root)).unwrap();
    let passing = [("auth_005_refresh", ids, Passed)];
    ledger::append(root, &run_of(3, Some(&[]), &passing)).unwrap();
    assert!(len() < long, "the replacement ledger is shorter");
    assert_eq!(texts(&mut state), ["test AUTH-005 passed"]);
}

#[test]
fn loop_043_recorded_run_prints_its_result_change() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    ledger::append(root, &[record(1, LedgerResult::Failed)]).unwrap();
    let mut state = WatchState::new(root, &root.join("specjutsu"), change(root));
    assert!(texts(&mut state).is_empty(), "first poll is a baseline");

    ledger::append(root, &[record(2, LedgerResult::Passed)]).unwrap();
    let lines = texts(&mut state);
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(
        lines[0].ends_with("test AUTH-005 passed (was failed)"),
        "{lines:?}"
    );
}

#[test]
fn loop_044_checked_task_prints_number_and_count() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let ch = change(root);
    let tasks = |two_one: &str| {
        format!(
            "## 1. Setup\n\n- [x] 1.1 One\n- [x] 1.2 Two\n\n## 2. Tokens\n\n\
             - [{two_one}] 2.1 Refresh (AUTH-005)\n- [ ] 2.2 Revoke\n- [ ] 2.3 Expire\n\n\
             ## 3. Docs\n\n- [ ] 3.1 README\n- [ ] 3.2 Site\n"
        )
    };
    put(
        root,
        "specjutsu/changes/add-oauth-login/tasks.md",
        &tasks(" "),
    );
    let mut state = WatchState::new(root, &root.join("specjutsu"), ch);
    assert!(texts(&mut state).is_empty(), "first poll is a baseline");

    put(
        root,
        "specjutsu/changes/add-oauth-login/tasks.md",
        &tasks("x"),
    );
    let lines = texts(&mut state);
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(lines[0].ends_with("task 2.1 done 3/7"), "{lines:?}");
}

// spec: LOOP-044
#[test]
fn loop_044_two_tasks_checked_in_one_poll_count_up() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let ch = change(root);
    let tasks = |mark: &str| {
        format!(
            "## 1. Setup\n\n- [x] 1.1 One\n- [x] 1.2 Two\n\n## 2. Tokens\n\n\
             - [{mark}] 2.1 Refresh (AUTH-005)\n- [{mark}] 2.2 Revoke\n- [ ] 2.3 Expire\n\n\
             ## 3. Docs\n\n- [ ] 3.1 README\n- [ ] 3.2 Site\n"
        )
    };
    let path = "specjutsu/changes/add-oauth-login/tasks.md";
    put(root, path, &tasks(" "));
    let mut state = WatchState::new(root, &root.join("specjutsu"), ch);
    assert!(texts(&mut state).is_empty(), "first poll is a baseline");

    put(root, path, &tasks("x"));
    assert_eq!(
        texts(&mut state),
        vec![
            "task 2.1 done 3/7".to_string(),
            "task 2.2 done 4/7".to_string()
        ]
    );
}

#[test]
fn loop_045_edited_file_prints_once_dirty_at_start_stays_quiet() {
    let repo = support::Repo::with_lib("");
    repo.write("src/auth/token.rs", "pub fn token() {}\n");
    repo.commit("token");
    let root = repo.path();
    repo.write("src/auth/token.rs", "pub fn token() -> u32 { 1 }\n");
    let mut state = WatchState::new(root, &root.join("specjutsu"), change(root));
    assert!(texts(&mut state).is_empty(), "first poll is a baseline");

    repo.write("src/auth/refresh.rs", "pub fn refresh() {}\n");
    let lines = texts(&mut state);
    assert_eq!(lines, vec!["edit src/auth/refresh.rs".to_string()]);
    assert!(
        texts(&mut state).is_empty(),
        "an unchanged file prints once"
    );
}

// spec: LOOP-045
#[test]
fn loop_045_paths_are_relative_to_a_subfolder_root() {
    let repo = support::Repo::with_lib("");
    repo.write("app/src/auth/token.rs", "pub fn token() {}\n");
    repo.write("other/x.rs", "pub fn x() {}\n");
    repo.commit("app");
    let root = repo.path().join("app");
    let mut state = WatchState::new(&root, &root.join("specjutsu"), change(&root));
    assert!(texts(&mut state).is_empty(), "first poll is a baseline");

    repo.write("app/src/auth/refresh.rs", "pub fn refresh() {}\n");
    repo.write("other/x.rs", "pub fn x() -> u8 { 1 }\n");
    let lines = texts(&mut state);
    assert_eq!(lines, vec!["edit src/auth/refresh.rs".to_string()]);
}

// spec: LOOP-045
#[test]
fn loop_045_committing_an_edit_prints_nothing_more() {
    let repo = support::Repo::with_lib("");
    let root = repo.path();
    let mut state = WatchState::new(root, &root.join("specjutsu"), change(root));
    assert!(texts(&mut state).is_empty(), "first poll is a baseline");

    repo.write("src/auth/refresh.rs", "pub fn refresh() {}\n");
    assert_eq!(
        texts(&mut state),
        vec!["edit src/auth/refresh.rs".to_string()]
    );
    repo.commit("refresh");
    assert!(texts(&mut state).is_empty(), "a commit replays no edits");
}

// spec: LOOP-045
#[test]
fn loop_045_reverting_an_edit_prints_an_edit() {
    let repo = support::Repo::with_lib("");
    repo.write("src/auth/token.rs", "pub fn token() {}\n");
    repo.commit("token");
    let root = repo.path();
    let mut state = WatchState::new(root, &root.join("specjutsu"), change(root));
    assert!(texts(&mut state).is_empty(), "first poll is a baseline");

    repo.write("src/auth/token.rs", "pub fn token() -> u32 { 1 }\n");
    assert_eq!(
        texts(&mut state),
        vec!["edit src/auth/token.rs".to_string()]
    );
    repo.git(&["checkout", "--", "src/auth/token.rs"]);
    assert_eq!(
        texts(&mut state),
        vec!["edit src/auth/token.rs".to_string()]
    );
}

// spec: LOOP-048
#[test]
fn loop_048_poll_leaves_the_git_index_untouched() {
    let repo = support::Repo::with_lib("");
    repo.write("src/auth/token.rs", "pub fn token() {}\n");
    repo.commit("token");
    let root = repo.path();
    let index = root.join(".git/index");
    let snapshot = || {
        let bytes = std::fs::read(&index).unwrap();
        let mtime = std::fs::metadata(&index).unwrap().modified().unwrap();
        (bytes, mtime)
    };
    let mut state = WatchState::new(root, &root.join("specjutsu"), change(root));
    texts(&mut state);
    let before = snapshot();

    // Same content, an mtime an hour back: a plain `git status` refreshes the index and
    // rewrites it, whatever the file system's mtime resolution.
    let hour_ago = std::time::SystemTime::now() - std::time::Duration::from_secs(3600);
    std::fs::File::options()
        .write(true)
        .open(root.join("src/auth/token.rs"))
        .unwrap()
        .set_modified(hour_ago)
        .unwrap();
    texts(&mut state);
    assert!(snapshot() == before, "a poll rewrote .git/index");

    repo.git(&["status", "--porcelain"]);
    assert!(
        snapshot() != before,
        "plain git status should rewrite the index here, or this test proves nothing"
    );
}

/// Poll and return the edit lines' paths, asserting no out-of-scope line came with them.
fn edits_only(state: &mut WatchState) -> Vec<String> {
    let lines = state.poll().unwrap();
    assert!(
        !lines.iter().any(|l| matches!(l, Line::OutOfScope { .. })),
        "{lines:?}"
    );
    lines.iter().map(|l| l.to_string()).collect()
}

/// tasks.md with `## 1. Setup` done, `## 2. Tokens` (`Files: src/auth/**`) current, and
/// `## 3. Docs` without a `Files:` line; `docs` makes group 3 current instead.
fn scoped_tasks(docs: bool) -> String {
    let two = if docs { "x" } else { " " };
    format!(
        "## 1. Setup\n\n- [x] 1.1 One\n\n## 2. Tokens\n\nFiles: src/auth/**\n\n\
         - [{two}] 2.1 Refresh (AUTH-005)\n\n## 3. Docs\n\n- [ ] 3.1 README\n"
    )
}

/// A repo holding the add-oauth-login change, with AUTH-005 specced and tested in
/// `tests/refresh.rs`, all committed.
fn scoped_repo(docs: bool) -> support::Repo {
    scoped_repo_in(support::Repo::with_lib(""), docs)
}

fn scoped_repo_in(repo: support::Repo, docs: bool) -> support::Repo {
    repo.write(
        "specjutsu/changes/add-oauth-login/tasks.md",
        &scoped_tasks(docs),
    );
    repo.write(
        "specjutsu/changes/add-oauth-login/specs/auth/spec.md",
        &support::spec_md(&[("AUTH-005", "Refresh a token")]),
    );
    repo.write("tests/refresh.rs", "#[test]\nfn auth_005_refresh() {}\n");
    repo.commit("change");
    repo
}

#[test]
fn loop_050_edit_outside_the_groups_globs_is_flagged() {
    let repo = scoped_repo(false);
    let root = repo.path();
    let mut state = WatchState::new(root, &root.join("specjutsu"), change(root));
    assert!(texts(&mut state).is_empty(), "first poll is a baseline");

    repo.write("src/billing/invoice.rs", "pub fn invoice() {}\n");
    let lines = texts(&mut state);
    assert_eq!(
        lines,
        vec![
            "edit src/billing/invoice.rs".to_string(),
            "⚠ out of scope src/billing/invoice.rs (2. Tokens: src/auth/**)".to_string(),
        ]
    );
}

// spec: LOOP-051
#[test]
fn loop_051_a_test_added_after_a_flag_is_in_scope() {
    let repo = scoped_repo(false);
    let root = repo.path();
    let mut state = WatchState::new(root, &root.join("specjutsu"), change(root));
    assert!(texts(&mut state).is_empty(), "first poll is a baseline");

    repo.write("src/billing/invoice.rs", "pub fn invoice() {}\n");
    assert_eq!(texts(&mut state).len(), 2, "the billing edit is flagged");
    repo.write(
        "tests/refresh_more.rs",
        "#[test]\nfn auth_005_refresh_again() {}\n",
    );
    assert_eq!(
        edits_only(&mut state),
        vec!["edit tests/refresh_more.rs".to_string()]
    );
}

#[test]
fn loop_051_change_folder_and_linked_tests_are_in_scope() {
    let repo = scoped_repo(false);
    let root = repo.path();
    let mut state = WatchState::new(root, &root.join("specjutsu"), change(root));
    assert!(texts(&mut state).is_empty(), "first poll is a baseline");

    repo.write(
        "tests/refresh.rs",
        "#[test]\nfn auth_005_refresh() {\n    assert!(true);\n}\n",
    );
    repo.write(
        "specjutsu/changes/add-oauth-login/tasks.md",
        &format!("{}\nNote.\n", scoped_tasks(false)),
    );
    let lines = edits_only(&mut state);
    assert_eq!(
        lines,
        vec![
            "edit specjutsu/changes/add-oauth-login/tasks.md".to_string(),
            "edit tests/refresh.rs".to_string(),
        ]
    );
}

/// `path` spelled relative to the current directory, by climbing to the filesystem root.
fn relative_to_cwd(path: &Path) -> std::path::PathBuf {
    use std::path::Component::Normal;
    let cwd = std::env::current_dir().unwrap();
    let mut rel = std::path::PathBuf::new();
    for _ in cwd.components().filter(|c| matches!(c, Normal(_))) {
        rel.push("..");
    }
    rel.extend(path.components().filter(|c| matches!(c, Normal(_))));
    rel
}

// spec: LOOP-051
#[test]
fn loop_051_change_folder_is_in_scope_with_relative_root_and_absolute_spec_root() {
    use sj_core::agent_loop::watch::Watch;
    // Under the target dir, so it shares a drive with the current directory on Windows.
    let parent = Path::new(env!("CARGO_TARGET_TMPDIR"));
    let repo = scoped_repo_in(support::Repo::with_lib_in(parent, ""), false);
    let spec_root = repo.path().join("specjutsu");
    let root = relative_to_cwd(repo.path());
    assert!(root.is_relative() && root.join("Cargo.toml").exists());
    let mut watch = Watch::start(&root, &spec_root, Some("add-oauth-login"), 5).unwrap();
    assert!(watch.poll().unwrap().is_empty(), "first poll is a baseline");

    repo.write(
        "specjutsu/changes/add-oauth-login/tasks.md",
        &format!("{}\nNote.\n", scoped_tasks(false)),
    );
    let lines: Vec<String> = watch
        .poll()
        .unwrap()
        .iter()
        .map(|l| l.to_string())
        .collect();
    assert_eq!(
        lines,
        vec!["edit specjutsu/changes/add-oauth-login/tasks.md".to_string()]
    );
}

#[test]
fn loop_052_group_without_files_line_never_flags() {
    let repo = scoped_repo(true);
    let root = repo.path();
    let mut state = WatchState::new(root, &root.join("specjutsu"), change(root));
    assert!(texts(&mut state).is_empty(), "first poll is a baseline");

    repo.write("README.md", "# Demo\n");
    repo.write("src/billing/invoice.rs", "pub fn invoice() {}\n");
    let lines = edits_only(&mut state);
    assert_eq!(
        lines,
        vec![
            "edit README.md".to_string(),
            "edit src/billing/invoice.rs".to_string(),
        ]
    );
}

#[test]
fn loop_053_five_red_runs_in_a_row_print_stuck_once() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let mut state =
        WatchState::new(root, &root.join("specjutsu"), change(root)).with_stuck_after(5);
    assert!(texts(&mut state).is_empty(), "first poll is a baseline");

    let mut feed = Vec::new();
    for ts in 1..=6 {
        ledger::append(root, &[record(ts, LedgerResult::Failed)]).unwrap();
        feed.push(texts(&mut state));
    }
    let stuck = "⚠ stuck AUTH-005 red 5 runs in a row".to_string();
    for (i, lines) in feed.iter().enumerate() {
        let expected = if i == 4 {
            vec!["test AUTH-005 failed".to_string(), stuck.clone()]
        } else {
            vec!["test AUTH-005 failed".to_string()]
        };
        assert_eq!(lines, &expected, "poll after record {}", i + 1);
    }
}

const STUCK_AUTH_005: &str = "⚠ stuck AUTH-005 red 5 runs in a row";

/// A run on which one test of AUTH-005 fails and then another passes.
fn failing_beside_passing(ts: u64) -> Vec<Record> {
    let ids: &[&str] = &["AUTH-005"];
    run_of(
        ts,
        None,
        &[
            ("auth_005_rejects_expired", ids, LedgerResult::Failed),
            ("auth_005_refresh", ids, LedgerResult::Passed),
        ],
    )
}

#[test]
fn loop_256_a_passing_test_beside_a_failing_one_does_not_end_the_streak() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let mut state =
        WatchState::new(root, &root.join("specjutsu"), change(root)).with_stuck_after(5);
    assert!(texts(&mut state).is_empty(), "first poll is a baseline");

    for ts in 1..=5 {
        ledger::append(root, &failing_beside_passing(ts)).unwrap();
        let expected: &[&str] = match ts {
            5 => &["test AUTH-005 failed", STUCK_AUTH_005],
            _ => &["test AUTH-005 failed"],
        };
        assert_eq!(texts(&mut state), expected, "poll after run {ts}");
    }
}

#[test]
fn loop_257_several_failing_tests_in_one_run_count_once() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let ids: &[&str] = &["AUTH-005"];
    let five_failing = [
        "auth_005_refresh",
        "auth_005_rejects_expired",
        "auth_005_rejects_revoked",
        "auth_005_rotates_the_token",
        "auth_005_allows_clock_skew",
    ]
    .map(|test| (test, ids, LedgerResult::Failed));
    let mut state =
        WatchState::new(root, &root.join("specjutsu"), change(root)).with_stuck_after(5);
    assert!(texts(&mut state).is_empty(), "first poll is a baseline");

    for ts in 1..=5 {
        ledger::append(root, &run_of(ts, None, &five_failing)).unwrap();
        let expected: &[&str] = match ts {
            5 => &["test AUTH-005 failed", STUCK_AUTH_005],
            _ => &["test AUTH-005 failed"],
        };
        assert_eq!(texts(&mut state), expected, "poll after run {ts}");
    }
}

#[test]
fn loop_259_a_streak_from_before_watch_starts_prints_only_after_a_new_one() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let ids: &[&str] = &["AUTH-005"];
    for ts in 1..=5 {
        ledger::append(root, &failing_beside_passing(ts)).unwrap();
    }
    let mut state =
        WatchState::new(root, &root.join("specjutsu"), change(root)).with_stuck_after(5);
    assert!(texts(&mut state).is_empty(), "first poll is a baseline");

    ledger::append(root, &failing_beside_passing(6)).unwrap();
    assert_eq!(texts(&mut state), ["test AUTH-005 failed"], "the 6th run");

    let whole = run_of(
        7,
        Some(ids),
        &[("auth_005_refresh", ids, LedgerResult::Passed)],
    );
    ledger::append(root, &whole).unwrap();
    assert_eq!(texts(&mut state), ["test AUTH-005 passed (was failed)"]);

    for ts in 8..=12 {
        ledger::append(root, &failing_beside_passing(ts)).unwrap();
        let expected: &[&str] = match ts {
            8 => &["test AUTH-005 failed (was passed)"],
            12 => &["test AUTH-005 failed", STUCK_AUTH_005],
            _ => &["test AUTH-005 failed"],
        };
        assert_eq!(texts(&mut state), expected, "poll after run {ts}");
    }
}

#[test]
fn loop_047_no_open_change_waits_for_one() {
    use sj_core::agent_loop::watch::Watch;
    let repo = support::Repo::with_lib("");
    let root = repo.path();
    let spec_root = root.join("specjutsu");
    let mut watch = Watch::start(root, &spec_root, None, 5).unwrap();
    let poll = |w: &mut Watch| -> Vec<String> {
        w.poll().unwrap().iter().map(|l| l.to_string()).collect()
    };
    assert_eq!(
        poll(&mut watch),
        vec!["no open changes, waiting".to_string()]
    );
    assert!(poll(&mut watch).is_empty(), "the waiting line prints once");

    repo.write(
        "specjutsu/changes/add-oauth-login/tasks.md",
        "# Tasks\n\n## 1. Tokens\n\n- [ ] 1.1 Refresh\n",
    );
    assert!(
        poll(&mut watch).is_empty(),
        "the change's first poll is a baseline"
    );

    repo.write("src/auth/refresh.rs", "pub fn refresh() {}\n");
    assert_eq!(
        poll(&mut watch),
        vec!["edit src/auth/refresh.rs".to_string()]
    );
}
