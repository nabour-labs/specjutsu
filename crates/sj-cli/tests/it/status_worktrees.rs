//! `sj status --worktrees` (specjutsu/changes/status-across-worktrees): one block per git
//! worktree, each read from that worktree's own changes and ledger.

use std::path::{Path, PathBuf};
use std::process::Command as Std;

use assert_cmd::Command;

fn put(root: &Path, rel: &str, content: &str) {
    let p = root.join(rel);
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, content).unwrap();
}

fn git(dir: &Path, args: &[&str]) {
    let out = Std::new("git")
        .args([
            "-c",
            "user.name=fixture",
            "-c",
            "user.email=fixture@example.com",
        ])
        .args(["-c", "commit.gpgsign=false", "-c", "core.autocrlf=false"])
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

/// An open change `name` whose delta adds `ids` and whose tasks.md is `tasks`.
fn change(root: &Path, name: &str, ids: &[&str], tasks: &str) {
    let mut delta = String::from(
        "## ADDED Requirements\n\n### Requirement: Work\nThe system SHALL do the work.\n\n",
    );
    for id in ids {
        delta.push_str(&format!(
            "#### Scenario: {id} Step {id}\n- **WHEN** {id} runs\n- **THEN** {id} holds\n\n"
        ));
    }
    put(
        root,
        &format!("openspec/changes/{name}/proposal.md"),
        "## Why\n\nWork.\n",
    );
    put(
        root,
        &format!("openspec/changes/{name}/specs/work/spec.md"),
        &delta,
    );
    put(root, &format!("openspec/changes/{name}/tasks.md"), tasks);
}

/// Ledger lines in `root`'s own ledger: (tree, ID, result).
fn ledger(root: &Path, records: &[(&str, &str, &str)]) {
    let mut s = String::new();
    for (i, (tree, id, result)) in records.iter().enumerate() {
        s.push_str(&format!(
            "{{\"v\":1,\"run\":\"r{i}\",\"ts\":{i},\"tree\":\"{tree}\",\"test\":\"t\",\"ids\":[\"{id}\"],\"result\":\"{result}\"}}\n"
        ));
    }
    put(root, ".specjutsu/ledger/runs.jsonl", &s);
}

/// `<tmp>/app` on `main` with no open change, `<tmp>/app-a` on `spec/a` with change `a`
/// (2 of 4 tasks checked, one proven scenario in its own ledger) and `<tmp>/app-b` on
/// `spec/b` with change `b` (0 of 3 tasks checked).
fn checkouts(tmp: &Path) -> PathBuf {
    let main = tmp.join("app");
    std::fs::create_dir_all(&main).unwrap();
    git(&main, &["init", "-q", "-b", "main"]);
    put(&main, "specjutsu.toml", "schema = 1\nmode = \"guided\"\n");
    put(&main, ".gitignore", ".specjutsu/\n");
    put(&main, "openspec/specs/.gitkeep", "");
    git(&main, &["add", "-A"]);
    git(&main, &["commit", "-q", "-m", "base"]);

    git(
        &main,
        &["worktree", "add", "-q", "../app-a", "-b", "spec/a"],
    );
    let a = tmp.join("app-a");
    change(
        &a,
        "a",
        &["WORK-001", "WORK-002", "WORK-003", "WORK-004"],
        "# Tasks\n\n- [x] 1.1 One (WORK-001)\n- [x] 1.2 Two (WORK-002)\n\
         - [ ] 1.3 Three (WORK-003)\n- [ ] 1.4 Four (WORK-004)\n",
    );
    ledger(
        &a,
        &[("t1", "WORK-001", "failed"), ("t2", "WORK-001", "passed")],
    );

    git(
        &main,
        &["worktree", "add", "-q", "../app-b", "-b", "spec/b"],
    );
    let b = tmp.join("app-b");
    change(
        &b,
        "b",
        &["WORK-011", "WORK-012", "WORK-013"],
        "# Tasks\n\n- [ ] 1.1 One (WORK-011)\n- [ ] 1.2 Two (WORK-012)\n\
         - [ ] 1.3 Three (WORK-013)\n",
    );
    main
}

/// The lines from `start` up to the next header in `headers`.
fn block(lines: &[String], start: usize, headers: &[usize]) -> String {
    let end = headers
        .iter()
        .copied()
        .filter(|&h| h > start)
        .min()
        .unwrap_or(lines.len());
    lines[start..end].join("\n")
}

// spec: LOOP-180
#[test]
fn loop_180_each_worktree_shows_its_own_changes_and_ledger() {
    let tmp = tempfile::tempdir().unwrap();
    let tmp = tmp.path().canonicalize().unwrap();
    let main = checkouts(&tmp);

    let out = Command::cargo_bin("sj")
        .unwrap()
        .args(["status", "--worktrees"])
        .current_dir(&main)
        .output()
        .unwrap();
    let text = String::from_utf8(out.stdout).unwrap();
    assert_eq!(
        out.status.code(),
        Some(0),
        "{text}\n{}",
        String::from_utf8_lossy(&out.stderr)
    );

    // Whitespace runs collapse so column padding doesn't matter.
    let lines: Vec<String> = text
        .lines()
        .map(|l| l.split_whitespace().collect::<Vec<_>>().join(" "))
        .collect();
    let find = |pred: &dyn Fn(&str) -> bool, what: &str| {
        lines
            .iter()
            .position(|l| pred(l))
            .unwrap_or_else(|| panic!("no block for {what}:\n{text}"))
    };
    let a = find(
        &|l| l.contains("../app-a") && l.contains("spec/a"),
        "../app-a (spec/a)",
    );
    let b = find(
        &|l| l.contains("../app-b") && l.contains("spec/b"),
        "../app-b (spec/b)",
    );
    let m = find(
        &|l| l.contains("main") && !l.contains("../app-a") && !l.contains("../app-b"),
        "main",
    );
    let headers = [m, a, b];

    let main_block = block(&lines, m, &headers);
    assert!(
        main_block.contains("no open changes"),
        "main block:\n{main_block}\n\n{text}"
    );

    let a_block = block(&lines, a, &headers);
    assert!(
        a_block.contains("a 2/4 tasks"),
        "../app-a block:\n{a_block}\n\n{text}"
    );
    assert!(
        a_block.contains("1 proven"),
        "../app-a block:\n{a_block}\n\n{text}"
    );

    let b_block = block(&lines, b, &headers);
    assert!(
        b_block.contains("b 0/3 tasks"),
        "../app-b block:\n{b_block}\n\n{text}"
    );
}

// spec: LOOP-181
#[test]
fn loop_181_a_worktree_whose_folder_is_gone_is_reported() {
    let tmp = tempfile::tempdir().unwrap();
    let tmp = tmp.path().canonicalize().unwrap();
    let main = checkouts(&tmp);
    git(
        &main,
        &["worktree", "add", "-q", "../app-c", "-b", "spec/c"],
    );
    std::fs::remove_dir_all(tmp.join("app-c")).unwrap();

    let out = Command::cargo_bin("sj")
        .unwrap()
        .args(["status", "--worktrees"])
        .current_dir(&main)
        .output()
        .unwrap();
    let text = String::from_utf8(out.stdout).unwrap();
    assert_eq!(
        out.status.code(),
        Some(0),
        "{text}\n{}",
        String::from_utf8_lossy(&out.stderr)
    );

    let lines: Vec<String> = text
        .lines()
        .map(|l| l.split_whitespace().collect::<Vec<_>>().join(" "))
        .collect();
    let find = |pred: &dyn Fn(&str) -> bool, what: &str| {
        lines
            .iter()
            .position(|l| pred(l))
            .unwrap_or_else(|| panic!("no block for {what}:\n{text}"))
    };
    let a = find(
        &|l| l.contains("../app-a") && l.contains("spec/a"),
        "../app-a (spec/a)",
    );
    let b = find(
        &|l| l.contains("../app-b") && l.contains("spec/b"),
        "../app-b (spec/b)",
    );
    let c = find(
        &|l| l.contains("../app-c") && l.contains("spec/c"),
        "../app-c (spec/c)",
    );
    let m = find(&|l| l.contains("main") && !l.contains("../app-"), "main");
    let headers = [m, a, b, c];

    let c_block = block(&lines, c, &headers);
    assert!(
        c_block.contains("missing (git worktree prune removes it)"),
        "../app-c block:\n{c_block}\n\n{text}"
    );

    // The other worktrees are still shown with their own changes.
    let a_block = block(&lines, a, &headers);
    assert!(
        a_block.contains("a 2/4 tasks"),
        "../app-a block:\n{a_block}\n\n{text}"
    );
    let b_block = block(&lines, b, &headers);
    assert!(
        b_block.contains("b 0/3 tasks"),
        "../app-b block:\n{b_block}\n\n{text}"
    );
    let main_block = block(&lines, m, &headers);
    assert!(
        main_block.contains("no open changes"),
        "main block:\n{main_block}\n\n{text}"
    );
}

fn json_out(dir: &Path, args: &[&str]) -> serde_json::Value {
    let out = Command::cargo_bin("sj")
        .unwrap()
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap();
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(
        out.status.success(),
        "sj {args:?}: {text}\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("sj {args:?}: {e}\n{text}"))
}

// spec: LOOP-182
#[test]
fn loop_182_json_lists_the_worktrees() {
    let tmp = tempfile::tempdir().unwrap();
    let tmp = tmp.path().canonicalize().unwrap();
    let main = checkouts(&tmp);

    let v = json_out(&main, &["status", "--worktrees", "--json"]);
    assert!(v.is_object(), "{v}");
    let worktrees = v["worktrees"].as_array().unwrap_or_else(|| panic!("{v}"));
    assert_eq!(worktrees.len(), 3, "{v}");

    for (branch, dir, current) in [
        ("main", tmp.join("app"), true),
        ("spec/a", tmp.join("app-a"), false),
        ("spec/b", tmp.join("app-b"), false),
    ] {
        let w = worktrees
            .iter()
            .find(|w| w["branch"] == branch)
            .unwrap_or_else(|| panic!("no worktree on {branch}: {v}"));
        for key in ["path", "branch", "current", "missing", "changes"] {
            assert!(w.get(key).is_some(), "{branch} has no {key}: {w}");
        }
        assert!(w["path"].is_string(), "{w}");
        assert_eq!(w["current"], current, "{w}");
        assert_eq!(w["missing"], false, "{w}");

        let own = json_out(&dir, &["status", "--json", "--root", dir.to_str().unwrap()]);
        assert_eq!(w["changes"], own, "{branch}");
    }
}

/// `<tmp>/app` on `main` and worktrees `../app-a`, `../app-b`, `../app-c`, each with one
/// open change whose task group has the given `Files:` line.
fn checkouts_with_files(tmp: &Path, files: &[(&str, &str)]) -> PathBuf {
    let main = tmp.join("app");
    std::fs::create_dir_all(&main).unwrap();
    git(&main, &["init", "-q", "-b", "main"]);
    put(&main, "specjutsu.toml", "schema = 1\nmode = \"guided\"\n");
    put(&main, ".gitignore", ".specjutsu/\n");
    put(&main, "openspec/specs/.gitkeep", "");
    git(&main, &["add", "-A"]);
    git(&main, &["commit", "-q", "-m", "base"]);

    for (i, (name, globs)) in files.iter().enumerate() {
        let rel = format!("../app-{name}");
        let branch = format!("spec/{name}");
        git(&main, &["worktree", "add", "-q", &rel, "-b", &branch]);
        let id = format!("WORK-{:03}", 100 + i);
        change(
            &tmp.join(format!("app-{name}")),
            name,
            &[&id],
            &format!("# Tasks\n\n## 1. Work\n\nFiles: {globs}\n\n- [ ] 1.1 Work ({id})\n"),
        );
    }
    main
}

// spec: LOOP-183
#[test]
fn loop_183_overlapping_globs_in_two_worktrees_are_named() {
    let tmp = tempfile::tempdir().unwrap();
    let tmp = tmp.path().canonicalize().unwrap();
    let main = checkouts_with_files(
        &tmp,
        &[
            ("a", "crates/sj-core/src/gain.rs, README.md"),
            ("b", "crates/sj-core/src/**"),
            ("c", "site/**"),
        ],
    );

    let out = Command::cargo_bin("sj")
        .unwrap()
        .args(["status", "--worktrees"])
        .current_dir(&main)
        .output()
        .unwrap();
    let text = String::from_utf8(out.stdout).unwrap();
    assert_eq!(
        out.status.code(),
        Some(0),
        "{text}\n{}",
        String::from_utf8_lossy(&out.stderr)
    );

    let lines: Vec<&str> = text.lines().map(str::trim).collect();
    assert!(
        lines.contains(&"overlap a b: crates/sj-core/src/gain.rs ~ crates/sj-core/src/**"),
        "{text}"
    );
    let overlaps: Vec<&&str> = lines.iter().filter(|l| l.starts_with("overlap ")).collect();
    assert!(
        overlaps.iter().all(|l| {
            let changes = l.split(':').next().unwrap();
            !changes.split_whitespace().skip(1).any(|c| c == "c")
        }),
        "an overlap line names c:\n{text}"
    );
}

// spec: LOOP-185
#[test]
fn loop_185_no_repeated_lines_and_no_change_against_itself() {
    let tmp = tempfile::tempdir().unwrap();
    let tmp = tmp.path().canonicalize().unwrap();
    let main = checkouts_with_files(&tmp, &[("b", "crates/sj-core/src/**")]);

    // Change `a` on `spec/a`, listing gain.rs in two task groups, committed so that
    // `../app-s` stacked on `spec/a` holds the same open change.
    git(
        &main,
        &["worktree", "add", "-q", "../app-a", "-b", "spec/a"],
    );
    let a = tmp.join("app-a");
    change(
        &a,
        "a",
        &["WORK-201", "WORK-202"],
        "# Tasks\n\n## 1. Gain\n\nFiles: crates/sj-core/src/gain.rs\n\n- [ ] 1.1 One (WORK-201)\n\n\
         ## 2. More gain\n\nFiles: crates/sj-core/src/gain.rs\n\n- [ ] 2.1 Two (WORK-202)\n",
    );
    git(&a, &["add", "-A"]);
    git(&a, &["commit", "-q", "-m", "change a"]);
    git(
        &main,
        &[
            "worktree", "add", "-q", "../app-s", "-b", "spec/s", "spec/a",
        ],
    );
    assert!(tmp.join("app-s/openspec/changes/a/tasks.md").is_file());

    let out = Command::cargo_bin("sj")
        .unwrap()
        .args(["status", "--worktrees"])
        .current_dir(&main)
        .output()
        .unwrap();
    let text = String::from_utf8(out.stdout).unwrap();
    assert_eq!(
        out.status.code(),
        Some(0),
        "{text}\n{}",
        String::from_utf8_lossy(&out.stderr)
    );

    let lines: Vec<&str> = text.lines().map(str::trim).collect();
    assert!(
        !lines.iter().any(|l| l.starts_with("overlap a a:")),
        "a change is compared with itself:\n{text}"
    );
    // Two worktrees hold `a` (`../app-a` and `../app-s`): the line once for each.
    let n = lines
        .iter()
        .filter(|l| **l == "overlap a b: crates/sj-core/src/gain.rs ~ crates/sj-core/src/**")
        .count();
    assert_eq!(n, 2, "{text}");
}

// spec: LOOP-186
#[test]
fn loop_186_json_lists_the_overlaps() {
    let tmp = tempfile::tempdir().unwrap();
    let tmp = tmp.path().canonicalize().unwrap();
    let main = checkouts_with_files(
        &tmp,
        &[
            ("a", "crates/sj-core/src/gain.rs, README.md"),
            ("b", "crates/sj-core/src/**"),
            ("c", "site/**"),
        ],
    );

    let v = json_out(&main, &["status", "--worktrees", "--json"]);
    let overlaps = v["overlaps"].as_array().unwrap_or_else(|| panic!("{v}"));
    assert_eq!(overlaps.len(), 1, "{v}");
    assert_eq!(overlaps[0]["changes"], serde_json::json!(["a", "b"]), "{v}");
    assert_eq!(
        overlaps[0]["globs"],
        serde_json::json!(["crates/sj-core/src/gain.rs", "crates/sj-core/src/**"]),
        "{v}"
    );
}

// spec: LOOP-184
#[test]
fn loop_184_a_change_without_a_files_line_is_named() {
    let tmp = tempfile::tempdir().unwrap();
    let tmp = tmp.path().canonicalize().unwrap();
    let main = checkouts_with_files(&tmp, &[]);
    git(
        &main,
        &["worktree", "add", "-q", "../app-d", "-b", "spec/d"],
    );
    change(
        &tmp.join("app-d"),
        "d",
        &["WORK-301"],
        "# Tasks\n\n## 1. Work\n\n- [ ] 1.1 Work (WORK-301)\n",
    );

    let out = Command::cargo_bin("sj")
        .unwrap()
        .args(["status", "--worktrees"])
        .current_dir(&main)
        .output()
        .unwrap();
    let text = String::from_utf8(out.stdout).unwrap();
    assert_eq!(
        out.status.code(),
        Some(0),
        "{text}\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        text.lines().any(|l| l.trim() == "no Files: line in d"),
        "{text}"
    );
}

/// A requirement block with one scenario, as both `specs/` and a delta write it.
fn requirement(name: &str, id: &str) -> String {
    format!(
        "### Requirement: {name}\nThe system SHALL do it.\n\n\
         #### Scenario: {id} It is done\n- **WHEN** asked\n- **THEN** it is done\n\n"
    )
}

/// A worktree `../app-<name>` on `spec/<name>`, cut from `main`'s HEAD, with the open change
/// `name`: its only delta spec is `delta`, for `capability`, and its one task group has
/// `Files: <globs>`.
fn worktree_with_delta(main: &Path, name: &str, globs: &str, capability: &str, delta: &str) {
    let rel = format!("../app-{name}");
    let branch = format!("spec/{name}");
    git(main, &["worktree", "add", "-q", &rel, "-b", &branch]);
    let root = main.parent().unwrap().join(format!("app-{name}"));
    let dir = format!("openspec/changes/{name}");
    put(&root, &format!("{dir}/proposal.md"), "## Why\n\nWork.\n");
    put(&root, &format!("{dir}/specs/{capability}/spec.md"), delta);
    put(
        &root,
        &format!("{dir}/tasks.md"),
        &format!("# Tasks\n\n## 1. Work\n\nFiles: {globs}\n\n- [ ] 1.1 Work (AUTH-001)\n"),
    );
}

/// Whether `line` is an `overlap <x> <y>: ...` line with `change` as `<x>` or `<y>`.
fn overlap_names(line: &str, change: &str) -> bool {
    line.strip_prefix("overlap ")
        .and_then(|l| l.split(':').next())
        .is_some_and(|pair| pair.split_whitespace().any(|c| c == change))
}

// spec: LOOP-214
#[test]
fn loop_214_two_changes_editing_the_same_requirement_are_named() {
    let tmp = tempfile::tempdir().unwrap();
    let tmp = tmp.path().canonicalize().unwrap();
    let main = checkouts_with_files(&tmp, &[]);
    let expire = requirement("Login tokens expire", "AUTH-001");
    let logout = requirement("Logout", "AUTH-002");
    put(
        &main,
        "openspec/specs/auth/spec.md",
        &format!("# auth\n\n## Purpose\n\nSigning in.\n\n## Requirements\n\n{expire}{logout}"),
    );
    git(&main, &["add", "-A"]);
    git(&main, &["commit", "-q", "-m", "auth spec"]);

    worktree_with_delta(
        &main,
        "a",
        "src/a.rs",
        "auth",
        &format!("## MODIFIED Requirements\n\n{expire}{logout}"),
    );
    worktree_with_delta(
        &main,
        "b",
        "src/b.rs",
        "auth",
        "## REMOVED Requirements\n\n### Requirement: Login tokens expire\n\
         **Reason**: Sessions replace tokens.\n**Migration**: none needed.\n\n\
         ## RENAMED Requirements\n\n- FROM: `### Requirement: Logout`\n\
         - TO: `### Requirement: Sign out`\n",
    );
    worktree_with_delta(
        &main,
        "c",
        "src/c.rs",
        "auth",
        &format!(
            "## ADDED Requirements\n\n{}",
            requirement("Passkeys", "AUTH-003")
        ),
    );

    let out = Command::cargo_bin("sj")
        .unwrap()
        .args(["status", "--worktrees"])
        .current_dir(&main)
        .output()
        .unwrap();
    let text = String::from_utf8(out.stdout).unwrap();
    assert_eq!(
        out.status.code(),
        Some(0),
        "{text}\n{}",
        String::from_utf8_lossy(&out.stderr)
    );

    let lines: Vec<&str> = text.lines().map(str::trim).collect();
    for want in [
        "overlap a b: requirement auth: Login tokens expire",
        "overlap a b: requirement auth: Logout",
    ] {
        assert!(lines.contains(&want), "no line `{want}`:\n{text}");
    }
    assert!(
        !lines.iter().any(|l| overlap_names(l, "c")),
        "an overlap line names c:\n{text}"
    );
}

// spec: LOOP-215
#[test]
fn loop_215_changed_files_no_files_line_lists_are_named() {
    let tmp = tempfile::tempdir().unwrap();
    let tmp = tmp.path().canonicalize().unwrap();
    let main = checkouts_with_files(&tmp, &[]);
    put(&main, "README.md", "# App\n");
    put(&main, "docs/a.md", "# A\n");
    git(&main, &["add", "-A"]);
    git(&main, &["commit", "-q", "-m", "docs"]);

    for (name, globs, id) in [
        ("a", "src/a.rs", "AUTH-001"),
        ("b", "README.md, docs/**", "AUTH-002"),
        ("c", "site/**", "AUTH-003"),
    ] {
        // A capability of its own for each change, so no requirement overlaps.
        worktree_with_delta(
            &main,
            name,
            globs,
            &format!("cap-{name}"),
            &format!(
                "## ADDED Requirements\n\n{}",
                requirement(&format!("Work of {name}"), id)
            ),
        );
    }

    let a = tmp.join("app-a");
    put(&a, "README.md", "# App\n\nFrom a.\n");
    put(&a, "src/a.rs", "pub fn a() {}\n");
    git(&a, &["add", "README.md", "src/a.rs"]);
    git(&a, &["commit", "-q", "-m", "work of a"]);
    put(&a, "docs/a.md", "# A\n\nEdited, not committed.\n");
    put(&a, "docs/b.md", "# B\n");
    put(&a, "docs/c.md", "# C\n");

    let c = tmp.join("app-c");
    put(&c, "README.md", "# App\n\nFrom c.\n");
    git(&c, &["add", "README.md"]);
    git(&c, &["commit", "-q", "-m", "work of c"]);

    let out = Command::cargo_bin("sj")
        .unwrap()
        .args(["status", "--worktrees"])
        .current_dir(&main)
        .output()
        .unwrap();
    let text = String::from_utf8(out.stdout).unwrap();
    assert_eq!(
        out.status.code(),
        Some(0),
        "{text}\n{}",
        String::from_utf8_lossy(&out.stderr)
    );

    let lines: Vec<&str> = text.lines().map(str::trim).collect();
    for want in [
        "overlap a b: changed README.md, docs/a.md, docs/b.md +1 more",
        "overlap a c: changed README.md",
        "overlap b c: changed README.md",
    ] {
        let n = lines.iter().filter(|l| **l == want).count();
        assert_eq!(n, 1, "lines `{want}`:\n{text}");
    }
    // `a` lists src/a.rs itself, so it is not an unlisted changed file.
    assert!(
        !lines
            .iter()
            .any(|l| l.contains(": changed ") && l.contains("src/a.rs")),
        "a changed line names src/a.rs:\n{text}"
    );
}

/// Commits the open change `name` in its worktree `root`, then archives it as `sj archive`
/// leaves it: its folder moved under `changes/archive/`, committed on the branch.
fn commit_and_archive(root: &Path, name: &str) {
    git(root, &["add", "-A"]);
    git(root, &["commit", "-q", "-m", "open change"]);
    let open = format!("openspec/changes/{name}");
    let archived = format!("openspec/changes/archive/2026-01-02-{name}");
    std::fs::create_dir_all(root.join("openspec/changes/archive")).unwrap();
    git(root, &["mv", &open, &archived]);
    git(root, &["commit", "-q", "-m", "archive the change"]);
    assert!(!root.join(&open).exists());
    assert!(root.join(&archived).join("tasks.md").is_file());
}

/// What `sj status --worktrees` prints in `dir`, which must exit 0.
fn worktrees_text(dir: &Path) -> String {
    let out = Command::cargo_bin("sj")
        .unwrap()
        .args(["status", "--worktrees"])
        .current_dir(dir)
        .output()
        .unwrap();
    let text = String::from_utf8(out.stdout).unwrap();
    assert_eq!(
        out.status.code(),
        Some(0),
        "{text}\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
    text
}

/// The `overlap` lines of `text`, in order.
fn overlap_lines(text: &str) -> Vec<&str> {
    text.lines()
        .map(str::trim)
        .filter(|l| l.starts_with("overlap "))
        .collect()
}

// spec: LOOP-216
#[test]
fn loop_216_a_change_archived_on_an_unmerged_branch_still_counts() {
    let tmp = tempfile::tempdir().unwrap();
    let tmp = tmp.path().canonicalize().unwrap();
    let main = checkouts_with_files(&tmp, &[]);
    let old = "openspec/changes/archive/2025-12-01-old";
    put(
        &main,
        &format!("{old}/proposal.md"),
        "## Why\n\nOld work.\n",
    );
    put(
        &main,
        &format!("{old}/tasks.md"),
        "# Tasks\n\n## 1. Work\n\nFiles: src/x.rs\n\n- [x] 1.1 Work (OLD-001)\n",
    );
    git(&main, &["add", "-A"]);
    git(&main, &["commit", "-q", "-m", "archived old"]);

    // `a` lists src/a.rs itself: only an open change's own globs are left out.
    for (name, globs, id) in [("a", "src/a.rs", "AUTH-001"), ("b", "src/**", "AUTH-002")] {
        worktree_with_delta(
            &main,
            name,
            globs,
            &format!("cap-{name}"),
            &format!(
                "## ADDED Requirements\n\n{}",
                requirement(&format!("Work of {name}"), id)
            ),
        );
    }
    let a = tmp.join("app-a");
    put(&a, "src/a.rs", "pub fn a() {}\n");
    commit_and_archive(&a, "a");

    // No change of its own: `old` was archived before this branch's merge-base.
    git(&main, &["worktree", "add", "-q", "../app-x", "-b", "fix/x"]);
    let x = tmp.join("app-x");
    put(&x, "src/x.rs", "pub fn x() {}\n");
    put(
        &x,
        &format!("{old}/proposal.md"),
        "## Why\n\nOld work, typo fixed.\n",
    );
    git(&x, &["add", "-A"]);
    git(&x, &["commit", "-q", "-m", "fix x"]);

    // The only overlap line: nothing for `old`, and src/x.rs, which `b`'s glob matches too,
    // belongs to no change.
    let text = worktrees_text(&main);
    assert_eq!(
        overlap_lines(&text),
        ["overlap a b: changed src/a.rs"],
        "{text}"
    );

    git(&main, &["merge", "-q", "--no-ff", "--no-edit", "spec/a"]);
    let text = worktrees_text(&main);
    assert!(
        overlap_lines(&text).is_empty(),
        "an overlap after the merge:\n{text}"
    );
}

// spec: LOOP-222
#[test]
fn loop_222_a_requirement_edited_by_a_change_archived_on_an_unmerged_branch_is_named() {
    let tmp = tempfile::tempdir().unwrap();
    let tmp = tmp.path().canonicalize().unwrap();
    let main = checkouts_with_files(&tmp, &[]);
    let expire = requirement("Login tokens expire", "AUTH-001");
    put(
        &main,
        "openspec/specs/auth/spec.md",
        &format!("# auth\n\n## Purpose\n\nSigning in.\n\n## Requirements\n\n{expire}"),
    );
    git(&main, &["add", "-A"]);
    git(&main, &["commit", "-q", "-m", "auth spec"]);

    let delta = format!("## MODIFIED Requirements\n\n{expire}");
    worktree_with_delta(&main, "a", "src/a.rs", "auth", &delta);
    worktree_with_delta(&main, "b", "src/b.rs", "auth", &delta);
    commit_and_archive(&tmp.join("app-a"), "a");

    let want = "overlap a b: requirement auth: Login tokens expire";
    let text = worktrees_text(&main);
    assert_eq!(overlap_lines(&text), [want], "{text}");

    git(&main, &["merge", "-q", "--no-ff", "--no-edit", "spec/a"]);
    let text = worktrees_text(&main);
    assert!(
        !overlap_lines(&text).contains(&want),
        "still printed after the merge:\n{text}"
    );
}

/// The `changed files not compared` lines of `text`, sorted.
fn not_compared_lines(text: &str) -> Vec<&str> {
    let mut lines: Vec<&str> = text
        .lines()
        .map(str::trim)
        .filter(|l| l.starts_with("changed files not compared"))
        .collect();
    lines.sort_unstable();
    lines
}

// spec: LOOP-217
#[test]
fn loop_217_no_default_base_is_said_once() {
    let tmp = tempfile::tempdir().unwrap();
    let tmp = tmp.path().canonicalize().unwrap();
    let main = checkouts_with_files(
        &tmp,
        &[
            ("a", "crates/sj-core/src/gain.rs, README.md"),
            ("b", "crates/sj-core/src/**"),
            ("c", "site/**"),
        ],
    );
    // No remote, and neither `main` nor `master`: none of the default bases resolves.
    git(&main, &["branch", "-m", "main", "trunk"]);

    let text = worktrees_text(&main);
    assert_eq!(
        not_compared_lines(&text),
        ["changed files not compared: no base"],
        "{text}"
    );
    assert_eq!(
        overlap_lines(&text),
        ["overlap a b: crates/sj-core/src/gain.rs ~ crates/sj-core/src/**"],
        "{text}"
    );

    let v = json_out(&main, &["status", "--worktrees", "--json"]);
    assert_eq!(
        v["not_compared"],
        serde_json::json!([{ "path": null, "reason": "no base" }]),
        "{v}"
    );
}

// spec: LOOP-224
#[test]
fn loop_224_a_worktree_that_cannot_be_compared_is_named() {
    let tmp = tempfile::tempdir().unwrap();
    let tmp = tmp.path().canonicalize().unwrap();
    let main = checkouts_with_files(&tmp, &[("a", "src/a.rs")]);
    let a = tmp.join("app-a");
    put(&a, "src/a.rs", "pub fn a() {}\n");
    git(&a, &["add", "-A"]);
    git(&a, &["commit", "-q", "-m", "work of a"]);

    // Stacked on `spec/a`, so it holds the folder and the file of `a` as well as its own.
    git(
        &main,
        &[
            "worktree", "add", "-q", "../app-s", "-b", "spec/s", "spec/a",
        ],
    );
    let s = tmp.join("app-s");
    change(
        &s,
        "s",
        &["WORK-201"],
        "# Tasks\n\n## 1. Work\n\nFiles: src/s.rs\n\n- [ ] 1.1 Work (WORK-201)\n",
    );
    put(&s, "src/s.rs", "pub fn s() {}\n");
    git(&s, &["add", "-A"]);
    git(&s, &["commit", "-q", "-m", "work of s"]);
    assert!(s.join("openspec/changes/a/tasks.md").is_file());

    // The same project files as `main`, in a root commit of their own.
    git(&main, &["worktree", "add", "-q", "--detach", "../app-o"]);
    let o = tmp.join("app-o");
    git(&o, &["checkout", "-q", "--orphan", "spec/o"]);
    put(&o, "src/o.rs", "pub fn o() {}\n");
    git(&o, &["add", "-A"]);
    git(&o, &["commit", "-q", "-m", "a history of its own"]);

    let text = worktrees_text(&main);
    assert_eq!(
        not_compared_lines(&text),
        [
            "changed files not compared in ../app-o: no merge-base with main",
            "changed files not compared in ../app-s: it works on a, s",
        ],
        "{text}"
    );
    assert!(overlap_lines(&text).is_empty(), "an overlap line:\n{text}");
}

/// `<tmp>/app` on `main`, whose committed specjutsu.toml has `[overlap] shared = <shared>`,
/// and a worktree `../app-<name>` for each change in `files` with its `Files:` globs. Each
/// change has a capability of its own, so no requirement overlaps.
fn checkouts_with_shared(tmp: &Path, shared: &str, files: &[(&str, &str)]) -> PathBuf {
    let main = checkouts_with_files(tmp, &[]);
    put(
        &main,
        "specjutsu.toml",
        &format!("schema = 1\nmode = \"guided\"\n\n[overlap]\nshared = {shared}\n"),
    );
    put(&main, "CHANGELOG.md", "# Changelog\n");
    git(&main, &["add", "-A"]);
    git(&main, &["commit", "-q", "-m", "shared files"]);

    for (i, (name, globs)) in files.iter().enumerate() {
        worktree_with_delta(
            &main,
            name,
            globs,
            &format!("cap-{name}"),
            &format!(
                "## ADDED Requirements\n\n{}",
                requirement(&format!("Work of {name}"), &format!("AUTH-{:03}", i + 1))
            ),
        );
    }
    main
}

/// The `shared` lines of `text`, in order.
fn shared_lines(text: &str) -> Vec<&str> {
    text.lines()
        .map(str::trim)
        .filter(|l| l.starts_with("shared "))
        .collect()
}

// spec: LOOP-218
#[test]
fn loop_218_a_shared_file_is_named_apart() {
    let tmp = tempfile::tempdir().unwrap();
    let tmp = tmp.path().canonicalize().unwrap();
    let main = checkouts_with_shared(
        &tmp,
        r#"["CHANGELOG.md", "docs/*.md"]"#,
        &[
            ("a", "CHANGELOG.md, docs/a.md, src/**"),
            ("b", "CHANGELOG.md, docs/**, src/b.rs"),
        ],
    );

    let text = worktrees_text(&main);
    assert_eq!(
        overlap_lines(&text),
        ["overlap a b: src/** ~ src/b.rs"],
        "{text}"
    );
    assert_eq!(
        shared_lines(&text),
        ["shared a b: CHANGELOG.md, docs/a.md"],
        "{text}"
    );
}

// spec: LOOP-225
#[test]
fn loop_225_a_shared_file_leaves_the_changed_line() {
    let tmp = tempfile::tempdir().unwrap();
    let tmp = tmp.path().canonicalize().unwrap();
    let main = checkouts_with_shared(
        &tmp,
        r#"["CHANGELOG.md"]"#,
        &[("a", "site/**"), ("b", "CHANGELOG.md, src/**")],
    );
    // Neither file is in the `Files:` of `a`.
    let a = tmp.join("app-a");
    put(&a, "CHANGELOG.md", "# Changelog\n\n- From a.\n");
    put(&a, "src/a.rs", "pub fn a() {}\n");
    git(&a, &["add", "CHANGELOG.md", "src/a.rs"]);
    git(&a, &["commit", "-q", "-m", "work of a"]);

    let text = worktrees_text(&main);
    assert_eq!(
        overlap_lines(&text),
        ["overlap a b: changed src/a.rs"],
        "{text}"
    );
    assert_eq!(shared_lines(&text), ["shared a b: CHANGELOG.md"], "{text}");
}

/// The lines after the worktree blocks of `text`, in order.
fn lines_after_blocks(text: &str) -> Vec<&str> {
    let (_, last) = text
        .trim_end()
        .rsplit_once("\n\n")
        .unwrap_or_else(|| panic!("no lines after the blocks:\n{text}"));
    last.lines().collect()
}

// spec: LOOP-219
#[test]
fn loop_219_the_lines_have_one_order_and_the_json_names_each_kind() {
    let tmp = tempfile::tempdir().unwrap();
    let tmp = tmp.path().canonicalize().unwrap();
    let main = checkouts_with_shared(&tmp, r#"["CHANGELOG.md"]"#, &[]);
    let delta = format!(
        "## MODIFIED Requirements\n\n{}",
        requirement("Login tokens expire", "AUTH-001")
    );
    worktree_with_delta(&main, "a", "CHANGELOG.md, src/ids.rs", "auth", &delta);
    worktree_with_delta(
        &main,
        "b",
        "CHANGELOG.md, docs/**, src/ids*",
        "auth",
        &delta,
    );
    git(
        &main,
        &["worktree", "add", "-q", "../app-d", "-b", "spec/d"],
    );
    change(
        &tmp.join("app-d"),
        "d",
        &["WORK-301"],
        "# Tasks\n\n## 1. Work\n\n- [ ] 1.1 Work (WORK-301)\n",
    );

    // `a` lists src/ids.rs but none of the four docs.
    let a = tmp.join("app-a");
    put(&a, "src/ids.rs", "pub fn ids() {}\n");
    for name in ["a", "b", "c", "d"] {
        put(&a, &format!("docs/{name}.md"), "# Doc\n");
    }
    git(&a, &["add", "-A"]);
    git(&a, &["commit", "-q", "-m", "work of a"]);

    // Stacked on `spec/a`, so it holds `a` too; src/s.rs meets no glob of `b`.
    git(
        &main,
        &[
            "worktree", "add", "-q", "../app-s", "-b", "spec/s", "spec/a",
        ],
    );
    let s = tmp.join("app-s");
    change(
        &s,
        "s",
        &["WORK-201"],
        "# Tasks\n\n## 1. Work\n\nFiles: src/s.rs\n\n- [ ] 1.1 Work (WORK-201)\n",
    );
    put(&s, "src/s.rs", "pub fn s() {}\n");
    git(&s, &["add", "-A"]);
    git(&s, &["commit", "-q", "-m", "work of s"]);

    // The glob pair once for each worktree holding `a`, everything else once.
    let text = worktrees_text(&main);
    assert_eq!(
        lines_after_blocks(&text),
        [
            "overlap a b: src/ids.rs ~ src/ids*",
            "overlap a b: src/ids.rs ~ src/ids*",
            "overlap a b: requirement auth: Login tokens expire",
            "overlap a b: changed docs/a.md, docs/b.md, docs/c.md +1 more",
            "shared a b: CHANGELOG.md",
            "no Files: line in d",
            "changed files not compared in ../app-s: it works on a, s",
        ],
        "{text}"
    );

    let v = json_out(&main, &["status", "--worktrees", "--json"]);
    let files = serde_json::json!({
        "changes": ["a", "b"], "kind": "files", "globs": ["src/ids.rs", "src/ids*"]
    });
    assert_eq!(
        v["overlaps"],
        serde_json::json!([
            files,
            files,
            {
                "changes": ["a", "b"],
                "kind": "requirement",
                "capability": "auth",
                "requirement": "Login tokens expire"
            },
            {
                "changes": ["a", "b"],
                "kind": "changed",
                "paths": ["docs/a.md", "docs/b.md", "docs/c.md", "docs/d.md"]
            },
        ]),
        "{v}"
    );
    assert_eq!(
        v["shared"],
        serde_json::json!([{ "changes": ["a", "b"], "paths": ["CHANGELOG.md"] }]),
        "{v}"
    );
    assert_eq!(v["no_files"], serde_json::json!(["d"]), "{v}");
    assert_eq!(
        v["not_compared"],
        serde_json::json!([{ "path": "../app-s", "reason": "it works on a, s" }]),
        "{v}"
    );
}

// spec: LOOP-219
#[test]
fn loop_219_requirement_lines_sort_as_text() {
    let tmp = tempfile::tempdir().unwrap();
    let tmp = tmp.path().canonicalize().unwrap();
    let main = checkouts_with_files(&tmp, &[]);
    let delta = |id| {
        format!(
            "## MODIFIED Requirements\n\n{}",
            requirement("Login tokens expire", id)
        )
    };
    for name in ["a", "b"] {
        let globs = format!("src/{name}.rs");
        worktree_with_delta(&main, name, &globs, "auth", &delta("AUTH-001"));
        put(
            &tmp.join(format!("app-{name}")),
            &format!("openspec/changes/{name}/specs/auth-x/spec.md"),
            &delta("AUTH-002"),
        );
    }

    // `-` sorts before `:`, though `auth` sorts before `auth-x`.
    let text = worktrees_text(&main);
    assert_eq!(
        lines_after_blocks(&text),
        [
            "overlap a b: requirement auth-x: Login tokens expire",
            "overlap a b: requirement auth: Login tokens expire",
        ],
        "{text}"
    );
}

/// `sj <args>` run in `dir`: its exit code, stdout and stderr.
fn sj(dir: &Path, args: &[&str]) -> (Option<i32>, String, String) {
    let out = Command::cargo_bin("sj")
        .unwrap()
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap();
    (
        out.status.code(),
        String::from_utf8(out.stdout).unwrap(),
        String::from_utf8(out.stderr).unwrap(),
    )
}

// spec: LOOP-220
#[test]
fn loop_220_a_planned_feature_that_overlaps_is_named() {
    let tmp = tempfile::tempdir().unwrap();
    let tmp = tmp.path().canonicalize().unwrap();
    let main = checkouts_with_files(&tmp, &[("a", "src/ids.rs")]);
    let a = tmp.join("app-a");
    git(&a, &["add", "-A"]);
    git(&a, &["commit", "-q", "-m", "change a"]);
    // `../app-b` holds `a` too, but not the site file that `../app-a` goes on to change.
    git(
        &main,
        &[
            "worktree", "add", "-q", "../app-b", "-b", "spec/b", "spec/a",
        ],
    );
    let b = tmp.join("app-b");
    assert!(b.join("openspec/changes/a/tasks.md").is_file());
    put(&a, "site/index.html", "<h1>App</h1>\n");
    git(&a, &["add", "-A"]);
    git(&a, &["commit", "-q", "-m", "site"]);
    assert!(!b.join("site/index.html").exists());

    let planned = ["--planned", "src/ids*", "--planned", "site/index.html"];
    let with = |flags: &[&'static str]| [&["status"], flags, &planned].concat();

    // The worktree sj runs in is compared as well, so `../app-a` gives the same lines.
    for dir in [&main, &a] {
        let (code, text, err) = sj(dir, &with(&["--worktrees"]));
        assert_eq!(code, Some(0), "in {}: {text}\n{err}", dir.display());
        assert_eq!(
            text,
            "overlap planned a: src/ids* ~ src/ids.rs\n\
             overlap planned a: changed site/index.html\n",
            "in {}",
            dir.display()
        );
    }

    // clap's usage errors exit 2 and name the argument that is missing or in conflict.
    for (flags, named) in [
        (&[][..], "--worktrees"),
        (&["--worktrees", "--json"][..], "--json"),
    ] {
        let (code, text, err) = sj(&main, &with(flags));
        assert_eq!(code, Some(2), "{flags:?}: {text}\n{err}");
        assert!(text.is_empty(), "{flags:?}: {text}");
        assert!(
            err.contains("--planned") && err.contains(named),
            "{flags:?} doesn't name --planned and {named}: {err}"
        );
    }
}

// spec: LOOP-221
#[test]
fn loop_221_a_planned_feature_that_is_clear_is_said_to_be() {
    let tmp = tempfile::tempdir().unwrap();
    let tmp = tmp.path().canonicalize().unwrap();
    let main = checkouts_with_shared(
        &tmp,
        r#"["CHANGELOG.md"]"#,
        &[("a", "src/ids.rs, CHANGELOG.md")],
    );
    git(
        &main,
        &["worktree", "add", "-q", "../app-d", "-b", "spec/d"],
    );
    change(
        &tmp.join("app-d"),
        "d",
        &["WORK-301"],
        "# Tasks\n\n## 1. Work\n\n- [ ] 1.1 Work (WORK-301)\n",
    );

    let (code, text, err) = sj(
        &main,
        &[
            "status",
            "--worktrees",
            "--planned",
            "site/index.html",
            "--planned",
            "CHANGELOG.md",
        ],
    );
    assert_eq!(code, Some(0), "{text}\n{err}");
    assert_eq!(
        text,
        "shared planned a: CHANGELOG.md\n\
         no overlap with planned\n\
         no Files: line in d\n"
    );
}
