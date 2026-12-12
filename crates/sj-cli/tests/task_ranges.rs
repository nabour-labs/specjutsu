//! `sj task done` with several tasks, ranges and `all`
//! (specjutsu/changes/infer-drafts-and-task-ranges, LOOP-068..072).

use std::path::Path;

use assert_cmd::Command;

fn put(root: &Path, rel: &str, content: &str) {
    let p = root.join(rel);
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, content).unwrap();
}

fn sj(root: &Path, args: &[&str]) -> Command {
    let mut c = Command::cargo_bin("sj").unwrap();
    c.args(args).arg("--root").arg(root);
    c
}

const TASKS: &str = "# Tasks

## 1. Cart

- [ ] 1.1 Add an item (CART-001)
- [ ] 1.2 Remove an item (CART-002)
- [ ] 1.3 Empty the cart (CART-003)

## 2. Docs

- [ ] 2.1 Cart docs (no-scenario: docs)
";

/// Change `c` with open tasks 1.1, 1.2, 1.3 and 2.1, in `mode`.
fn project(mode: &str) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    put(
        root,
        "specjutsu.toml",
        &format!("schema = 1\nmode = \"{mode}\"\n"),
    );
    let mut delta = String::from(
        "## ADDED Requirements\n\n### Requirement: Cart\nThe system SHALL keep a cart.\n\n",
    );
    for (id, name) in [
        ("CART-001", "Add an item"),
        ("CART-002", "Remove an item"),
        ("CART-003", "Empty the cart"),
    ] {
        delta.push_str(&format!(
            "#### Scenario: {id} {name}\n- **WHEN** the shopper asks to {name}\n- **THEN** {id} holds\n\n"
        ));
    }
    put(root, "openspec/changes/c/proposal.md", "## Why\n\nCart.\n");
    put(root, "openspec/changes/c/specs/cart/spec.md", &delta);
    put(root, "openspec/changes/c/tasks.md", TASKS);
    dir
}

fn tasks_file(root: &Path) -> std::path::PathBuf {
    root.join("openspec/changes/c/tasks.md")
}

fn checked(numbers: &[&str]) -> String {
    let mut s = TASKS.to_string();
    for n in numbers {
        s = s.replace(&format!("- [ ] {n} "), &format!("- [x] {n} "));
    }
    s
}

fn run(root: &Path, args: &[&str]) -> (i32, String) {
    let out = sj(root, args).output().unwrap();
    (
        out.status.code().unwrap(),
        String::from_utf8(out.stdout).unwrap() + &String::from_utf8(out.stderr).unwrap(),
    )
}

#[test]
fn loop_068_a_range_checks_every_task_in_it() {
    let dir = project("guided");
    let (code, out) = run(dir.path(), &["task", "done", "c", "1.1-1.3"]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("task: done 1.1 Add an item"), "{out}");
    assert!(out.contains("task: done 1.2 Remove an item"), "{out}");
    assert!(out.contains("task: done 1.3 Empty the cart"), "{out}");
    assert!(!out.contains("2.1"), "{out}");
    assert_eq!(
        std::fs::read_to_string(tasks_file(dir.path())).unwrap(),
        checked(&["1.1", "1.2", "1.3"])
    );
}

#[test]
fn loop_069_several_numbers_and_all() {
    let dir = project("guided");
    let (code, out) = run(dir.path(), &["task", "done", "c", "1.1", "2.1"]);
    assert_eq!(code, 0, "{out}");
    assert_eq!(
        std::fs::read_to_string(tasks_file(dir.path())).unwrap(),
        checked(&["1.1", "2.1"])
    );
    let (code, out) = run(dir.path(), &["task", "done", "c", "all"]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("task: done 1.2 Remove an item"), "{out}");
    assert!(out.contains("task: done 1.3 Empty the cart"), "{out}");
    assert!(!out.contains("1.1"), "{out}");
    assert!(!out.contains("2.1"), "{out}");
    assert_eq!(
        std::fs::read_to_string(tasks_file(dir.path())).unwrap(),
        checked(&["1.1", "1.2", "1.3", "2.1"])
    );
    // With nothing left open, `all` says so.
    let (code, out) = run(dir.path(), &["task", "done", "c", "all"]);
    assert_eq!(code, 0, "{out}");
    assert_eq!(out, "task: none open\n");
}

#[test]
fn loop_070_a_refused_task_in_a_batch_leaves_the_others_checked() {
    let dir = project("strict");
    let mut ledger = String::new();
    for (i, (tree, id, result)) in [
        ("t1", "CART-001", "failed"),
        ("t2", "CART-001", "passed"),
        ("t1", "CART-002", "passed"),
        ("t2", "CART-002", "passed"),
        ("t1", "CART-003", "failed"),
        ("t2", "CART-003", "passed"),
    ]
    .iter()
    .enumerate()
    {
        ledger.push_str(&format!(
            "{{\"v\":1,\"run\":\"r{i}\",\"ts\":{i},\"tree\":\"{tree}\",\"test\":\"t\",\"ids\":[\"{id}\"],\"result\":\"{result}\"}}\n"
        ));
    }
    put(dir.path(), ".specjutsu/ledger/runs.jsonl", &ledger);
    let (code, out) = run(dir.path(), &["task", "done", "c", "1.1-1.3"]);
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("task: done 1.1 Add an item"), "{out}");
    assert!(out.contains("task: refused"), "{out}");
    assert!(
        out.contains("unproven CART-002 (no red run recorded)"),
        "{out}"
    );
    assert!(out.contains("task: done 1.3 Empty the cart"), "{out}");
    assert_eq!(
        std::fs::read_to_string(tasks_file(dir.path())).unwrap(),
        checked(&["1.1", "1.3"])
    );
}

#[test]
fn loop_071_an_unknown_task_number_checks_nothing() {
    let dir = project("guided");
    let (code, out) = run(dir.path(), &["task", "done", "c", "1.1-1.9"]);
    assert_eq!(code, 2, "{out}");
    assert!(out.contains("no task 1.9"), "{out}");
    for (spec, why) in [
        ("1.1-", "range 1.1- has no end"),
        ("-1.3", "range -1.3 has no start"),
    ] {
        let (code, out) = run(dir.path(), &["task", "done", "c", spec]);
        assert_eq!(code, 2, "{out}");
        assert!(out.contains(why), "{out}");
    }
    assert_eq!(
        std::fs::read_to_string(tasks_file(dir.path())).unwrap(),
        TASKS
    );
}

#[test]
fn loop_072_a_reversed_range_checks_nothing() {
    let dir = project("guided");
    let (code, out) = run(dir.path(), &["task", "done", "c", "1.3-1.1"]);
    assert_eq!(code, 2, "{out}");
    assert!(out.contains("range 1.3-1.1 runs backwards"), "{out}");
    assert_eq!(
        std::fs::read_to_string(tasks_file(dir.path())).unwrap(),
        TASKS
    );
}
