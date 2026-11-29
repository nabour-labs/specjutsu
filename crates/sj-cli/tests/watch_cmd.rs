//! `sj watch` CLI scenarios (specjutsu/changes/watch-feed).

#[path = "../../sj-core/tests/support/mod.rs"]
mod support;

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use assert_cmd::Command;
use predicates::prelude::*;
use support::Repo;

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

#[test]
fn loop_048_watch_runs_no_tests_and_records_nothing() {
    let repo = Repo {
        dir: tempfile::tempdir().unwrap(),
    };
    repo.git(&["init", "-q", "-b", "main"]);
    let root = repo.path().to_path_buf();
    // The suite's command leaves a marker if anything starts it.
    let marker = root.join("started.marker");
    let command = if cfg!(windows) {
        format!(r#"type nul > "{}""#, marker.display())
    } else {
        format!(r#"touch "{}""#, marker.display())
    };
    repo.write(
        "specjutsu.toml",
        &format!(
            "schema = 1\n\n[[package]]\npath = \"svc\"\nsources = [\"svc/src/**\"]\n\n\
             [[package.suite]]\nrunner = \"junit\"\ntests = [\"svc/tests/**\"]\n\
             command = '{command}'\nreport = \"build/junit.xml\"\n"
        ),
    );
    repo.write(
        "specjutsu/changes/add-oauth-login/tasks.md",
        "# Tasks\n\n## 1. Login\n\n- [ ] 1.1 Sign in (SVC-001)\n",
    );
    repo.write("svc/tests/a.test.js", "it(\"SVC-001 works\", () => {})\n");
    repo.write("svc/src/login.js", "export const v = 0;\n");
    let ledger = r#"{"v":1,"run":"1-1","ts":1,"tree":"aaaa","test":"svc_001_works","ids":["SVC-001"],"result":"failed"}"#;
    repo.write(".specjutsu/ledger/runs.jsonl", &format!("{ledger}\n"));
    repo.write(
        ".specjutsu/ledger/gain.jsonl",
        "{\"v\":1,\"command\":\"test\",\"ts\":\"2026-11-22T10:00:00Z\",\"printed\":100,\"raw\":4000}\n",
    );
    repo.commit("base");
    let read = |rel: &str| std::fs::read(root.join(rel)).unwrap();
    let ledger_before = read(".specjutsu/ledger/runs.jsonl");
    let gain_before = read(".specjutsu/ledger/gain.jsonl");

    // Files keep changing until `sj` exits, so some change falls between two polls however
    // long the binary takes to start and take its baseline.
    let stop = Arc::new(AtomicBool::new(false));
    let writer = {
        let (root, stop) = (root.clone(), Arc::clone(&stop));
        std::thread::spawn(move || {
            let mut n = 1u64;
            while !stop.load(Ordering::Relaxed) {
                std::fs::write(
                    root.join("svc/src/login.js"),
                    format!("export const v = {n};\n"),
                )
                .unwrap();
                n += 1;
                std::thread::sleep(Duration::from_millis(200));
            }
        })
    };
    let out = sj(
        &root,
        &[
            "watch",
            "add-oauth-login",
            "--interval",
            "1",
            "--polls",
            "3",
        ],
    )
    .timeout(Duration::from_secs(30))
    .output()
    .unwrap();
    stop.store(true, Ordering::Relaxed);
    writer.join().unwrap();

    let stdout = String::from_utf8_lossy(&out.stdout);
    assert_eq!(
        out.status.code(),
        Some(0),
        "stdout: {stdout}\nstderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        stdout.contains("edit svc/src/login.js"),
        "polls ran: {stdout}"
    );
    for line in stdout.lines().filter(|l| !l.is_empty()) {
        assert!(
            starts_with_hh_mm_ss(line),
            "no HH:MM:SS timestamp: {line:?}"
        );
    }
    assert!(!marker.exists(), "a test command was started");
    assert_eq!(read(".specjutsu/ledger/runs.jsonl"), ledger_before);
    assert_eq!(read(".specjutsu/ledger/gain.jsonl"), gain_before);
}

/// Whether `line` starts with `HH:MM:SS ` (two digits, colon, two digits, colon, two digits).
fn starts_with_hh_mm_ss(line: &str) -> bool {
    let b = line.as_bytes();
    b.len() > 9
        && [0, 1, 3, 4, 6, 7].iter().all(|&i| b[i].is_ascii_digit())
        && b[2] == b':'
        && b[5] == b':'
        && b[8] == b' '
}

// spec: LOOP-048
#[cfg(unix)]
#[test]
fn loop_048_ctrl_c_exits_0() {
    use std::io::BufRead;
    use std::process::{Command, Stdio};

    let repo = Repo::with_lib("");
    repo.write(
        "specjutsu/changes/add-oauth-login/tasks.md",
        "# Tasks\n\n## 1. Login\n\n- [ ] 1.1 Sign in\n",
    );
    repo.commit("change");
    let mut child = Command::new(assert_cmd::cargo::cargo_bin("sj"))
        .args(["watch", "add-oauth-login", "--interval", "1", "--root"])
        .arg(repo.path())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let stdout = child.stdout.take().unwrap();
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        for line in std::io::BufReader::new(stdout)
            .lines()
            .map_while(Result::ok)
        {
            let _ = tx.send(line);
        }
    });
    // Keep a file changing until an edit line shows the poll loop runs, so the Ctrl-C
    // handler, installed before the first poll, is in place.
    let stop = Arc::new(AtomicBool::new(false));
    let writer = {
        let (root, stop) = (repo.path().to_path_buf(), Arc::clone(&stop));
        std::thread::spawn(move || {
            let mut n = 1u64;
            while !stop.load(Ordering::Relaxed) {
                std::fs::write(root.join("src/lib.rs"), format!("// {n}\n")).unwrap();
                n += 1;
                std::thread::sleep(Duration::from_millis(200));
            }
        })
    };
    let deadline = std::time::Instant::now() + Duration::from_secs(30);
    let looping = loop {
        let left = deadline.saturating_duration_since(std::time::Instant::now());
        match rx.recv_timeout(left) {
            Ok(line) if line.contains(" edit ") => break true,
            Ok(_) => {}
            Err(_) => break false,
        }
    };
    stop.store(true, Ordering::Relaxed);
    writer.join().unwrap();
    if !looping {
        child.kill().unwrap();
        panic!("no edit line within 30s");
    }

    // SAFETY: sends SIGINT to the child we spawned.
    assert_eq!(
        unsafe { libc::kill(child.id() as libc::pid_t, libc::SIGINT) },
        0
    );
    let deadline = std::time::Instant::now() + Duration::from_secs(10);
    let status = loop {
        if let Some(status) = child.try_wait().unwrap() {
            break status;
        }
        if std::time::Instant::now() > deadline {
            child.kill().unwrap();
            panic!("sj watch did not exit after SIGINT");
        }
        std::thread::sleep(Duration::from_millis(50));
    };
    assert_eq!(status.code(), Some(0), "{status:?}");
}
