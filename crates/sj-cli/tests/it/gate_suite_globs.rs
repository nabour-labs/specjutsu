//! GATE-288..298 (specjutsu/changes/suite-by-globs): with several suites of one runner in a
//! package, each test belongs to the suite whose globs hold it. GATE-299..303
//! (fix-testdir-accepting): each side reads its own `playwright.config` for default globs.
//!
//! A shell script committed as `tools/pw.sh` stands in for Playwright (Unix only). Each suite's
//! `command` passes it the suite's tag. It logs `run <tag> <STAGE> <buggy|fixed> <folder>
//! <files…>`; a test fails on an assertion until `src/chat.ts` says `sent`, and fails to load
//! when it imports `ping` and `src/chat.ts` has none.

#![cfg_attr(not(unix), allow(dead_code))]

use assert_cmd::Command;

use crate::support::Repo;

/// `sj gate --base main --json` with `args`, the fake logging to `FAKE_LOG`.
fn gate(repo: &Repo, log: &std::path::Path, args: &[&str]) -> (Option<i32>, serde_json::Value) {
    let mut cmd = Command::cargo_bin("sj").unwrap();
    for name in ["CI", "GITHUB_ACTIONS", "CARGO_TARGET_DIR", "STAGE"] {
        cmd.env_remove(name);
    }
    let out = cmd
        .args(["gate", "--base", "main", "--json"])
        .args(args)
        .arg("--root")
        .arg(repo.path())
        .env("FAKE_LOG", log)
        .output()
        .unwrap();
    let report = serde_json::from_slice(&out.stdout).unwrap_or_else(|e| panic!("{e}: {out:?}"));
    (out.status.code(), report)
}

fn failures(report: &serde_json::Value) -> Vec<&str> {
    report["failures"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|f| f.as_str())
        .collect()
}

/// The `(ID, red kind)` of each proven scenario.
fn proven(report: &serde_json::Value) -> Vec<(&str, &str)> {
    report["proven"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| (p["id"].as_str().unwrap(), p["red"].as_str().unwrap()))
        .collect()
}

#[cfg(unix)]
const FAKE: &str = r#"tag="$1"
shift
src=buggy
grep -q sent src/chat.ts && src=fixed
files=""
cases=""
code=0
for a in "$@"; do
  case "$a" in test|--*) continue ;; esac
  f="${a%:*}"
  files="$files $f"
  name=$(sed -n 's/^test("\([^"]*\)".*/\1/p' "$f")
  if grep -q 'import { ping }' "$f" && ! grep -q ping src/chat.ts; then
    cases="$cases<testcase classname=\"$f\" name=\"$f\"><failure message=\"SyntaxError: no export named ping\"/></testcase>"
    code=1
  elif [ "$src" = fixed ]; then
    cases="$cases<testcase classname=\"$f\" name=\"$name\"/>"
  else
    cases="$cases<testcase classname=\"$f\" name=\"$name\"><failure message=\"expected sent\"/></testcase>"
    code=1
  fi
done
echo "run $tag ${STAGE:-none} $src $(pwd -P)$files" >> "$FAKE_LOG"
printf '<testsuites><testsuite name="e2e">%s</testsuite></testsuites>' "$cases" > "$PLAYWRIGHT_JUNIT_OUTPUT_NAME"
exit $code
"#;

const E2E: &str = "apps/app/e2e/**";
const SMOKE: &str = "apps/app/smoke/**";
const SKIP: &str = "red_on_base = \"skip\"\nreason = \"needs staging\"\n";
const ASSERT: &str = "red_on_base = \"assert\"\n";
/// A skipped suite whose `unverifiable` lines are warnings.
const ACCEPTING: &str =
    "red_on_base = \"skip\"\nreason = \"needs staging\"\nallow_unverifiable = true\n";

const ADDED_LINE: &str = "allow-unverifiable-added apps/app:playwright";

const E2E_TEST: &str =
    "// spec: CHAT-002\ntest(\"shows a sent message\", async () => { expect(send()).toBe('sent') })\n";
const SMOKE_TEST: &str =
    "// spec: CHAT-003\ntest(\"sends from smoke\", async () => { expect(send()).toBe('sent') })\n";

/// A `playwright` suite for `tests`, run by the fake with `tag`, plus the lines of `extra`.
fn suite(tag: &str, tests: &str, extra: &str) -> String {
    format!(
        "\n[[package.suite]]\nrunner = \"playwright\"\ntests = [\"{tests}\"]\n\
         command = \"sh ../../tools/pw.sh {tag}\"\n{extra}"
    )
}

/// The project file: `apps/app` with `suites`.
fn config(suites: &[String]) -> String {
    format!(
        "schema = 1\nspec_root = \"openspec\"\n\n[[package]]\npath = \"apps/app\"\n\
         sources = [\"apps/app/src/**\"]\n{}",
        suites.concat()
    )
}

/// A repo whose `main` has `apps/app` with `suites`, on a branch whose change `chat` adds the
/// scenarios `ids`.
#[cfg(unix)]
fn app(suites: &[String], ids: &[&str]) -> Repo {
    app_on(suites, ids, |_| {})
}

/// Like `app`, with what `base` writes committed on `main` too. No `ids` opens no change.
#[cfg(unix)]
fn app_on(suites: &[String], ids: &[&str], base: impl FnOnce(&Repo)) -> Repo {
    let repo = Repo {
        dir: tempfile::tempdir().unwrap(),
    };
    repo.git(&["init", "-q", "-b", "main"]);
    repo.write("specjutsu.toml", &config(suites));
    repo.write("tools/pw.sh", FAKE);
    repo.write("openspec/specs/.gitkeep", "");
    repo.write("apps/app/src/chat.ts", "export const send = () => {}\n");
    base(&repo);
    repo.commit("base");
    repo.branch("feature");
    if !ids.is_empty() {
        let scenarios: Vec<(&str, &str)> = ids.iter().map(|id| (*id, "Sends")).collect();
        repo.add_change("chat", &scenarios);
    }
    repo
}

/// Write `files` and the source that makes them pass, and commit.
#[cfg(unix)]
fn green(repo: &Repo, subject: &str, files: &[(&str, &str)]) {
    for (path, content) in files {
        repo.write(path, content);
    }
    repo.write(
        "apps/app/src/chat.ts",
        "export const send = () => 'sent'\nexport const ping = () => 'pong'\n",
    );
    repo.commit(subject);
}

/// The repo of GATE-288 and GATE-289: one new passing test under each suite.
#[cfg(unix)]
fn e2e_and_smoke(e2e: &str, smoke: &str) -> Repo {
    let repo = app(
        &[suite("e2e", E2E, e2e), suite("smoke", SMOKE, smoke)],
        &["CHAT-002", "CHAT-003"],
    );
    green(
        &repo,
        "send",
        &[
            ("apps/app/e2e/chat.spec.ts", E2E_TEST),
            ("apps/app/smoke/ping.spec.ts", SMOKE_TEST),
        ],
    );
    repo
}

/// One run of the fake: the suite's tag, its `STAGE`, the source it ran on, whether it ran in
/// the checkout itself, and the test files it was given.
#[derive(Debug, PartialEq)]
struct Run {
    tag: String,
    stage: String,
    src: String,
    at_head: bool,
    files: Vec<String>,
}

#[cfg(unix)]
fn run(tag: &str, stage: &str, src: &str, at_head: bool, file: &str) -> Run {
    Run {
        tag: tag.into(),
        stage: stage.into(),
        src: src.into(),
        at_head,
        files: vec![file.into()],
    }
}

/// The log's lines, each split into words.
fn log_lines(log: &std::path::Path) -> Vec<Vec<String>> {
    std::fs::read_to_string(log)
        .unwrap_or_default()
        .lines()
        .map(|l| l.split_whitespace().map(String::from).collect())
        .collect()
}

#[cfg(unix)]
fn runs(repo: &Repo, log: &std::path::Path) -> Vec<Run> {
    let head = repo.path().join("apps/app").canonicalize().unwrap();
    log_lines(log)
        .into_iter()
        .filter(|w| w[0] == "run")
        .map(|w| Run {
            tag: w[1].clone(),
            stage: w[2].clone(),
            src: w[3].clone(),
            at_head: std::path::Path::new(&w[4]) == head,
            files: w[5..].to_vec(),
        })
        .collect()
}

/// Every file the runs on base were given.
#[cfg(unix)]
fn files_on_base(runs: &[Run]) -> Vec<&str> {
    runs.iter()
        .filter(|r| !r.at_head)
        .flat_map(|r| r.files.iter().map(String::as_str))
        .collect()
}

#[cfg(unix)]
#[test]
fn gate_288_skip_on_a_second_suite_is_honoured() {
    let repo = e2e_and_smoke("", SKIP);
    let out = tempfile::tempdir().unwrap();
    let log = out.path().join("calls.log");
    let (code, report) = gate(&repo, &log, &[]);

    assert_eq!(
        failures(&report),
        ["unverifiable CHAT-003 sends from smoke (needs staging)"],
        "{report:#}"
    );
    assert_eq!(code, Some(1), "{report:#}");
    assert_eq!(proven(&report), [("CHAT-002", "red:assert")], "{report:#}");
    let runs = runs(&repo, &log);
    assert_eq!(files_on_base(&runs), ["e2e/chat.spec.ts"], "{runs:#?}");
}

#[cfg(unix)]
#[test]
fn gate_289_skip_on_a_first_suite_does_not_cover_the_seconds_tests() {
    let repo = e2e_and_smoke(SKIP, "");
    let out = tempfile::tempdir().unwrap();
    let log = out.path().join("calls.log");
    let (code, report) = gate(&repo, &log, &[]);

    assert_eq!(
        failures(&report),
        ["unverifiable CHAT-002 shows a sent message (needs staging)"],
        "{report:#}"
    );
    assert_eq!(code, Some(1), "{report:#}");
    assert_eq!(proven(&report), [("CHAT-003", "red:assert")], "{report:#}");
    let runs = runs(&repo, &log);
    assert_eq!(files_on_base(&runs), ["smoke/ping.spec.ts"], "{runs:#?}");
}

#[cfg(unix)]
#[test]
fn gate_290_assert_on_a_second_suite_is_honoured() {
    let repo = app(
        &[suite("e2e", E2E, ""), suite("smoke", SMOKE, ASSERT)],
        &["CHAT-003"],
    );
    let test = format!("import {{ ping }} from '../src/chat'\n{SMOKE_TEST}");
    green(&repo, "ping", &[("apps/app/smoke/ping.spec.ts", &test)]);
    let out = tempfile::tempdir().unwrap();
    let (code, report) = gate(&repo, &out.path().join("calls.log"), &[]);

    assert_eq!(
        failures(&report),
        ["compile-red CHAT-003 sends from smoke (suite requires an assertion failure on base)"],
        "{report:#}"
    );
    assert_eq!(code, Some(1), "{report:#}");
}

#[cfg(unix)]
#[test]
fn gate_291_each_test_runs_with_its_own_suites_command_env_and_setup() {
    let own = |stage: &str| {
        format!(
            "env = {{ STAGE = \"{stage}\" }}\n\
             setup = 'echo \"setup {stage} $STAGE $(pwd -P)\" >> \"$FAKE_LOG\"'\n"
        )
    };
    let repo = app(
        &[
            suite("e2e", E2E, &own("e2e")),
            suite("smoke", SMOKE, &own("smoke")),
        ],
        &["CHAT-003"],
    );
    green(
        &repo,
        "send",
        &[("apps/app/smoke/ping.spec.ts", SMOKE_TEST)],
    );
    let out = tempfile::tempdir().unwrap();
    let log = out.path().join("calls.log");
    let (code, report) = gate(&repo, &log, &[]);

    assert_eq!(
        runs(&repo, &log),
        [
            run("smoke", "smoke", "fixed", true, "smoke/ping.spec.ts"),
            run("smoke", "smoke", "buggy", false, "smoke/ping.spec.ts"),
        ],
        "{report:#}"
    );
    // The one setup is the second suite's, in the base worktree, before the base run.
    let lines = log_lines(&log);
    let setups: Vec<usize> = (0..lines.len())
        .filter(|&i| lines[i][0] == "setup")
        .collect();
    assert_eq!(setups.len(), 1, "{lines:#?}");
    let setup = &lines[setups[0]];
    assert_eq!(setup[1..3], ["smoke", "smoke"], "{lines:#?}");
    let base_run = lines
        .iter()
        .position(|w| w[0] == "run" && w[3] == "buggy")
        .unwrap();
    assert!(setups[0] < base_run, "{lines:#?}");
    assert_eq!(setup[3], lines[base_run][4], "{lines:#?}");
    assert_eq!(code, Some(0), "{report:#}");
    assert_eq!(proven(&report), [("CHAT-003", "red:assert")], "{report:#}");
}

#[cfg(unix)]
#[test]
fn gate_292_the_more_specific_glob_wins() {
    let repo = app(
        &[
            suite("e2e", "apps/app/**/*.spec.ts", ""),
            suite("smoke", SMOKE, SKIP),
        ],
        &["CHAT-003"],
    );
    green(
        &repo,
        "send",
        &[("apps/app/smoke/ping.spec.ts", SMOKE_TEST)],
    );
    let out = tempfile::tempdir().unwrap();
    let log = out.path().join("calls.log");
    let (code, report) = gate(&repo, &log, &[]);

    assert_eq!(
        failures(&report),
        ["unverifiable CHAT-003 sends from smoke (needs staging)"],
        "{report:#}"
    );
    assert_eq!(code, Some(1), "{report:#}");
    let runs = runs(&repo, &log);
    assert!(files_on_base(&runs).is_empty(), "{runs:#?}");
}

#[test]
fn gate_293_two_cargo_suites_each_keep_their_policy() {
    let repo = Repo::with_lib("pub fn answer() -> i32 { 1 }\n");
    repo.write(
        "specjutsu.toml",
        &format!(
            "schema = 1\nspec_root = \"openspec\"\n\n[[package]]\npath = \".\"\n\
             sources = [\"src/**\"]\n\n[[package.suite]]\nrunner = \"cargo\"\n\
             tests = [\"tests/unit*.rs\"]\n\n[[package.suite]]\nrunner = \"cargo\"\n\
             tests = [\"tests/live*.rs\"]\n{SKIP}"
        ),
    );
    repo.commit("config");
    repo.branch("feature");
    repo.add_change("answers", &[("MATH-001", "Unit"), ("MATH-002", "Live")]);
    repo.write(
        "tests/unit.rs",
        "#[test]\nfn math_001_answers_two() {\n    assert_eq!(demo::answer(), 2);\n}\n",
    );
    repo.write(
        "tests/live.rs",
        "#[test]\nfn math_002_answers_live() {\n    assert_eq!(demo::answer(), 2);\n}\n",
    );
    repo.write("src/lib.rs", "pub fn answer() -> i32 { 2 }\n");
    repo.commit("answer");
    let out = tempfile::tempdir().unwrap();
    let (code, report) = gate(&repo, &out.path().join("calls.log"), &[]);

    assert_eq!(
        failures(&report),
        ["unverifiable MATH-002 math_002_answers_live (needs staging)"],
        "{report:#}"
    );
    assert_eq!(code, Some(1), "{report:#}");
    assert_eq!(proven(&report), [("MATH-001", "red:assert")], "{report:#}");
}

/// A smoke test committed as `test(CHAT-003): red`, then edited, without weakening it, in the
/// commit that makes it pass, so the gate has a test commit to replay.
#[cfg(unix)]
fn edited_after_red(smoke: &str) -> Repo {
    let repo = app(
        &[suite("e2e", E2E, ""), suite("smoke", SMOKE, smoke)],
        &["CHAT-003"],
    );
    repo.write("apps/app/smoke/ping.spec.ts", SMOKE_TEST);
    repo.commit("test(CHAT-003): red");
    let edited = SMOKE_TEST.replace(" })\n", "; expect(send()).toBeTruthy() })\n");
    assert_ne!(edited, SMOKE_TEST);
    green(
        &repo,
        "feat(CHAT-003): green",
        &[("apps/app/smoke/ping.spec.ts", &edited)],
    );
    repo
}

#[cfg(unix)]
#[test]
fn gate_294_a_skipped_second_suites_test_is_not_replayed() {
    let repo = edited_after_red(SKIP);
    let out = tempfile::tempdir().unwrap();
    let log = out.path().join("calls.log");
    let (code, report) = gate(&repo, &log, &["--allow-unverifiable"]);

    // The head run is the only one: no base run, and no replay.
    assert_eq!(
        runs(&repo, &log),
        [run("smoke", "none", "fixed", true, "smoke/ping.spec.ts")],
        "{report:#}"
    );
    assert_eq!(code, Some(0), "{report:#}");
}

#[cfg(unix)]
#[test]
fn gate_297_a_replayed_test_runs_with_its_own_suites_command() {
    let repo = edited_after_red("");
    let out = tempfile::tempdir().unwrap();
    let log = out.path().join("calls.log");
    let (code, report) = gate(&repo, &log, &[]);

    // Head, red-on-base, then the replay: head's code outside the checkout.
    assert_eq!(
        runs(&repo, &log),
        [
            run("smoke", "none", "fixed", true, "smoke/ping.spec.ts"),
            run("smoke", "none", "buggy", false, "smoke/ping.spec.ts"),
            run("smoke", "none", "fixed", false, "smoke/ping.spec.ts"),
        ],
        "{report:#}"
    );
    assert_eq!(code, Some(0), "{report:#}");
}

#[cfg(unix)]
#[test]
fn gate_295_a_second_suite_can_accept() {
    let repo = e2e_and_smoke(SKIP, ACCEPTING);
    let out = tempfile::tempdir().unwrap();
    let (code, report) = gate(&repo, &out.path().join("calls.log"), &[]);

    assert_eq!(
        failures(&report),
        ["unverifiable CHAT-002 shows a sent message (needs staging)"],
        "{report:#}"
    );
    let smoke = serde_json::json!("unverifiable CHAT-003 sends from smoke (needs staging)");
    assert!(
        report["warnings"].as_array().unwrap().contains(&smoke),
        "{report:#}"
    );
    assert_eq!(code, Some(1), "{report:#}");
}

#[cfg(unix)]
#[test]
fn gate_296_moving_test_files_into_an_accepting_suite_is_new() {
    let wide = suite("e2e", "apps/app/**/*.spec.ts", ACCEPTING);
    // The second suite lacks the setting whether it runs on base or skips it.
    for second in ["", SKIP] {
        let repo = app(
            &[wide.clone(), suite("smoke", SMOKE, second)],
            &["CHAT-003"],
        );
        repo.write("specjutsu.toml", &config(std::slice::from_ref(&wide)));
        green(
            &repo,
            "send",
            &[("apps/app/smoke/ping.spec.ts", SMOKE_TEST)],
        );
        let out = tempfile::tempdir().unwrap();
        let (code, report) = gate(&repo, &out.path().join("calls.log"), &[]);

        assert!(
            failures(&report).contains(&ADDED_LINE),
            "second suite {second:?}: {report:#}"
        );
        assert_eq!(code, Some(1), "second suite {second:?}: {report:#}");
    }
}

#[cfg(unix)]
#[test]
fn gate_298_turning_the_setting_on_for_another_suite_is_new() {
    let first = suite("e2e", E2E, ACCEPTING);
    let repo = app(&[first.clone(), suite("smoke", SMOKE, SKIP)], &["CHAT-002"]);
    repo.write(
        "specjutsu.toml",
        &config(&[first, suite("smoke", SMOKE, ACCEPTING)]),
    );
    green(&repo, "send", &[("apps/app/e2e/chat.spec.ts", E2E_TEST)]);
    let out = tempfile::tempdir().unwrap();
    let (code, report) = gate(&repo, &out.path().join("calls.log"), &[]);

    let failures = failures(&report);
    assert!(failures.contains(&ADDED_LINE), "{report:#}");
    assert!(
        failures.contains(&"unverifiable CHAT-002 shows a sent message (needs staging)"),
        "{report:#}"
    );
    assert_eq!(code, Some(1), "{report:#}");
}

const PW_CONFIG: &str = "apps/app/playwright.config.ts";
const CHAT_SPEC: &str = "apps/app/smoke/chat.spec.ts";
const CHAT_TEST: &str =
    "// spec: CHAT-002\ntest(\"sends a message\", async () => { expect(send()).toBe('sent') })\n";
const CHAT_LINE: &str = "unverifiable CHAT-002 sends a message (needs staging)";

/// A `playwright` suite with no `tests`, run by the fake with `tag`, plus the lines of `extra`.
fn bare_suite(tag: &str, extra: &str) -> String {
    format!(
        "\n[[package.suite]]\nrunner = \"playwright\"\ncommand = \"sh ../../tools/pw.sh {tag}\"\n{extra}"
    )
}

/// A `playwright.config.ts` with `testDir`.
fn test_dir(dir: &str) -> String {
    format!("export default {{ testDir: \"{dir}\" }}\n")
}

/// `sj gate`'s exit code and report, with a log nothing reads.
fn report_of(repo: &Repo) -> (Option<i32>, serde_json::Value) {
    let out = tempfile::tempdir().unwrap();
    gate(repo, &out.path().join("calls.log"), &[])
}

/// The gate failed with `allow-unverifiable-added apps/app:playwright`.
fn assert_added(repo: &Repo) -> serde_json::Value {
    let (code, report) = report_of(repo);
    assert!(failures(&report).contains(&ADDED_LINE), "{report:#}");
    assert_eq!(code, Some(1), "{report:#}");
    report
}

/// The gate passed with no `allow-unverifiable-added` line, and CHAT-002's `unverifiable` line
/// is a warning.
fn assert_kept(repo: &Repo) {
    let (code, report) = report_of(repo);
    assert_eq!(code, Some(0), "{report:#}");
    assert!(failures(&report).is_empty(), "{report:#}");
    assert!(
        !report.to_string().contains("allow-unverifiable-added"),
        "{report:#}"
    );
    let line = serde_json::json!(CHAT_LINE);
    assert!(
        report["warnings"].as_array().unwrap().contains(&line),
        "{report:#}"
    );
}

#[cfg(unix)]
#[test]
fn gate_299_a_new_test_dir_is_a_new_test_glob() {
    let accepting = bare_suite("e2e", ACCEPTING);
    let base = |repo: &Repo| repo.write(PW_CONFIG, &test_dir("./e2e"));

    let repo = app_on(std::slice::from_ref(&accepting), &["CHAT-002"], base);
    repo.write(PW_CONFIG, &test_dir("./smoke"));
    green(&repo, "send", &[(CHAT_SPEC, CHAT_TEST)]);
    let report = assert_added(&repo);
    assert!(failures(&report).contains(&CHAT_LINE), "{report:#}");

    // The change only sets `testDir`.
    let repo = app_on(&[accepting], &[], base);
    repo.write(PW_CONFIG, &test_dir("./smoke"));
    repo.commit("testDir");
    assert_added(&repo);
}

#[cfg(unix)]
#[test]
fn gate_300_the_merge_base_places_files_by_its_own_test_dir() {
    let wide = suite("e2e", "apps/app/**/*.spec.ts", ACCEPTING);
    let repo = app_on(&[wide.clone(), bare_suite("smoke", "")], &[], |repo| {
        repo.write(PW_CONFIG, &test_dir("./smoke"));
        repo.write(
            CHAT_SPEC,
            "test(\"sends a message\", async () => { expect(send()).toBe('sent') })\n",
        );
    });
    repo.write("specjutsu.toml", &config(&[wide]));
    repo.write(PW_CONFIG, &test_dir("./e2e"));
    repo.commit("one suite");

    assert_added(&repo);
}

#[cfg(unix)]
#[test]
fn gate_301_an_unchanged_test_dir_keeps_the_setting() {
    let repo = app_on(&[bare_suite("e2e", ACCEPTING)], &["CHAT-002"], |repo| {
        repo.write(PW_CONFIG, &test_dir("./smoke"))
    });
    repo.write(
        PW_CONFIG,
        "export default { testDir: \"./smoke\", timeout: 30000 }\n",
    );
    green(&repo, "send", &[(CHAT_SPEC, CHAT_TEST)]);

    assert_kept(&repo);
}

#[cfg(unix)]
#[test]
fn gate_302_writing_out_the_default_glob_is_new() {
    let repo = app_on(&[bare_suite("e2e", ACCEPTING)], &[], |repo| {
        repo.write(PW_CONFIG, "export default {}\n")
    });
    let written = suite("e2e", "apps/app/e2e/**/*.spec.ts", ACCEPTING);
    repo.write("specjutsu.toml", &config(&[written]));
    repo.commit("tests");

    assert_added(&repo);
}

#[cfg(unix)]
#[test]
fn gate_303_a_linked_playwright_config_is_followed_at_the_merge_base() {
    let accepting = bare_suite("e2e", ACCEPTING);
    let base = |repo: &Repo| {
        repo.write("playwright.shared.ts", &test_dir("./smoke"));
        std::os::unix::fs::symlink("../../playwright.shared.ts", repo.path().join(PW_CONFIG))
            .unwrap();
    };

    let repo = app_on(std::slice::from_ref(&accepting), &[], base);
    // Removed first: writing through the link would change its target.
    std::fs::remove_file(repo.path().join(PW_CONFIG)).unwrap();
    repo.write(PW_CONFIG, &test_dir("./e2e"));
    repo.commit("own config");
    assert_added(&repo);

    let repo = app_on(&[accepting], &["CHAT-002"], base);
    green(&repo, "send", &[(CHAT_SPEC, CHAT_TEST)]);
    assert_kept(&repo);
}
