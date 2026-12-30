//! DEMO-001 to DEMO-019 (specjutsu/changes/add-sj-demo): `sj demo`.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use assert_cmd::Command;
use tempfile::TempDir;

use crate::support::Repo;

const RED: &str = "test: fail — 2 failed, 0 passed";
const GREEN: &str = "test: pass — 2 passed";
const PROVEN: &str = "gate: pass — 2 scenarios proven (2 red:assert)";

/// The variables that would change what the demo, its `git` or its `cargo` do.
const CLEARED: &[&str] = &[
    "CARGO",
    "CARGO_BUILD_TARGET",
    "CARGO_BUILD_TARGET_DIR",
    "CARGO_ENCODED_RUSTFLAGS",
    "CARGO_TARGET_DIR",
    "RUSTC",
    "RUSTFLAGS",
    "CI",
    "GITHUB_ACTIONS",
    "EMAIL",
    "GIT_ALTERNATE_OBJECT_DIRECTORIES",
    "GIT_AUTHOR_EMAIL",
    "GIT_AUTHOR_NAME",
    "GIT_COMMITTER_EMAIL",
    "GIT_COMMITTER_NAME",
    "GIT_COMMON_DIR",
    "GIT_CONFIG_COUNT",
    "GIT_CONFIG_NOSYSTEM",
    "GIT_CONFIG_PARAMETERS",
    "GIT_CONFIG_SYSTEM",
    "GIT_DIR",
    "GIT_GRAFT_FILE",
    "GIT_IMPLICIT_WORK_TREE",
    "GIT_INDEX_FILE",
    "GIT_NO_REPLACE_OBJECTS",
    "GIT_OBJECT_DIRECTORY",
    "GIT_PREFIX",
    "GIT_REPLACE_REF_BASE",
    "GIT_SHALLOW_FILE",
    "GIT_WORK_TREE",
];

/// A folder of the test's own: `tmp/` is the system's temporary folder for the demo, `cwd/` the
/// folder it runs in, and `gitconfig` its global git config, empty unless a test writes it.
struct Sandbox {
    dir: TempDir,
}

impl Sandbox {
    fn new() -> Self {
        let sandbox = Sandbox {
            dir: tempfile::tempdir().unwrap(),
        };
        std::fs::create_dir(sandbox.tmp()).unwrap();
        std::fs::create_dir(sandbox.cwd()).unwrap();
        std::fs::write(sandbox.gitconfig(), "").unwrap();
        sandbox
    }

    fn path(&self) -> &Path {
        self.dir.path()
    }

    fn tmp(&self) -> PathBuf {
        self.path().join("tmp")
    }

    fn cwd(&self) -> PathBuf {
        self.path().join("cwd")
    }

    fn gitconfig(&self) -> PathBuf {
        self.path().join("gitconfig")
    }

    /// `sj demo <args>` with `path` as the `PATH`.
    fn demo(&self, args: &[&str], path: OsString) -> Command {
        let mut cmd = Command::cargo_bin("sj").unwrap();
        for name in CLEARED {
            cmd.env_remove(name);
        }
        cmd.arg("demo")
            .args(args)
            .current_dir(self.cwd())
            .env("PATH", path)
            .env("GIT_CONFIG_GLOBAL", self.gitconfig())
            .env("TMPDIR", self.tmp())
            .env("TMP", self.tmp())
            .env("TEMP", self.tmp());
        cmd
    }

    /// The `sj-demo-` folders in the temporary folder.
    fn demo_folders(&self) -> Vec<OsString> {
        std::fs::read_dir(self.tmp())
            .unwrap()
            .map(|e| e.unwrap().file_name())
            .filter(|n| n.to_string_lossy().starts_with("sj-demo-"))
            .collect()
    }
}

/// What a run of the demo printed and how it ended.
struct Run {
    code: Option<i32>,
    stdout: String,
    stderr: String,
}

impl Run {
    fn of(cmd: &mut Command) -> Self {
        let out = cmd.output().unwrap();
        Run {
            code: out.status.code(),
            stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
        }
    }

    fn all(&self) -> String {
        format!(
            "exit {:?}\nstdout:\n{}\nstderr:\n{}",
            self.code, self.stdout, self.stderr
        )
    }

    fn lines(&self) -> Vec<&str> {
        self.stdout.lines().collect()
    }

    /// The index of the first line at or after `from` for which `wanted` holds.
    fn find(&self, from: usize, what: &str, wanted: impl Fn(&str) -> bool) -> usize {
        self.lines()
            .iter()
            .enumerate()
            .skip(from)
            .find(|(_, l)| wanted(l))
            .map(|(i, _)| i)
            .unwrap_or_else(|| panic!("no {what} from line {from}:\n{}", self.all()))
    }

    /// The path on the `project ` line.
    fn project(&self) -> PathBuf {
        let lines = self.lines();
        let line = lines[self.find(0, "`project ` line", |l| l.starts_with("project "))];
        PathBuf::from(line["project ".len()..].trim())
    }
}

/// The `PATH` the tests run with, which has `git` and `cargo`.
fn outer_path() -> OsString {
    std::env::var_os("PATH").expect("the tests run with a PATH")
}

/// An executable script in `dir`: `name` running `unix`, or `name.cmd` running `windows`.
fn script(dir: &Path, name: &str, unix: &str, windows: &str) {
    std::fs::create_dir_all(dir).unwrap();
    if cfg!(windows) {
        std::fs::write(dir.join(format!("{name}.cmd")), windows).unwrap();
    } else {
        let file = dir.join(name);
        std::fs::write(&file, unix).unwrap();
        executable(&file);
    }
}

fn executable(file: &Path) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(file, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    #[cfg(not(unix))]
    let _ = file;
}

/// The run DEMO-001 to DEMO-004 and DEMO-006 assert on: `sj demo --runner cargo`.
struct Shared {
    run: Run,
    /// What the run left, read before its temporary folder is removed; `None` when the run
    /// printed no `project ` line.
    left: Option<Left>,
}

struct Left {
    is_dir: bool,
    name: String,
    /// The project's parent and the temporary folder, links resolved.
    parent: Option<PathBuf>,
    tmp: PathBuf,
    has_config: bool,
    spec: String,
}

fn shared() -> &'static Shared {
    static SHARED: OnceLock<Shared> = OnceLock::new();
    SHARED.get_or_init(|| {
        let sandbox = Sandbox::new();
        let run = Run::of(&mut sandbox.demo(&["--runner", "cargo"], outer_path()));
        let left = run
            .lines()
            .iter()
            .any(|l| l.starts_with("project "))
            .then(|| {
                let project = run.project();
                Left {
                    is_dir: project.is_dir(),
                    name: project
                        .file_name()
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or_default(),
                    parent: project.parent().and_then(|p| p.canonicalize().ok()),
                    tmp: sandbox.tmp().canonicalize().unwrap(),
                    has_config: project.join("specjutsu.toml").is_file(),
                    spec: std::fs::read_to_string(project.join("specjutsu/specs/auth/spec.md"))
                        .unwrap_or_default(),
                }
            });
        Shared { run, left }
    })
}

#[test]
fn demo_001_a_proven_change_passes_the_gate() {
    let run = &shared().run;
    let mut from = 0;
    for wanted in [RED, GREEN, "verify: ok", PROVEN] {
        from = run.find(from, &format!("line `{wanted}`"), |l| l == wanted) + 1;
    }
    assert_eq!(run.code, Some(0), "{}", run.all());
}

#[test]
fn demo_002_each_command_is_printed_before_its_output() {
    let run = &shared().run;
    let commands: Vec<(usize, &str)> = run
        .lines()
        .into_iter()
        .enumerate()
        .filter(|(_, l)| l.starts_with("$ sj "))
        .collect();
    let wanted = [
        "$ sj spec approve add-token-check",
        "$ sj status",
        "$ sj test",
        "$ sj test",
        "$ sj task done add-token-check 1.1",
        "$ sj verify",
        "$ sj spec archive add-token-check",
        "$ sj gate --base main",
        "$ sj gate --base main",
    ];
    assert_eq!(commands.len(), wanted.len(), "{}", run.all());
    for ((_, line), start) in commands.iter().zip(wanted) {
        assert!(
            line.starts_with(start),
            "`{line}`, not `{start}`:\n{}",
            run.all()
        );
    }

    let red = run.find(0, "red result", |l| l == RED);
    let (first, second) = (commands[2].0, commands[3].0);
    assert!(first < red && red < second, "{}", run.all());
}

#[test]
fn demo_003_the_gate_refuses_a_deleted_test() {
    let run = &shared().run;
    let gate = |l: &str| l.starts_with("$ sj gate --base main");
    let first = run.find(0, "first gate command", gate);
    let second = run.find(first + 1, "second gate command", gate);
    run.find(second + 1, "failed gate", |l| l == "gate: fail — 1 problem");
    run.find(second + 1, "removed test", |l| {
        l.starts_with("fail    removed-test") && l.contains("auth_001_rejects_expired_token")
    });
    assert_eq!(run.code, Some(0), "{}", run.all());
}

#[test]
fn demo_004_it_ends_with_the_result_the_project_and_a_next_step() {
    let run = &shared().run;
    let lines = run.lines();
    assert!(lines.len() >= 3, "{}", run.all());
    let last = &lines[lines.len() - 3..];
    assert!(last[0].starts_with("demo: ok"), "{}", run.all());
    assert!(last[1].starts_with("project "), "{}", run.all());
    assert!(run.project().is_absolute(), "{}", run.all());
    assert!(last[2].starts_with("hint    "), "{}", run.all());
    assert!(last[2].contains("sj init --agents"), "{}", run.all());
}

#[test]
fn demo_005_a_step_with_another_result_stops_the_demo() {
    let sandbox = Sandbox::new();
    // cargo itself runs, and building the project's tests fails.
    let rustc = sandbox.path().join("no-such-rustc");
    let run = Run::of(
        sandbox
            .demo(&["--runner", "cargo"], outer_path())
            .env("RUSTC", &rustc),
    );

    let test = run.find(0, "`$ sj test` line", |l| l.starts_with("$ sj test"));
    let built = run.find(test + 1, "build failure", |l| {
        l == "test: fail — build failed"
    });
    let failed = run.find(built + 1, "`demo: failed` line", |l| {
        l.starts_with("demo: failed at `sj test`")
    });
    let lines = run.lines();
    assert!(
        lines[built..failed]
            .iter()
            .any(|l| l.contains("no-such-rustc")),
        "{}",
        run.all()
    );
    assert!(lines[failed].contains(RED), "{}", run.all());
    run.find(failed + 1, "`project ` line", |l| l.starts_with("project "));
    assert!(
        !lines[test + 1..].iter().any(|l| l.starts_with("$ sj ")),
        "{}",
        run.all()
    );
    assert_eq!(run.code, Some(1), "{}", run.all());
}

#[test]
fn demo_006_the_project_is_left_in_the_temporary_folder() {
    let Shared { run, left } = shared();
    let left = left
        .as_ref()
        .unwrap_or_else(|| panic!("no `project ` line:\n{}", run.all()));
    assert!(left.is_dir, "{}", run.all());
    assert!(left.name.starts_with("sj-demo-"), "{}", run.all());
    assert_eq!(left.parent.as_ref(), Some(&left.tmp), "{}", run.all());
    assert!(left.has_config, "{}", run.all());
    assert!(left.spec.contains("AUTH-001"), "{}", left.spec);
    assert!(left.spec.contains("AUTH-002"), "{}", left.spec);
}

#[test]
fn demo_007_the_current_folder_is_untouched() {
    const NOTES: &[u8] = b"my notes\r\nwith no newline at the end";
    let sandbox = Sandbox::new();
    let notes = sandbox.cwd().join("notes.txt");
    std::fs::write(&notes, NOTES).unwrap();

    let run = Run::of(&mut sandbox.demo(&["--runner", "cargo"], outer_path()));

    assert_eq!(run.code, Some(0), "{}", run.all());
    let project = run.project().canonicalize().unwrap();
    assert!(
        !project.starts_with(sandbox.cwd().canonicalize().unwrap()),
        "{}",
        run.all()
    );
    let held: Vec<OsString> = std::fs::read_dir(sandbox.cwd())
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .collect();
    assert_eq!(held, ["notes.txt"], "{}", run.all());
    assert_eq!(std::fs::read(&notes).unwrap(), NOTES);
}

/// `sj demo --runner cargo --dir try-sj`.
const INTO_TRY_SJ: &[&str] = &["--runner", "cargo", "--dir", "try-sj"];

#[test]
fn demo_008_dir_chooses_the_folder_inside_a_cargo_workspace() {
    let sandbox = Sandbox::new();
    std::fs::write(
        sandbox.cwd().join("Cargo.toml"),
        "[workspace]\nmembers = []\n",
    )
    .unwrap();
    let dir = sandbox.cwd().join("try-sj");
    assert!(!dir.exists());

    let run = Run::of(&mut sandbox.demo(INTO_TRY_SJ, outer_path()));

    assert_eq!(run.code, Some(0), "{}", run.all());
    assert!(dir.join("specjutsu.toml").is_file(), "{}", run.all());
    let project = run.project();
    assert!(project.is_absolute(), "{}", run.all());
    assert_eq!(
        project.file_name(),
        Some("try-sj".as_ref()),
        "{}",
        run.all()
    );
    run.find(0, "passing gate", |l| l == PROVEN);
}

#[test]
fn demo_009_dir_accepts_an_empty_folder() {
    let sandbox = Sandbox::new();
    let dir = sandbox.cwd().join("try-sj");
    std::fs::create_dir(&dir).unwrap();

    let run = Run::of(&mut sandbox.demo(INTO_TRY_SJ, outer_path()));

    assert_eq!(run.code, Some(0), "{}", run.all());
    assert!(dir.join("specjutsu.toml").is_file(), "{}", run.all());
}

#[test]
fn demo_010_a_folder_that_holds_files_is_refused() {
    let sandbox = Sandbox::new();
    let dir = sandbox.cwd().join("try-sj");
    std::fs::create_dir(&dir).unwrap();
    std::fs::write(dir.join("keep.txt"), "keep me\n").unwrap();

    let run = Run::of(&mut sandbox.demo(INTO_TRY_SJ, outer_path()));

    assert_eq!(run.code, Some(2), "{}", run.all());
    assert!(
        run.stderr
            .lines()
            .any(|l| l == "sj: demo: try-sj is not empty"),
        "{}",
        run.all()
    );
    assert!(
        !run.lines().iter().any(|l| l.starts_with("$ sj ")),
        "{}",
        run.all()
    );
    let held: Vec<OsString> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .collect();
    assert_eq!(held, ["keep.txt"], "{}", run.all());
}

#[test]
fn demo_011_a_file_is_refused() {
    const BYTES: &[u8] = b"not a folder\r\nwith no newline at the end";
    let sandbox = Sandbox::new();
    let file = sandbox.cwd().join("try-sj");
    std::fs::write(&file, BYTES).unwrap();

    let run = Run::of(&mut sandbox.demo(INTO_TRY_SJ, outer_path()));

    assert_eq!(run.code, Some(2), "{}", run.all());
    assert!(
        run.stderr
            .lines()
            .any(|l| l == "sj: demo: try-sj is not a folder"),
        "{}",
        run.all()
    );
    assert_eq!(std::fs::read(&file).unwrap(), BYTES, "{}", run.all());
}

#[test]
fn demo_012_cargo_is_used_when_both_are_installed() {
    let sandbox = Sandbox::new();
    let bin = sandbox.path().join("bin");
    script(
        &bin,
        "node",
        "#!/bin/sh\necho v22.21.1\n",
        "@echo off\r\necho v22.21.1\r\n",
    );
    let path =
        std::env::join_paths(std::iter::once(bin).chain(std::env::split_paths(&outer_path())))
            .unwrap();

    let run = Run::of(&mut sandbox.demo(&[], path));

    assert_eq!(run.code, Some(0), "{}", run.all());
    let project = run.project();
    assert!(project.join("Cargo.toml").is_file(), "{}", run.all());
    assert!(!project.join("package.json").exists(), "{}", run.all());
}

#[test]
fn demo_013_git_is_missing() {
    let sandbox = Sandbox::new();
    // The only folder on the `PATH` holds a `cargo` and no `git`.
    let bin = sandbox.path().join("bin");
    script(
        &bin,
        "cargo",
        "#!/bin/sh\necho 'cargo 1.93.1'\n",
        "@echo off\r\necho cargo 1.93.1\r\n",
    );

    let run = Run::of(&mut sandbox.demo(&["--runner", "cargo"], bin.into_os_string()));

    assert_eq!(run.code, Some(2), "{}", run.all());
    assert!(
        run.stderr
            .lines()
            .any(|l| l == "sj: demo needs git on the PATH"),
        "{}",
        run.all()
    );
    let added = sandbox.demo_folders();
    assert!(added.is_empty(), "{added:?}\n{}", run.all());
}

/// A report Node 22.21.1 wrote for the two tests of the demo's Node project.
fn report(name: &str) -> PathBuf {
    ["tests", "fixtures", "demo", name]
        .iter()
        .fold(PathBuf::from(env!("CARGO_MANIFEST_DIR")), |p, part| {
            p.join(part)
        })
}

/// A fake `node` in `dir` that prints `version`. As `node --test` it writes `report.xml`: the red
/// report, exiting 1, while `src/auth.js` holds the stub, which says `not implemented`, and the
/// green report after.
fn fake_node(dir: &Path, version: &str) {
    let (red, green) = (report("node-red.xml"), report("node-green.xml"));
    let (red, green) = (red.display(), green.display());
    script(
        dir,
        "node",
        &format!(
            r#"#!/bin/sh
if [ "$1" = "--version" ]; then
    echo {version}
    exit 0
fi
[ "$1" = "--test" ] || exit 9
PATH=/usr/bin:/bin
if grep -q 'not implemented' src/auth.js; then
    cp '{red}' report.xml
    exit 1
fi
cp '{green}' report.xml
"#
        ),
        &format!(
            r#"@echo off
if "%~1"=="--version" (
    echo {version}
    exit /b 0
)
if not "%~1"=="--test" exit /b 9
"%SystemRoot%\System32\findstr.exe" /c:"not implemented" src\auth.js >nul
if errorlevel 1 (
    copy /y "{green}" report.xml >nul
    exit /b 0
)
copy /y "{red}" report.xml >nul
exit /b 1
"#
        )
        .replace('\n', "\r\n"),
    );
}

/// The tests' own `PATH`, with a `node` that prints `version` ahead of it.
fn with_node(sandbox: &Sandbox, version: &str) -> OsString {
    let bin = sandbox.path().join("bin");
    fake_node(&bin, version);
    std::env::join_paths(std::iter::once(bin).chain(std::env::split_paths(&outer_path()))).unwrap()
}

/// The `PATH` of a machine with `git` and a `node` that prints `version`, and no `cargo`.
fn without_cargo(sandbox: &Sandbox, version: &str) -> OsString {
    let bin = sandbox.path().join("bin");
    fake_node(&bin, version);
    let name = if cfg!(windows) { "git.exe" } else { "git" };
    let git = std::env::split_paths(&outer_path())
        .map(|d| d.join(name))
        .find(|p| p.is_file())
        .expect("the tests run with git on the PATH");
    let path = if cfg!(windows) {
        // `cmd`, which runs a suite's command, is found without the `PATH`.
        std::env::join_paths([bin.as_path(), git.parent().unwrap()]).unwrap()
    } else {
        // The folder `git` is in may hold a `cargo` too: only `git` and `sh`, which runs a
        // suite's command, are passed on.
        let git = format!("#!/bin/sh\nexec '{}' \"$@\"\n", git.display());
        script(&bin, "git", &git, "");
        script(&bin, "sh", "#!/bin/sh\nexec /bin/sh \"$@\"\n", "");
        bin.into_os_string()
    };
    for dir in std::env::split_paths(&path) {
        for cargo in ["cargo", "cargo.exe", "cargo.cmd"] {
            assert!(!dir.join(cargo).exists(), "{dir:?} holds {cargo}");
        }
    }
    path
}

/// The project on the run's `project ` line is the Node one.
fn assert_node_project(run: &Run) {
    let project = run.project();
    assert!(project.join("package.json").is_file(), "{}", run.all());
    assert!(!project.join("Cargo.toml").exists(), "{}", run.all());
}

#[test]
fn demo_014_node_is_used_when_cargo_is_missing() {
    let sandbox = Sandbox::new();
    let path = without_cargo(&sandbox, "v22.21.1");

    let run = Run::of(&mut sandbox.demo(&[], path));

    run.find(0, "passing gate", |l| l == PROVEN);
    assert_node_project(&run);
    assert_eq!(run.code, Some(0), "{}", run.all());
}

#[test]
fn demo_015_runner_node_wins_over_an_installed_cargo() {
    let sandbox = Sandbox::new();
    let path = with_node(&sandbox, "v22.21.1");

    let run = Run::of(&mut sandbox.demo(&["--runner", "node"], path));

    assert_eq!(run.code, Some(0), "{}", run.all());
    assert_node_project(&run);
}

#[test]
fn demo_016_no_usable_runner() {
    let sandbox = Sandbox::new();
    let path = without_cargo(&sandbox, "v20.11.0");

    let run = Run::of(&mut sandbox.demo(&[], path));

    assert_eq!(run.code, Some(2), "{}", run.all());
    assert!(
        run.stderr
            .lines()
            .any(|l| l == "sj: demo needs cargo, or Node 22 or later, on the PATH"),
        "{}",
        run.all()
    );
    let added = sandbox.demo_folders();
    assert!(added.is_empty(), "{added:?}\n{}", run.all());
}

#[test]
fn demo_017_the_named_runner_is_missing() {
    let sandbox = Sandbox::new();
    let path = with_node(&sandbox, "v20.11.0");

    let run = Run::of(&mut sandbox.demo(&["--runner", "node"], path));

    assert_eq!(run.code, Some(2), "{}", run.all());
    assert!(
        run.stderr
            .lines()
            .any(|l| l == "sj: demo: --runner node needs Node 22 or later on the PATH"),
        "{}",
        run.all()
    );
    let added = sandbox.demo_folders();
    assert!(added.is_empty(), "{added:?}\n{}", run.all());
}

/// A path as git's config and a hook's `sh` read it on every system.
fn slashed(path: &Path) -> String {
    path.to_str().unwrap().replace('\\', "/")
}

/// `git <args>` in `dir`, with `sandbox`'s global config only; whether it succeeded.
fn git_succeeds(sandbox: &Sandbox, dir: &Path, args: &[&str]) -> bool {
    let mut cmd = std::process::Command::new("git");
    for name in CLEARED {
        cmd.env_remove(name);
    }
    cmd.args([
        "-c",
        "user.name=fixture",
        "-c",
        "user.email=fixture@example.com",
    ])
    .args(args)
    .current_dir(dir)
    .env("GIT_CONFIG_GLOBAL", sandbox.gitconfig())
    .env("GIT_CONFIG_NOSYSTEM", "1")
    .output()
    .unwrap()
    .status
    .success()
}

#[test]
fn demo_018_signing_and_hooks_in_the_global_git_config() {
    let sandbox = Sandbox::new();
    let hooks = sandbox.path().join("hooks");
    let marker = sandbox.path().join("post-checkout-ran");
    std::fs::create_dir(&hooks).unwrap();
    for (name, body) in [
        ("pre-commit", "#!/bin/sh\nexit 1\n".to_string()),
        (
            "post-checkout",
            format!("#!/bin/sh\necho ran > '{}'\n", slashed(&marker)),
        ),
    ] {
        std::fs::write(hooks.join(name), body).unwrap();
        executable(&hooks.join(name));
    }
    // No identity, and signing that fails whatever keys this machine has.
    std::fs::write(
        sandbox.gitconfig(),
        format!(
            "[user]\n\tuseConfigOnly = true\n[commit]\n\tgpgsign = true\n\
             [gpg]\n\tprogram = \"{}\"\n[core]\n\thooksPath = \"{}\"\n",
            slashed(&sandbox.path().join("no-such-gpg")),
            slashed(&hooks)
        ),
    )
    .unwrap();

    // The config bites: without the demo's settings a commit fails and a checkout marks.
    let scratch = sandbox.path().join("scratch");
    std::fs::create_dir(&scratch).unwrap();
    let git = |args: &[&str]| git_succeeds(&sandbox, &scratch, args);
    assert!(git(&["init", "-q", "-b", "main"]));
    let empty = ["commit", "-q", "--allow-empty", "-m", "a"];
    assert!(!git(&empty), "signing and the pre-commit hook refuse it");
    let mut quiet = vec![
        "-c",
        "commit.gpgsign=false",
        "-c",
        "core.hooksPath=no-hooks",
    ];
    quiet.extend(empty);
    assert!(git(&quiet));
    assert!(git(&["checkout", "-q", "-b", "other"]));
    assert!(marker.is_file(), "the post-checkout hook runs");
    std::fs::remove_file(&marker).unwrap();

    let run = Run::of(
        sandbox
            .demo(&["--runner", "cargo"], outer_path())
            .env("GIT_CONFIG_NOSYSTEM", "1"),
    );

    run.find(0, "passing gate", |l| l == PROVEN);
    assert_eq!(run.code, Some(0), "{}", run.all());
    assert!(!marker.exists(), "{}", run.all());
}

#[test]
fn demo_019_git_variables_that_point_at_another_repository() {
    let sandbox = Sandbox::new();
    let other = Repo::with_lib("");
    let git_dir = other.path().join(".git");
    let index = git_dir.join("index");
    let state = || {
        (
            other.git(&["rev-list", "--all"]),
            other.git(&["for-each-ref", "--format=%(HEAD) %(refname) %(objectname)"]),
        )
    };
    let before = state();
    assert_eq!(before.0.lines().count(), 1, "{}", before.0);
    let index_before = std::fs::read(&index).unwrap();

    let run = Run::of(
        sandbox
            .demo(&["--runner", "cargo"], outer_path())
            .env("GIT_DIR", &git_dir)
            .env("GIT_WORK_TREE", other.path())
            .env("GIT_INDEX_FILE", &index),
    );

    assert_eq!(run.code, Some(0), "{}", run.all());
    assert_eq!(
        std::fs::read(&index).unwrap(),
        index_before,
        "{}",
        run.all()
    );
    assert_eq!(state(), before, "{}", run.all());
}
