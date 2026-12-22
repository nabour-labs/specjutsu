//! CONF-011 from specjutsu/changes/project-config: `sj doctor`.

use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::Stdio;

use assert_cmd::Command;
use predicates::prelude::*;

fn write(root: &Path, rel: &str, content: &str) {
    let p = root.join(rel);
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, content).unwrap();
}

/// A project with both spec-root folders and the given packages.
fn project(packages: &str) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    write(
        dir.path(),
        "specjutsu.toml",
        &format!("schema = 1\n{packages}"),
    );
    std::fs::create_dir_all(dir.path().join("openspec/specs")).unwrap();
    std::fs::create_dir_all(dir.path().join("openspec/changes")).unwrap();
    dir
}

const WORKER: &str = "\n[[package]]\npath = \"python/worker\"\nsources = []\n\n\
                      [[package.suite]]\nrunner = \"pytest\"\ntests = []\n";

/// A `sj doctor` command with PATH set to `path` only, and no uv or virtualenv settings
/// inherited from the shell that runs the tests.
fn doctor_command(root: &Path, path: &Path) -> Command {
    let mut cmd = Command::cargo_bin("sj").unwrap();
    cmd.args(["doctor", "--root"])
        .arg(root)
        .env("PATH", path)
        .env_remove("UV_PROJECT_ENVIRONMENT")
        .env_remove("VIRTUAL_ENV");
    cmd
}

/// `sj doctor` with PATH set to `path` only.
fn doctor(root: &Path, path: &Path) -> assert_cmd::assert::Assert {
    doctor_command(root, path).assert()
}

/// An executable script in `dir`: `name` running `unix`, or `name.cmd` running `windows`.
fn script(dir: &Path, name: &str, unix: &str, windows: &str) -> PathBuf {
    if cfg!(windows) {
        let file = format!("{name}.cmd");
        write(dir, &file, windows);
        dir.join(file)
    } else {
        write(dir, name, unix);
        let p = dir.join(name);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
        p
    }
}

/// A fake executable `name` in `dir`.
fn fake_exe(dir: &Path, name: &str) {
    script(dir, name, "#!/bin/sh\nexit 0\n", "@echo off\r\n");
}

/// A fake `uv` in `dir` that creates `.venv` in its working folder and then fails, as `uv run`
/// does in a project without pytest. It is run once in a scratch folder, with only `dir` on
/// PATH, to prove it works: otherwise a missing `.venv` would prove nothing about doctor.
fn fake_uv(dir: &Path) {
    let uv = script(
        dir,
        "uv",
        "#!/bin/sh\n/bin/mkdir -p .venv\nexit 2\n",
        "@echo off\r\nif not exist .venv mkdir .venv\r\nexit /b 2\r\n",
    );
    let scratch = tempfile::tempdir().unwrap();
    let status = loop {
        let run = std::process::Command::new(&uv)
            .current_dir(scratch.path())
            .env("PATH", dir)
            .status();
        match run {
            // ETXTBSY: another test's child still holds the new script open for writing.
            Err(e) if cfg!(unix) && e.raw_os_error() == Some(26) => std::thread::yield_now(),
            run => break run.unwrap(),
        }
    };
    assert_eq!(status.code(), Some(2));
    assert!(scratch.path().join(".venv").is_dir());
}

/// The folder a virtual environment keeps its executables in.
const VENV_BIN: &str = if cfg!(windows) { "Scripts" } else { "bin" };

#[test]
fn conf_011_doctor_reports_a_missing_runner_executable() {
    let dir = project(WORKER);
    let empty = tempfile::tempdir().unwrap();
    doctor(dir.path(), empty.path())
        .code(1)
        .stdout(predicate::str::contains(
            "missing runner pytest (python/worker)",
        ));

    let bin = tempfile::tempdir().unwrap();
    fake_exe(bin.path(), "pytest");
    doctor(dir.path(), bin.path())
        .success()
        .stdout("doctor: ok\n");
}

#[test]
fn conf_011_node_runners_are_found_in_node_modules_bin() {
    let dir = project(
        "\n[[package]]\npath = \"apps/api\"\nsources = []\n\n\
         [[package.suite]]\nrunner = \"vitest\"\ntests = []\n",
    );
    let empty = tempfile::tempdir().unwrap();
    doctor(dir.path(), empty.path())
        .code(1)
        .stdout(predicate::str::contains("missing runner vitest (apps/api)"));

    // Hoisted to the workspace root, as pnpm and npm do.
    fake_exe(&dir.path().join("node_modules/.bin"), "vitest");
    doctor(dir.path(), empty.path()).success();
}

#[test]
fn conf_011_doctor_lists_every_problem_and_passes_a_clean_setup() {
    let clean = project("");
    let empty = tempfile::tempdir().unwrap();
    doctor(clean.path(), empty.path())
        .success()
        .stdout("doctor: ok\n");

    let dir = tempfile::tempdir().unwrap();
    write(
        dir.path(),
        "specjutsu.toml",
        "schema = 1\n\n[[package]]\npath = \"packages/ui\"\nsources = []\n",
    );
    doctor(dir.path(), empty.path())
        .code(1)
        .stdout(predicate::str::starts_with("doctor: 3 problems\n"))
        .stdout(predicate::str::contains("no runner: packages/ui"))
        .stdout(predicate::str::contains(
            "missing spec root: specjutsu/specs",
        ))
        .stdout(predicate::str::contains(
            "missing spec root: specjutsu/changes",
        ));
}

#[test]
fn conf_011_a_bad_config_is_a_finding_not_an_environment_error() {
    let dir = project("spec_rot = \"x\"\n");
    let empty = tempfile::tempdir().unwrap();
    doctor(dir.path(), empty.path())
        .code(1)
        .stdout(predicate::str::starts_with("doctor: 1 problem\n"))
        .stdout(predicate::str::contains("spec_rot"));
}

#[test]
fn conf_069_doctor_flags_a_placeholder_junit_suite() {
    let dir = project(
        "\n[[package]]\npath = \"go/sdk\"\nsources = [\"go/sdk/**\"]\n\n\
         [[package.suite]]\nrunner = \"junit\"\ntests = [\"go/sdk/**/*_test.go\"]\n\
         command = \"TODO: a command that writes a JUnit report\"\nreport = \"TODO-junit.xml\"\n",
    );
    let empty = tempfile::tempdir().unwrap();
    let run = doctor(dir.path(), empty.path());
    let out = run.get_output();
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert_eq!(out.status.code(), Some(1), "{stdout}");
    assert!(
        stdout.contains("placeholder junit suite: go/sdk (set command and report)"),
        "{stdout}"
    );
}

/// A `[[package]]` at `path` with one suite; `setup` is its setup command, if it has one.
fn node_package(path: &str, runner: &str, setup: Option<&str>) -> String {
    let setup = setup.map_or(String::new(), |s| format!("setup = \"{s}\"\n"));
    format!(
        "\n[[package]]\npath = \"{path}\"\nsources = []\n\n\
         [[package.suite]]\nrunner = \"{runner}\"\ntests = []\n{setup}"
    )
}

/// The stdout lines of a `sj doctor` run that exits 1, with no runner on PATH.
fn failing_doctor_lines(root: &Path) -> Vec<String> {
    let empty = tempfile::tempdir().unwrap();
    let run = doctor(root, empty.path()).code(1);
    String::from_utf8_lossy(&run.get_output().stdout)
        .lines()
        .map(str::to_owned)
        .collect()
}

fn count(lines: &[String], line: &str) -> usize {
    lines.iter().filter(|l| *l == line).count()
}

#[test]
fn conf_096_a_fresh_clone_gets_one_install_hint_per_setup_command() {
    let pnpm = Some("pnpm install --frozen-lockfile");
    let dir = project(
        &[
            node_package("apps/web", "vitest", pnpm),
            node_package("apps/api", "vitest", pnpm),
            node_package("packages/ui", "vitest", pnpm),
            node_package("apps/e2e", "playwright", Some("npm ci")),
            node_package("packages/util", "vitest", None),
        ]
        .concat(),
    );
    let lines = failing_doctor_lines(dir.path());
    let shown = lines.join("\n");

    assert_eq!(count(&lines, "doctor: 5 problems"), 1, "{shown}");
    for line in [
        "missing runner vitest (apps/web)",
        "missing runner vitest (apps/api)",
        "missing runner vitest (packages/ui)",
        "missing runner playwright (apps/e2e)",
        "missing runner vitest (packages/util)",
        "hint    dependencies are not installed: run pnpm install --frozen-lockfile (3 suites)",
        "hint    dependencies are not installed: run npm ci (1 suite)",
    ] {
        assert_eq!(count(&lines, line), 1, "{line:?} in:\n{shown}");
    }
    // The suite with no `setup` adds no third hint.
    let hints = lines
        .iter()
        .filter(|l| l.contains("dependencies are not installed"))
        .count();
    assert_eq!(hints, 2, "{shown}");
}

#[test]
fn conf_097_installed_dependencies_without_the_runner_get_no_hint() {
    let dir = project(&node_package("apps/api", "vitest", Some("npm ci")));
    std::fs::create_dir_all(dir.path().join("node_modules")).unwrap();
    let lines = failing_doctor_lines(dir.path());
    let shown = lines.join("\n");

    assert_eq!(
        count(&lines, "missing runner vitest (apps/api)"),
        1,
        "{shown}"
    );
    assert!(!shown.contains("dependencies are not installed"), "{shown}");
}

#[test]
fn conf_098_looking_for_pytest_leaves_no_virtual_environment_behind() {
    let bin = tempfile::tempdir().unwrap();
    fake_uv(bin.path());
    let hint = "hint    dependencies are not installed: run uv sync --frozen (1 suite)";

    for root_venv in [true, false] {
        let dir = project(&node_package(
            "python/worker",
            "pytest",
            Some("uv sync --frozen"),
        ));
        write(
            dir.path(),
            "python/worker/test_worker.py",
            "def test_worker():\n    pass\n",
        );
        if root_venv {
            std::fs::create_dir(dir.path().join(".venv")).unwrap();
        }

        for run in 1..=2 {
            let assert = doctor(dir.path(), bin.path()).code(1);
            let stdout = String::from_utf8_lossy(&assert.get_output().stdout);
            let lines: Vec<String> = stdout.lines().map(str::to_owned).collect();
            let shown = format!("root .venv: {root_venv}, run {run}:\n{stdout}");

            assert_eq!(
                count(&lines, "missing runner pytest (python/worker)"),
                1,
                "{shown}"
            );
            assert!(
                !dir.path().join("python/worker/.venv").exists(),
                "the package got a .venv; {shown}"
            );
            if !root_venv {
                assert_eq!(count(&lines, hint), 1, "{shown}");
            }
        }
    }
}

#[test]
fn conf_011_pytest_in_the_venv_of_the_package_or_a_parent_counts_with_uv_on_path() {
    let bin = tempfile::tempdir().unwrap();
    fake_uv(bin.path());
    for venv in ["python/worker/.venv", "python/.venv", ".venv"] {
        let dir = project(WORKER);
        std::fs::create_dir_all(dir.path().join("python/worker")).unwrap();
        fake_exe(&dir.path().join(venv).join(VENV_BIN), "pytest");

        let assert = doctor(dir.path(), bin.path());
        let out = assert.get_output();
        let stdout = String::from_utf8_lossy(&out.stdout);
        assert_eq!(stdout, "doctor: ok\n", "pytest in {venv}");
        assert_eq!(out.status.code(), Some(0), "pytest in {venv}");
    }
}

#[test]
fn conf_011_pytest_is_found_in_the_environment_uv_project_environment_names() {
    let bin = tempfile::tempdir().unwrap();
    fake_uv(bin.path());
    let dir = project(WORKER);
    std::fs::create_dir_all(dir.path().join("python/worker")).unwrap();
    fake_exe(
        &dir.path().join("python/worker/uv-env").join(VENV_BIN),
        "pytest",
    );

    doctor_command(dir.path(), bin.path())
        .env("UV_PROJECT_ENVIRONMENT", "uv-env")
        .assert()
        .success()
        .stdout("doctor: ok\n");
}

#[test]
fn conf_011_pytest_in_the_package_venv_is_missing_without_uv_on_path() {
    let dir = project(WORKER);
    fake_exe(
        &dir.path().join("python/worker/.venv").join(VENV_BIN),
        "pytest",
    );

    let lines = failing_doctor_lines(dir.path());
    let shown = lines.join("\n");
    assert_eq!(
        count(&lines, "missing runner pytest (python/worker)"),
        1,
        "{shown}"
    );
}

#[test]
fn conf_011_pytest_only_in_venv_is_missing_when_uv_project_environment_names_another_folder() {
    let bin = tempfile::tempdir().unwrap();
    fake_uv(bin.path());
    let dir = project(WORKER);
    fake_exe(
        &dir.path().join("python/worker/.venv").join(VENV_BIN),
        "pytest",
    );

    let assert = doctor_command(dir.path(), bin.path())
        .env("UV_PROJECT_ENVIRONMENT", "uv-env")
        .assert()
        .code(1);
    let stdout = String::from_utf8_lossy(&assert.get_output().stdout);
    let lines: Vec<String> = stdout.lines().map(str::to_owned).collect();
    assert_eq!(
        count(&lines, "missing runner pytest (python/worker)"),
        1,
        "{stdout}"
    );
}

#[test]
fn conf_097_the_uv_project_environment_folder_without_pytest_gets_no_hint() {
    let bin = tempfile::tempdir().unwrap();
    fake_uv(bin.path());
    let dir = project(&node_package(
        "python/worker",
        "pytest",
        Some("uv sync --frozen"),
    ));
    std::fs::create_dir_all(dir.path().join("python/worker/uv-env")).unwrap();

    let assert = doctor_command(dir.path(), bin.path())
        .env("UV_PROJECT_ENVIRONMENT", "uv-env")
        .assert()
        .code(1);
    let stdout = String::from_utf8_lossy(&assert.get_output().stdout);
    let lines: Vec<String> = stdout.lines().map(str::to_owned).collect();

    assert_eq!(
        count(&lines, "missing runner pytest (python/worker)"),
        1,
        "{stdout}"
    );
    assert!(
        !stdout.contains("dependencies are not installed"),
        "{stdout}"
    );
}

/// Asserts that `sj`, as `command` starts it, ends with exit code 141 and nothing on standard
/// error when its reader takes one line and closes the pipe. Returns the whole output, captured
/// first: it is more than a 64 KiB pipe and the reader's 8 KiB buffer hold, so `sj` is still
/// writing when the reader goes.
fn assert_ends_quietly_when_the_reader_leaves(
    command: impl Fn() -> std::process::Command,
) -> String {
    let full = String::from_utf8(command().output().unwrap().stdout).unwrap();
    assert!(full.len() > 75_000, "only {} bytes of output", full.len());

    let mut child = command()
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut reader = BufReader::new(child.stdout.take().unwrap());
    let mut line = String::new();
    reader.read_line(&mut line).unwrap();
    drop(reader);
    let out = child.wait_with_output().unwrap();

    assert_eq!(line.lines().next(), full.lines().next());
    let stderr = String::from_utf8_lossy(&out.stderr);
    // On Unix a death by signal has no exit code, so it fails here too.
    assert_eq!((stderr.as_ref(), out.status.code()), ("", Some(141)));
    full
}

#[test]
fn conf_099_doctor_ends_quietly_when_its_reader_leaves() {
    let packages: String = (1..=3000)
        .map(|n| {
            format!(
                "\n[[package]]\npath = \"packages/a-long-enough-package-name-{n:04}\"\n\
                 sources = []\n"
            )
        })
        .collect();
    let dir = project(&packages);
    let empty = tempfile::tempdir().unwrap();

    let full = assert_ends_quietly_when_the_reader_leaves(|| {
        let mut cmd = std::process::Command::new(assert_cmd::cargo::cargo_bin("sj"));
        cmd.args(["doctor", "--root"])
            .arg(dir.path())
            .env("PATH", empty.path())
            .env_remove("UV_PROJECT_ENVIRONMENT")
            .env_remove("VIRTUAL_ENV");
        cmd
    });
    assert_eq!(full.lines().next(), Some("doctor: 3000 problems"));
}

#[test]
fn conf_099_completions_end_quietly_when_their_reader_leaves() {
    let dir = tempfile::tempdir().unwrap();
    assert_ends_quietly_when_the_reader_leaves(|| {
        let mut cmd = std::process::Command::new(assert_cmd::cargo::cargo_bin("sj"));
        cmd.current_dir(dir.path()).args(["completions", "bash"]);
        cmd
    });
}
