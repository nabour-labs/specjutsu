//! specjutsu/changes/shared-specs-read in a git hook of a linked worktree, where git exports an
//! absolute `GIT_DIR` to the hook: the shared specs are read as they are without it, for a project
//! at the repository's top and for one in a subfolder.

use std::path::{Path, PathBuf};
use std::process::Output;

use assert_cmd::Command;
use tempfile::TempDir;

use crate::approved::approve;
use crate::base_read_errors::text;
use crate::shared_support::{config, mount, move_pin, AUTH_SPEC};
use crate::support::{spec_md, Repo};

const LISTS_AUTH: &str = "path = \"contract\"\ncapabilities = [\"auth\"]\n";

/// The shared `auth`, which the repo owns, in the spec repository.
const SHARED_AUTH: &str = "specjutsu/specs/auth/spec.md";

/// Where a project sits in its repository: at the top, or in a subfolder.
const PROJECTS: [&str; 2] = ["", "svc"];

/// The variables git sets for a hook, which a test sets itself or keeps unset.
const GIT_VARS: [&str; 5] = [
    "GIT_DIR",
    "GIT_WORK_TREE",
    "GIT_INDEX_FILE",
    "GIT_COMMON_DIR",
    "GIT_PREFIX",
];

/// `rel` in the project at `dir`, as a path from the repository's top.
fn at(dir: &str, rel: &str) -> String {
    Path::new(dir)
        .join(rel)
        .to_string_lossy()
        .replace('\\', "/")
}

/// A repo whose `main` has a cargo project at `dir` with `lib` as its code, which owns `auth`
/// from the submodule `contract` and has `files`. Returns it on the branch `feature`, with the
/// spec repository.
fn sharing(dir: &str, lib: &str, files: &[(&str, &str)]) -> (Repo, Repo) {
    let repo = Repo::with_lib("");
    repo.write(
        &at(dir, "Cargo.toml"),
        "[package]\nname = \"demo\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[workspace]\n",
    );
    repo.write(&at(dir, "src/lib.rs"), lib);
    repo.write(&at(dir, "openspec/specs/.gitkeep"), "");
    repo.write(".gitignore", "target/\nCargo.lock\n**/.specjutsu/ledger/\n");
    let specs = mount(&repo, &at(dir, "contract"), &[(SHARED_AUTH, AUTH_SPEC)]);
    repo.write(&at(dir, "specjutsu.toml"), &config(LISTS_AUTH));
    for (rel, content) in files {
        repo.write(&at(dir, rel), content);
    }
    repo.commit("main: share auth");
    repo.branch("feature");
    (repo, specs)
}

/// A linked worktree of a repo, with its submodules checked out.
struct Linked {
    _dir: TempDir,
    top: PathBuf,
    /// The worktree's own git directory, which git exports to its hooks as `GIT_DIR`.
    git_dir: PathBuf,
}

/// A linked worktree at `repo`'s `HEAD`, on the new branch `linked`.
fn linked_worktree(repo: &Repo) -> Linked {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path().join("wt");
    let to = top.to_str().unwrap();
    repo.git(&["worktree", "add", "-q", "-b", "linked", to]);
    repo.git(&[
        "-C",
        to,
        "-c",
        "protocol.file.allow=always",
        "submodule",
        "update",
        "-q",
        "--init",
    ]);
    let git_dir = PathBuf::from(
        repo.git(&["-C", to, "rev-parse", "--absolute-git-dir"])
            .trim(),
    );
    assert!(git_dir.is_absolute(), "{}", git_dir.display());
    Linked {
        _dir: dir,
        top,
        git_dir,
    }
}

/// `sj <args>` run in `cwd` with none of [`GIT_VARS`] but those `vars` sets.
fn sj(cwd: &Path, args: &[&str], vars: &[(&str, &Path)]) -> Output {
    let mut cmd = Command::cargo_bin("sj").unwrap();
    cmd.args(args)
        .current_dir(cwd)
        .env_remove("CLAUDE_PROJECT_DIR")
        .env_remove("CARGO_TARGET_DIR");
    for var in GIT_VARS {
        cmd.env_remove(var);
    }
    for (var, value) in vars {
        cmd.env(var, value);
    }
    cmd.output().unwrap()
}

/// What `out` did, when it didn't exit 0 with the last line of stdout starting with `verdict`.
fn not_ok(state: &str, out: &Output, verdict: &str) -> Option<String> {
    let ok = out.status.code() == Some(0)
        && String::from_utf8_lossy(&out.stdout)
            .lines()
            .any(|l| l.starts_with(verdict));
    (!ok).then(|| format!("{state}: {:?}\n{}", out.status.code(), text(out)))
}

/// Code that already does what `AUTH-001` says, with a wrong sum.
const WRONG_SUM: &str = "pub fn accepts(expired: bool) -> bool { !expired }\n\
                         pub fn add(a: i32, b: i32) -> i32 { a - b }\n";

/// The repo's test of the shared `AUTH-001`.
const AUTH_TEST: &str = "// spec: AUTH-001\n#[test]\nfn auth_001_expired_is_refused() {\n    \
                         assert!(!demo::accepts(true));\n}\n";

// As a `pre-push` hook runs the gate, with `GIT_DIR` alone, and as a `commit-msg` hook does, with
// `GIT_INDEX_FILE` too.
#[test]
fn gate_228_a_hook_in_a_linked_worktree_passes_existing_shared_scenarios() {
    let mut wrong: Vec<String> = Vec::new();
    for dir in PROJECTS {
        let (repo, _specs) = sharing(dir, WRONG_SUM, &[("tests/auth.rs", AUTH_TEST)]);
        repo.write(
            &at(dir, "openspec/changes/math/proposal.md"),
            "## Why\n\nTest.\n",
        );
        repo.write(
            &at(dir, "openspec/changes/math/specs/math/spec.md"),
            &spec_md(&[("MATH-001", "Add")]),
        );
        repo.write(
            &at(dir, "openspec/changes/math/tasks.md"),
            "- [ ] 1.1 Add (MATH-001)\n",
        );
        repo.write(
            &at(dir, "tests/add.rs"),
            "#[test]\nfn math_001_adds() { assert_eq!(demo::add(2, 2), 4); }\n",
        );
        approve(&repo.path().join(dir), "math");
        repo.commit("test(MATH-001): red");
        repo.write(&at(dir, "src/lib.rs"), &WRONG_SUM.replace("a - b", "a + b"));
        repo.commit("feat(MATH-001): green");
        let wt = linked_worktree(&repo);
        let project = wt.top.join(dir);
        let root = project.to_str().unwrap();
        let index = wt.git_dir.join("index");
        let pre_push: &[(&str, &Path)] = &[("GIT_DIR", &wt.git_dir)];
        let commit: &[(&str, &Path)] = &[("GIT_DIR", &wt.git_dir), ("GIT_INDEX_FILE", &index)];

        for (command, verdict) in [("gate", "gate: pass"), ("verify", "verify: ok")] {
            let args = [command, "--base", "main", "--root", root];
            // The fixture is right: without git's variables the command passes.
            assert_eq!(
                not_ok(dir, &sj(&project, &args, &[]), verdict),
                None,
                "{command} outside a hook"
            );
            for (name, hook) in [("pre-push", pre_push), ("commit-msg", commit)] {
                let state = format!("sj {command} from {name}, project `{dir}`");
                wrong.extend(not_ok(&state, &sj(&project, &args, hook), verdict));
            }
        }
        // Nothing run from a hook changes the worktree's index.
        let status = repo.git(&["-C", wt.top.to_str().unwrap(), "status", "--porcelain"]);
        if !status.is_empty() {
            wrong.push(format!(
                "project `{dir}`, status after the hooks:\n{status}"
            ));
        }
    }

    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Stages a change of the project's `src/lib.rs` in the worktree at `top` and runs
/// `sj hook git commit-msg` on `message` there, with the variables `vars`.
fn commit_msg(
    top: &Path,
    git_dir: &Path,
    dir: &str,
    message: &str,
    vars: &[(&str, &Path)],
) -> Output {
    std::fs::write(top.join(at(dir, "src/lib.rs")), "pub fn lock() {}\n").unwrap();
    let staged = std::process::Command::new("git")
        .args(["-c", "core.autocrlf=false", "add", &at(dir, "src/lib.rs")])
        .current_dir(top)
        .output()
        .unwrap();
    assert!(staged.status.success(), "{}", text(&staged));
    let file = git_dir.join("COMMIT_EDITMSG");
    std::fs::write(&file, format!("{message}\n")).unwrap();
    let file = file.to_str().unwrap();
    sj(top, &["hook", "git", "commit-msg", file], vars)
}

/// `None` when `out` passes with no output; else what it did in `state`.
fn not_passed(state: &str, out: &Output) -> Option<String> {
    let passed = out.status.code() == Some(0) && text(out).is_empty();
    (!passed).then(|| format!("{state}: {:?}\n{}", out.status.code(), text(out)))
}

#[test]
fn loop_241_a_commit_in_a_linked_worktree_reads_the_shared_specs() {
    let mut wrong: Vec<String> = Vec::new();
    for dir in PROJECTS {
        let (repo, specs) = sharing(dir, "", &[]);
        // The moved pin brings the `[keep]` scenario `AUTH-002`, which needs no red run.
        let kept = "\n#### Scenario: AUTH-002 [keep] Lock\n- **WHEN** a password is wrong\n\
                    - **THEN** it locks\n";
        move_pin(
            &repo,
            &at(dir, "contract"),
            &specs,
            &[(SHARED_AUTH, &format!("{AUTH_SPEC}{kept}"))],
        );
        repo.write(
            &at(dir, "openspec/changes/lockout/proposal.md"),
            "## Why\n\nImplement the contract.\n",
        );
        repo.write(
            &at(dir, "openspec/changes/lockout/tasks.md"),
            "- [ ] 1.1 Lock (AUTH-002)\n",
        );
        repo.write(
            &at(dir, "tests/lock.rs"),
            "#[test]\nfn auth_002_lock() {}\n",
        );
        repo.commit("test: lock");
        let wt = linked_worktree(&repo);
        // As git runs a `commit-msg` hook in a linked worktree.
        let index = wt.git_dir.join("index");
        let hook: &[(&str, &Path)] = &[("GIT_DIR", &wt.git_dir), ("GIT_INDEX_FILE", &index)];

        // `UTF-8` is no scenario, which only a hook that reads the shared specs can tell.
        for message in ["feat(AUTH-002): green", "fix(UTF-8): thing"] {
            // The fixture is right: without git's variables the commit passes.
            let plain = commit_msg(&wt.top, &wt.git_dir, dir, message, &[]);
            assert_eq!(not_passed(dir, &plain), None, "{message} outside a hook");
            let state = format!("`{message}`, project `{dir}`");
            wrong.extend(not_passed(
                &state,
                &commit_msg(&wt.top, &wt.git_dir, dir, message, hook),
            ));
        }
    }

    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
