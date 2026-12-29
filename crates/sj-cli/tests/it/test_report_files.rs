//! RUN-080..083, RUN-085, RUN-086, RUN-088 and RUN-090..092 from
//! specjutsu/changes/join-report-files: which suite file a name in a Vitest or Jest report
//! stands for, when several files end with it.
//!
//! The fake runners are those of `test_vitest_edges` (Unix only).

#![cfg(unix)]

use crate::support;
use crate::test_vitest_edges::{
    ledger_records, results_of, runner_repo, sj, stdout, vitest_case, JEST_PACKAGE, VITEST_PACKAGE,
};

use support::Repo;

/// A test file whose tests only exist once it runs, so none of them is traced.
const DYNAMIC: &str = "registerDynamic()\n";

/// A test file with one traced test of AUTH-001.
const AUTH_001: &str = "it('AUTH-001 adds', () => {})\n";

const SUB_TEST: &str = "app/src/sub/a.test.ts::AUTH-001 adds";
const SRC_TEST: &str = "app/src/a.test.ts::AUTH-001 adds";

/// A hook's failure as jest-junit writes it: JSON, whose `\n` is two characters.
const JEST_BOOM: &str = "{&quot;message&quot;:&quot;&quot;,&quot;stack&quot;:\
    &quot;Error: boom\\n    at Object.&lt;anonymous&gt;&quot;}";

/// A case's name and, for a failed case, its message.
type Case<'a> = (&'a str, Option<&'a str>);

/// A Vitest report with one suite for each file.
fn vitest_files(files: &[(&str, &[Case])]) -> String {
    let suites: String = files
        .iter()
        .map(|(file, cases)| {
            let cases: String = cases
                .iter()
                .map(|(name, failure)| vitest_case(file, name, *failure))
                .collect();
            format!("<testsuite name=\"{file}\">\n{cases}</testsuite>\n")
        })
        .collect();
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" ?>\n\
         <testsuites name=\"vitest tests\">\n{suites}</testsuites>\n"
    )
}

/// A Jest report of `(file, name, failure)` cases, as jest-junit writes them with file paths.
fn jest_files(cases: &[(&str, &str, Option<&str>)]) -> String {
    let cases: String = cases
        .iter()
        .map(|(file, name, failure)| {
            let body = failure.map_or(String::new(), |f| format!("<failure>{f}</failure>"));
            format!("<testcase classname=\"\" name=\"{name}\" file=\"{file}\">{body}</testcase>\n")
        })
        .collect();
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<testsuites name=\"jest tests\">\n\
         <testsuite name=\"a\">\n{cases}</testsuite>\n</testsuites>\n"
    )
}

/// A repo whose `package` suite is `globs` and holds `files`, with a runner that writes
/// `report` and exits with `code`, and a change adding AUTH-001.
fn files_repo(package: &str, globs: &str, files: &[(&str, &str)], report: &str, code: i32) -> Repo {
    let repo = runner_repo(
        &package.replace("app/src/**/*.test.ts", globs),
        report,
        &format!("exit {code}\n"),
    );
    for (path, source) in files {
        repo.write(path, source);
    }
    repo.add_change("demo", &[("AUTH-001", "adds")]);
    repo
}

/// The `(test, result)` of each ledger record of AUTH-001.
fn auth_001_records(repo: &Repo) -> Vec<(String, String)> {
    ledger_records(repo)
        .iter()
        .filter(|r| r["ids"] == serde_json::json!(["AUTH-001"]))
        .map(|r| {
            (
                r["test"].as_str().unwrap().to_string(),
                r["result"].as_str().unwrap().to_string(),
            )
        })
        .collect()
}

/// What `sj` printed and how it exited, for an assertion's message.
fn said(out: &std::process::Output) -> String {
    format!(
        "exit {:?}\n{}{}",
        out.status.code(),
        stdout(out),
        String::from_utf8_lossy(&out.stderr)
    )
}

#[test]
fn run_080_a_failing_test_of_another_file_is_not_a_traced_tests_result() {
    let vitest = vitest_files(&[
        ("src/sub/a.test.ts", &[("AUTH-001 adds", None)]),
        ("a.test.ts", &[("AUTH-001 adds", Some("boom"))]),
    ]);
    let jest = jest_files(&[
        ("src/sub/a.test.ts", "AUTH-001 adds", None),
        ("a.test.ts", "AUTH-001 adds", Some("boom")),
    ]);
    let mut wrong = Vec::new();
    for (runner, package, report) in [
        ("vitest", VITEST_PACKAGE, vitest),
        ("jest", JEST_PACKAGE, jest),
    ] {
        let repo = files_repo(
            package,
            "app/**/*.test.ts",
            &[
                ("app/src/sub/a.test.ts", AUTH_001),
                ("app/a.test.ts", DYNAMIC),
            ],
            &report,
            1,
        );

        let out = sj(&repo, &["test"]);
        let got = results_of(&repo, 0, SUB_TEST);
        if out.status.code() != Some(1) || got != ["passed"] {
            wrong.push(format!("{runner}: recorded {got:?}, {}", said(&out)));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn run_081_a_hook_of_another_file_is_not_recorded() {
    let vitest_file_hook = vitest_files(&[
        ("src/sub/a.test.ts", &[("AUTH-001 adds", None)]),
        ("a.test.ts", &[("other", None), ("a.test.ts", Some("boom"))]),
    ]);
    let jest_after_all = jest_files(&[
        ("src/sub/a.test.ts", "AUTH-001 adds", None),
        ("a.test.ts", "other", None),
        (
            "a.test.ts",
            "Test execution failure: could be caused by test hooks like &apos;afterAll&apos;.",
            Some(JEST_BOOM),
        ),
    ]);
    let vitest_describe_hook = vitest_files(&[
        ("src/sub/a.test.ts", &[("g > AUTH-001 adds", None)]),
        (
            "a.test.ts",
            &[("g > AUTH-001 adds", None), ("g", Some("boom"))],
        ),
    ]);
    let file_hook = "afterAll(() => {\n  throw new Error('boom')\n})\n\n\
                     it('other', () => {})\n";
    let describe_hook = "describe('g', () => {\n  \
                         afterAll(() => {\n    throw new Error('boom')\n  })\n  \
                         registerDynamic()\n})\n";
    let grouped = "describe('g', () => {\n  it('AUTH-001 adds', () => {})\n})\n";

    let mut wrong = Vec::new();
    for (case, package, sub, other, report, name) in [
        (
            "vitest file hook",
            VITEST_PACKAGE,
            AUTH_001,
            file_hook,
            vitest_file_hook,
            "AUTH-001 adds",
        ),
        (
            "jest afterAll",
            JEST_PACKAGE,
            AUTH_001,
            file_hook,
            jest_after_all,
            "AUTH-001 adds",
        ),
        (
            "vitest describe hook",
            VITEST_PACKAGE,
            grouped,
            describe_hook,
            vitest_describe_hook,
            "g > AUTH-001 adds",
        ),
    ] {
        let repo = files_repo(
            package,
            "app/**/*.test.ts",
            &[("app/src/sub/a.test.ts", sub), ("app/a.test.ts", other)],
            &report,
            1,
        );

        let out = sj(&repo, &["test"]);
        let got = auth_001_records(&repo);
        let want = [(
            format!("app/src/sub/a.test.ts::{name}"),
            "passed".to_string(),
        )];
        if out.status.code() != Some(1) || got != want {
            wrong.push(format!("{case}: recorded {got:?}, {}", said(&out)));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn run_082_a_hook_of_a_file_outside_the_suite_is_not_recorded() {
    let repo = files_repo(
        VITEST_PACKAGE,
        "app/src/**/*.test.ts",
        &[
            ("app/src/sub/a.test.ts", AUTH_001),
            (
                "app/a.test.ts",
                "afterAll(() => {\n  throw new Error('boom')\n})\n",
            ),
        ],
        &vitest_files(&[
            ("src/sub/a.test.ts", &[("AUTH-001 adds", None)]),
            ("a.test.ts", &[("a.test.ts", Some("boom"))]),
        ]),
        1,
    );

    let out = sj(&repo, &["test"]);
    assert_eq!(out.status.code(), Some(1), "{}", said(&out));
    assert_eq!(
        auth_001_records(&repo),
        [(SUB_TEST.to_string(), "passed".to_string())],
        "{}",
        said(&out)
    );
}

#[test]
fn run_083_a_load_error_of_another_file_is_not_recorded() {
    let repo = files_repo(
        VITEST_PACKAGE,
        "app/**/*.test.ts",
        &[
            ("app/src/sub/a.test.ts", AUTH_001),
            ("app/a.test.ts", "import './nope'\n"),
        ],
        &vitest_files(&[(
            "a.test.ts",
            &[("a.test.ts", Some("Cannot find module ./nope"))],
        )]),
        1,
    );

    let out = sj(&repo, &["test"]);
    let text = stdout(&out);
    assert_eq!(out.status.code(), Some(1), "{}", said(&out));
    assert!(text.contains("a.test.ts"), "{}", said(&out));
    assert!(!text.contains("app/src/sub/a.test.ts"), "{}", said(&out));
    let got = results_of(&repo, 0, SUB_TEST);
    assert!(got.is_empty(), "recorded {got:?}, {}", said(&out));
}

#[test]
fn run_085_a_runner_rooted_below_the_package_still_joins() {
    let repo = files_repo(
        VITEST_PACKAGE,
        "app/src/**/*.test.ts",
        &[
            ("app/src/a.test.ts", AUTH_001),
            ("app/a.test.ts", DYNAMIC),
            ("a.test.ts", DYNAMIC),
        ],
        &vitest_files(&[(
            "a.test.ts",
            &[
                ("AUTH-001 adds", Some("expected 3")),
                ("a.test.ts", Some("hook boom")),
            ],
        )]),
        1,
    );

    let out = sj(&repo, &["test", "AUTH-001"]);
    assert_eq!(out.status.code(), Some(1), "{}", said(&out));
    assert!(
        stdout(&out)
            .lines()
            .any(|l| l.trim() == "app/src/a.test.ts: hook boom"),
        "{}",
        said(&out)
    );
    assert_eq!(
        auth_001_records(&repo),
        [(SRC_TEST.to_string(), "build-failed".to_string())],
        "{}",
        said(&out)
    );
}

#[test]
fn run_086_the_reports_other_names_show_the_runners_root() {
    let repo = files_repo(
        VITEST_PACKAGE,
        "app/**/*.test.ts",
        &[
            ("app/a.test.ts", DYNAMIC),
            ("app/src/a.test.ts", AUTH_001),
            ("app/src/b.test.ts", "it('other', () => {})\n"),
        ],
        &vitest_files(&[
            ("a.test.ts", &[("AUTH-001 adds", None)]),
            ("b.test.ts", &[("other", None)]),
        ]),
        0,
    );

    let out = sj(&repo, &["test"]);
    assert_eq!(results_of(&repo, 0, SRC_TEST), ["passed"], "{}", said(&out));
}

/// The new scenario's test is in `app/src/sub/a.test.ts`; on base the report also has a
/// same-titled failing test of `app/a.test.ts`, which must not count as its red.
#[test]
fn run_088_sj_gate_reads_a_reports_files_the_same_way() {
    let passed: (&str, &[Case]) = ("src/sub/a.test.ts", &[("AUTH-001 adds", None)]);
    let base = vitest_files(&[passed, ("a.test.ts", &[("AUTH-001 adds", Some("boom"))])]);
    let repo = runner_repo(
        &VITEST_PACKAGE.replace("app/src/**/*.test.ts", "app/**/*.test.ts"),
        &base,
        "exit 0\n",
    );
    repo.write(".gitignore", ".specjutsu/\ncalls.log\n");
    repo.write("openspec/specs/.gitkeep", "");
    repo.write("app/a.test.ts", DYNAMIC);
    repo.commit("base");
    repo.branch("work");
    repo.write(
        "openspec/specs/auth/spec.md",
        &support::spec_md(&[("AUTH-001", "adds")]),
    );
    // The gate's audit refuses a test that asserts nothing.
    repo.write(
        "app/src/sub/a.test.ts",
        "it('AUTH-001 adds', () => {\n  expect(1 + 2).toBe(3)\n})\n",
    );
    repo.write("app/report.src.xml", &vitest_files(&[passed]));
    repo.commit("AUTH-001");

    let out = sj(&repo, &["gate", "--base", "main"]);
    assert_eq!(out.status.code(), Some(1), "{}", said(&out));
    assert!(
        stdout(&out)
            .lines()
            .any(|l| l == "fail    green-on-base AUTH-001 adds"),
        "{}",
        said(&out)
    );
}

#[test]
fn run_090_a_scoped_runs_file_is_preferred_on_a_tie() {
    let repo = files_repo(
        VITEST_PACKAGE,
        "app/**/*.test.ts",
        &[("app/a.test.ts", DYNAMIC), ("app/src/a.test.ts", AUTH_001)],
        &vitest_files(&[("a.test.ts", &[("AUTH-001 adds", None)])]),
        0,
    );

    let out = sj(&repo, &["test", "AUTH-001"]);
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    assert_eq!(results_of(&repo, 0, SRC_TEST), ["passed"], "{}", said(&out));
}

#[test]
fn run_091_a_tie_goes_to_the_file_nearest_the_package_folder() {
    let repo = files_repo(
        VITEST_PACKAGE,
        "app/src/**/*.test.ts",
        &[
            ("app/src/a.test.ts", DYNAMIC),
            ("app/src/sub/a.test.ts", AUTH_001),
        ],
        &vitest_files(&[("a.test.ts", &[("AUTH-001 adds", Some("boom"))])]),
        1,
    );

    let out = sj(&repo, &["test"]);
    assert_eq!(out.status.code(), Some(1), "{}", said(&out));
    let got = results_of(&repo, 0, SUB_TEST);
    assert!(got.is_empty(), "recorded {got:?}, {}", said(&out));
}

#[test]
fn run_092_files_equally_near_both_take_the_name() {
    let repo = files_repo(
        VITEST_PACKAGE,
        "app/**/*.test.ts",
        &[("app/x/a.test.ts", AUTH_001), ("app/y/a.test.ts", DYNAMIC)],
        &vitest_files(&[("a.test.ts", &[("AUTH-001 adds", None)])]),
        0,
    );

    let out = sj(&repo, &["test", "AUTH-001"]);
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    assert_eq!(
        results_of(&repo, 0, "app/x/a.test.ts::AUTH-001 adds"),
        ["passed"],
        "{}",
        said(&out)
    );
}
