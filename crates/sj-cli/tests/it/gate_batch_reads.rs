//! GATE-198..201 and GATE-204 (specjutsu/changes/gate-batch-reads): `sj gate` reads the files of
//! the base and of a `test(<ID>)` commit without a git process for each, so the count doesn't grow
//! with the project, and reads them as before.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Output;

use assert_cmd::Command;

use crate::approved;
use crate::gate_id_clash::{failures, forked, math_spec, on_main, MAIN_SPEC};
use crate::support::{spec_md, Repo};

/// A run of `sj`, and the git processes it started.
pub(crate) struct Traced {
    pub(crate) out: Output,
    /// How many processes ran each git subcommand.
    pub(crate) git: BTreeMap<String, usize>,
}

impl Traced {
    pub(crate) fn processes(&self) -> usize {
        self.git.values().sum()
    }
}

/// `sj <args> --root <root>`, counting the git processes it starts from git's trace2 events
/// (design.md, "Counting processes in tests"). git's own children have a `/` in their `sid`
/// and aren't counted.
pub(crate) fn traced(root: &Path, args: &[&str]) -> Traced {
    let dir = tempfile::tempdir().unwrap();
    let events = dir.path().join("trace2.json");
    let out = Command::cargo_bin("sj")
        .unwrap()
        .args(args)
        .arg("--root")
        .arg(root)
        .env("GIT_TRACE2_EVENT", &events)
        .env_remove("GIT_TRACE2_PARENT_SID")
        .output()
        .unwrap();
    let mut git = BTreeMap::new();
    for line in fs::read_to_string(&events).unwrap_or_default().lines() {
        let event: serde_json::Value =
            serde_json::from_str(line).unwrap_or_else(|e| panic!("{e}: {line}"));
        if event["event"] != "start" || event["sid"].as_str().unwrap().contains('/') {
            continue;
        }
        *git.entry(subcommand(&event["argv"])).or_insert(0) += 1;
    }
    assert!(!git.is_empty(), "no git process traced:\n{}", text(&out));
    Traced { out, git }
}

/// The subcommand in a git process's `argv`.
fn subcommand(argv: &serde_json::Value) -> String {
    let mut args = argv.as_array().unwrap().iter().skip(1);
    while let Some(arg) = args.next().and_then(|a| a.as_str()) {
        match arg {
            "-c" | "-C" => {
                args.next();
            }
            a if a.starts_with('-') => {}
            a => return a.to_string(),
        }
    }
    argv.to_string()
}

/// stdout then stderr.
fn text(out: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

const CONFIG: &str = "schema = 1\nspec_root = \"openspec\"\n\n[[package]]\npath = \".\"\n\
                      sources = [\"src/**\"]\n\n[[package.suite]]\nrunner = \"cargo\"\n\
                      tests = [\"tests/**/*.rs\"]\n";

/// `sj gate --base main` on a project whose `main` holds what `fill` writes, on a branch that
/// only adds `notes.md`.
fn gate_on_notes_branch(fill: impl FnOnce(&Repo)) -> Traced {
    let repo = Repo::with_lib("pub fn add(a: i32, b: i32) -> i32 { a + b }\n");
    repo.write(".gitignore", "target/\nCargo.lock\n.specjutsu/\n");
    repo.write("specjutsu.toml", CONFIG);
    fill(&repo);
    repo.commit("main: the project");
    repo.branch("feature");
    repo.write("notes.md", "Notes.\n");
    repo.commit("docs: notes");
    traced(repo.path(), &["gate", "--base", "main"])
}

/// `count` archived changes, each with a `tasks.md` and a `spec.md`.
fn archived_changes(repo: &Repo, count: usize) {
    for i in 1..=count {
        let dir = format!("openspec/changes/archive/2026-01-01-old-{i:02}");
        let id = format!("MATH-{i:03}");
        repo.write(
            &format!("{dir}/tasks.md"),
            &format!("# Tasks\n\n- [x] 1.1 Add ({id})\n"),
        );
        repo.write(
            &format!("{dir}/specs/math/spec.md"),
            &spec_md(&[(&id, "Adds")]),
        );
    }
}

/// `count` of each: capability specs, approved open changes with an open task, and test files.
fn live_files(repo: &Repo, count: usize) {
    for i in 1..=count {
        let id = format!("MATH-{i:03}");
        repo.write(
            &format!("openspec/specs/cap-{i:02}/spec.md"),
            &math_spec(&[(&id, "Adds")]),
        );
        repo.write(
            &format!("tests/add_{i:02}.rs"),
            &format!(
                "#[test]\nfn math_{i:03}_adds() {{\n    assert_eq!(demo::add(1, 1), 2);\n}}\n"
            ),
        );
        let change = format!("change-{i:02}");
        let next = format!("MATH-{:03}", 100 + i);
        repo.write(
            &format!("openspec/changes/{change}/proposal.md"),
            "## Why\n\nTest.\n",
        );
        repo.write(
            &format!("openspec/changes/{change}/specs/math/spec.md"),
            &spec_md(&[(&next, "Subtracts")]),
        );
        repo.write(
            &format!("openspec/changes/{change}/tasks.md"),
            &format!("# Tasks\n\n- [ ] 1.1 Subtract ({next})\n"),
        );
        approved::approve(repo.path(), &change);
    }
}

#[test]
fn gate_198_archived_changes_add_no_git_processes() {
    let few = gate_on_notes_branch(|r| archived_changes(r, 3));
    let many = gate_on_notes_branch(|r| archived_changes(r, 60));
    assert_eq!(few.out.status.code(), Some(0), "{}", text(&few.out));
    assert_eq!(many.out.status.code(), Some(0), "{}", text(&many.out));
    assert_eq!(
        String::from_utf8_lossy(&few.out.stdout),
        String::from_utf8_lossy(&many.out.stdout)
    );
    assert_eq!(
        few.processes(),
        many.processes(),
        "git processes with 3 archived changes: {:?}\nwith 60: {:?}",
        few.git,
        many.git
    );
}

#[test]
fn gate_199_capabilities_open_changes_and_test_files_add_no_git_processes() {
    let few = gate_on_notes_branch(|r| live_files(r, 2));
    let many = gate_on_notes_branch(|r| live_files(r, 20));
    assert_eq!(few.out.status.code(), Some(0), "{}", text(&few.out));
    assert_eq!(many.out.status.code(), Some(0), "{}", text(&many.out));
    assert_eq!(
        few.processes(),
        many.processes(),
        "git processes with 2 of each: {:?}\nwith 20: {:?}",
        few.git,
        many.git
    );
}

#[test]
fn gate_200_a_base_spec_path_with_spaces_and_accents_is_read() {
    let repo = forked();
    repo.add_change("mult", &[("MATH-002", "Multiplies")]);
    repo.commit("spec: propose mult");
    on_main(&repo, |r| {
        r.write(
            "openspec/specs/calcul été/spec.md",
            &math_spec(&[("MATH-002", "Subtracts")]),
        )
    });

    let out = Command::cargo_bin("sj")
        .unwrap()
        .args(["gate", "--base", "main", "--json", "--root"])
        .arg(repo.path())
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert!(
        failures(&v)
            .iter()
            .any(|f| f.contains("MATH-002") && f.contains("specs/calcul été/spec.md")),
        "{v}"
    );
}

/// The loose object file of blob `id`, made writable: git writes them read-only.
#[allow(clippy::permissions_set_readonly_false)]
pub(crate) fn loose_object(repo: &Repo, id: &str) -> PathBuf {
    let (dir, file) = id.split_at(2);
    let object = repo.path().join(".git/objects").join(dir).join(file);
    let mut permissions = fs::metadata(&object).unwrap().permissions();
    permissions.set_readonly(false);
    fs::set_permissions(&object, permissions).unwrap();
    object
}

/// With the object of `main:<path>` deleted, `sj gate --base main` exits 2 naming `path` and
/// prints no `gate:` line. Restores the object.
fn assert_unreadable(repo: &Repo, path: &str) {
    let id = repo.git(&["rev-parse", &format!("main:{path}")]);
    let object = loose_object(repo, id.trim());
    let content = fs::read(&object).unwrap();
    fs::remove_file(&object).unwrap();

    let out = Command::cargo_bin("sj")
        .unwrap()
        .args(["gate", "--base", "main", "--root"])
        .arg(repo.path())
        .output()
        .unwrap();
    fs::write(&object, content).unwrap();

    let all = text(&out);
    assert_eq!(out.status.code(), Some(2), "{path}: {all}");
    assert!(all.contains(path), "no `{path}` in:\n{all}");
    assert!(
        !all.lines().any(|l| l.starts_with("gate:")),
        "{path}: {all}"
    );
}

#[test]
fn gate_201_an_unreadable_base_spec_file_is_an_environment_error() {
    const ARCHIVED: &str = "openspec/changes/archive/2026-01-01-sqrt/specs/math/spec.md";
    let repo = forked();
    on_main(&repo, |r| {
        r.write(ARCHIVED, &spec_md(&[("MATH-006", "Square roots")]))
    });
    repo.write("notes.md", "Notes.\n");
    repo.commit("docs: notes");
    // Different objects, so each case loses one file only.
    assert_ne!(
        repo.git(&["rev-parse", &format!("main:{MAIN_SPEC}")]),
        repo.git(&["rev-parse", &format!("main:{ARCHIVED}")])
    );

    assert_unreadable(&repo, MAIN_SPEC);
    assert_unreadable(&repo, ARCHIVED);
}

/// `sj gate --base main` on a project whose `main` has `count` test files, on a branch that adds
/// MATH-002 in an open change, with a `test(MATH-002): red` and a `feat(MATH-002): green` commit.
fn gate_on_red_green_branch(count: usize) -> Traced {
    let repo = Repo::with_lib("pub fn add(a: i32, b: i32) -> i32 { a + b }\n");
    repo.write(".gitignore", "target/\nCargo.lock\n.specjutsu/\n");
    repo.write("specjutsu.toml", CONFIG);
    for i in 1..=count {
        repo.write(
            &format!("tests/base_{i:02}.rs"),
            &format!("#[test]\nfn base_{i:02}() {{}}\n"),
        );
    }
    repo.commit("main: the project");
    repo.branch("feature");
    repo.add_change("mult", &[("MATH-002", "Multiplies")]);
    repo.write(
        "openspec/changes/mult/tasks.md",
        "# Tasks\n\n- [ ] 1.1 Multiply (MATH-002)\n",
    );
    repo.write(
        "tests/mult.rs",
        "#[test]\nfn math_002_multiplies() {\n    assert_eq!(demo::mul(2, 3), 6);\n}\n",
    );
    repo.commit("test(MATH-002): red");
    repo.write(
        "src/lib.rs",
        "pub fn add(a: i32, b: i32) -> i32 { a + b }\npub fn mul(a: i32, b: i32) -> i32 { a * b }\n",
    );
    repo.commit("feat(MATH-002): green");
    traced(repo.path(), &["gate", "--base", "main"])
}

#[test]
fn gate_204_test_files_on_the_base_add_no_git_processes_to_the_test_drift_check() {
    // Two separate projects, so they can run at once.
    let (few, many) = std::thread::scope(|s| {
        let few = s.spawn(|| gate_on_red_green_branch(2));
        let many = gate_on_red_green_branch(20);
        (few.join().unwrap(), many)
    });
    assert_eq!(few.out.status.code(), Some(0), "{}", text(&few.out));
    assert_eq!(many.out.status.code(), Some(0), "{}", text(&many.out));
    assert_eq!(
        few.processes(),
        many.processes(),
        "git processes with 2 test files on main: {:?}\nwith 20: {:?}",
        few.git,
        many.git
    );
}
