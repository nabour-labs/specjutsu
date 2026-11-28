//! `sj watch` core: lines from successive ledger and tasks.md states
//! (specjutsu/changes/watch-feed).

mod support;

use std::path::Path;

use sj_core::agent_loop::watch::WatchState;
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

#[test]
fn loop_043_recorded_run_prints_its_result_change() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    ledger::append(root, &[record(1, LedgerResult::Failed)]).unwrap();
    let mut state = WatchState::new(root, change(root));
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
    let mut state = WatchState::new(root, ch);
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

#[test]
fn loop_045_edited_file_prints_once_dirty_at_start_stays_quiet() {
    let repo = support::Repo::with_lib("");
    repo.write("src/auth/token.rs", "pub fn token() {}\n");
    repo.commit("token");
    let root = repo.path();
    repo.write("src/auth/token.rs", "pub fn token() -> u32 { 1 }\n");
    let mut state = WatchState::new(root, change(root));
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
    let mut state = WatchState::new(&root, change(&root));
    assert!(texts(&mut state).is_empty(), "first poll is a baseline");

    repo.write("app/src/auth/refresh.rs", "pub fn refresh() {}\n");
    repo.write("other/x.rs", "pub fn x() -> u8 { 1 }\n");
    let lines = texts(&mut state);
    assert_eq!(lines, vec!["edit src/auth/refresh.rs".to_string()]);
}
