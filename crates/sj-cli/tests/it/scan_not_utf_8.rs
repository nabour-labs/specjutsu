//! TRACE-042..044, RUN-059..061, GATE-219..220, GATE-225..227 and MIG-028
//! (specjutsu/changes/scan-tests-not-utf-8): the scan of the working tree reads a test file that
//! isn't UTF-8 like any other, and names one it can't read, and the gate's and the audit's checks
//! read it the same way. A migration that can't scan the tests says so. LOOP-237 and ADAPT-132:
//! `sj task done` stops at such a file, and the pre-edit hook names it.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Output;

use assert_cmd::Command;

use crate::base_read_errors::{assert_only_audit_problem, text, write_latin_1, LIB, ONE_ASSERTION};
use crate::gate_id_clash::math_spec;
use crate::support::Repo;

/// Root reads and writes a file whatever its mode says, unless it lacks these capabilities.
#[cfg(unix)]
const NO_CAPS: [&str; 2] = ["--inh-caps=-all", "--bounding-set=-all"];

/// A file that `sj` can't read, or can't write, until this is dropped. Run `sj` through
/// [`Denied::sj`], so that this holds as root too.
pub(crate) struct Denied {
    path: PathBuf,
    original: fs::Permissions,
    /// The mode didn't stop this process, so `sj` runs through `setpriv`.
    #[cfg(unix)]
    drop_caps: bool,
    /// The handle that keeps every other process from opening the file.
    #[cfg(windows)]
    held: Option<fs::File>,
}

impl Denied {
    /// Takes the read permission of `path` away.
    #[cfg(unix)]
    pub(crate) fn read(path: &Path) -> Self {
        Self::with_mode(path, |_| 0, |p| fs::File::open(p).is_ok(), r#"cat "$1""#)
    }

    /// Holds `path` open without sharing it.
    #[cfg(windows)]
    pub(crate) fn read(path: &Path) -> Self {
        use std::os::windows::fs::OpenOptionsExt;

        let original = fs::metadata(path).unwrap().permissions();
        let held = fs::OpenOptions::new()
            .read(true)
            .share_mode(0)
            .open(path)
            .unwrap();
        Denied {
            path: path.to_path_buf(),
            original,
            held: Some(held),
        }
    }

    /// Takes the write permissions of `path` away.
    #[cfg(unix)]
    pub(crate) fn write(path: &Path) -> Self {
        Self::with_mode(
            path,
            |mode| mode & !0o222,
            |p| fs::OpenOptions::new().append(true).open(p).is_ok(),
            r#"true >>"$1""#,
        )
    }

    /// Makes `path` read-only.
    #[cfg(windows)]
    pub(crate) fn write(path: &Path) -> Self {
        let original = fs::metadata(path).unwrap().permissions();
        let mut read_only = original.clone();
        read_only.set_readonly(true);
        fs::set_permissions(path, read_only).unwrap();
        Denied {
            path: path.to_path_buf(),
            original,
            held: None,
        }
    }

    /// Changes the mode of `path`. If this process still gets `through`, `attempt`, a shell
    /// command on the file as `$1`, has to fail without the capabilities.
    #[cfg(unix)]
    fn with_mode(
        path: &Path,
        mode: impl Fn(u32) -> u32,
        through: impl Fn(&Path) -> bool,
        attempt: &str,
    ) -> Self {
        use std::os::unix::fs::PermissionsExt;

        let original = fs::metadata(path).unwrap().permissions();
        let denied = fs::Permissions::from_mode(mode(original.mode()));
        fs::set_permissions(path, denied).unwrap();
        let guard = Denied {
            path: path.to_path_buf(),
            original,
            drop_caps: through(path),
        };
        if guard.drop_caps {
            let status = std::process::Command::new("setpriv")
                .args(NO_CAPS)
                .args(["sh", "-c", &format!("! ({attempt}) >/dev/null 2>&1"), "sh"])
                .arg(path)
                .status()
                .unwrap_or_else(|e| panic!("this user gets past file modes, and no setpriv: {e}"));
            assert!(
                status.success(),
                "`{attempt}` on {} still works without capabilities ({status})",
                path.display()
            );
        }
        guard
    }

    /// `sj`, run so that the file is denied to it.
    pub(crate) fn sj(&self) -> Command {
        #[cfg(unix)]
        if self.drop_caps {
            let mut cmd = Command::new("setpriv");
            cmd.args(NO_CAPS).arg(assert_cmd::cargo::cargo_bin("sj"));
            return cmd;
        }
        Command::cargo_bin("sj").unwrap()
    }
}

impl Drop for Denied {
    fn drop(&mut self) {
        #[cfg(windows)]
        drop(self.held.take());
        let _ = fs::set_permissions(&self.path, self.original.clone());
    }
}

/// `sj <args> --root <repo>`, with the fixture building in its own `target/` (see `base_read_errors::sj`).
fn sj(mut command: Command, repo: &Repo, args: &[&str]) -> Output {
    command
        .args(args)
        .arg("--root")
        .arg(repo.path())
        .env_remove("CARGO_TARGET_DIR")
        .output()
        .unwrap()
}

fn plain_sj(repo: &Repo, args: &[&str]) -> Output {
    sj(Command::cargo_bin("sj").unwrap(), repo, args)
}

fn has_line(out: &Output, line: &str) -> bool {
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .any(|l| l == line)
}

const VITEST_CONFIG: &str = "schema = 1\n\n[[package]]\npath = \".\"\nsources = [\"src/**\"]\n\n\
    [[package.suite]]\nrunner = \"vitest\"\ntests = [\"tests/**/*.test.ts\"]\n";

const ADDS_TS: &str = "test('MATH-001 adds', () => {})\n";

/// A repo with a vitest suite, the scenario `MATH-001 Adds` and `tests/a.test.ts` = `test`,
/// committed on `main`, with the branch `feature` checked out.
fn vitest_repo(test: &[u8]) -> Repo {
    let repo = Repo {
        dir: tempfile::tempdir().unwrap(),
    };
    repo.git(&["init", "-q", "-b", "main"]);
    // Taking a permission away changes the ctime, and git would then read the file.
    repo.git(&["config", "core.trustctime", "false"]);
    repo.write("specjutsu.toml", VITEST_CONFIG);
    repo.write("pnpm-lock.yaml", "");
    repo.write("src/math.ts", "export const add = (a, b) => a + b\n");
    repo.write(
        "openspec/specs/math/spec.md",
        &math_spec(&[("MATH-001", "Adds")]),
    );
    let file = repo.path().join("tests/a.test.ts");
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(&file, test).unwrap();
    // Older than the index, so git doesn't read the file to tell whether it changed.
    fs::File::options()
        .write(true)
        .open(&file)
        .unwrap()
        .set_modified(std::time::SystemTime::now() - std::time::Duration::from_secs(3600))
        .unwrap();
    repo.commit("base");
    repo.branch("feature");
    repo
}

/// A Cargo project with the scenario `MATH-001 Adds` and a passing `math_001_adds` in
/// `tests/a.rs` that leaves the file `ran` behind, and `old/notes.rs`, part of no target, with a
/// byte that isn't UTF-8.
fn cargo_repo_with_latin_1_notes() -> Repo {
    let repo = Repo::with_lib(LIB);
    repo.write(
        "openspec/specs/math/spec.md",
        &math_spec(&[("MATH-001", "Adds")]),
    );
    repo.write(
        "tests/a.rs",
        "#[test]\nfn math_001_adds() {\n    \
         std::fs::write(concat!(env!(\"CARGO_MANIFEST_DIR\"), \"/ran\"), \"\").unwrap();\n    \
         assert_eq!(demo::add(1, 1), 2);\n}\n",
    );
    write_latin_1(&repo, "old/notes.rs", "pub fn old() {}\n");
    repo
}

#[test]
fn trace_042_tests_in_a_file_that_isnt_utf_8_are_found() {
    let repo = Repo::with_lib(LIB);
    repo.write(
        "specjutsu.toml",
        "schema = 1\n\n[[package]]\npath = \".\"\nsources = [\"src/**\"]\n\n\
         [[package.suite]]\nrunner = \"cargo\"\ntests = [\"tests/**/*.rs\"]\n\n\
         [[package.suite]]\nrunner = \"vitest\"\ntests = [\"tests/**/*.test.ts\"]\n",
    );
    repo.write(
        "openspec/specs/math/spec.md",
        &math_spec(&[("MATH-001", "Adds"), ("MATH-002", "Multiplies")]),
    );
    write_latin_1(&repo, "tests/a.rs", "#[test]\nfn math_001_adds() {}\n");
    write_latin_1(
        &repo,
        "tests/b.test.ts",
        "test('MATH-002 multiplies', () => {})\n",
    );

    let out = plain_sj(&repo, &["trace"]);

    assert_eq!(out.status.code(), Some(0), "{}", text(&out));
    assert!(
        has_line(&out, "trace: 2 mapped, 0 gaps, 0 orphans, 0 without ID"),
        "{}",
        text(&out)
    );
}

#[test]
fn trace_043_a_test_file_that_cant_be_read_stops_the_command() {
    let repo = vitest_repo(ADDS_TS.as_bytes());
    let denied = Denied::read(&repo.path().join("tests/a.test.ts"));
    let commands: [&[&str]; 3] = [
        &["trace"],
        &["test", "MATH-001"],
        &["gate", "--base", "main"],
    ];

    let mut wrong = Vec::new();
    for args in commands {
        let out = sj(denied.sj(), &repo, args);
        let report = format!("{}:", args[0]);
        let stopped = out.status.code() == Some(2)
            && String::from_utf8_lossy(&out.stderr).contains("cannot read tests/a.test.ts")
            && !String::from_utf8_lossy(&out.stdout)
                .lines()
                .any(|l| l.starts_with(&report));
        if !stopped {
            wrong.push(format!(
                "sj {args:?}: {:?}\n{}",
                out.status.code(),
                text(&out)
            ));
        }
    }

    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn trace_044_no_test_is_found_in_a_utf_16_file() {
    // Little-endian, after its byte order mark.
    let utf_16: Vec<u8> = format!("\u{feff}{ADDS_TS}")
        .encode_utf16()
        .flat_map(u16::to_le_bytes)
        .collect();
    let repo = vitest_repo(&utf_16);

    let out = plain_sj(&repo, &["trace"]);

    assert_eq!(out.status.code(), Some(0), "{}", text(&out));
    // The line goes on with where the scenario is.
    assert!(
        String::from_utf8_lossy(&out.stdout)
            .lines()
            .any(|l| l.starts_with("gap     MATH-001 Adds ")),
        "{}",
        text(&out)
    );
}

#[cfg(unix)]
#[test]
fn run_059_a_test_in_a_file_that_isnt_utf_8_runs_by_its_scenario_id() {
    use std::os::unix::fs::PermissionsExt;

    let repo = vitest_repo(ADDS_TS.as_bytes());
    write_latin_1(&repo, "tests/a.test.ts", ADDS_TS);
    // A fake `pnpm`: it logs its arguments and reports `MATH-001 adds` as passed.
    let bin = tempfile::tempdir().unwrap();
    let pnpm = bin.path().join("pnpm");
    fs::write(
        &pnpm,
        "#!/bin/sh\necho \"$*\" >> \"$FAKE_LOG\"\nfor a in \"$@\"; do\n  case \"$a\" in --outputFile.junit=*) \
         printf '<testsuites><testsuite name=\"tests/a.test.ts\"><testcase \
         classname=\"tests/a.test.ts\" name=\"MATH-001 adds\"/></testsuite></testsuites>' \
         > \"${a#--outputFile.junit=}\" ;;\n  esac\ndone\n",
    )
    .unwrap();
    fs::set_permissions(&pnpm, fs::Permissions::from_mode(0o755)).unwrap();
    let log = bin.path().join("calls.log");
    let mut command = Command::cargo_bin("sj").unwrap();
    command
        .env(
            "PATH",
            format!(
                "{}:{}",
                bin.path().display(),
                std::env::var("PATH").unwrap()
            ),
        )
        .env("FAKE_LOG", &log);

    let out = sj(command, &repo, &["test", "MATH-001"]);

    assert_eq!(out.status.code(), Some(0), "{}", text(&out));
    assert!(has_line(&out, "test: pass — 1 passed"), "{}", text(&out));
    let calls = fs::read_to_string(&log).unwrap();
    assert_eq!(calls.lines().count(), 1, "{calls}");
    assert!(
        calls.contains("tests/a.test.ts") && calls.contains("MATH-001 adds"),
        "the run doesn't select the test: {calls}"
    );
}

#[test]
fn run_060_a_rust_file_that_isnt_utf_8_doesnt_stop_a_cargo_run() {
    let repo = cargo_repo_with_latin_1_notes();

    let out = plain_sj(&repo, &["test", "MATH-001"]);

    assert_eq!(out.status.code(), Some(0), "{}", text(&out));
    assert!(has_line(&out, "test: pass — 1 passed"), "{}", text(&out));
    assert!(repo.path().join("ran").exists(), "{}", text(&out));
}

#[test]
fn run_061_a_rust_file_that_cant_be_read_is_named() {
    let repo = cargo_repo_with_latin_1_notes();
    let denied = Denied::read(&repo.path().join("old/notes.rs"));

    let out = sj(denied.sj(), &repo, &["test", "MATH-001"]);

    assert_eq!(out.status.code(), Some(2), "{}", text(&out));
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("cannot read old/notes.rs"),
        "{}",
        text(&out)
    );
    assert!(
        !String::from_utf8_lossy(&out.stdout)
            .lines()
            .any(|l| l.starts_with("test:")),
        "{}",
        text(&out)
    );
    assert!(!repo.path().join("ran").exists(), "a test ran");
}

/// `sj gate --base main` with a fake `pnpm` first on PATH. Its vitest run reports each of
/// `cases`, (test file, test name, marker), whose file is there: as passed when `src/math.ts`
/// holds the marker, and as failed when it doesn't.
#[cfg(unix)]
fn gate_with_fake_vitest(repo: &Repo, cases: &[(&str, &str, &str)]) -> Output {
    use std::os::unix::fs::PermissionsExt;

    let mut script = String::from(
        r#"#!/bin/sh
for a in "$@"; do
  case "$a" in --outputFile.junit=*) out="${a#--outputFile.junit=}" ;; esac
done
body=""
code=0
report() {
  [ -f "$1" ] || return 0
  if grep -q "$3" src/math.ts; then
    body="$body<testcase classname=\"$1\" name=\"$2\"/>"
  else
    body="$body<testcase classname=\"$1\" name=\"$2\"><failure message=\"expected true, got false\"/></testcase>"
    code=1
  fi
}
"#,
    );
    for (file, name, marker) in cases {
        script.push_str(&format!("report '{file}' '{name}' '{marker}'\n"));
    }
    script.push_str(
        "printf '<testsuites><testsuite name=\"vitest\">%s</testsuite></testsuites>' \"$body\" \
         > \"$out\"\nexit $code\n",
    );
    let bin = tempfile::tempdir().unwrap();
    let pnpm = bin.path().join("pnpm");
    fs::write(&pnpm, script).unwrap();
    fs::set_permissions(&pnpm, fs::Permissions::from_mode(0o755)).unwrap();
    let mut command = Command::cargo_bin("sj").unwrap();
    command.env(
        "PATH",
        format!(
            "{}:{}",
            bin.path().display(),
            std::env::var("PATH").unwrap()
        ),
    );
    sj(command, repo, &["gate", "--base", "main"])
}

#[cfg(unix)]
#[test]
fn gate_219_a_scenario_tested_in_a_file_that_isnt_utf_8_is_proven() {
    let repo = vitest_repo(ADDS_TS.as_bytes());
    repo.add_change("mult", &[("MATH-002", "Multiplies")]);
    repo.write(
        "src/math.ts",
        "export const add = (a, b) => a + b\nexport const multiply = (a, b) => a * b\n",
    );
    write_latin_1(
        &repo,
        "tests/b.test.ts",
        "test('MATH-002 multiplies', () => { expect(multiply(2, 3)).toBe(6) })\n",
    );
    repo.commit("feat(MATH-002): multiply");

    let out = gate_with_fake_vitest(
        &repo,
        &[
            ("tests/a.test.ts", "MATH-001 adds", "add"),
            ("tests/b.test.ts", "MATH-002 multiplies", "multiply"),
        ],
    );

    assert_eq!(out.status.code(), Some(0), "{}", text(&out));
    assert!(
        String::from_utf8_lossy(&out.stdout).contains("1 scenario proven"),
        "{}",
        text(&out)
    );
}

#[cfg(unix)]
#[test]
fn gate_220_an_untouched_test_in_a_file_that_isnt_utf_8_is_recognised() {
    let repo = vitest_repo(&[b"// caf\xe9\n", ADDS_TS.as_bytes()].concat());
    repo.write(
        "openspec/changes/negatives/proposal.md",
        "## Why\n\nTest.\n",
    );
    repo.write(
        "openspec/changes/negatives/specs/math/spec.md",
        "## MODIFIED Requirements\n\n### Requirement: Math\nThe system SHALL do math.\n\n\
         #### Scenario: MATH-001 Adds\n- **WHEN** called\n\
         - **THEN** it works, also for negative numbers\n",
    );
    repo.write(
        "src/math.ts",
        "export const add = (a, b) => a + b // handles negatives\n",
    );
    repo.write(
        "tests/c.test.ts",
        "test('MATH-001 adds negatives', () => { expect(add(-1, -1)).toBe(-2) })\n",
    );
    repo.commit("feat(MATH-001): add negative numbers");

    let out = gate_with_fake_vitest(
        &repo,
        &[
            ("tests/a.test.ts", "MATH-001 adds", "add"),
            ("tests/c.test.ts", "MATH-001 adds negatives", "negatives"),
        ],
    );

    assert_eq!(out.status.code(), Some(0), "{}", text(&out));
    assert!(
        has_line(
            &out,
            "info    green-on-base MATH-001 adds (untouched; MATH-001 is proven by \
             MATH-001 adds negatives)"
        ),
        "{}",
        text(&out)
    );
}

/// Commits `content` as `rel`, dated before the index so that git doesn't read the file again.
fn commit_unread(repo: &Repo, rel: &str, content: &str) {
    repo.write(rel, content);
    fs::File::options()
        .write(true)
        .open(repo.path().join(rel))
        .unwrap()
        .set_modified(std::time::SystemTime::now() - std::time::Duration::from_secs(3600))
        .unwrap();
    repo.commit(rel);
}

#[test]
fn gate_225_the_audit_names_a_branchs_file_it_cant_read() {
    let edited = vitest_repo(ADDS_TS.as_bytes());
    commit_unread(&edited, "tests/a.test.ts", &format!("// edited\n{ADDS_TS}"));
    let added = vitest_repo(ADDS_TS.as_bytes());
    commit_unread(
        &added,
        "tests/n.test.ts",
        "test('adds nothing', () => {})\n",
    );
    let manifest = vitest_repo(ADDS_TS.as_bytes());
    manifest.git(&["checkout", "-q", "main"]);
    commit_unread(&manifest, "package.json", "{\"name\": \"demo\"}\n");
    manifest.git(&["checkout", "-q", "-B", "feature"]);
    commit_unread(
        &manifest,
        "package.json",
        "{\"name\": \"demo\", \"dependencies\": {\"left-pad\": \"1.0.0\"}}\n",
    );
    let cases: [(&Repo, &str, &[&str]); 3] = [
        (&edited, "tests/a.test.ts", &["audit", "--base", "main"]),
        (&added, "tests/n.test.ts", &["audit", "--base", "main"]),
        (
            &manifest,
            "package.json",
            &["audit", "--base", "main", "--registry"],
        ),
    ];

    let mut wrong = Vec::new();
    for (repo, file, args) in cases {
        let denied = Denied::read(&repo.path().join(file));
        let mut command = denied.sj();
        // No network, whatever the audit makes of the manifest.
        command.env("SJ_REGISTRY_NPM", "http://127.0.0.1:9");
        let out = sj(command, repo, args);
        let stdout = String::from_utf8_lossy(&out.stdout);
        let stopped = out.status.code() == Some(2)
            && String::from_utf8_lossy(&out.stderr).contains(&format!("cannot read {file}"))
            && !stdout.lines().any(|l| l.starts_with("audit:"))
            && !stdout.contains("removed-test");
        if !stopped {
            wrong.push(format!(
                "{file}: sj {args:?}: {:?}\n{}",
                out.status.code(),
                text(&out)
            ));
        }
    }

    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn gate_225_the_audit_with_no_config_names_a_test_file_it_cant_read() {
    let repo = Repo::with_lib(LIB);
    commit_unread(&repo, "tests/a.rs", ONE_ASSERTION);
    repo.branch("feature");
    commit_unread(&repo, "tests/a.rs", &format!("// edited\n{ONE_ASSERTION}"));
    let denied = Denied::read(&repo.path().join("tests/a.rs"));

    let out = sj(denied.sj(), &repo, &["audit", "--base", "main"]);

    let stdout = String::from_utf8_lossy(&out.stdout);
    assert_eq!(out.status.code(), Some(2), "{}", text(&out));
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("cannot read tests/a.rs"),
        "{}",
        text(&out)
    );
    assert!(!stdout.contains("removed-test"), "{}", text(&out));
}

#[test]
fn gate_226_a_test_folder_replaced_by_a_file_is_still_reported() {
    let repo = Repo::with_lib(LIB);
    repo.write("tests/unit/a.rs", ONE_ASSERTION);
    repo.commit("main: tests");
    repo.branch("feature");
    fs::remove_dir_all(repo.path().join("tests/unit")).unwrap();
    repo.write("tests/unit", "moved\n");
    repo.commit("replace the test folder with a file");

    let out = plain_sj(&repo, &["audit", "--base", "main"]);

    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    assert_only_audit_problem(&out, "removed-test tests/unit/a.rs › math_001_adds");
}

#[test]
fn gate_227_an_unreadable_file_that_is_no_test_doesnt_stop_the_audit() {
    let repo = vitest_repo(ADDS_TS.as_bytes());
    repo.write("notes.md", "Notes.\n");
    repo.commit("add notes");
    repo.write("data.db", "locked\n");
    let denied = Denied::read(&repo.path().join("data.db"));

    let out = sj(denied.sj(), &repo, &["audit", "--base", "main"]);

    assert_eq!(out.status.code(), Some(0), "{}", text(&out));
    assert!(has_line(&out, "audit: clean"), "{}", text(&out));
}

#[test]
fn gate_227_an_unreadable_file_that_is_no_manifest_doesnt_stop_a_registry_audit() {
    let repo = vitest_repo(ADDS_TS.as_bytes());
    repo.write("notes.md", "Notes.\n");
    repo.commit("add notes");
    repo.write("data.db", "locked\n");
    let denied = Denied::read(&repo.path().join("data.db"));

    let out = sj(
        denied.sj(),
        &repo,
        &["audit", "--base", "main", "--registry"],
    );

    assert_eq!(out.status.code(), Some(0), "{}", text(&out));
    assert!(has_line(&out, "audit: clean"), "{}", text(&out));
}

#[test]
fn gate_227_an_unreadable_file_in_a_skipped_folder_doesnt_stop_the_audit() {
    let repo = vitest_repo(ADDS_TS.as_bytes());
    // The suite's glob matches each of these, but the scan leaves their folders out.
    let skipped = ["fixtures", "node_modules", "target", ".venv", "venv"]
        .map(|d| format!("tests/{d}/x.test.ts"));
    for file in &skipped {
        commit_unread(&repo, file, "test('adds nothing', () => {})\n");
    }
    let denied = skipped
        .each_ref()
        .map(|f| Denied::read(&repo.path().join(f)));

    let out = sj(denied[0].sj(), &repo, &["audit", "--base", "main"]);

    assert_eq!(out.status.code(), Some(0), "{}", text(&out));
    assert!(has_line(&out, "audit: clean"), "{}", text(&out));
}

#[test]
fn mig_028_an_unreadable_test_file_is_named_after_a_migration() {
    let repo = Repo::with_lib("");
    // Taking a permission away changes the ctime, and git would then call the file modified.
    repo.git(&["config", "core.trustctime", "false"]);
    repo.write(
        "openspec/specs/math/spec.md",
        "# math Specification\n\n## Purpose\nMath.\n\n## Requirements\n\n\
         ### Requirement: Add\nThe system SHALL add.\n\n\
         #### Scenario: Adds two numbers\n- **WHEN** 1 and 2 are added\n\
         - **THEN** the result is 3\n",
    );
    repo.write("openspec/changes/.gitkeep", "");
    commit_unread(&repo, "tests/a.rs", "#[test]\nfn adds() {}\n");
    let denied = Denied::read(&repo.path().join("tests/a.rs"));
    assert_eq!(
        repo.git(&["status", "--porcelain", "--untracked-files=all"]),
        ""
    );

    let out = sj(
        denied.sj(),
        &repo,
        &["migrate", "--from", "openspec", "--write"],
    );

    assert_eq!(out.status.code(), Some(0), "{}", text(&out));
    assert!(has_line(&out, "migrate: wrote openspec"), "{}", text(&out));
    assert!(has_line(&out, "doctor  ok"), "{}", text(&out));
    assert!(
        String::from_utf8_lossy(&out.stderr)
            .lines()
            .any(|l| l.starts_with("warn ") && l.contains("cannot read tests/a.rs")),
        "{}",
        text(&out)
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        !stdout.lines().any(|l| l.starts_with("next:")),
        "{}",
        text(&out)
    );
    assert_eq!(
        stdout.lines().last(),
        Some("rollback: sj migrate --undo"),
        "{}",
        text(&out)
    );
}

/// [`vitest_repo`] in `mode`, with the change `mult` committed on `feature`: it adds `MATH-002`,
/// which has no red run, and its task 1.1 names it.
fn branch_with_open_task(mode: &str) -> Repo {
    let repo = vitest_repo(ADDS_TS.as_bytes());
    repo.write(
        "specjutsu.toml",
        &VITEST_CONFIG.replacen("\n\n", &format!("\nmode = \"{mode}\"\n\n"), 1),
    );
    repo.add_change("mult", &[("MATH-002", "Multiplies")]);
    repo.write(
        "openspec/changes/mult/tasks.md",
        "- [ ] 1.1 Multiply (MATH-002)\n",
    );
    repo.commit("spec: multiply");
    repo
}

#[test]
fn loop_237_closing_a_task_stops_at_a_test_file_that_cant_be_read() {
    let mut wrong = Vec::new();
    for mode in ["guided", "strict", "advisory"] {
        let repo = branch_with_open_task(mode);
        let tasks = repo.path().join("openspec/changes/mult/tasks.md");
        let before = fs::read(&tasks).unwrap();
        let denied = Denied::read(&repo.path().join("tests/a.test.ts"));

        let out = sj(denied.sj(), &repo, &["task", "done", "mult", "1.1"]);

        let stopped = out.status.code() == Some(2)
            && String::from_utf8_lossy(&out.stderr).contains("cannot read tests/a.test.ts")
            && fs::read(&tasks).unwrap() == before;
        if !stopped {
            wrong.push(format!(
                "{mode}: {:?}, tasks.md {:?}\n{}",
                out.status.code(),
                String::from_utf8_lossy(&fs::read(&tasks).unwrap()),
                text(&out)
            ));
        }
    }

    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// `sj hook check-edit src/math.ts` in `repo`.
fn check_edit(mut command: Command, repo: &Repo) -> Output {
    command
        .current_dir(repo.path())
        .args(["hook", "check-edit", "src/math.ts"])
        .env_remove("CLAUDE_PROJECT_DIR")
        .output()
        .unwrap()
}

#[test]
fn adapt_132_the_pre_edit_hook_names_a_test_file_it_cant_read() {
    let repo = branch_with_open_task("guided");
    let readable = check_edit(Command::cargo_bin("sj").unwrap(), &repo);
    assert_eq!(readable.status.code(), Some(2), "{}", text(&readable));
    assert!(
        !text(&readable).contains("cannot read"),
        "{}",
        text(&readable)
    );
    let denied = Denied::read(&repo.path().join("tests/a.test.ts"));

    let out = check_edit(denied.sj(), &repo);

    assert_eq!(out.status.code(), Some(2), "{}", text(&out));
    assert!(
        text(&out).contains("cannot read tests/a.test.ts"),
        "{}",
        text(&out)
    );
}

/// Without a default branch the scenarios aren't compared with anything, so nothing else would
/// scan the tests.
#[test]
fn loop_237_closing_a_task_stops_without_a_default_branch_too() {
    let repo = branch_with_open_task("guided");
    repo.git(&["branch", "-m", "main", "trunk"]);
    let tasks = repo.path().join("openspec/changes/mult/tasks.md");
    let before = fs::read(&tasks).unwrap();
    let denied = Denied::read(&repo.path().join("tests/a.test.ts"));

    let out = sj(denied.sj(), &repo, &["task", "done", "mult", "1.1"]);

    assert_eq!(out.status.code(), Some(2), "{}", text(&out));
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("cannot read tests/a.test.ts"),
        "{}",
        text(&out)
    );
    assert_eq!(fs::read(&tasks).unwrap(), before);
}

#[test]
fn adapt_132_the_pre_edit_hook_names_the_file_without_a_default_branch_too() {
    let repo = branch_with_open_task("guided");
    repo.git(&["branch", "-m", "main", "trunk"]);
    let denied = Denied::read(&repo.path().join("tests/a.test.ts"));

    let out = check_edit(denied.sj(), &repo);

    assert_eq!(out.status.code(), Some(2), "{}", text(&out));
    assert!(
        text(&out).contains("cannot read tests/a.test.ts"),
        "{}",
        text(&out)
    );
}
