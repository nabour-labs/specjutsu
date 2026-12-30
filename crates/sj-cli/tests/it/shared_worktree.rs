//! specjutsu/changes/shared-specs-read in git hooks, where `sj` reads the project's own repository
//! with the environment git gave the hook, and the shared submodule without it: in a main work
//! tree, a linked one and a repository that is a submodule, with real hooks and with the variables
//! set by hand. So too where a user's `GIT_DIR` names a work tree with no `.git` of its own, or
//! with another repository's `.git` at or above its top, where `.git` is a symlink, and where the
//! git directory names the work tree with `core.worktree`, as a submodule's does.
//!
//! A relative `GIT_DIR` or `GIT_WORK_TREE`, as `git --work-tree=. commit` gives a hook, names its
//! folder from where git started the hook. specjutsu/changes/relative-git-work-tree has `sj` make
//! both absolute at startup, where git finds that git directory there by itself, so that the git
//! it runs in a subfolder project reads the same ones.
//!
//! In a linked worktree git gives a hook `GIT_DIR` alone, and then takes the folder git runs in
//! for the top of the work tree. specjutsu/changes/hook-linked-worktree-git-dir has `sj` ignore
//! that `GIT_DIR` where it starts at the top, so a project in a subfolder is judged there too.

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

/// [`sharing`] with the branch adding a tested local `MATH-001` and its code, which passes
/// `sj gate` and `sj verify` against `main`.
fn with_math(dir: &str) -> (Repo, Repo) {
    let (repo, specs) = sharing(dir, WRONG_SUM, &[("tests/auth.rs", AUTH_TEST)]);
    add_math(&repo, dir);
    (repo, specs)
}

/// [`with_math`] for a project with no `[shared]` table, which only mounts the submodule.
fn plain_math(dir: &str) -> (Repo, Repo) {
    let (repo, specs) = sharing(dir, WRONG_SUM, &[("specjutsu.toml", &plain_config())]);
    add_math(&repo, dir);
    (repo, specs)
}

/// The config of [`sharing`] without its `[shared]` table.
fn plain_config() -> String {
    config("").replace("\n[shared]\n", "")
}

/// Adds the tested `MATH-001` of the project at `dir` and its code, in a commit each.
fn add_math(repo: &Repo, dir: &str) {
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
}

// As a `pre-push` hook runs the gate, with `GIT_DIR` alone, and as a `commit-msg` hook does, with
// `GIT_INDEX_FILE` too.
#[test]
fn gate_228_a_hook_in_a_linked_worktree_passes_existing_shared_scenarios() {
    let mut wrong: Vec<String> = Vec::new();
    let (repo, _specs) = with_math("");
    let wt = linked_worktree(&repo);
    let root = wt.top.to_str().unwrap();
    let index = wt.git_dir.join("index");
    let pre_push: &[(&str, &Path)] = &[("GIT_DIR", &wt.git_dir)];
    let commit: &[(&str, &Path)] = &[("GIT_DIR", &wt.git_dir), ("GIT_INDEX_FILE", &index)];

    for (command, verdict) in [("gate", "gate: pass"), ("verify", "verify: ok")] {
        let args = [command, "--base", "main", "--root", root];
        // The fixture is right: without git's variables the command passes.
        assert_eq!(
            not_ok("no variables", &sj(&wt.top, &args, &[]), verdict),
            None,
            "{command} outside a hook"
        );
        // Git runs a hook at the top of the work tree.
        let hooked = [command, "--base", "main", "--root", "."];
        for (name, hook) in [("pre-push", pre_push), ("commit-msg", commit)] {
            let state = format!("sj {command} from {name}");
            wrong.extend(not_ok(&state, &sj(&wt.top, &hooked, hook), verdict));
        }
    }
    // Nothing run from a hook changes the worktree's index.
    let status = repo.git(&["-C", root, "status", "--porcelain"]);
    if !status.is_empty() {
        wrong.push(format!("status after the hooks:\n{status}"));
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
    let (repo, specs) = sharing("", "", &[]);
    // The moved pin brings the `[keep]` scenario `AUTH-002`, which needs no red run.
    let kept = "\n#### Scenario: AUTH-002 [keep] Lock\n- **WHEN** a password is wrong\n\
                - **THEN** it locks\n";
    move_pin(
        &repo,
        "contract",
        &specs,
        &[(SHARED_AUTH, &format!("{AUTH_SPEC}{kept}"))],
    );
    repo.write(
        "openspec/changes/lockout/proposal.md",
        "## Why\n\nImplement the contract.\n",
    );
    repo.write(
        "openspec/changes/lockout/tasks.md",
        "- [ ] 1.1 Lock (AUTH-002)\n",
    );
    repo.write("tests/lock.rs", "#[test]\nfn auth_002_lock() {}\n");
    repo.commit("test: lock");
    let wt = linked_worktree(&repo);
    // As git runs a `commit-msg` hook in a linked worktree.
    let index = wt.git_dir.join("index");
    let hook: &[(&str, &Path)] = &[("GIT_DIR", &wt.git_dir), ("GIT_INDEX_FILE", &index)];

    // `UTF-8` is no scenario, which only a hook that reads the shared specs can tell.
    for message in ["feat(AUTH-002): green", "fix(UTF-8): thing"] {
        // The fixture is right: without git's variables the commit passes.
        let plain = commit_msg(&wt.top, &wt.git_dir, "", message, &[]);
        assert_eq!(
            not_passed("no variables", &plain),
            None,
            "{message} outside a hook"
        );
        wrong.extend(not_passed(
            message,
            &commit_msg(&wt.top, &wt.git_dir, "", message, hook),
        ));
    }

    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// [`sharing`] with a moved pin that brings the new shared `AUTH-002`, which the active local
/// task names and which has no red run.
fn locking(dir: &str) -> (Repo, Repo) {
    let (repo, specs) = sharing(dir, "", &[]);
    let new = "\n#### Scenario: AUTH-002 Lock\n- **WHEN** a password is wrong\n\
               - **THEN** it locks\n";
    move_pin(
        &repo,
        &at(dir, "contract"),
        &specs,
        &[(SHARED_AUTH, &format!("{AUTH_SPEC}{new}"))],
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
    approve(&repo.path().join(dir), "lockout");
    repo.commit("test: lock");
    (repo, specs)
}

/// Runs `git <args>` in `cwd` with none of [`GIT_VARS`] but those `vars` sets, and returns its
/// stdout.
fn git_with(cwd: &Path, args: &[&str], vars: &[(&str, &Path)]) -> String {
    let mut cmd = std::process::Command::new("git");
    cmd.args(["-c", "core.autocrlf=false"])
        .args(args)
        .current_dir(cwd);
    for var in GIT_VARS {
        cmd.env_remove(var);
    }
    for (var, value) in vars {
        cmd.env(var, value);
    }
    let out = cmd.output().unwrap();
    assert!(out.status.success(), "git {args:?}: {}", text(&out));
    String::from_utf8(out.stdout).unwrap()
}

/// What is staged for the work tree at `top` in `git_dir`'s own index, and in `index` when it
/// names another.
fn staged(top: &Path, git_dir: &Path, index: Option<&Path>) -> (String, Option<String>) {
    let list = |index: Option<&Path>| {
        let mut vars = vec![("GIT_DIR", git_dir), ("GIT_WORK_TREE", top)];
        vars.extend(index.map(|index| ("GIT_INDEX_FILE", index)));
        git_with(top, &["ls-files", "--stage"], &vars)
    };
    (list(None), index.map(|index| list(Some(index))))
}

/// Moves `.git` of the work tree at `top` to `to`, telling the project's submodule where its work
/// tree is from there.
fn move_git_dir(top: &Path, to: &Path, dir: &str) {
    std::fs::rename(top.join(".git"), to).unwrap();
    let contract = at(dir, "contract");
    let module = to.join("modules").join(&contract);
    let config = module.join("config");
    let work_tree = top.join(&contract);
    git_with(
        top,
        &[
            "config",
            "-f",
            config.to_str().unwrap(),
            "core.worktree",
            work_tree.to_str().unwrap(),
        ],
        &[],
    );
}

/// A repository at `ob.git` whose work tree `o/b` has no `.git`, so only `GIT_DIR` says which
/// repository it is. `o` is a plain folder until [`Apart::enclose`].
struct Apart {
    _repo: Repo,
    _dir: TempDir,
    outer: PathBuf,
    top: PathBuf,
    git_dir: PathBuf,
}

impl Apart {
    fn new(repo: Repo, dir: &str) -> Apart {
        let tmp = tempfile::tempdir().unwrap();
        let outer = tmp.path().join("o");
        std::fs::create_dir(&outer).unwrap();
        let top = outer.join("b");
        std::fs::rename(repo.path(), &top).unwrap();
        let git_dir = tmp.path().join("ob.git");
        move_git_dir(&top, &git_dir, dir);
        let apart = Apart {
            _repo: repo,
            _dir: tmp,
            outer,
            top,
            git_dir,
        };
        apart.point_submodule(dir);
        apart
    }

    /// Writes the submodule's `.git` file, which named the old place by a relative path.
    fn point_submodule(&self, dir: &str) {
        let contract = at(dir, "contract");
        std::fs::write(
            self.top.join(&contract).join(".git"),
            format!(
                "gitdir: {}\n",
                at(
                    self.git_dir.to_str().unwrap(),
                    &format!("modules/{contract}")
                )
            ),
        )
        .unwrap();
    }

    /// Makes the git directory `o/.git`, above its work tree `o/b`.
    fn move_above(&mut self, dir: &str) {
        let above = self.outer.join(".git");
        std::fs::rename(&self.git_dir, &above).unwrap();
        self.git_dir = above;
        self.point_submodule(dir);
    }

    /// Makes `o`, the folder above the work tree, an unrelated repository.
    fn enclose(&self) {
        git_with(&self.outer, &["init", "-q", "-b", "main"], &[]);
    }
}

/// `None` when `out` refused the commit for `AUTH-002`; else what it did in `state`.
fn not_held(state: &str, out: &Output) -> Option<String> {
    let held = out.status.code() != Some(0)
        && text(out).contains("write a failing test for AUTH-002 first");
    (!held).then(|| format!("{state}: {:?}\n{}", out.status.code(), text(out)))
}

/// `sj hook git commit-msg` on `message` run at `top`, with the variables `vars`.
fn hook_git(top: &Path, git_dir: &Path, message: &str, vars: &[(&str, &Path)]) -> Output {
    let file = git_dir.join("COMMIT_EDITMSG");
    std::fs::write(&file, format!("{message}\n")).unwrap();
    sj(
        top,
        &["hook", "git", "commit-msg", file.to_str().unwrap()],
        vars,
    )
}

#[test]
fn loop_241_a_git_dir_inside_another_repository_still_holds_the_commit() {
    let mut wrong: Vec<String> = Vec::new();
    for dir in PROJECTS {
        let apart = Apart::new(locking(dir).0, dir);
        let (top, git_dir) = (apart.top.as_path(), apart.git_dir.as_path());
        let lib = at(dir, "src/lib.rs");
        std::fs::write(top.join(&lib), "pub fn lock() {}\n").unwrap();
        let repo_vars: &[(&str, &Path)] = &[("GIT_DIR", git_dir), ("GIT_WORK_TREE", top)];
        git_with(top, &["add", &lib], repo_vars);

        let mut states: Vec<(&str, Vec<(&str, &Path)>)> = vec![
            ("an absolute `GIT_WORK_TREE`", repo_vars.to_vec()),
            // `.` names the folder `sj` starts in, here the top of the work tree.
            (
                "`GIT_WORK_TREE=.`",
                vec![("GIT_DIR", git_dir), ("GIT_WORK_TREE", Path::new("."))],
            ),
        ];
        // With `GIT_DIR` alone git takes the folder it runs in for the top of the work tree, which
        // for a project in a subfolder is not the top.
        if dir.is_empty() {
            states.push(("`GIT_DIR` alone", vec![("GIT_DIR", git_dir)]));
        }
        let message = "feat(AUTH-002): green";
        // The fixture is right: with no repository above, the hook holds the commit.
        for (name, vars) in &states {
            let out = hook_git(top, git_dir, message, vars);
            assert_eq!(not_held(name, &out), None, "project `{dir}`, `o` plain");
        }
        apart.enclose();
        for (name, vars) in &states {
            let state = format!("{name}, project `{dir}`, `o` a repository");
            wrong.extend(not_held(&state, &hook_git(top, git_dir, message, vars)));
        }
    }

    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Stages a source change in `apart`, whose work tree has no `.git` yet, and checks that the hook
/// holds it under each of [`both_vars`].
fn stage_held(apart: &Apart, dir: &str) {
    let (top, git_dir) = (apart.top.as_path(), apart.git_dir.as_path());
    let lib = at(dir, "src/lib.rs");
    std::fs::write(top.join(&lib), "pub fn lock() {}\n").unwrap();
    git_with(
        top,
        &["add", &lib],
        &[("GIT_DIR", git_dir), ("GIT_WORK_TREE", top)],
    );
    // The fixture is right: with no other `.git` in the way, the hook holds the commit.
    assert_eq!(held_under_both_vars(apart, dir), Vec::<String>::new());
}

/// The environments that name both `apart`'s repository and its work tree, as a user does, and
/// what `sj hook git commit-msg` did under each where it didn't hold the commit.
fn held_under_both_vars(apart: &Apart, dir: &str) -> Vec<String> {
    let (top, git_dir) = (apart.top.as_path(), apart.git_dir.as_path());
    let index = git_dir.join("index");
    let absolute = [("GIT_DIR", git_dir), ("GIT_WORK_TREE", top)];
    let mut states: Vec<(&str, Vec<(&str, &Path)>)> = vec![
        ("an absolute `GIT_WORK_TREE`", absolute.to_vec()),
        (
            "an absolute `GIT_WORK_TREE` and `GIT_INDEX_FILE`",
            [&absolute[..], &[("GIT_INDEX_FILE", index.as_path())]].concat(),
        ),
    ];
    // What `git --git-dir=<dir> --work-tree=<tree> commit` gives its hook, run at the top of the
    // work tree.
    states.push((
        "`GIT_WORK_TREE=.` and `GIT_INDEX_FILE`",
        vec![
            ("GIT_DIR", git_dir),
            ("GIT_WORK_TREE", Path::new(".")),
            ("GIT_INDEX_FILE", index.as_path()),
        ],
    ));
    let message = "feat(AUTH-002): green";
    states
        .iter()
        .filter_map(|(name, vars)| {
            let state = format!("{name}, project `{dir}`");
            not_held(&state, &hook_git(top, git_dir, message, vars))
        })
        .collect()
}

#[test]
fn loop_241_a_work_tree_with_another_repositorys_dot_git_still_holds_the_commit() {
    let mut wrong: Vec<String> = Vec::new();
    for dir in PROJECTS {
        // The `.git` at the work tree's top is a folder, or a file that names one elsewhere.
        for separate in [false, true] {
            let apart = Apart::new(locking(dir).0, dir);
            stage_held(&apart, dir);
            let other = tempfile::tempdir().unwrap();
            let elsewhere = format!(
                "--separate-git-dir={}",
                other.path().join("other.git").to_str().unwrap()
            );
            let mut init = vec!["init", "-q", "-b", "main"];
            if separate {
                init.push(&elsewhere);
            }
            git_with(&apart.top, &init, &[]);
            assert_eq!(apart.top.join(".git").is_file(), separate);
            wrong.extend(
                held_under_both_vars(&apart, dir)
                    .into_iter()
                    .map(|w| format!("`.git` file: {separate}, {w}")),
            );
        }
    }

    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn loop_241_a_git_dir_above_its_work_tree_still_holds_the_commit() {
    let mut wrong: Vec<String> = Vec::new();
    for dir in PROJECTS {
        let mut apart = Apart::new(locking(dir).0, dir);
        stage_held(&apart, dir);
        apart.move_above(dir);
        wrong.extend(held_under_both_vars(&apart, dir));
    }

    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Stages a source change in the work tree at `top` and runs `sj hook git commit-msg` there with
/// `git_dir` as `GIT_DIR` and no `GIT_WORK_TREE`; `relative` is `git_dir` as a path from `top`.
/// Returns what the hook did under each environment where it didn't hold the commit, or changed
/// what was staged.
fn held_under_git_dir_alone(top: &Path, git_dir: &Path, relative: &str, dir: &str) -> Vec<String> {
    let lib = at(dir, "src/lib.rs");
    std::fs::write(top.join(&lib), "pub fn lock() {}\n").unwrap();
    let both: &[(&str, &Path)] = &[("GIT_DIR", git_dir), ("GIT_WORK_TREE", top)];
    git_with(top, &["add", &lib], both);

    let judge = |name: &str, named: &Path, index: Option<&Path>| {
        let mut vars = vec![("GIT_DIR", named)];
        vars.extend(index.map(|index| ("GIT_INDEX_FILE", index)));
        let state = format!("{name}, project `{dir}`");
        let before = staged(top, git_dir, index);
        let out = hook_git(top, git_dir, "feat(AUTH-002): green", &vars);
        let wrote = (staged(top, git_dir, index) != before)
            .then(|| format!("{state}: the hook changed what is staged"));
        let not = not_held(&state, &out);
        (not.is_some() || wrote.is_some()).then(|| {
            [not, wrote]
                .into_iter()
                .flatten()
                .collect::<Vec<_>>()
                .join("\n")
        })
    };
    let relative = Path::new(relative);
    let index = git_dir.join("index");
    let relative_index = relative.join("index");
    // The two with an index are what `git --git-dir=<dir> commit` gives its hook, run at the top of
    // the work tree, with `<dir>` absolute or relative.
    let mut wrong: Vec<String> = [
        ("`GIT_DIR` alone", git_dir, None),
        ("a relative `GIT_DIR` alone", relative, None),
        (
            "`GIT_DIR` and `GIT_INDEX_FILE`",
            git_dir,
            Some(index.as_path()),
        ),
        (
            "a relative `GIT_DIR` and `GIT_INDEX_FILE`",
            relative,
            Some(relative_index.as_path()),
        ),
    ]
    .into_iter()
    .filter_map(|(name, named, index)| judge(name, named, index))
    .collect();

    // `git commit <path>` gives its hook an index of that commit alone; the default one then holds
    // no source.
    let partial = git_dir.join("next-index-1.lock");
    std::fs::copy(&index, &partial).unwrap();
    git_with(top, &["reset", "-q"], both);
    wrong.extend(judge(
        "`GIT_DIR` and a partial commit's `GIT_INDEX_FILE`",
        git_dir,
        Some(&partial),
    ));
    std::fs::remove_file(&partial).unwrap();
    wrong
}

// Without `GIT_WORK_TREE`, git takes the folder it runs in for the top of the work tree, whatever
// `.git` is there.
#[test]
fn loop_241_a_git_dir_alone_with_another_dot_git_at_the_top_still_holds_the_commit() {
    let mut wrong: Vec<String> = Vec::new();
    for dir in PROJECTS {
        for dot_git in [
            "a folder",
            "a file",
            "an empty folder",
            #[cfg(unix)]
            "a symlink",
        ] {
            let apart = Apart::new(locking(dir).0, dir);
            let (top, git_dir) = (apart.top.as_path(), apart.git_dir.as_path());
            let held = || held_under_git_dir_alone(top, git_dir, "../../ob.git", dir);
            // The fixture is right: with no `.git` at the top, the hook holds the commit.
            assert_eq!(held(), Vec::<String>::new());

            let other = tempfile::tempdir().unwrap();
            let theirs = other.path().join("other.git");
            match dot_git {
                "a folder" => {
                    git_with(top, &["init", "-q", "-b", "main"], &[]);
                }
                "a file" => {
                    let elsewhere = format!("--separate-git-dir={}", theirs.to_str().unwrap());
                    git_with(top, &["init", "-q", "-b", "main", &elsewhere], &[]);
                }
                "an empty folder" => std::fs::create_dir(top.join(".git")).unwrap(),
                #[cfg(unix)]
                "a symlink" => {
                    let theirs = theirs.to_str().unwrap();
                    git_with(top, &["init", "-q", "--bare", "-b", "main", theirs], &[]);
                    std::os::unix::fs::symlink(theirs, top.join(".git")).unwrap();
                }
                _ => unreachable!(),
            }
            assert!(top.join(".git").exists(), "{dot_git}");
            wrong.extend(
                held()
                    .into_iter()
                    .map(|w| format!("`.git` is {dot_git}, {w}")),
            );
        }
    }

    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

// The `.git` at the top is the same repository's, for another of its work trees.
#[test]
fn loop_241_a_git_dir_alone_of_another_work_tree_still_holds_the_commit() {
    let mut wrong: Vec<String> = Vec::new();
    for dir in PROJECTS {
        let (repo, _specs) = locking(dir);
        let wt = linked_worktree(&repo);

        // `GIT_DIR` is the main work tree's `.git`, at the top of a linked worktree.
        let main_git_dir = repo.path().join(".git");
        let name = repo.path().file_name().unwrap().to_str().unwrap();
        let relative = format!("../../{name}/.git");
        let held = || held_under_git_dir_alone(&wt.top, &main_git_dir, &relative, dir);
        // The fixture is right: with the linked worktree's `.git` out of the way, the hook holds
        // the commit.
        let (link, aside) = (wt.top.join(".git"), wt.top.join("dot-git"));
        std::fs::rename(&link, &aside).unwrap();
        assert_eq!(held(), Vec::<String>::new());
        std::fs::rename(&aside, &link).unwrap();
        wrong.extend(
            held()
                .into_iter()
                .map(|w| format!("main `GIT_DIR`, linked work tree: {w}")),
        );

        // `GIT_DIR` is the linked worktree's, at the top of the main work tree.
        let top = repo.path();
        let lib = at(dir, "src/lib.rs");
        repo.write(&lib, "pub fn lock() {}\n");
        let both: &[(&str, &Path)] = &[("GIT_DIR", &wt.git_dir), ("GIT_WORK_TREE", top)];
        git_with(top, &["add", &lib], both);
        // The fixture is right: with `GIT_WORK_TREE` naming the tree too, the hook holds the commit.
        let out = hook_git(top, &wt.git_dir, "feat(AUTH-002): green", both);
        assert_eq!(not_held(dir, &out), None);
        let name = wt.git_dir.file_name().unwrap().to_str().unwrap();
        let relative = format!(".git/worktrees/{name}");
        wrong.extend(
            held_under_git_dir_alone(top, &wt.git_dir, &relative, dir)
                .into_iter()
                .map(|w| format!("linked `GIT_DIR`, main work tree: {w}")),
        );
    }

    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn loop_241_a_git_dir_alone_above_its_work_tree_still_holds_the_commit() {
    let mut wrong: Vec<String> = Vec::new();
    for dir in PROJECTS {
        let mut apart = Apart::new(locking(dir).0, dir);
        let top = apart.top.clone();
        // The fixture is right: with the git directory elsewhere, the hook holds the commit.
        assert_eq!(
            held_under_git_dir_alone(&top, &apart.git_dir, "../../ob.git", dir),
            Vec::<String>::new()
        );
        apart.move_above(dir);
        wrong.extend(held_under_git_dir_alone(
            &top,
            &apart.git_dir,
            "../.git",
            dir,
        ));
    }

    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn gate_228_a_git_dir_inside_another_repository_passes_existing_shared_scenarios() {
    let mut wrong: Vec<String> = Vec::new();
    for dir in PROJECTS {
        let apart = Apart::new(with_math(dir).0, dir);
        let project = apart.top.join(dir);
        let root = project.to_str().unwrap();
        let vars: &[(&str, &Path)] = &[("GIT_DIR", &apart.git_dir), ("GIT_WORK_TREE", &apart.top)];
        let commands = [("gate", "gate: pass"), ("verify", "verify: ok")];
        let run = |command: &str| sj(&project, &[command, "--base", "main", "--root", root], vars);

        // The fixture is right: with no repository above, the command passes.
        for (command, verdict) in commands {
            assert_eq!(
                not_ok(dir, &run(command), verdict),
                None,
                "{command}, `o` plain"
            );
        }
        apart.enclose();
        for (command, verdict) in commands {
            let state = format!("sj {command}, project `{dir}`, `o` a repository");
            wrong.extend(not_ok(&state, &run(command), verdict));
        }
    }

    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

// The repositories of the two `loop_241` tests above, where the gate reads another one or none.
#[test]
fn gate_228_a_git_dir_under_or_over_another_dot_git_passes_existing_shared_scenarios() {
    let mut wrong: Vec<String> = Vec::new();
    for dir in PROJECTS {
        for above in [false, true] {
            let mut apart = Apart::new(with_math(dir).0, dir);
            let project = apart.top.join(dir);
            let root = project.to_str().unwrap();
            let commands = [("gate", "gate: pass"), ("verify", "verify: ok")];
            let run = |apart: &Apart, command: &str| {
                let vars: &[(&str, &Path)] =
                    &[("GIT_DIR", &apart.git_dir), ("GIT_WORK_TREE", &apart.top)];
                sj(&project, &[command, "--base", "main", "--root", root], vars)
            };

            // The fixture is right: with no other `.git` in the way, the command passes.
            for (command, verdict) in commands {
                let out = run(&apart, command);
                assert_eq!(not_ok(dir, &out, verdict), None, "{command}, `o` plain");
            }
            let case = if above {
                apart.move_above(dir);
                "`GIT_DIR` is `o/.git`"
            } else {
                git_with(&apart.top, &["init", "-q", "-b", "main"], &[]);
                "another `.git` at the top"
            };
            for (command, verdict) in commands {
                let state = format!("sj {command}, project `{dir}`, {case}");
                wrong.extend(not_ok(&state, &run(&apart, command), verdict));
            }
        }
    }

    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

// `git --git-dir=.git --work-tree=. push` gives its hook both as relative paths. The git `sj` runs
// in the shared submodule gets neither.
#[test]
fn gate_228_a_relative_git_dir_passes_existing_shared_scenarios() {
    let (repo, _specs) = with_math("");
    let vars: &[(&str, &Path)] = &[
        ("GIT_DIR", Path::new(".git")),
        ("GIT_WORK_TREE", Path::new(".")),
    ];
    let args = ["gate", "--base", "main", "--root", "."];

    // The fixture is right: without git's variables the command passes.
    let plain = sj(repo.path(), &args, &[]);
    assert_eq!(not_ok("no variables", &plain, "gate: pass"), None);
    let hook = sj(repo.path(), &args, vars);
    assert_eq!(
        not_ok("a relative `GIT_DIR`", &hook, "gate: pass"),
        None,
        "sj gate from the top"
    );
}

// `git --git-dir=.git commit <path>` hands its hook `GIT_DIR` and the index of that commit alone.
#[cfg(unix)]
#[test]
fn loop_241_a_partial_commit_is_judged_by_its_index_when_dot_git_is_a_symlink() {
    let mut wrong: Vec<String> = Vec::new();
    for dir in PROJECTS {
        let (repo, _specs) = locking(dir);
        let top = repo.path();
        let store = tempfile::tempdir().unwrap();
        let real = store.path().join("repo.git");
        move_git_dir(top, &real, dir);
        std::os::unix::fs::symlink(&real, top.join(".git")).unwrap();

        let lib = at(dir, "src/lib.rs");
        repo.write(&lib, "pub fn lock() {}\n");
        repo.write("README.md", "Lock.\n");
        // One index holds the source and the other only the README.
        let with_source = real.join("with-source");
        let without = real.join("without-source");
        for (index, path) in [(&with_source, lib.as_str()), (&without, "README.md")] {
            let vars: &[(&str, &Path)] = &[("GIT_INDEX_FILE", index)];
            git_with(top, &["read-tree", "HEAD"], vars);
            git_with(top, &["add", path], vars);
        }

        let link = top.join(".git");
        let git_dirs = [
            ("GIT_DIR=.git", Path::new(".git")),
            ("an absolute `GIT_DIR` through the link", link.as_path()),
            ("a `GIT_DIR` naming the link's target", real.as_path()),
        ];
        // The default index, the commit's own, and whether the hook holds that commit.
        let cases = [
            (&without, &with_source, true),
            (&with_source, &without, false),
        ];
        for (default, commits, held) in cases {
            std::fs::copy(default, real.join("index")).unwrap();
            let message = if held {
                "feat(AUTH-002): green"
            } else {
                "docs: lock"
            };
            let judge = |state: &str, vars: &[(&str, &Path)]| {
                let out = hook_git(top, &real, message, vars);
                if held {
                    not_held(state, &out)
                } else {
                    not_passed(state, &out)
                }
            };
            // The fixture is right: with the commit's index and no `GIT_DIR`, the hook judges it.
            let plain: &[(&str, &Path)] = &[("GIT_INDEX_FILE", commits)];
            assert_eq!(judge(dir, plain), None, "`{message}` without `GIT_DIR`");
            for (name, git_dir) in git_dirs {
                let vars: &[(&str, &Path)] = &[("GIT_DIR", git_dir), ("GIT_INDEX_FILE", commits)];
                wrong.extend(judge(
                    &format!("`{message}`, {name}, project `{dir}`"),
                    vars,
                ));
            }
        }
    }

    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The path to `to` from the folder `from`.
fn relative_to(from: &Path, to: &Path) -> PathBuf {
    let (from, to) = (from.canonicalize().unwrap(), to.canonicalize().unwrap());
    let shared = from.ancestors().find(|a| to.starts_with(a)).unwrap();
    let up = from.strip_prefix(shared).unwrap().components();
    up.map(|_| Path::new(".."))
        .collect::<PathBuf>()
        .join(to.strip_prefix(shared).unwrap())
}

// `o/.git` is a `gitdir:` file that names `GIT_DIR`, and git still takes `o/b`, where it runs the
// hook, for the top of the work tree.
#[test]
fn loop_241_a_git_dir_alone_that_a_dot_git_file_above_names_still_holds_the_commit() {
    let mut wrong: Vec<String> = Vec::new();
    for dir in PROJECTS {
        let apart = Apart::new(locking(dir).0, dir);
        let (top, git_dir) = (apart.top.as_path(), apart.git_dir.as_path());
        let held = || held_under_git_dir_alone(top, git_dir, "../../ob.git", dir);
        // The fixture is right: with no `.git` above, the hook holds the commit.
        assert_eq!(held(), Vec::<String>::new());
        let link = format!("gitdir: {}\n", git_dir.to_str().unwrap());
        std::fs::write(apart.outer.join(".git"), link).unwrap();
        wrong.extend(held());
    }

    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

// A linked worktree's `GIT_DIR` alone, in a subfolder with the files staged that way: git takes
// the subfolder for the top of the work tree, and the project is there.
#[test]
fn loop_241_a_git_dir_alone_in_a_subfolder_still_holds_the_commit() {
    let (repo, _specs) = locking("svc");
    let wt = linked_worktree(&repo);
    let project = wt.top.join("svc");
    let relative = relative_to(&project, &wt.git_dir);

    // The fixture is right: with `GIT_WORK_TREE` naming the subfolder too, the hook holds the
    // commit.
    let both: &[(&str, &Path)] = &[("GIT_DIR", &wt.git_dir), ("GIT_WORK_TREE", &project)];
    std::fs::write(project.join("src/lib.rs"), "pub fn lock() {}\n").unwrap();
    git_with(&project, &["add", "src/lib.rs"], both);
    let out = hook_git(&project, &wt.git_dir, "feat(AUTH-002): green", both);
    assert_eq!(not_held("`GIT_WORK_TREE` too", &out), None);
    git_with(&project, &["reset", "-q"], both);

    let wrong = held_under_git_dir_alone(&project, &wt.git_dir, relative.to_str().unwrap(), "");

    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

// The `.git` at the work tree's top names a repository under `GIT_DIR/modules/`.
#[test]
fn loop_241_a_git_dir_alone_with_its_own_module_at_the_top_still_holds_the_commit() {
    let mut wrong: Vec<String> = Vec::new();
    for dir in PROJECTS {
        for dot_git in [
            "a file naming a new repository",
            "a file naming the submodule's",
            #[cfg(unix)]
            "a symlink",
        ] {
            let apart = Apart::new(locking(dir).0, dir);
            let (top, git_dir) = (apart.top.as_path(), apart.git_dir.as_path());
            let held = || held_under_git_dir_alone(top, git_dir, "../../ob.git", dir);
            // The fixture is right: with no `.git` at the top, the hook holds the commit.
            assert_eq!(held(), Vec::<String>::new());

            let module = git_dir.join("modules/other");
            let to = module.to_str().unwrap();
            match dot_git {
                "a file naming a new repository" => {
                    let elsewhere = format!("--separate-git-dir={to}");
                    git_with(top, &["init", "-q", "-b", "main", &elsewhere], &[]);
                }
                "a file naming the submodule's" => {
                    let theirs = git_dir.join("modules").join(at(dir, "contract"));
                    let link = format!("gitdir: {}\n", theirs.to_str().unwrap());
                    std::fs::write(top.join(".git"), link).unwrap();
                }
                #[cfg(unix)]
                "a symlink" => {
                    git_with(top, &["init", "-q", "--bare", "-b", "main", to], &[]);
                    std::os::unix::fs::symlink(&module, top.join(".git")).unwrap();
                }
                _ => unreachable!(),
            }
            assert!(top.join(".git").exists(), "{dot_git}");
            wrong.extend(
                held()
                    .into_iter()
                    .map(|w| format!("`.git` is {dot_git}, {w}")),
            );
        }
    }

    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Makes `top` a repository of its own, whose `main` tracks the files that are there when `all`,
/// and else none.
fn init_other(top: &Path, all: bool) {
    git_with(top, &["init", "-q", "-b", "main"], &[]);
    if all {
        git_with(top, &["add", "-A"], &[]);
    }
    let commit = [
        "-c",
        "user.name=fixture",
        "-c",
        "user.email=fixture@example.com",
        "-c",
        "commit.gpgsign=false",
        "commit",
        "-q",
        "--allow-empty",
        "-m",
        "theirs",
    ];
    git_with(top, &commit, &[]);
}

/// `sj gate --base main` on the project at `dir`, run at the top of the work tree at `top` with the
/// variables `vars`. A `pre-push` hook runs it so, with `GIT_DIR` alone.
fn gate_at_top(top: &Path, dir: &str, vars: &[(&str, &Path)]) -> Output {
    let root = if dir.is_empty() { "." } else { dir };
    sj(top, &["gate", "--base", "main", "--root", root], vars)
}

#[test]
fn gate_228_another_repositorys_dot_git_does_not_pass_an_unspecified_change_in_a_hook() {
    let mut wrong: Vec<String> = Vec::new();
    for (dir, shared) in PROJECTS.into_iter().flat_map(|d| [(d, true), (d, false)]) {
        let plain = plain_config();
        let files: &[(&str, &str)] = if shared {
            &[("tests/auth.rs", AUTH_TEST)]
        } else {
            &[("specjutsu.toml", &plain)]
        };
        let (repo, _specs) = sharing(dir, WRONG_SUM, files);
        repo.write(&at(dir, "src/lib.rs"), &WRONG_SUM.replace("a - b", "a + b"));
        repo.commit("fix: add");
        let apart = Apart::new(repo, dir);
        let (top, git_dir) = (apart.top.as_path(), apart.git_dir.as_path());
        let alone: &[(&str, &Path)] = &[("GIT_DIR", git_dir)];
        let judge = |state: &str, vars: &[(&str, &Path)]| {
            let before = staged(top, git_dir, None);
            let out = gate_at_top(top, dir, vars);
            let wrote = staged(top, git_dir, None) != before;
            // With `GIT_DIR` alone git takes a subfolder project for the top, where there is no
            // submodule to read: the gate stops there, and refuses the push all the same.
            let unread = shared && !dir.is_empty() && vars.len() == 1;
            let failed = if unread {
                out.status.code() == Some(2) && text(&out).contains("is not a git submodule")
            } else {
                out.status.code() == Some(1) && text(&out).contains("unspecified change")
            };
            (!failed || wrote).then(|| {
                let code = out.status.code();
                let state = format!("{state}, project `{dir}`, shared: {shared}");
                format!("{state}: {code:?}, staged changed: {wrote}\n{}", text(&out))
            })
        };
        // The fixture is right: with `GIT_WORK_TREE` naming the tree too, the gate fails the change.
        let both = [alone, &[("GIT_WORK_TREE", top)]].concat();
        assert_eq!(judge("`GIT_WORK_TREE` too", &both), None);
        wrong.extend(judge("`GIT_DIR` alone", alone));

        init_other(top, true);
        let theirs = git_with(top, &["ls-files", "--stage"], &[]);
        wrong.extend(judge("another `.git` at the top", alone));
        assert_eq!(git_with(top, &["ls-files", "--stage"], &[]), theirs);
    }

    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

// An outer `.git`, as `GIT_DIR` or naming it, and another repository's at the top of the work tree.
#[test]
fn gate_228_a_git_dir_alone_in_a_hook_passes_existing_shared_scenarios_whatever_dot_git_is_there() {
    let mut wrong: Vec<String> = Vec::new();
    for (dir, shared) in [("", true), ("", false), ("svc", false)] {
        let fixture = if shared { with_math } else { plain_math };
        let mut apart = Apart::new(fixture(dir).0, dir);
        let top = apart.top.clone();
        let judge = |git_dir: &Path, work_dir: &Path, state: &str| {
            let before = staged(&top, work_dir, None);
            let out = gate_at_top(&top, dir, &[("GIT_DIR", git_dir)]);
            let wrote = (staged(&top, work_dir, None) != before)
                .then(|| format!("{state}: the gate changed what is staged"));
            let state = format!("{state}, project `{dir}`, shared: {shared}");
            [not_ok(&state, &out, "gate: pass"), wrote]
                .into_iter()
                .flatten()
                .collect::<Vec<_>>()
        };
        let ob = apart.git_dir.clone();
        // The fixture is right: with `GIT_WORK_TREE` naming the tree too, the gate passes.
        let both: &[(&str, &Path)] = &[("GIT_DIR", &ob), ("GIT_WORK_TREE", &top)];
        let out = gate_at_top(&top, dir, both);
        assert_eq!(not_ok(dir, &out, "gate: pass"), None);
        wrong.extend(judge(&ob, &ob, "no `.git` at or above the top"));

        let outer = apart.outer.join(".git");
        std::fs::write(&outer, format!("gitdir: {}\n", ob.to_str().unwrap())).unwrap();
        wrong.extend(judge(&outer, &ob, "`GIT_DIR` is `o/.git`, a file"));
        wrong.extend(judge(&ob, &ob, "`o/.git` is a file naming `GIT_DIR`"));
        std::fs::remove_file(&outer).unwrap();

        for (all, case) in [
            (true, "another `.git` at the top, tracking the same files"),
            (false, "another `.git` at the top, tracking nothing"),
        ] {
            init_other(&top, all);
            wrong.extend(judge(&ob, &ob, case));
            std::fs::remove_dir_all(top.join(".git")).unwrap();
        }

        apart.move_above(dir);
        wrong.extend(judge(&outer, &outer, "`GIT_DIR` is `o/.git`, a folder"));
    }

    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Changes the project's `src/lib.rs` in the work tree at `top` as `git commit -a` and
/// `git commit <path>` find it: the index of that commit, which each makes in `git_dir`, holds the
/// change, and the default index doesn't. Returns those indexes by command.
fn commit_indexes(top: &Path, git_dir: &Path, dir: &str) -> [(&'static str, PathBuf); 2] {
    let lib = at(dir, "src/lib.rs");
    std::fs::write(top.join(&lib), "pub fn lock() {}\n").unwrap();
    [
        ("`git commit -a`", "index.lock"),
        ("`git commit <path>`", "next-index-1.lock"),
    ]
    .map(|(command, name)| {
        let index = git_dir.join(name);
        std::fs::copy(git_dir.join("index"), &index).unwrap();
        let vars: &[(&str, &Path)] = &[
            ("GIT_DIR", git_dir),
            ("GIT_WORK_TREE", top),
            ("GIT_INDEX_FILE", &index),
        ];
        git_with(top, &["add", &lib], vars);
        (command, index)
    })
}

/// What `sj hook git commit-msg --root <root>`, run in `cwd` as a hook that left the top of the
/// work tree runs it, did under each of [`commit_indexes`] where it didn't hold the commit.
/// `linked` says git gives the hook `GIT_DIR` too, as in a linked worktree.
fn held_from(
    cwd: &Path,
    root: &Path,
    (top, git_dir, linked): (&Path, &Path, bool),
    dir: &str,
) -> Vec<String> {
    let message = git_dir.join("COMMIT_EDITMSG");
    std::fs::write(&message, "feat(AUTH-002): green\n").unwrap();
    let message = message.to_str().unwrap();
    let relative = if dir.is_empty() { "." } else { dir };
    let hook = |cwd: &Path, root: &str, vars: &[(&str, &Path)]| {
        sj(
            cwd,
            &["hook", "git", "commit-msg", "--root", root, message],
            vars,
        )
    };
    commit_indexes(top, git_dir, dir)
        .iter()
        .filter_map(|(command, index)| {
            let mut vars = vec![("GIT_INDEX_FILE", index.as_path())];
            if linked {
                vars.push(("GIT_DIR", git_dir));
            }
            // The fixture is right: run at the top of the work tree, the hook holds the commit.
            assert_eq!(not_held(command, &hook(top, relative, &vars)), None);
            let state = format!("{command}, project `{dir}`");
            not_held(&state, &hook(cwd, root.to_str().unwrap(), &vars))
        })
        .collect()
}

// `cd src; sj hook git commit-msg --root ..` in a hook of a linked worktree.
#[test]
fn loop_241_a_hook_in_a_subfolder_of_a_linked_worktree_holds_the_commit() {
    let (repo, _specs) = locking("");
    let wt = linked_worktree(&repo);
    let src = wt.top.join("src");
    let git = (wt.top.as_path(), wt.git_dir.as_path(), true);
    let wrong = held_from(&src, Path::new(".."), git, "");

    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

// `cd /; sj hook git commit-msg --root <project>` in a hook of a linked worktree.
#[test]
fn loop_241_a_hook_outside_a_linked_worktree_holds_the_commit() {
    let (repo, _specs) = locking("");
    let wt = linked_worktree(&repo);
    let outside = tempfile::tempdir().unwrap();
    let git = (wt.top.as_path(), wt.git_dir.as_path(), true);
    let wrong = held_from(outside.path(), &wt.top, git, "");

    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

// The same in the main work tree, where git gives the hook the index and no `GIT_DIR`.
#[test]
fn loop_241_a_hook_outside_the_main_work_tree_holds_the_commit() {
    let mut wrong: Vec<String> = Vec::new();
    for dir in PROJECTS {
        let (repo, _specs) = locking(dir);
        let git_dir = repo.path().join(".git");
        let outside = tempfile::tempdir().unwrap();
        let git = (repo.path(), git_dir.as_path(), false);
        wrong.extend(held_from(outside.path(), &repo.path().join(dir), git, dir));
    }

    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// A work tree whose git directory names its top with `core.worktree`, so git takes that for the
/// top wherever it runs.
struct Named {
    _repo: Repo,
    _dir: TempDir,
    top: PathBuf,
    git_dir: PathBuf,
}

impl Named {
    /// `repo`'s branch `feature` as the submodule `mod` of another repository.
    fn submodule(repo: Repo) -> Named {
        let dir = tempfile::tempdir().unwrap();
        let parent = dir.path();
        git_with(parent, &["init", "-q", "-b", "main"], &[]);
        let allow = ["-c", "protocol.file.allow=always", "submodule"];
        let url = repo.path().to_str().unwrap();
        git_with(
            parent,
            &[&allow[..], &["add", "-q", url, "mod"]].concat(),
            &[],
        );
        let top = parent.join("mod");
        let update = ["update", "-q", "--init"];
        git_with(&top, &[&allow[..], &update].concat(), &[]);
        git_with(&top, &["branch", "-q", "main", "origin/main"], &[]);
        let git_dir = git_with(&top, &["rev-parse", "--absolute-git-dir"], &[]);
        Named {
            top,
            git_dir: PathBuf::from(git_dir.trim()),
            _repo: repo,
            _dir: dir,
        }
    }

    /// `repo`, whose project is at `dir`, with `.git` moved to a folder that names the work tree.
    fn separate(repo: Repo, dir: &str) -> Named {
        let tmp = tempfile::tempdir().unwrap();
        let top = repo.path().to_path_buf();
        let git_dir = tmp.path().join("repo.git");
        move_git_dir(&top, &git_dir, dir);
        let config = git_dir.join("config");
        let set = ["config", "-f", config.to_str().unwrap(), "core.worktree"];
        git_with(&top, &[&set[..], &[top.to_str().unwrap()]].concat(), &[]);
        let contract = at(dir, "contract");
        let module = git_dir.join("modules").join(&contract);
        for (dot_git, to) in [(".git".into(), &git_dir), (at(&contract, ".git"), &module)] {
            let link = format!("gitdir: {}\n", to.to_str().unwrap());
            std::fs::write(top.join(dot_git), link).unwrap();
        }
        Named {
            top,
            git_dir,
            _repo: repo,
            _dir: tmp,
        }
    }
}

#[test]
fn loop_241_a_hook_in_a_subfolder_holds_the_commit_where_the_git_dir_names_the_work_tree() {
    let mut wrong: Vec<String> = Vec::new();
    for (dir, submodule) in PROJECTS.into_iter().flat_map(|d| [(d, true), (d, false)]) {
        let (repo, _specs) = locking(dir);
        let tree = if submodule {
            Named::submodule(repo)
        } else {
            Named::separate(repo, dir)
        };
        let (top, git_dir) = (tree.top.as_path(), tree.git_dir.as_path());
        let lib = at(dir, "src/lib.rs");
        std::fs::write(top.join(&lib), "pub fn lock() {}\n").unwrap();
        git_with(top, &["add", &lib], &[]);
        let file = git_dir.join("COMMIT_EDITMSG");
        std::fs::write(&file, "feat(AUTH-002): green\n").unwrap();
        let file = file.to_str().unwrap();
        // As git runs a `commit-msg` hook in such a work tree.
        let index = git_dir.join("index");
        let vars: &[(&str, &Path)] = &[("GIT_DIR", git_dir), ("GIT_INDEX_FILE", &index)];
        let hook = |cwd: &Path, root: Option<&str>| {
            let mut args = vec!["hook", "git", "commit-msg", file];
            args.extend(root.into_iter().flat_map(|root| ["--root", root]));
            sj(cwd, &args, vars)
        };

        // The fixture is right: run at the top of the work tree, the hook holds the commit.
        assert_eq!(not_held(dir, &hook(top, None)), None);
        let project = top.join(dir);
        let src = project.join("src");
        let outside = tempfile::tempdir().unwrap();
        for (name, cwd, root) in [
            ("`cd <project>`", project.as_path(), None),
            ("`cd <project>/src`", &src, None),
            ("`cd <project>/src` with `--root ..`", &src, Some("..")),
            ("`cd` outside", outside.path(), project.to_str()),
        ] {
            let state = format!("{name}, project `{dir}`, submodule: {submodule}");
            wrong.extend(not_held(&state, &hook(cwd, root)));
        }
    }

    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

// `cd <project>; sj gate --base main` in a `pre-push` hook, on a branch that only adds a note and
// on one that adds a tested local scenario with its code, with and without a `[shared]` table.
#[test]
fn gate_228_a_hook_in_a_subfolder_passes_where_the_git_dir_names_the_work_tree() {
    let mut wrong: Vec<String> = Vec::new();
    for (dir, submodule) in PROJECTS.into_iter().flat_map(|d| [(d, true), (d, false)]) {
        for (shared, code) in [(true, false), (false, false), (true, true)] {
            let (repo, _specs) = if code {
                with_math(dir)
            } else {
                let plain = plain_config();
                let files: &[(&str, &str)] = if shared {
                    &[("tests/auth.rs", AUTH_TEST)]
                } else {
                    &[("specjutsu.toml", &plain)]
                };
                let (repo, specs) = sharing(dir, WRONG_SUM, files);
                repo.write(&at(dir, "NOTES.md"), "Notes.\n");
                repo.commit("docs: notes");
                (repo, specs)
            };
            let tree = if submodule {
                Named::submodule(repo)
            } else {
                Named::separate(repo, dir)
            };
            let (top, git_dir) = (tree.top.as_path(), tree.git_dir.as_path());
            let vars: &[(&str, &Path)] = &[("GIT_DIR", git_dir)];
            let project = top.join(dir);
            let src = project.join("src");
            for (name, cwd, root) in [
                ("`cd <project>`", &project, "."),
                ("`cd <project>/src` with `--root ..`", &src, ".."),
            ] {
                let state = format!(
                    "{name}, project `{dir}`, submodule: {submodule}, shared: {shared}, \
                     a source change: {code}"
                );
                let before = staged(top, git_dir, None);
                let out = sj(cwd, &["gate", "--base", "main", "--root", root], vars);
                wrong.extend(not_ok(&state, &out, "gate: pass"));
                if staged(top, git_dir, None) != before {
                    wrong.push(format!("{state}: the gate changed what is staged"));
                }
            }
        }
    }

    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Writes `body` as the hook `name` in `hooks`, after `top`, the folder git starts it in, `msg`,
/// the message file of a `commit-msg` hook, and `sj`.
fn install(hooks: &Path, name: &str, body: &str) {
    let sj = assert_cmd::cargo::cargo_bin("sj");
    let sj = sj.to_string_lossy().replace('\\', "/");
    let script = format!(
        "#!/bin/sh\ntop=$PWD\ncase $1 in /*|?:*) msg=$1 ;; *) msg=$top/$1 ;; esac\n\
         sj='{sj}'\n{body}\n"
    );
    std::fs::create_dir_all(hooks).unwrap();
    let file = hooks.join(name);
    std::fs::write(&file, script).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
}

/// Runs `git <args>` in `cwd` with the hooks in `hooks`, and none of [`GIT_VARS`] set.
fn git_hooked(cwd: &Path, hooks: &Path, args: &[&str]) -> Output {
    hooked_command(cwd, hooks, args).output().unwrap()
}

/// The command [`git_hooked`] runs.
fn hooked_command(cwd: &Path, hooks: &Path, args: &[&str]) -> std::process::Command {
    let hooks = format!("core.hooksPath={}", hooks.to_str().unwrap());
    let mut cmd = std::process::Command::new("git");
    for config in [
        "user.name=fixture",
        "user.email=fixture@example.com",
        "commit.gpgsign=false",
        "core.autocrlf=false",
        &hooks,
    ] {
        cmd.args(["-c", config]);
    }
    cmd.args(args)
        .current_dir(cwd)
        .env_remove("CLAUDE_PROJECT_DIR")
        .env_remove("CARGO_TARGET_DIR");
    for var in GIT_VARS {
        cmd.env_remove(var);
    }
    cmd
}

/// The options that name `apart`'s repository on the command line, and its work tree too when
/// `work_tree`: git passes them on to its hooks, as `GIT_DIR` and `GIT_WORK_TREE`.
fn named(apart: &Apart, work_tree: bool) -> Vec<String> {
    let mut args = vec![format!("--git-dir={}", apart.git_dir.to_str().unwrap())];
    if work_tree {
        args.push(format!("--work-tree={}", apart.top.to_str().unwrap()));
    }
    args
}

/// `git <options> <args>` at `apart`'s top, with the hooks of its git directory.
fn git_apart(apart: &Apart, options: &[String], args: &[&str]) -> Output {
    let args: Vec<&str> = options
        .iter()
        .map(String::as_str)
        .chain(args.iter().copied())
        .collect();
    git_hooked(&apart.top, &apart.git_dir.join("hooks"), &args)
}

// `cd ..; sj hook git commit-msg --root "$top"` in a hook of `git --git-dir=<dir> commit`: the
// work tree has no `.git`, and the hook left it.
#[test]
fn loop_241_a_hook_that_leaves_a_work_tree_with_no_dot_git_holds_the_commit() {
    let mut wrong: Vec<String> = Vec::new();
    for dir in PROJECTS {
        for work_tree in [false, true] {
            let apart = Apart::new(locking(dir).0, dir);
            install(
                &apart.git_dir.join("hooks"),
                "commit-msg",
                "cd .. && exec \"$sj\" hook git commit-msg --root \"$top\" \"$msg\"",
            );
            std::fs::write(apart.top.join(at(dir, "src/lib.rs")), "pub fn lock() {}\n").unwrap();
            let out = git_apart(
                &apart,
                &named(&apart, work_tree),
                &["commit", "-a", "-m", "feat(AUTH-002): green"],
            );
            let state = format!("project `{dir}`, `--work-tree`: {work_tree}");
            wrong.extend(not_held(&state, &out));
        }
    }

    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

// `cd ..; sj gate --base main --root "$top"` in a `pre-push` hook of the same repository: the gate
// judges the work tree, and reads no file beside it.
#[test]
fn gate_228_a_hook_that_leaves_a_work_tree_with_no_dot_git_hashes_no_file_outside_it() {
    let mut wrong: Vec<String> = Vec::new();
    // Each with `--work-tree` or without, with a `[shared]` table or without, and with a tested
    // local scenario, whose red run makes the gate hash the tree, or an unspecified change.
    for case in 0..8 {
        let (work_tree, shared, specified) = (case & 1 != 0, case & 2 != 0, case & 4 != 0);
        let (repo, _specs) = if specified {
            (if shared { with_math } else { plain_math })("")
        } else {
            let plain = plain_config();
            let files: &[(&str, &str)] = if shared {
                &[("tests/auth.rs", AUTH_TEST)]
            } else {
                &[("specjutsu.toml", &plain)]
            };
            let (repo, specs) = sharing("", WRONG_SUM, files);
            repo.write("src/lib.rs", &WRONG_SUM.replace("a - b", "a + b"));
            repo.commit("fix: add");
            (repo, specs)
        };
        let apart = Apart::new(repo, "");
        let outside = apart.outer.join("private.txt");
        std::fs::write(&outside, "outside the work tree\n").unwrap();
        install(
            &apart.git_dir.join("hooks"),
            "pre-push",
            "cd .. && exec \"$sj\" gate --base main --root \"$top\"",
        );
        let remote = tempfile::tempdir().unwrap();
        let bare = remote.path().join("remote.git");
        let bare = bare.to_str().unwrap();
        git_with(remote.path(), &["init", "-q", "--bare", bare], &[]);

        let options = named(&apart, work_tree);
        let out = git_apart(&apart, &options, &["push", bare, "HEAD:refs/heads/z"]);

        let state = format!("`--work-tree`: {work_tree}, shared: {shared}, specified: {specified}");
        let (pushed, verdict) = if specified {
            (true, "gate: pass")
        } else {
            (false, "unspecified change")
        };
        if out.status.success() != pushed || !text(&out).contains(verdict) {
            wrong.push(format!("{state}: {:?}\n{}", out.status.code(), text(&out)));
        }
        let file = outside.to_str().unwrap();
        let blob = git_with(&apart.outer, &["hash-object", file], &[]);
        if git_apart(&apart, &options, &["cat-file", "-e", blob.trim()])
            .status
            .success()
        {
            wrong.push(format!(
                "{state}: the outside file is in the object database"
            ));
        }
    }

    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Where git runs a repository's hooks from.
#[derive(Debug, Clone, Copy)]
enum Layout {
    /// The repository's main work tree, where git gives a hook no `GIT_DIR`.
    Main,
    /// A linked worktree, where `GIT_DIR` is absolute.
    Linked,
    /// A linked worktree, with a hook that drops `GIT_DIR` before it runs `sj`.
    LinkedUnset,
    /// The repository as a submodule of another, where `GIT_DIR` is absolute too.
    Submodule,
}

/// Every layout with every project it can hold. In a linked worktree `sj` ignores the hook's
/// `GIT_DIR` when it starts at the top of the work tree, so only a hook that changes folder before
/// it runs `sj` needs `unset GIT_DIR` there.
const LAYOUTS: [(Layout, &str); 7] = [
    (Layout::Main, ""),
    (Layout::Main, "svc"),
    (Layout::Linked, ""),
    (Layout::Linked, "svc"),
    (Layout::LinkedUnset, "svc"),
    (Layout::Submodule, ""),
    (Layout::Submodule, "svc"),
];

/// A repository set out as a [`Layout`].
struct Hooked {
    top: PathBuf,
    hooks: PathBuf,
    _keep: Box<dyn std::any::Any>,
}

impl Hooked {
    fn new(repo: Repo, layout: Layout) -> Hooked {
        match layout {
            Layout::Main => Hooked {
                top: repo.path().to_path_buf(),
                hooks: repo.path().join(".git/hooks"),
                _keep: Box::new(repo),
            },
            Layout::Linked | Layout::LinkedUnset => {
                let wt = linked_worktree(&repo);
                Hooked {
                    top: wt.top.clone(),
                    hooks: repo.path().join(".git/hooks"),
                    _keep: Box::new((repo, wt)),
                }
            }
            Layout::Submodule => {
                let module = Named::submodule(repo);
                Hooked {
                    top: module.top.clone(),
                    hooks: module.git_dir.join("hooks"),
                    _keep: Box::new(module),
                }
            }
        }
    }

    /// Installs the hook `name`, which runs `sj <args>` at the top of the work tree.
    fn run_on(&self, layout: Layout, name: &str, args: &str) {
        let unset = match layout {
            Layout::LinkedUnset => "unset GIT_DIR\n",
            _ => "",
        };
        install(&self.hooks, name, &format!("{unset}exec \"$sj\" {args}"));
    }

    fn git(&self, args: &[&str]) -> Output {
        git_hooked(&self.top, &self.hooks, args)
    }
}

// A real `pre-push` hook runs the gate, which reads the base shared specs in the submodule: without
// them `AUTH-001` would be new, and the push would fail.
#[test]
fn gate_228_a_pre_push_hook_reads_the_shared_submodule() {
    let mut wrong: Vec<String> = Vec::new();
    for (layout, dir) in LAYOUTS {
        let (repo, _specs) = with_math(dir);
        let hooked = Hooked::new(repo, layout);
        let root = if dir.is_empty() { "." } else { dir };
        hooked.run_on(
            layout,
            "pre-push",
            &format!("gate --base main --root {root}"),
        );
        let remote = tempfile::tempdir().unwrap();
        let bare = remote.path().join("remote.git");
        let bare = bare.to_str().unwrap();
        git_with(remote.path(), &["init", "-q", "--bare", bare], &[]);

        let out = hooked.git(&["push", bare, "HEAD:refs/heads/z"]);

        if !out.status.success() || !text(&out).contains("gate: pass") {
            let code = out.status.code();
            wrong.push(format!(
                "{layout:?}, project `{dir}`: {code:?}\n{}",
                text(&out)
            ));
        }
    }

    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// [`sharing`] with a moved pin that brings the `[keep]` scenario `AUTH-002`, which needs no red
/// run and which the active local task names.
fn keeping(dir: &str) -> (Repo, Repo) {
    let (repo, specs) = sharing(dir, "", &[]);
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
    (repo, specs)
}

// A real `commit-msg` hook: a `[keep]` shared scenario and a scope that is no scenario pass, which
// only a hook that reads the shared specs can tell, and a new shared scenario is held.
#[test]
fn loop_241_a_commit_msg_hook_reads_the_shared_submodule() {
    let mut wrong: Vec<String> = Vec::new();
    for (layout, dir) in LAYOUTS {
        for kept in [true, false] {
            let (repo, _specs) = if kept { keeping(dir) } else { locking(dir) };
            let hooked = Hooked::new(repo, layout);
            hooked.run_on(layout, "commit-msg", "hook git commit-msg \"$msg\"");
            std::fs::write(hooked.top.join(at(dir, "src/lib.rs")), "pub fn lock() {}\n").unwrap();
            let messages: &[&str] = if kept {
                &["feat(AUTH-002): green", "fix(UTF-8): thing"]
            } else {
                &["feat(AUTH-002): green"]
            };
            for message in messages {
                let out = hooked.git(&["commit", "-a", "-m", message]);
                let state = format!("{layout:?}, `{message}`, project `{dir}`");
                if !kept {
                    wrong.extend(not_held(&state, &out));
                } else if out.status.success() {
                    git_with(&hooked.top, &["reset", "-q", "--soft", "HEAD~"], &[]);
                } else {
                    wrong.push(format!("{state}: {:?}\n{}", out.status.code(), text(&out)));
                }
            }
        }
    }

    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

// A test edited after its red commit is replayed in a temporary checkout, where the hook's
// variables must not point git back at the repository it runs for.
#[test]
fn gate_228_a_pre_push_hook_replays_tests_without_touching_its_work_tree() {
    let mut wrong: Vec<String> = Vec::new();
    for (layout, dir) in LAYOUTS {
        let (repo, _specs) = with_math(dir);
        repo.write(
            &at(dir, "tests/add.rs"),
            "#[test]\nfn math_001_adds() { assert_eq!(demo::add(2, 2), 2 + 2); }\n",
        );
        repo.commit("chore: tidy");
        let hooked = Hooked::new(repo, layout);
        let root = if dir.is_empty() { "." } else { dir };
        hooked.run_on(
            layout,
            "pre-push",
            &format!("gate --base main --root {root}"),
        );
        let remote = tempfile::tempdir().unwrap();
        let bare = remote.path().join("remote.git");
        let bare = bare.to_str().unwrap();
        git_with(remote.path(), &["init", "-q", "--bare", bare], &[]);

        let out = hooked.git(&["push", bare, "HEAD:refs/heads/z"]);

        let state = format!("{layout:?}, project `{dir}`");
        if !out.status.success() || !text(&out).contains("gate: pass") {
            wrong.push(format!("{state}: {:?}\n{}", out.status.code(), text(&out)));
        }
        let status = git_with(&hooked.top, &["status", "--porcelain"], &[]);
        if !status.is_empty() {
            wrong.push(format!("{state}, status after the push:\n{status}"));
        }
    }

    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// A repo whose `main` has a cargo project in `app`, with `sources = ["src/**"]` and the main spec
/// `AUTH-001`, on the branch `feature`.
fn in_app() -> Repo {
    let repo = Repo::with_lib("");
    repo.write(
        "app/Cargo.toml",
        "[package]\nname = \"app\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[workspace]\n",
    );
    repo.write("app/specjutsu.toml", &plain_config());
    repo.write("app/src/auth.rs", "pub fn auth() {}\n");
    repo.write("app/openspec/specs/auth/spec.md", AUTH_SPEC);
    repo.commit("main: app");
    repo.branch("feature");
    repo
}

/// Commits, in the work tree at `top`, an approved change in `app` that adds `AUTH-002` and whose
/// one task names `ids`, with no red run for any; then stages a change of `app/src/auth.rs`.
fn stage_locking_app(repo: &Repo, top: &Path, ids: &str) {
    let change = top.join("app/openspec/changes/lockout");
    std::fs::create_dir_all(change.join("specs/auth")).unwrap();
    std::fs::write(change.join("proposal.md"), "## Why\n\nLock.\n").unwrap();
    std::fs::write(
        change.join("specs/auth/spec.md"),
        spec_md(&[("AUTH-002", "Lock")]),
    )
    .unwrap();
    std::fs::write(change.join("tasks.md"), format!("- [ ] 1.1 Lock ({ids})\n")).unwrap();
    approve(&top.join("app"), "lockout");
    let to = top.to_str().unwrap();
    repo.git(&["-C", to, "add", "-A"]);
    repo.git(&["-C", to, "commit", "-q", "-m", "docs: plan lockout"]);
    std::fs::write(top.join("app/src/auth.rs"), "pub fn lock() {}\n").unwrap();
    repo.git(&["-C", to, "add", "app/src/auth.rs"]);
}

/// The refusal of a commit of `app/src/auth.rs` for want of a red run of `AUTH-002`.
const APP_HELD: &str =
    "specjutsu: app/src/auth.rs: write a failing test for AUTH-002 first (sj test AUTH-002)";

/// `None` when `out` refused with [`APP_HELD`] and asked nothing of `AUTH-001`; else what it did in
/// `state`.
fn not_app_held(state: &str, out: &Output) -> Option<String> {
    let held = !out.status.success()
        && String::from_utf8_lossy(&out.stderr)
            .lines()
            .any(|l| l == APP_HELD)
        && !text(out).contains("AUTH-001");
    (!held).then(|| format!("{state}: {:?}\n{}", out.status.code(), text(out)))
}

#[test]
fn adapt_142_the_commit_hook_checks_a_subfolder_project_named_by_root() {
    let repo = in_app();
    let wt = linked_worktree(&repo);
    stage_locking_app(&repo, &wt.top, "AUTH-002");
    let hooks = repo.path().join(".git/hooks");
    install(
        &hooks,
        "commit-msg",
        "exec \"$sj\" hook git commit-msg --root app \"$1\"",
    );
    // The fixture is right: without git's variables the hook holds the commit.
    let message = wt.git_dir.join("COMMIT_EDITMSG");
    std::fs::write(&message, "chore: lock\n").unwrap();
    let message = message.to_str().unwrap();
    let args = ["hook", "git", "commit-msg", "--root", "app", message];
    assert_eq!(not_app_held("no variables", &sj(&wt.top, &args, &[])), None);
    let head = || git_with(&wt.top, &["rev-parse", "HEAD"], &[]);
    let before = head();

    let out = git_hooked(&wt.top, &hooks, &["commit", "-m", "chore: lock"]);

    assert_eq!(not_app_held("the hook", &out), None);
    assert_eq!(head(), before);
}

#[test]
fn adapt_143_the_installed_hook_needs_no_red_run_for_a_subfolders_unchanged_scenario() {
    let repo = in_app();
    Command::cargo_bin("sj")
        .unwrap()
        .args(["init", "--agents", "git"])
        .current_dir(repo.path().join("app"))
        .env("GIT_CONFIG_GLOBAL", "/nonexistent/specjutsu-test-gitconfig")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env_remove("CLAUDE_PROJECT_DIR")
        .assert()
        .success();
    let hooks = repo.path().join(".git/hooks");
    assert!(hooks.join("commit-msg").is_file());
    let wt = linked_worktree(&repo);
    stage_locking_app(&repo, &wt.top, "AUTH-001, AUTH-002");
    // The fixture is right: without git's variables the hook asks for `AUTH-002` alone.
    let message = wt.git_dir.join("COMMIT_EDITMSG");
    std::fs::write(&message, "chore: lock\n").unwrap();
    let args = ["hook", "git", "commit-msg", message.to_str().unwrap()];
    assert_eq!(not_app_held("no variables", &sj(&wt.top, &args, &[])), None);
    let head = || git_with(&wt.top, &["rev-parse", "HEAD"], &[]);
    let before = head();

    // The installed block finds this build's `sj` on `PATH`.
    let bin = assert_cmd::cargo::cargo_bin("sj");
    let rest = std::env::var_os("PATH").unwrap();
    let path = std::env::join_paths(
        std::iter::once(bin.parent().unwrap().to_path_buf()).chain(std::env::split_paths(&rest)),
    )
    .unwrap();
    let out = hooked_command(&wt.top, &hooks, &["commit", "-m", "chore: lock"])
        .env("PATH", path)
        .output()
        .unwrap();

    assert_eq!(not_app_held("the installed hook", &out), None);
    assert_eq!(head(), before);
}

#[test]
fn adapt_144_a_gate_run_by_a_hook_reads_a_subfolder_projects_shared_specs() {
    let (repo, _specs) = with_math("app");
    let wt = linked_worktree(&repo);
    let args = ["gate", "--base", "main", "--root", "app"];
    // The fixture is right: outside a hook the gate passes.
    let plain = sj(&wt.top, &args, &[]);
    assert_eq!(not_ok("no variables", &plain, "gate: pass"), None);

    let out = sj(&wt.top, &args, &[("GIT_DIR", &wt.git_dir)]);

    assert_eq!(not_ok("`GIT_DIR` alone", &out, "gate: pass"), None);
}

#[test]
fn adapt_145_a_git_dir_is_kept_where_the_start_folder_is_not_the_top_of_its_work_tree() {
    let mut apart = Apart::new(locking("").0, "");
    apart.move_above("");
    assert_eq!(apart.git_dir, apart.outer.join(".git"));
    assert!(!apart.top.join(".git").exists());
    // The hook gets `GIT_DIR` alone, or it exits before `sj` runs.
    install(
        &apart.git_dir.join("hooks"),
        "commit-msg",
        "[ -n \"$GIT_DIR\" ] && [ -z \"${GIT_WORK_TREE+set}\" ] || exit 3\n\
         exec \"$sj\" hook git commit-msg \"$msg\"",
    );
    std::fs::write(apart.top.join("src/lib.rs"), "pub fn lock() {}\n").unwrap();

    let out = git_apart(
        &apart,
        &named(&apart, false),
        &["commit", "-a", "-m", "feat(AUTH-002): green"],
    );

    assert_eq!(not_held("`GIT_DIR` is `o/.git`", &out), None);
}

// `git --git-dir=<top>/.git --work-tree=<top> commit` names both, and `GIT_WORK_TREE` stays for the
// git `sj` runs in `app`: without `GIT_DIR`, that git would read the other repository there.
#[test]
fn adapt_145_a_git_dir_is_kept_where_git_work_tree_is_set() {
    let mut wrong: Vec<String> = Vec::new();
    for linked in [false, true] {
        // The `.git` in `app` is a folder, or a file that names one elsewhere.
        for separate in [false, true] {
            let repo = in_app();
            let wt = linked.then(|| linked_worktree(&repo));
            let (top, git_dir) = match &wt {
                Some(wt) => (wt.top.clone(), wt.git_dir.clone()),
                None => (repo.path().to_path_buf(), repo.path().join(".git")),
            };
            stage_locking_app(&repo, &top, "AUTH-002");
            let message = git_dir.join("COMMIT_EDITMSG");
            std::fs::write(&message, "chore: lock\n").unwrap();
            let message = message.to_str().unwrap();
            let args = ["hook", "git", "commit-msg", "--root", "app", message];
            let vars: &[(&str, &Path)] = &[("GIT_DIR", &git_dir), ("GIT_WORK_TREE", &top)];
            // The fixture is right: with no other `.git` in `app`, the hook holds the commit.
            assert_eq!(not_app_held("no `app/.git`", &sj(&top, &args, vars)), None);

            let other = tempfile::tempdir().unwrap();
            let elsewhere = format!(
                "--separate-git-dir={}",
                other.path().join("other.git").to_str().unwrap()
            );
            let mut init = vec!["init", "-q", "-b", "main"];
            if separate {
                init.push(&elsewhere);
            }
            git_with(&top.join("app"), &init, &[]);
            assert_eq!(top.join("app/.git").is_file(), separate);

            let state = format!("linked work tree: {linked}, `app/.git` file: {separate}");
            wrong.extend(not_app_held(&state, &sj(&top, &args, vars)));
        }
    }

    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

// Git reports an empty `--show-prefix` inside a git directory too, which has no work tree to be the
// top of: without `GIT_DIR`, the git `sj` runs in the project would find another repository or none.
#[test]
fn adapt_145_a_git_dir_is_kept_in_a_bare_repository_and_inside_a_git_directory() {
    let mut wrong: Vec<String> = Vec::new();

    // Started inside `.git`, which is `o/.git`, on the project in its work tree `o/b`.
    let mut apart = Apart::new(locking("").0, "");
    apart.move_above("");
    let (top, git_dir) = (apart.top.as_path(), apart.git_dir.as_path());
    std::fs::write(top.join("src/lib.rs"), "pub fn lock() {}\n").unwrap();
    let both: &[(&str, &Path)] = &[("GIT_DIR", git_dir), ("GIT_WORK_TREE", top)];
    git_with(top, &["add", "src/lib.rs"], both);
    let message = git_dir.join("COMMIT_EDITMSG");
    std::fs::write(&message, "feat(AUTH-002): green\n").unwrap();
    let (message, root) = (message.to_str().unwrap(), top.to_str().unwrap());
    let args = ["hook", "git", "commit-msg", "--root", root, message];
    let alone: &[(&str, &Path)] = &[("GIT_DIR", git_dir)];
    // The fixture is right: started at the top of the work tree, the hook holds the commit.
    assert_eq!(not_held("at the top", &sj(top, &args, alone)), None);
    std::fs::create_dir_all(git_dir.join("hooks")).unwrap();
    for (state, start) in [
        ("started in `.git`", git_dir.to_path_buf()),
        ("started in `.git/hooks`", git_dir.join("hooks")),
    ] {
        wrong.extend(not_held(state, &sj(&start, &args, alone)));
    }

    // Started in a bare repository, on a project outside it that has no `.git`.
    let repo = in_app();
    let dir = tempfile::tempdir().unwrap();
    let bare = dir.path().join("bare.git");
    let from = repo.path().to_str().unwrap();
    git_with(
        dir.path(),
        &["clone", "-q", "--bare", from, bare.to_str().unwrap()],
        &[],
    );
    let site = dir.path().join("site");
    std::fs::create_dir_all(site.join("openspec/specs")).unwrap();
    std::fs::write(site.join("specjutsu.toml"), plain_config()).unwrap();
    let args = ["status", "--worktrees", "--root", site.to_str().unwrap()];
    let vars: &[(&str, &Path)] = &[("GIT_DIR", &bare)];
    let listed = |state: &str, out: &Output| {
        let listed =
            out.status.success() && String::from_utf8_lossy(&out.stdout).contains("bare.git");
        (!listed).then(|| format!("{state}: {:?}\n{}", out.status.code(), text(out)))
    };
    // The fixture is right: started outside any repository, `sj` reads the bare one.
    assert_eq!(listed("outside", &sj(dir.path(), &args, vars)), None);
    wrong.extend(listed(
        "started in a bare repository",
        &sj(&bare, &args, vars),
    ));

    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// [`in_app`] with [`stage_locking_app`] in its main checkout, and a `commit-msg` hook that runs
/// `sj hook git commit-msg --root app "$1"` once `given`, a shell test of the variables git gave
/// it, holds, and else exits 3. Before it runs `sj` it leaves [`HOOK_RAN`] in `GIT_DIR`. Returns
/// the repo and its hooks folder.
fn hooked_app(given: &str) -> (Repo, PathBuf) {
    let repo = in_app();
    stage_locking_app(&repo, repo.path(), "AUTH-002");
    let hooks = repo.path().join(".git/hooks");
    install(
        &hooks,
        "commit-msg",
        &format!(
            "{given} || exit 3\n: > \"$GIT_DIR/{HOOK_RAN}\"\n\
             exec \"$sj\" hook git commit-msg --root app \"$1\""
        ),
    );
    (repo, hooks)
}

/// The file [`hooked_app`]'s hook leaves.
const HOOK_RAN: &str = "hook-ran";

/// A shell test that git gave a hook an absolute `GIT_DIR` and `GIT_WORK_TREE=.`.
const ABSOLUTE_GIT_DIR: &str =
    "case $GIT_DIR in /*|?:*) true ;; *) false ;; esac && [ \"$GIT_WORK_TREE\" = . ]";

/// `git --git-dir=<top>/.git --work-tree=<top> commit -m "chore: lock"` at the top of `repo`, with
/// the hooks in `hooks`.
fn commit_naming_both(repo: &Repo, hooks: &Path) -> Output {
    let top = repo.path();
    let git_dir = format!("--git-dir={}", top.join(".git").to_str().unwrap());
    let work_tree = format!("--work-tree={}", top.to_str().unwrap());
    let args = [&git_dir, &work_tree, "commit", "-m", "chore: lock"];
    git_hooked(top, hooks, &args)
}

#[test]
fn adapt_146_the_commit_hook_holds_a_commit_made_with_a_relative_git_dir_and_work_tree() {
    let (repo, hooks) = hooked_app("[ \"$GIT_DIR\" = .git ] && [ \"$GIT_WORK_TREE\" = . ]");
    let head = || git_with(repo.path(), &["rev-parse", "HEAD"], &[]);
    let before = head();

    let args = ["--work-tree=.", "commit", "-m", "chore: lock"];
    let out = git_hooked(repo.path(), &hooks, &args);

    assert_eq!(not_app_held("`--work-tree=.`", &out), None);
    assert_eq!(head(), before);
}

#[test]
fn adapt_147_the_commit_hook_holds_a_commit_made_with_a_relative_git_work_tree_alone() {
    let (repo, hooks) = hooked_app(ABSOLUTE_GIT_DIR);
    let head = || git_with(repo.path(), &["rev-parse", "HEAD"], &[]);
    let before = head();

    let out = commit_naming_both(&repo, &hooks);

    assert_eq!(not_app_held("`--git-dir` and `--work-tree`", &out), None);
    assert_eq!(head(), before);
}

#[test]
fn adapt_148_a_file_outside_the_project_is_not_judged_under_a_relative_git_work_tree() {
    let (repo, hooks) = hooked_app(ABSOLUTE_GIT_DIR);
    repo.git(&["restore", "--staged", "--worktree", "app/src/auth.rs"]);
    repo.write("src/build.rs", "fn main() {}\n");
    repo.git(&["add", "src/build.rs"]);
    let staged = repo.git(&["diff", "--cached", "--name-only"]);
    assert_eq!(staged, "src/build.rs\n");
    let head = || git_with(repo.path(), &["rev-parse", "HEAD"], &[]);
    let before = head();

    let out = commit_naming_both(&repo, &hooks);

    assert!(
        out.status.success(),
        "{:?}\n{}",
        out.status.code(),
        text(&out)
    );
    let ran = repo.path().join(".git").join(HOOK_RAN);
    assert!(ran.is_file(), "the hook did not run `sj`");
    assert_ne!(head(), before);
    let committed = repo.git(&["show", "--name-only", "--format=", "HEAD"]);
    assert_eq!(committed, "src/build.rs\n");
}
