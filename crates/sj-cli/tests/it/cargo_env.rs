//! CONF-110, RUN-062, GATE-244, GATE-245 and LOOP-246 (specjutsu/changes/cargo-suite-env): the
//! `cargo` suites' `env`.

use assert_cmd::Command;

use crate::approved;
use crate::base_read_errors::text;
use crate::shared_support::trace;
use crate::support::Repo;

/// Package paths, each with the `GREETING` of each of its `cargo` suites.
type Packages<'a> = &'a [(&'a str, &'a [&'a str])];

/// A `specjutsu.toml` with a package for each of `packages`, which has one `cargo` suite for each
/// of its values, setting `GREETING` to it.
fn config(packages: Packages) -> String {
    let mut config = String::from("schema = 1\nspec_root = \"openspec\"\n");
    for (path, greetings) in packages {
        config.push_str(&format!(
            "\n[[package]]\npath = \"{path}\"\nsources = [\"src/**\"]\n"
        ));
        for greeting in *greetings {
            config.push_str(&format!(
                "\n[[package.suite]]\nrunner = \"cargo\"\ntests = [\"tests/**/*.rs\"]\n\
                 env = {{ GREETING = \"{greeting}\" }}\n"
            ));
        }
    }
    config
}

#[test]
fn conf_110_two_cargo_suites_that_disagree_are_refused() {
    let repo = Repo::with_lib("");

    // Both say `hi`: the file is accepted.
    repo.write(
        "specjutsu.toml",
        &config(&[("crates/x", &["hi"]), ("crates/y", &["hi"])]),
    );
    let out = trace(&repo);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out));

    // `hi` and `yo`, in two packages and then in one.
    let cases: [(Packages, &[&str]); 2] = [
        (
            &[("crates/x", &["hi"]), ("crates/y", &["yo"])],
            &["specjutsu.toml", "GREETING", "crates/x", "crates/y"],
        ),
        (
            &[("crates/x", &["hi", "yo"])],
            &["specjutsu.toml", "GREETING", "crates/x"],
        ),
    ];
    for (packages, named) in cases {
        repo.write("specjutsu.toml", &config(packages));
        let out = trace(&repo);
        let all = text(&out);
        assert_eq!(out.status.code(), Some(2), "{all}");
        let stderr = String::from_utf8_lossy(&out.stderr);
        for needle in named {
            assert!(stderr.contains(needle), "no `{needle}` on stderr:\n{all}");
        }
    }
}

const ANSWER_1: &str = "pub fn answer() -> i32 { 1 }\n";
const ANSWER_2: &str = "pub fn answer() -> i32 { 2 }\n";

/// A repo on `main` with `src/lib.rs` = `lib` and one `cargo` suite whose `env` is `env`, then a
/// `feature` branch whose change `greet` adds FOO-001, approved.
fn project(lib: &str, env: &str) -> Repo {
    let repo = Repo::with_lib(lib);
    repo.write(
        ".gitignore",
        "target/\nsuite-target/\nCargo.lock\n.specjutsu/\n",
    );
    repo.write(
        "specjutsu.toml",
        &format!(
            "schema = 1\nspec_root = \"openspec\"\n\n[[package]]\npath = \".\"\n\
             sources = [\"src/**\"]\n\n[[package.suite]]\nrunner = \"cargo\"\n\
             tests = [\"tests/**/*.rs\"]\nenv = {env}\n"
        ),
    );
    repo.commit("config");
    repo.branch("feature");
    repo.add_change("greet", &[("FOO-001", "Greet")]);
    repo.write(
        "openspec/changes/greet/tasks.md",
        "- [ ] 1.1 Greet (FOO-001)\n",
    );
    approved::approve(repo.path(), "greet");
    repo
}

fn commit(repo: &Repo, subject: &str, path: &str, content: &str) {
    repo.write(path, content);
    repo.commit(subject);
}

/// `sj <args>` on `repo`, with every variable these tests depend on unset.
fn sj(repo: &Repo, args: &[&str]) -> Command {
    let mut cmd = Command::cargo_bin("sj").unwrap();
    for name in ["GREETING", "CARGO_TARGET_DIR", "CI", "GITHUB_ACTIONS"] {
        cmd.env_remove(name);
    }
    cmd.args(args).arg("--root").arg(repo.path());
    cmd
}

#[test]
fn run_062_the_build_and_the_tests_get_the_cargo_suites_env() {
    let repo = project("", "{ GREETING = \"hi\" }");
    repo.write(
        "tests/greet.rs",
        "#[test]
fn foo_001_greets() {
    assert_eq!(env!(\"GREETING\"), \"hi\");
    assert_eq!(std::env::var(\"GREETING\").as_deref(), Ok(\"hi\"));
}
",
    );

    let out = sj(&repo, &["test", "FOO-001"])
        .env("GREETING", "outer")
        .output()
        .unwrap();
    let all = text(&out);
    assert_eq!(out.status.code(), Some(0), "{all}");
    assert!(all.contains("test: pass — 1 passed"), "{all}");
}

#[test]
fn gate_244_the_head_and_base_runs_get_the_env() {
    let repo = project(
        ANSWER_1,
        "{ GREETING = \"hi\", CARGO_TARGET_DIR = \"suite-target\" }",
    );
    commit(
        &repo,
        "test(FOO-001): red",
        "tests/greet.rs",
        "#[test]
fn foo_001_answers() {
    assert_eq!(env!(\"GREETING\"), \"hi\");
    assert_eq!(demo::answer(), 2);
}
",
    );
    commit(&repo, "feat(FOO-001): green", "src/lib.rs", ANSWER_2);

    let out = sj(&repo, &["gate", "--base", "main", "--json"])
        .output()
        .unwrap();
    let all = text(&out);
    assert_eq!(out.status.code(), Some(0), "{all}");
    let report: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(report["pass"], true, "{report:#}");
    assert_eq!(report["proven"][0]["id"], "FOO-001", "{report:#}");
    assert_eq!(report["proven"][0]["red"], "red:assert", "{report:#}");

    // The head run built in the suite's folder, the base run in the gate's own.
    assert!(repo.path().join("suite-target/debug").is_dir(), "{all}");
    assert!(!repo.path().join("target/debug").exists(), "{all}");
    assert!(repo.path().join("target/sj-base/debug").is_dir(), "{all}");
}

#[test]
fn gate_245_the_replayed_test_gets_the_env() {
    const TEST: &str = "#[test]
fn foo_001_answers() {
    assert_eq!(std::env::var(\"GREETING\").as_deref(), Ok(\"hi\"));
    assert_eq!(demo::answer(), 2);
}
";
    let repo = project(ANSWER_1, "{ GREETING = \"hi\" }");
    commit(&repo, "test(FOO-001): red", "tests/greet.rs", TEST);
    // The green commit edits the test without weakening it, so the gate replays the red one.
    repo.write(
        "tests/greet.rs",
        &TEST.replace(
            "    assert_eq!(demo::answer(), 2);\n",
            "    assert_eq!(demo::answer(), 2);\n    assert!(demo::answer() > 0);\n",
        ),
    );
    commit(&repo, "feat(FOO-001): green", "src/lib.rs", ANSWER_2);

    let out = sj(&repo, &["gate", "--base", "main"]).output().unwrap();
    let all = text(&out);
    assert_eq!(out.status.code(), Some(0), "{all}");
    assert!(all.contains("gate: pass"), "{all}");
    assert!(!all.contains("test-weakened"), "{all}");
}

#[test]
fn loop_246_verify_builds_a_test_that_needs_the_env_at_compile_time() {
    let repo = project(ANSWER_1, "{ GREETING = \"hi\" }");
    commit(
        &repo,
        "test(FOO-001): red",
        "tests/greet.rs",
        "#[test]
fn foo_001_answers() {
    assert_eq!(env!(\"GREETING\"), \"hi\");
    assert_eq!(demo::answer(), 2);
}
",
    );
    // The runs that set this up have `GREETING` from outside too, so only `sj verify`'s own
    // build depends on the suite's `env`.
    let test = || {
        let out = sj(&repo, &["test", "FOO-001"])
            .env("GREETING", "hi")
            .output()
            .unwrap();
        (out.status.code(), text(&out))
    };
    let (code, all) = test();
    assert_eq!(code, Some(1), "{all}");
    commit(&repo, "feat(FOO-001): green", "src/lib.rs", ANSWER_2);
    let (code, all) = test();
    assert_eq!(code, Some(0), "{all}");

    let out = sj(&repo, &["verify"]).output().unwrap();
    let all = text(&out);
    assert!(!all.contains("build-failed"), "{all}");
    assert!(all.lines().any(|l| l == "verify: ok"), "{all}");
    assert_eq!(out.status.code(), Some(0), "{all}");
}
