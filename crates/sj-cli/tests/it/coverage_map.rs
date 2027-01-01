//! DRIFT-002..004 from specjutsu/changes/spec-drift: `sj coverage map` with a fixture coverage
//! command that copies canned LCOV files, so no coverage tool is needed.

use std::path::{Path, PathBuf};
use std::process::Command as Std;

use assert_cmd::Command;

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Std::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .env("GIT_AUTHOR_NAME", "t")
        .env("GIT_AUTHOR_EMAIL", "t@example.com")
        .env("GIT_COMMITTER_NAME", "t")
        .env("GIT_COMMITTER_EMAIL", "t@example.com")
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}

fn write(root: &Path, rel: &str, content: &str) {
    let p = root.join(rel);
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, content).unwrap();
}

/// LCOV for `file` with `ranges` hit once, plus one line that was not hit and a test file
/// that is not a source.
fn lcov(file: &str, ranges: &[(usize, usize)]) -> String {
    let mut s = format!("TN:\nSF:{file}\n");
    for (a, b) in ranges {
        for l in *a..=*b {
            s.push_str(&format!("DA:{l},1\n"));
        }
    }
    s.push_str("DA:999,0\nend_of_record\nSF:tests/cov.rs\nDA:1,1\nend_of_record\n");
    s
}

struct Project {
    dir: tempfile::TempDir,
    log: PathBuf,
    _logdir: tempfile::TempDir,
}

impl Project {
    /// `scenarios`: (ID, LCOV body). Each scenario gets one test, `t_<n>`, whose coverage is
    /// the LCOV body.
    fn new(scenarios: &[(&str, String)]) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let logdir = tempfile::tempdir().unwrap();
        let log = logdir.path().join("runs.log");
        let r = dir.path();
        let copy = if cfg!(windows) {
            format!(
                "copy /Y lcov\\{{tests}}.lcov {{lcov}} >NUL && echo run>> \"{}\"",
                log.display()
            )
        } else {
            format!(
                "cp lcov/{{tests}}.lcov {{lcov}} && echo run >> '{}'",
                log.display()
            )
        };
        write(
            r,
            "specjutsu.toml",
            &format!(
                "schema = 1\n\n[[package]]\npath = \".\"\nsources = [\"src/**\"]\n\n[[package.suite]]\nrunner = \"cargo\"\ntests = [\"tests/**/*.rs\"]\ncoverage = '''{copy}'''\n"
            ),
        );
        write(r, ".gitignore", ".specjutsu/\n");
        write(r, "src/lib.rs", "// lib\n");
        let mut spec =
            String::from("## Requirements\n\n### Requirement: R\nThe system SHALL r.\n\n");
        let mut tests = String::new();
        for (n, (id, body)) in scenarios.iter().enumerate() {
            spec.push_str(&format!(
                "#### Scenario: {id} Case\n- **WHEN** x\n- **THEN** y\n\n"
            ));
            tests.push_str(&format!(
                "// spec: {id}\n#[test]\nfn t_{n}() {{ assert!(true); }}\n\n"
            ));
            write(r, &format!("lcov/t_{n}.lcov"), body);
        }
        write(r, "openspec/specs/r/spec.md", &spec);
        write(r, "tests/cov.rs", &tests);
        git(r, &["init", "-q", "-b", "main"]);
        git(r, &["add", "-A"]);
        git(r, &["commit", "-qm", "init"]);
        Project {
            dir,
            log,
            _logdir: logdir,
        }
    }

    fn map(&self) -> String {
        let out = Command::cargo_bin("sj")
            .unwrap()
            .args(["coverage", "map", "--root"])
            .arg(self.dir.path())
            .output()
            .unwrap();
        let text = format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        assert!(out.status.success(), "{text}");
        text
    }

    fn json(&self) -> serde_json::Value {
        let text =
            std::fs::read_to_string(self.dir.path().join(".specjutsu/coverage-map.json")).unwrap();
        serde_json::from_str(&text).unwrap()
    }

    fn runs(&self) -> usize {
        std::fs::read_to_string(&self.log)
            .unwrap_or_default()
            .lines()
            .count()
    }
}

#[test]
fn drift_002_the_map_holds_each_scenario_s_lines() {
    let p = Project::new(&[
        ("AUTH-003", lcov("src/auth.rs", &[(10, 30)])),
        ("AUTH-004", lcov("src/auth.rs", &[(40, 55)])),
    ]);
    p.map();
    let v = p.json();
    assert_eq!(
        v["scenarios"]["AUTH-003"]["src/auth.rs"],
        serde_json::json!([[10, 30]])
    );
    assert_eq!(
        v["scenarios"]["AUTH-004"]["src/auth.rs"],
        serde_json::json!([[40, 55]])
    );
    assert!(
        v["scenarios"]["AUTH-003"].get("tests/cov.rs").is_none(),
        "a test file is not a source: {v}"
    );
    let head = git(p.dir.path(), &["rev-parse", "HEAD"]);
    assert_eq!(v["commit"], head.trim());
}

#[test]
fn drift_003_lines_most_scenarios_run_are_shared_not_owned() {
    let scenarios: Vec<(String, String)> = (1..=10)
        .map(|n| {
            let own = (100 + n * 10, 105 + n * 10);
            let ranges = if n <= 8 { vec![(1, 9), own] } else { vec![own] };
            (format!("LIB-{n:03}"), lcov("src/lib.rs", &ranges))
        })
        .collect();
    let refs: Vec<(&str, String)> = scenarios
        .iter()
        .map(|(a, b)| (a.as_str(), b.clone()))
        .collect();
    let p = Project::new(&refs);
    let out = p.map();
    assert!(out.contains("9 shared lines dropped"), "{out}");
    let v = p.json();
    for n in 1..=10 {
        let ranges = &v["scenarios"][format!("LIB-{n:03}")]["src/lib.rs"];
        let own = 100 + n * 10;
        assert_eq!(
            ranges,
            &serde_json::json!([[own, own + 5]]),
            "LIB-{n:03}: {v}"
        );
    }
}

#[test]
fn drift_004_an_up_to_date_map_is_not_rebuilt() {
    let p = Project::new(&[
        ("AUTH-003", lcov("src/auth.rs", &[(10, 30)])),
        ("AUTH-004", lcov("src/auth.rs", &[(40, 55)])),
    ]);
    p.map();
    assert_eq!(p.runs(), 2);
    let out = p.map();
    assert!(out.contains("coverage map up to date"), "{out}");
    assert_eq!(p.runs(), 2, "the second run ran tests");
}

/// A project whose `.gitignore` covers only the ledger, as `sj adopt` writes it.
fn ledger_only_ignore() -> Project {
    let p = Project::new(&[
        ("AUTH-003", lcov("src/auth.rs", &[(10, 30)])),
        ("AUTH-004", lcov("src/auth.rs", &[(40, 55)])),
    ]);
    write(p.dir.path(), ".gitignore", ".specjutsu/ledger/\n");
    git(p.dir.path(), &["commit", "-qam", "ignore only the ledger"]);
    p
}

#[test]
fn drift_013_a_map_git_does_not_ignore_is_not_rebuilt() {
    let p = ledger_only_ignore();
    p.map();
    assert_eq!(p.runs(), 2);
    let status = git(p.dir.path(), &["status", "--porcelain", "-uall"]);
    assert!(status.contains(".specjutsu/coverage-map.json"), "{status}");
    let out = p.map();
    assert!(out.contains("coverage map up to date"), "{out}");
    assert_eq!(p.runs(), 2, "the second run ran tests");
}

#[test]
fn drift_014_keep_an_edit_makes_the_map_out_of_date() {
    let p = ledger_only_ignore();
    p.map();
    write(p.dir.path(), "src/lib.rs", "// edited\n");
    p.map();
    assert_eq!(p.runs(), 4);
}

/// specjutsu/changes/suite-by-globs: two cargo suites whose coverage commands log their own
/// name and the tests they were given. AUTH-003's only test is in the first, AUTH-004's in
/// the second.
#[test]
fn drift_015_a_second_suite_s_coverage_command_maps_its_tests() {
    let p = Project::new(&[
        ("AUTH-003", lcov("src/auth.rs", &[(10, 30)])),
        ("AUTH-004", lcov("src/auth.rs", &[(40, 55)])),
    ]);
    let r = p.dir.path();
    let suite = |name: &str| {
        let copy = if cfg!(windows) {
            format!(
                "copy /Y lcov\\{{tests}}.lcov {{lcov}} >NUL && echo {name} {{tests}}>> \"{}\"",
                p.log.display()
            )
        } else {
            format!(
                "cp lcov/{{tests}}.lcov {{lcov}} && echo {name} {{tests}} >> '{}'",
                p.log.display()
            )
        };
        format!(
            "[[package.suite]]\nrunner = \"cargo\"\ntests = [\"tests/{name}/**/*.rs\"]\ncoverage = '''{copy}'''\n"
        )
    };
    write(
        r,
        "specjutsu.toml",
        &format!(
            "schema = 1\n\n[[package]]\npath = \".\"\nsources = [\"src/**\"]\n\n{}\n{}",
            suite("first"),
            suite("second")
        ),
    );
    std::fs::remove_file(r.join("tests/cov.rs")).unwrap();
    for (dir, id, n) in [("first", "AUTH-003", 0), ("second", "AUTH-004", 1)] {
        write(
            r,
            &format!("tests/{dir}/cov.rs"),
            &format!("// spec: {id}\n#[test]\nfn t_{n}() {{ assert!(true); }}\n"),
        );
    }
    git(r, &["add", "-A"]);
    git(r, &["commit", "-qm", "two suites"]);

    p.map();

    let log = std::fs::read_to_string(&p.log).unwrap();
    let mut runs: Vec<&str> = log.lines().map(str::trim).collect();
    runs.sort();
    assert_eq!(runs, ["first t_0", "second t_1"]);
}

/// specjutsu/changes/coverage-map-cargo-env: package `.` has a `cargo` and a `vitest` suite,
/// neither with an `env`, and package `other` a `cargo` suite that sets `GREETING`. Each
/// coverage command logs its suite's runner and the `GREETING` it got.
#[test]
fn drift_016_a_cargo_coverage_command_gets_another_cargo_suite_s_env() {
    let p = Project::new(&[("AUTH-003", lcov("src/auth.rs", &[(10, 30)]))]);
    let r = p.dir.path();
    let coverage = |runner: &str| {
        if cfg!(windows) {
            format!(
                "copy /Y lcov\\t_0.lcov {{lcov}} >NUL && echo {runner} %GREETING%>> \"{}\"",
                p.log.display()
            )
        } else {
            format!(
                "cp lcov/t_0.lcov {{lcov}} && echo {runner} \"$GREETING\" >> '{}'",
                p.log.display()
            )
        }
    };
    write(
        r,
        "specjutsu.toml",
        &format!(
            "schema = 1\n\n\
             [[package]]\npath = \".\"\nsources = [\"src/**\"]\n\n\
             [[package.suite]]\nrunner = \"cargo\"\ntests = [\"tests/**/*.rs\"]\ncoverage = '''{}'''\n\n\
             [[package.suite]]\nrunner = \"vitest\"\ntests = [\"web/**/*.test.ts\"]\ncoverage = '''{}'''\n\n\
             [[package]]\npath = \"other\"\nsources = [\"src/**\"]\n\n\
             [[package.suite]]\nrunner = \"cargo\"\ntests = [\"tests/**/*.rs\"]\nenv = {{ GREETING = \"hi\" }}\n",
            coverage("cargo"),
            coverage("vitest"),
        ),
    );
    write(r, "other/src/lib.rs", "// lib\n");
    write(
        r,
        "openspec/specs/web/spec.md",
        "## Requirements\n\n### Requirement: W\nThe system SHALL w.\n\n\
         #### Scenario: WEB-001 Case\n- **WHEN** x\n- **THEN** y\n",
    );
    write(
        r,
        "web/cov.test.ts",
        "// spec: WEB-001\ntest(\"greets\", () => {});\n",
    );
    git(r, &["add", "-A"]);
    git(r, &["commit", "-qm", "a cargo and a vitest suite"]);

    let out = Command::cargo_bin("sj")
        .unwrap()
        .env("GREETING", "outer")
        .args(["coverage", "map", "--root"])
        .arg(r)
        .output()
        .unwrap();
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(out.status.success(), "{text}");

    let log = std::fs::read_to_string(&p.log).unwrap();
    let mut runs: Vec<&str> = log.lines().map(str::trim).collect();
    runs.sort();
    assert_eq!(runs, ["cargo hi", "vitest outer"]);
}
