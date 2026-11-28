//! `sj watch` CLI scenarios: usage errors that exit 2 (specjutsu/changes/watch-feed).

use std::path::Path;

use assert_cmd::Command;
use predicates::prelude::*;

fn sj(root: &Path, args: &[&str]) -> Command {
    let mut c = Command::cargo_bin("sj").unwrap();
    c.args(args).arg("--root").arg(root);
    c
}

#[test]
fn loop_046_several_open_changes_need_a_name() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    for name in ["add-oauth-login", "fix-logout"] {
        let p = root.join("specjutsu/changes").join(name);
        std::fs::create_dir_all(&p).unwrap();
        std::fs::write(p.join("tasks.md"), "# Tasks\n\n## 1. A\n\n- [ ] 1.1 One\n").unwrap();
    }
    sj(root, &["watch"])
        .assert()
        .code(2)
        .stderr(predicate::str::contains(
            "several open changes: add-oauth-login, fix-logout; name one",
        ));
}

#[test]
fn loop_049_zero_interval_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    sj(dir.path(), &["watch", "--interval", "0"])
        .assert()
        .code(2)
        .stderr(predicate::str::contains(
            "--interval must be a whole number of seconds, at least 1",
        ));
}
