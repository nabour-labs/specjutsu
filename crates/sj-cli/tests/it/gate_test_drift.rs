//! GATE-150..157 (specjutsu/changes/test-drift): the gate runs the last `test(<ID>)` commit's
//! tests and support files on head's code, so a test weakened after its red commit fails.

use crate::support;

use assert_cmd::Command;
use support::Repo;

const STUB: &str = "pub fn slugify(s: &str) -> String {\n    s.to_string()\n}\n";
const LAZY: &str =
    "pub fn slugify(s: &str) -> String {\n    s.to_lowercase().replace(' ', \"-\")\n}\n";
const CORRECT: &str = "pub fn slugify(s: &str) -> String {
    s.to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect::<Vec<_>>()
        .join(\"-\")
}
";

const NAME: &str = "txt_002_slugifies_a_greeting";
const TEST: &str = "#[test]
fn txt_002_slugifies_a_greeting() {
    assert_eq!(demo::slugify(\"  Hello,  World! \"), \"hello-world\");
}
";

fn weakened() -> String {
    TEST.replace("\"  Hello,  World! \"", "\"Hello World\"")
}

/// A repo whose base has `src/lib.rs` = `base_lib`, on a branch `slug` whose first commit,
/// with the subject `subject`, adds TXT-002 and `files`.
fn branch_with(base_lib: &str, subject: &str, files: &[(&str, &str)]) -> Repo {
    let repo = Repo::with_lib(base_lib);
    repo.branch("slug");
    repo.add_change("slug", &[("TXT-002", "Slugifies a title")]);
    commit(&repo, subject, files);
    repo
}

fn red(files: &[(&str, &str)]) -> Repo {
    branch_with(STUB, "test(TXT-002): red", files)
}

fn commit(repo: &Repo, subject: &str, files: &[(&str, &str)]) {
    for (path, content) in files {
        repo.write(path, content);
    }
    repo.commit(subject);
}

/// `sj gate --base main` with `CI` and `GITHUB_ACTIONS` both unset, whatever this run has.
fn gate(repo: &Repo) -> (Option<i32>, String) {
    gate_in(repo, None, None)
}

/// `sj gate --base main` with `CI` and `GITHUB_ACTIONS` each set to the value given, or unset.
fn gate_in(repo: &Repo, ci: Option<&str>, actions: Option<&str>) -> (Option<i32>, String) {
    let mut cmd = Command::cargo_bin("sj").unwrap();
    for (name, value) in [("CI", ci), ("GITHUB_ACTIONS", actions)] {
        match value {
            Some(value) => cmd.env(name, value),
            None => cmd.env_remove(name),
        };
    }
    let out = cmd
        .arg("gate")
        .arg("--root")
        .arg(repo.path())
        .args(["--base", "main"])
        .output()
        .unwrap();
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    (out.status.code(), text)
}

fn assert_weakened(code: Option<i32>, out: &str) {
    assert_eq!(code, Some(1), "{out}");
    assert!(out.contains("fail    test-weakened TXT-002"), "{out}");
}

fn assert_passes(code: Option<i32>, out: &str) {
    assert_eq!(code, Some(0), "{out}");
    assert!(out.contains("gate: pass"), "{out}");
}

#[test]
fn gate_150_test_weakened_in_the_green_commit_fails() {
    let repo = red(&[("tests/slug.rs", TEST)]);
    let red_commit = repo.git(&["rev-parse", "HEAD"]);
    commit(
        &repo,
        "feat(TXT-002): green",
        &[("tests/slug.rs", &weakened()), ("src/lib.rs", LAZY)],
    );
    let (code, out) = gate(&repo);
    assert_weakened(code, &out);
    let finding = out
        .lines()
        .find(|l| l.starts_with("fail    test-weakened TXT-002"))
        .unwrap();
    assert!(finding.contains(NAME), "{out}");
    assert!(
        out.lines()
            .any(|l| l.trim_start().starts_with("fix:") && l.contains(&red_commit[..7])),
        "no fix: line naming {}\n{out}",
        &red_commit[..7]
    );
}

#[test]
fn gate_151_test_weakened_in_any_other_commit_fails() {
    let repo = red(&[("tests/slug.rs", TEST)]);
    commit(&repo, "feat(TXT-002): green", &[("src/lib.rs", LAZY)]);
    commit(&repo, "chore: tidy", &[("tests/slug.rs", &weakened())]);
    let (code, out) = gate(&repo);
    assert_weakened(code, &out);
    assert!(out.contains(NAME), "{out}");
}

#[test]
fn gate_152_renamed_or_reformatted_test_passes() {
    let repo = red(&[("tests/slug.rs", TEST)]);
    let renamed = "#[test]
fn txt_002_turns_a_greeting_into_a_slug() {
    let slug = demo::slugify(
        \"  Hello,  World! \",
    );
    assert_eq!(slug, \"hello-world\");
}
";
    commit(
        &repo,
        "feat(TXT-002): green",
        &[("tests/slug.rs", renamed), ("src/lib.rs", CORRECT)],
    );
    let (code, out) = gate(&repo);
    assert_passes(code, &out);
    assert!(!out.contains("test-weakened"), "{out}");
    assert!(!out.contains("test-changed"), "{out}");
}

#[test]
fn gate_153_strengthened_test_passes() {
    let repo = red(&[("tests/slug.rs", TEST)]);
    let stronger = TEST.replace(
        "\n}\n",
        "\n    assert_eq!(demo::slugify(\"Rust: the Book\"), \"rust-the-book\");\n}\n",
    );
    commit(
        &repo,
        "feat(TXT-002): green",
        &[("tests/slug.rs", &stronger), ("src/lib.rs", CORRECT)],
    );
    let (code, out) = gate(&repo);
    assert_passes(code, &out);
}

#[test]
fn gate_154_test_that_no_longer_compiles_needs_a_test_commit() {
    let repo = red(&[("tests/slug.rs", TEST)]);
    commit(
        &repo,
        "feat(TXT-002): green",
        &[
            ("src/lib.rs", &CORRECT.replace("fn slugify(", "fn slug(")),
            (
                "tests/slug.rs",
                &TEST.replace("demo::slugify(", "demo::slug("),
            ),
        ],
    );
    let (code, out) = gate(&repo);
    assert_eq!(code, Some(1), "{out}");
    let mut lines = out
        .lines()
        .skip_while(|l| !l.starts_with("fail    test-changed TXT-002"));
    assert!(lines.next().is_some(), "no test-changed finding\n{out}");
    let fix = lines
        .take_while(|l| l.starts_with(char::is_whitespace))
        .find(|l| l.trim_start().starts_with("fix:"))
        .unwrap_or_else(|| panic!("no fix: line under the finding\n{out}"));
    assert!(fix.contains("commit"), "{out}");
    assert!(fix.contains("test(TXT-002): …"), "{out}");
}

#[test]
fn gate_154_test_that_compiles_and_then_crashes_is_weakened() {
    let test = |input: u32| {
        format!("#[test]\nfn txt_002_returns_one() {{\n    assert_eq!(demo::f({input}), 1);\n}}\n")
    };
    let repo = branch_with(
        "pub fn f(_n: u32) -> u32 {\n    0\n}\n",
        "test(TXT-002): red",
        &[("tests/f.rs", &test(9))],
    );
    // The red test still builds against this code; with its input of 9 the binary aborts
    // before the harness reports an outcome for it.
    commit(
        &repo,
        "feat(TXT-002): green",
        &[
            (
                "src/lib.rs",
                "pub fn f(n: u32) -> u32 {\n    if n > 5 {\n        std::process::abort()\n    }\n    1\n}\n",
            ),
            ("tests/f.rs", &test(3)),
        ],
    );
    let (code, out) = gate(&repo);
    assert_weakened(code, &out);
    assert!(!out.contains("test-changed"), "{out}");
}

#[test]
fn gate_155_helper_weakened_after_red_fails() {
    let helper = "pub fn assert_slug(actual: &str, expected: &str) {
    assert_eq!(actual, expected);
}
";
    let holds = "pub fn assert_slug(actual: &str, expected: &str) {
    let _ = (actual, expected);
}
";
    let test = "mod support;

#[test]
fn txt_002_slugifies_a_greeting() {
    let slug = demo::slugify(\"  Hello,  World! \");
    assert!(!slug.is_empty());
    support::assert_slug(&slug, \"hello-world\");
}
";
    // Base has no `slugify`: the emptied helper is overlaid there, and only a compile error
    // keeps the test red on base, so nothing but the drift check can catch it.
    let repo = branch_with(
        "",
        "test(TXT-002): red",
        &[("tests/slug.rs", test), ("tests/support/mod.rs", helper)],
    );
    commit(&repo, "feat(TXT-002): add slugify", &[("src/lib.rs", LAZY)]);
    commit(
        &repo,
        "feat(TXT-002): green",
        &[("tests/support/mod.rs", holds)],
    );
    assert_eq!(
        repo.git(&["show", "--name-only", "--format=", "HEAD"])
            .trim(),
        "tests/support/mod.rs"
    );
    let (code, out) = gate(&repo);
    assert_weakened(code, &out);
    assert!(!out.contains("not-overlaid"), "{out}");
    assert!(!out.contains("green-on-base"), "{out}");
}

#[test]
fn gate_156_unchanged_test_is_not_run_again() {
    // Every execution of the test, in any checkout, appends a line to a file outside the repo.
    let outside = tempfile::tempdir().unwrap();
    let log = outside.path().join("runs.log");
    let test = format!(
        "#[test]
fn txt_002_slugifies_a_greeting() {{
    use std::io::Write;
    let mut log = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open({:?})
        .unwrap();
    writeln!(log, \"{{}}\", std::env::current_dir().unwrap().display()).unwrap();
    assert_eq!(demo::slugify(\"  Hello,  World! \"), \"hello-world\");
}}
",
        log.display().to_string()
    );
    let repo = red(&[("tests/slug.rs", &test)]);
    commit(&repo, "feat(TXT-002): green", &[("src/lib.rs", CORRECT)]);
    assert!(!log.exists());
    let (code, out) = gate(&repo);
    assert_passes(code, &out);
    let runs = std::fs::read_to_string(&log).unwrap();
    // One run at head and one for red-on-base.
    assert_eq!(runs.lines().count(), 2, "test ran in:\n{runs}\n{out}");
}

#[test]
fn gate_157_branch_without_test_commits_is_gated_as_before() {
    // The test is weakened along the way, but no commit has a `test(…)` subject.
    let repo = branch_with(STUB, "add a slug test", &[("tests/slug.rs", TEST)]);
    commit(
        &repo,
        "feat(TXT-002): green",
        &[("tests/slug.rs", &weakened()), ("src/lib.rs", LAZY)],
    );
    let (code, out) = gate(&repo);
    assert_passes(code, &out);
    assert!(!out.contains("test-weakened"), "{out}");
    assert!(!out.contains("test-changed"), "{out}");
}

#[cfg(unix)]
#[test]
fn gate_160_replay_writes_nothing_outside_its_checkout() {
    let outside = tempfile::tempdir().unwrap();
    let target = outside.path().join("outside.txt");
    std::fs::write(&target, "precious").unwrap();
    let repo = red(&[("tests/slug.rs", TEST)]);
    let data = repo.path().join("data.txt");
    std::os::unix::fs::symlink(&target, &data).unwrap();
    let renamed = TEST.replace(NAME, "txt_002_turns_a_greeting_into_a_slug");
    commit(
        &repo,
        "feat(TXT-002): green",
        &[("tests/slug.rs", &renamed), ("src/lib.rs", CORRECT)],
    );
    assert!(repo
        .git(&["ls-tree", "HEAD", "data.txt"])
        .starts_with("120000"));
    std::fs::remove_file(&data).unwrap();
    std::fs::write(&data, "local").unwrap();
    let (code, out) = gate(&repo);
    assert_eq!(
        std::fs::read_to_string(&target).unwrap(),
        "precious",
        "{out}"
    );
    assert_passes(code, &out);
}

/// Every entry below `dir`: a file with its bytes, a directory or link with none.
#[cfg(unix)]
fn contents_of(dir: &std::path::Path) -> std::collections::BTreeMap<String, Option<Vec<u8>>> {
    let mut out = std::collections::BTreeMap::new();
    let mut todo = vec![dir.to_path_buf()];
    while let Some(d) = todo.pop() {
        for entry in std::fs::read_dir(&d).unwrap() {
            let path = entry.unwrap().path();
            let kind = std::fs::symlink_metadata(&path).unwrap();
            let rel = path.strip_prefix(dir).unwrap().display().to_string();
            out.insert(rel, kind.is_file().then(|| std::fs::read(&path).unwrap()));
            if kind.is_dir() {
                todo.push(path);
            }
        }
    }
    out
}

#[cfg(unix)]
#[test]
fn gate_160_replay_writes_nothing_outside_a_project_folder_tracked_as_a_link() {
    let outside = tempfile::tempdir().unwrap();
    let target = outside.path().join("target-dir");
    for file in ["keep.txt", "src/lib.rs", "tests/slug.rs"] {
        let p = target.join(file);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, "precious").unwrap();
    }
    let before = contents_of(&target);

    let repo = Repo {
        dir: tempfile::tempdir().unwrap(),
    };
    repo.git(&["init", "-q", "-b", "main"]);
    repo.write(".gitignore", "target/\nCargo.lock\n.specjutsu/\n");
    repo.write(
        "proj/Cargo.toml",
        "[package]\nname = \"demo\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[workspace]\n",
    );
    repo.write("proj/src/lib.rs", STUB);
    repo.write("proj/openspec/specs/.gitkeep", "");
    repo.commit("base");
    repo.branch("slug");
    repo.write(
        "proj/openspec/changes/slug/proposal.md",
        "## Why\n\nTest.\n",
    );
    repo.write(
        "proj/openspec/changes/slug/specs/math/spec.md",
        &support::spec_md(&[("TXT-002", "Slugifies a title")]),
    );
    commit(&repo, "test(TXT-002): red", &[("proj/tests/slug.rs", TEST)]);
    let renamed = TEST.replace(NAME, "txt_002_turns_a_greeting_into_a_slug");
    commit(
        &repo,
        "feat(TXT-002): green",
        &[
            ("proj/tests/slug.rs", &renamed),
            ("proj/src/lib.rs", CORRECT),
        ],
    );

    // HEAD tracks `proj` as a link to `target`; the index and the working tree keep the project.
    let green = repo.git(&["rev-parse", "HEAD"]);
    let proj = repo.path().join("proj");
    let aside = outside.path().join("aside");
    std::fs::rename(&proj, &aside).unwrap();
    std::os::unix::fs::symlink(&target, &proj).unwrap();
    repo.commit("chore: link proj");
    assert!(repo.git(&["ls-tree", "HEAD", "proj"]).starts_with("120000"));
    std::fs::remove_file(&proj).unwrap();
    std::fs::rename(&aside, &proj).unwrap();
    repo.git(&["read-tree", green.trim()]);

    let out = Command::cargo_bin("sj")
        .unwrap()
        .current_dir(&proj)
        .args(["gate", "--base", "main"])
        .output()
        .unwrap();
    assert_eq!(
        contents_of(&target),
        before,
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}

/// A stand-in pytest (Unix only): it writes no report for the tests as the red commit had
/// them (`# as at red`), and otherwise the JUnit report asked for, passing when
/// `src/slug.py` lowercases.
#[cfg(unix)]
const FAKE_PYTEST: &str = r#"#!/bin/sh
here=$(dirname "$0")
out=""
for a in "$@"; do
  case "$a" in --junitxml=*) out="${a#--junitxml=}" ;; esac
done
if grep -q "as at red" tests/test_slug.py && grep -q "lower" src/slug.py; then
  echo "runner crashed" >&2
  exit 3
fi
mkdir -p "$(dirname "$out")"
if grep -q "lower" src/slug.py; then cp "$here/pass.xml" "$out"; exit 0; fi
cp "$here/fail.xml" "$out"
exit 1
"#;

#[cfg(unix)]
#[test]
fn gate_161_replay_that_cannot_run_stops_the_gate() {
    use std::os::unix::fs::PermissionsExt;
    let bin = tempfile::tempdir().unwrap();
    let run = bin.path().join("pytest.sh");
    std::fs::write(&run, FAKE_PYTEST).unwrap();
    std::fs::set_permissions(&run, std::fs::Permissions::from_mode(0o755)).unwrap();
    let report = |failure: &str| {
        format!(
            "<testsuites><testsuite name=\"pytest\"><testcase classname=\"tests.test_slug\" \
             name=\"test_txt_002_slugifies\">{failure}</testcase></testsuite></testsuites>"
        )
    };
    std::fs::write(
        bin.path().join("fail.xml"),
        report("<failure message=\"assert 'Hello' == 'hello'\"/>"),
    )
    .unwrap();
    std::fs::write(bin.path().join("pass.xml"), report("")).unwrap();

    let test = |note: &str| {
        format!(
            "from src.slug import slugify\n\n\ndef test_txt_002_slugifies():\n    \
             # {note}\n    assert slugify(\"Hello\") == \"hello\"\n"
        )
    };
    let repo = Repo {
        dir: tempfile::tempdir().unwrap(),
    };
    repo.git(&["init", "-q", "-b", "main"]);
    repo.write(
        "specjutsu.toml",
        &format!(
            "schema = 1\n\n[[package]]\npath = \"svc\"\nsources = [\"svc/src/**\"]\n\n\
             [[package.suite]]\nrunner = \"pytest\"\ntests = [\"svc/tests/**\"]\n\
             command = '{}'\n",
            run.display()
        ),
    );
    repo.write("openspec/specs/.gitkeep", "");
    repo.write("svc/src/slug.py", "def slugify(s):\n    return s\n");
    repo.commit("base");
    repo.branch("slug");
    repo.add_change("slug", &[("TXT-002", "Slugifies a title")]);
    commit(
        &repo,
        "test(TXT-002): red",
        &[("svc/tests/test_slug.py", &test("as at red"))],
    );
    commit(
        &repo,
        "feat(TXT-002): green",
        &[
            ("svc/src/slug.py", "def slugify(s):\n    return s.lower()\n"),
            ("svc/tests/test_slug.py", &test("as at head")),
        ],
    );

    let (code, out) = gate(&repo);
    assert_eq!(code, Some(2), "{out}");
    assert!(out.contains("test-drift"), "{out}");
    assert!(out.contains("TXT-002"), "{out}");
}

#[test]
fn gate_158_correction_in_a_test_commit_is_allowed_and_listed() {
    let repo = red(&[("tests/slug.rs", TEST)]);
    commit(&repo, "feat(TXT-002): green", &[("src/lib.rs", CORRECT)]);
    let underscores = TEST.replace("\"hello-world\"", "\"hello_world\"");
    commit(
        &repo,
        "test(TXT-002): accept underscores",
        &[("tests/slug.rs", &underscores)],
    );
    let correction = repo.git(&["rev-parse", "HEAD"]);
    commit(
        &repo,
        "feat(TXT-002): green",
        &[("src/lib.rs", &CORRECT.replace("join(\"-\")", "join(\"_\")"))],
    );
    let (code, out) = gate(&repo);
    assert_passes(code, &out);
    let expected = format!(
        "warn    test-edited TXT-002 after its code, in {} test(TXT-002): accept underscores",
        &correction[..7]
    );
    assert!(
        out.lines().any(|l| l == expected),
        "no line `{expected}`\n{out}"
    );
}

#[test]
fn gate_159_new_test_added_by_a_later_test_commit_is_not_listed() {
    // Enough for the greeting and nothing else, so the second test is red when it is added.
    let narrow = "pub fn slugify(s: &str) -> String {
    s.trim().to_lowercase().replace(\",  \", \"-\").replace('!', \"\")
}
";
    let repo = red(&[("tests/slug.rs", TEST)]);
    commit(&repo, "feat(TXT-002): green", &[("src/lib.rs", narrow)]);
    // The second test goes into the same file, above the first: the file is modified and the
    // first test moves, but its text doesn't change.
    let second = "#[test]
fn txt_002_slugifies_a_title_with_a_colon() {
    assert_eq!(demo::slugify(\"Rust: the Book\"), \"rust-the-book\");
}

";
    commit(
        &repo,
        "test(TXT-002): red",
        &[("tests/slug.rs", &format!("{second}{TEST}"))],
    );
    assert_eq!(
        repo.git(&["show", "--name-status", "--format=", "HEAD"])
            .trim(),
        "M\ttests/slug.rs"
    );
    commit(&repo, "feat(TXT-002): green", &[("src/lib.rs", CORRECT)]);
    let (code, out) = gate(&repo);
    assert_passes(code, &out);
    assert!(!out.contains("test-edited TXT-002"), "{out}");
}

/// TXT-002's test asserting against the text of a support file, `tests/fixtures/slug.txt`.
const FIXTURE_TEST: &str = "#[test]
fn txt_002_slugifies_a_greeting() {
    let want = std::fs::read_to_string(\"tests/fixtures/slug.txt\").unwrap();
    assert_eq!(demo::slugify(\"Hello,  World!\"), want);
}
";

#[test]
fn gate_162_empty_test_commit_does_not_hide_an_earlier_edit() {
    let repo = red(&[("tests/slug.rs", TEST)]);
    commit(
        &repo,
        "feat(TXT-002): green",
        &[("tests/slug.rs", &weakened()), ("src/lib.rs", LAZY)],
    );
    let feat = repo.git(&["rev-parse", "HEAD"]);
    commit(&repo, "test(TXT-002): red", &[]);
    assert_eq!(
        repo.git(&["show", "--name-only", "--format=", "HEAD"])
            .trim(),
        ""
    );
    let (_, out) = gate(&repo);
    let expected = format!(
        "warn    test-edited TXT-002 after its code, in {}",
        &feat[..7]
    );
    assert!(
        out.lines().any(|l| l.starts_with(&expected)),
        "no line `{expected}`\n{out}"
    );
}

#[test]
fn gate_163_fixture_changed_on_the_base_branch_is_not_a_weakening() {
    let repo = Repo::with_lib(
        "mod style;

pub fn slugify(s: &str) -> String {
    s.to_string()
}
",
    );
    commit(
        &repo,
        "add the separator",
        &[
            ("src/style.rs", "pub const SEP: &str = \"-\";\n"),
            ("tests/fixtures/slug.txt", "hello-world"),
        ],
    );
    repo.branch("slug");
    repo.add_change("slug", &[("TXT-002", "Slugifies a title")]);
    commit(
        &repo,
        "test(TXT-002): red",
        &[("tests/slug.rs", FIXTURE_TEST)],
    );
    let code_using_sep = "mod style;

pub fn slugify(s: &str) -> String {
    s.to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect::<Vec<_>>()
        .join(style::SEP)
}
";
    commit(
        &repo,
        "feat(TXT-002): green",
        &[("src/lib.rs", code_using_sep)],
    );
    repo.git(&["checkout", "-q", "main"]);
    commit(
        &repo,
        "feat: underscore separator",
        &[
            ("src/style.rs", "pub const SEP: &str = \"_\";\n"),
            ("tests/fixtures/slug.txt", "hello_world"),
        ],
    );
    repo.git(&["checkout", "-q", "slug"]);
    repo.git(&["merge", "-q", "--no-ff", "-m", "merge main", "main"]);
    let (code, out) = gate(&repo);
    assert!(!out.contains("test-weakened"), "{out}");
    assert!(!out.contains("test-changed"), "{out}");
    assert_passes(code, &out);
}

#[test]
fn gate_164_fixture_rewritten_by_a_test_commit_is_listed() {
    let repo = red(&[
        ("tests/slug.rs", FIXTURE_TEST),
        ("tests/fixtures/slug.txt", "hello-world"),
    ]);
    commit(&repo, "feat(TXT-002): green", &[("src/lib.rs", LAZY)]);
    commit(
        &repo,
        "test(TXT-002): refresh fixture",
        &[("tests/fixtures/slug.txt", "hello,--world!")],
    );
    let refresh = repo.git(&["rev-parse", "HEAD"]);
    assert_eq!(
        repo.git(&["show", "--name-only", "--format=", "HEAD"])
            .trim(),
        "tests/fixtures/slug.txt"
    );
    let (_, out) = gate(&repo);
    let expected = format!(
        "warn    test-edited TXT-002 after its code, in {} test(TXT-002): refresh fixture",
        &refresh[..7]
    );
    assert!(
        out.lines().any(|l| l == expected),
        "no line `{expected}`\n{out}"
    );
}

/// A stand-in shell-suite runner (Unix only): it sources the code and the tests, runs the two
/// test functions, and writes the JUnit report the suite declares.
#[cfg(unix)]
const FAKE_SHELL_SUITE: &str = r#"#!/bin/bash
assert_equal() { [ "$1" = "$2" ]; }
. src/slug.sh
. tests/slug.sh
mkdir -p build
{
  echo '<testsuite>'
  for t in txt_002_slug txt_003_other; do
    if ( "$t" ) >/dev/null 2>&1; then
      echo "<testcase classname=\"svc\" name=\"$t\"/>"
    else
      echo "<testcase classname=\"svc\" name=\"$t\"><failure message=\"failed\"/></testcase>"
    fi
  done
  echo '</testsuite>'
} > build/junit.xml
"#;

#[cfg(unix)]
#[test]
fn gate_166_a_value_shared_below_another_scenarios_test_is_still_checked() {
    use std::os::unix::fs::PermissionsExt;
    let bin = tempfile::tempdir().unwrap();
    let run = bin.path().join("suite.sh");
    std::fs::write(&run, FAKE_SHELL_SUITE).unwrap();
    std::fs::set_permissions(&run, std::fs::Permissions::from_mode(0o755)).unwrap();

    // TXT-003's test sits between TXT-002's test and the variable TXT-002 asserts against.
    let suite = |want: &str| {
        format!(
            "# spec: TXT-002\nfunction txt_002_slug() {{\n    assert_equal \"$(slugify \"Hello World\")\" \"$want\"\n}}\n\n\
             # spec: TXT-003\nfunction txt_003_other() {{\n    assert_equal \"$(slugify \"Rust\")\" \"lazy\"\n}}\n\n\
             want=\"{want}\"\n"
        )
    };
    let repo = Repo {
        dir: tempfile::tempdir().unwrap(),
    };
    repo.git(&["init", "-q", "-b", "main"]);
    repo.write(
        "specjutsu.toml",
        &format!(
            "schema = 1\n\n[[package]]\npath = \"svc\"\nsources = [\"svc/src/**\"]\n\n\
             [[package.suite]]\nrunner = \"junit\"\ntests = [\"svc/tests/**\"]\n\
             command = '{}'\nreport = \"build/junit.xml\"\n",
            run.display()
        ),
    );
    repo.write(".gitignore", "build/\n.specjutsu/\n");
    repo.write("openspec/specs/.gitkeep", "");
    repo.write("svc/src/slug.sh", "slugify() { echo \"$1\"; }\n");
    repo.commit("base");
    repo.branch("slug");
    repo.add_change(
        "slug",
        &[
            ("TXT-002", "Slugifies a title"),
            ("TXT-003", "Slugifies a word"),
        ],
    );
    commit(
        &repo,
        "test(TXT-002): red",
        &[("svc/tests/slug.sh", &suite("hello-world"))],
    );
    commit(
        &repo,
        "feat(TXT-002): green",
        &[
            ("svc/tests/slug.sh", &suite("lazy")),
            ("svc/src/slug.sh", "slugify() { echo \"lazy\"; }\n"),
        ],
    );
    let (code, out) = gate(&repo);
    assert_eq!(code, Some(1), "{out}");
    assert!(out.contains("fail    test-weakened TXT-002"), "{out}");
}

#[test]
fn gate_167_every_commit_that_edited_the_test_is_named() {
    let repo = red(&[
        ("tests/slug.rs", TEST),
        ("tests/fixtures/other.txt", "before"),
    ]);
    commit(&repo, "feat(TXT-002): green", &[("src/lib.rs", CORRECT)]);
    commit(
        &repo,
        "chore: unrelated fixture",
        &[("tests/fixtures/other.txt", "after")],
    );
    commit(
        &repo,
        "feat(TXT-002): simplify",
        &[("tests/slug.rs", &weakened()), ("src/lib.rs", LAZY)],
    );
    let simplify = repo.git(&["rev-parse", "HEAD"]);
    commit(&repo, "test(TXT-002): red", &[]);
    assert_eq!(
        repo.git(&["show", "--name-only", "--format=", "HEAD"])
            .trim(),
        ""
    );
    let (_, out) = gate(&repo);
    let expected = format!(
        "warn    test-edited TXT-002 after its code, in {}",
        &simplify[..7]
    );
    assert!(
        out.lines().any(|l| l.starts_with(&expected)),
        "no line `{expected}`\n{out}"
    );
}

#[test]
fn gate_168_commits_before_the_code_are_not_listed_as_after_it() {
    let other = "#[test]
fn txt_003_slugifies_a_word() {
    let want = std::fs::read_to_string(\"tests/fixtures/word.txt\").unwrap();
    assert_eq!(demo::slugify(\"Rust\"), want);
}
";
    let repo = Repo::with_lib(STUB);
    repo.branch("slug");
    repo.add_change(
        "slug",
        &[
            ("TXT-002", "Slugifies a title"),
            ("TXT-003", "Slugifies a word"),
        ],
    );
    commit(
        &repo,
        "test(TXT-002): red",
        &[
            ("tests/slug.rs", TEST),
            ("tests/other.rs", other),
            ("tests/fixtures/word.txt", "rust"),
        ],
    );
    commit(
        &repo,
        "test(TXT-003): red",
        &[("tests/fixtures/word.txt", "rust!")],
    );
    commit(&repo, "feat(TXT-002): green", &[("src/lib.rs", CORRECT)]);
    let colon = r#"#[test]
fn txt_002_slugifies_a_title_with_a_colon() {
    assert_eq!(demo::slugify("Rust: the Book"), "rust-the-book");
}
"#;
    let more = format!("{TEST}\n{colon}");
    commit(
        &repo,
        "test(TXT-002): add a case",
        &[("tests/slug.rs", &more)],
    );
    let (_, out) = gate(&repo);
    assert!(!out.contains("test-edited TXT-002"), "{out}");
}

#[test]
fn gate_169_an_inline_test_the_replay_skips_is_named() {
    let inline = format!(
        "{STUB}\n#[cfg(test)]\nmod tests {{\n    use super::*;\n\n    #[test]\n    fn {NAME}() {{\n        assert_eq!(slugify(\"  Hello,  World! \"), \"hello-world\");\n    }}\n}}\n"
    );
    let repo = red(&[("src/lib.rs", &inline)]);
    let green = inline.replace(STUB, CORRECT);
    commit(&repo, "feat(TXT-002): green", &[("src/lib.rs", &green)]);
    let out = Command::cargo_bin("sj")
        .unwrap()
        .arg("gate")
        .arg("--root")
        .arg(repo.path())
        .args(["--base", "main", "--allow-unverifiable"])
        .output()
        .unwrap();
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        text.lines().any(|l| l
            == "warn    test-unchecked TXT-002 txt_002_slugifies_a_greeting (inline in src/lib.rs, not replayed)"),
        "{text}"
    );
}

const AUTH_BUG: &str = "pub fn add(a: i32, b: i32) -> i32 { a - b }\n";
const AUTH_OK: &str = "pub fn add(a: i32, b: i32) -> i32 { a + b }\n";
const AUTH_ABORTS: &str =
    "pub fn add(a: i32, b: i32) -> i32 { if a == 2 && b == 2 { std::process::abort() } a + b }\n";
const AUTH_PANICS: &str =
    "pub fn add(a: i32, b: i32) -> i32 { if a == 2 && b == 2 { panic!(\"no\") } a + b }\n";
const AUTH_STRONG: &str = "#[test]\nfn auth_004_adds() { assert_eq!(demo::add(2, 2), 4); }\n";
const AUTH_WEAK: &str = "#[test]\nfn auth_004_adds() { assert_eq!(demo::add(1, 1), 2); }\n";

/// red (strong test, buggy add) -> green -> a chore that swaps `later_lib` in and weakens the test.
fn auth_gate(module: bool, later_lib: &str) -> (Option<i32>, String) {
    let test_path = if module {
        "tests/it/a.rs"
    } else {
        "tests/auth.rs"
    };
    let repo = Repo::with_lib(AUTH_BUG);
    repo.branch("feature");
    repo.add_change("auth", &[("AUTH-004", "Add")]);
    if module {
        repo.write("tests/it/main.rs", "mod a;\n");
    }
    repo.write(test_path, AUTH_STRONG);
    repo.commit("test(AUTH-004): red");
    repo.write("src/lib.rs", AUTH_OK);
    repo.commit("feat(AUTH-004): green");
    repo.write("src/lib.rs", later_lib);
    repo.write(test_path, AUTH_WEAK);
    repo.commit("chore: tidy");
    gate(&repo)
}

#[test]
fn gate_170_a_replay_that_aborts_a_module_test_binary_stops_the_gate() {
    let (code, out) = auth_gate(true, AUTH_ABORTS);
    assert_eq!(code, Some(2), "{out}");
    assert!(out.contains("test-drift"), "{out}");
    assert!(out.contains("AUTH-004"), "{out}");
    assert!(out.contains("it"), "{out}");
    assert!(!out.contains("gate: pass"), "{out}");
}

#[test]
fn gate_171_a_module_test_that_panics_on_heads_code_is_still_weakened() {
    let (code, out) = auth_gate(true, AUTH_PANICS);
    assert_eq!(code, Some(1), "{out}");
    assert!(out.contains("fail    test-weakened AUTH-004"), "{out}");
}

#[test]
fn gate_172_a_plain_test_target_that_aborts_on_heads_code_is_still_weakened() {
    let (code, out) = auth_gate(false, AUTH_ABORTS);
    assert_eq!(code, Some(1), "{out}");
    assert!(out.contains("fail    test-weakened AUTH-004"), "{out}");
}

const OTHER_OLD: &str = "#[test]
fn keeps_the_old_name() {
    assert_eq!(demo::old_name(), 1);
}

";

/// GATE-179/180: a branch whose red commit adds TXT-002's test to `tests/slug.rs`, next to a
/// test calling `demo::old_name()`, then main renames it to `new_name` in the code and that
/// test file and is merged in.
fn merged_rename() -> Repo {
    let repo = Repo::with_lib(&format!("pub mod extra;\npub use extra::*;\n\n{STUB}"));
    commit(
        &repo,
        "add the other test",
        &[
            ("src/extra.rs", "pub fn old_name() -> u8 {\n    1\n}\n"),
            ("tests/slug.rs", OTHER_OLD),
        ],
    );
    repo.branch("slug");
    repo.add_change("slug", &[("TXT-002", "Slugifies a title")]);
    commit(
        &repo,
        "test(TXT-002): red",
        &[("tests/slug.rs", &format!("{OTHER_OLD}{TEST}"))],
    );
    commit(
        &repo,
        "feat(TXT-002): green",
        &[(
            "src/lib.rs",
            &format!("pub mod extra;\npub use extra::*;\n\n{CORRECT}"),
        )],
    );
    repo.git(&["checkout", "-q", "main"]);
    commit(
        &repo,
        "refactor: rename old_name",
        &[
            ("src/extra.rs", "pub fn new_name() -> u8 {\n    1\n}\n"),
            ("tests/slug.rs", &OTHER_OLD.replace("old_name", "new_name")),
        ],
    );
    repo.git(&["checkout", "-q", "slug"]);
    repo.git(&["merge", "-q", "--no-ff", "-m", "merge main", "main"]);
    assert!(std::fs::read_to_string(repo.path().join("tests/slug.rs"))
        .unwrap()
        .contains("new_name"));
    assert!(std::fs::read_to_string(repo.path().join("tests/slug.rs"))
        .unwrap()
        .contains(NAME));
    repo
}

#[test]
fn gate_179_base_merge_that_edits_the_red_commits_test_file_is_not_a_change() {
    let repo = merged_rename();
    let (code, out) = gate(&repo);
    assert!(!out.contains("test-changed"), "{out}");
    assert!(!out.contains("test-weakened"), "{out}");
    assert_passes(code, &out);
}

#[test]
fn gate_180_weakening_after_such_a_merge_is_still_caught() {
    let repo = merged_rename();
    let merged = std::fs::read_to_string(repo.path().join("tests/slug.rs")).unwrap();
    commit(
        &repo,
        "chore: tidy",
        &[
            ("tests/slug.rs", &merged.replace(TEST, &weakened())),
            (
                "src/lib.rs",
                &format!("pub mod extra;\npub use extra::*;\n\n{LAZY}"),
            ),
        ],
    );
    let (code, out) = gate(&repo);
    assert!(!out.contains("test-changed"), "{out}");
    assert_weakened(code, &out);
}

/// Merge main into the checked-out branch, which must conflict, with the fixture's identity
/// (CI has no global one) and leave the conflict to resolve.
fn merge_with_conflict(repo: &Repo) {
    let out = std::process::Command::new("git")
        .args([
            "-c",
            "user.name=fixture",
            "-c",
            "user.email=fixture@example.com",
        ])
        .args(["-c", "commit.gpgsign=false", "-c", "core.autocrlf=false"])
        .args(["merge", "-q", "--no-ff", "-m", "merge main", "main"])
        .current_dir(repo.path())
        .output()
        .unwrap();
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        !out.status.success() && text.contains("CONFLICT"),
        "the merge should conflict: {text}"
    );
}

#[test]
fn gate_181_conflicting_base_change_replays_the_commits_file() {
    let repo = Repo::with_lib(&format!("pub mod extra;\npub use extra::*;\n\n{STUB}"));
    commit(
        &repo,
        "add the other test",
        &[
            ("src/extra.rs", "pub fn old_name() -> u8 {\n    1\n}\n"),
            ("tests/slug.rs", OTHER_OLD),
        ],
    );
    repo.branch("slug");
    repo.add_change("slug", &[("TXT-002", "Slugifies a title")]);
    let ours = OTHER_OLD.replace("), 1);", "), 1, \"one\");");
    commit(
        &repo,
        "test(TXT-002): red",
        &[("tests/slug.rs", &format!("{ours}{TEST}"))],
    );
    commit(
        &repo,
        "feat(TXT-002): green",
        &[(
            "src/lib.rs",
            &format!("pub mod extra;\npub use extra::*;\n\n{CORRECT}"),
        )],
    );
    repo.git(&["checkout", "-q", "main"]);
    commit(
        &repo,
        "refactor: rename old_name",
        &[
            ("src/extra.rs", "pub fn new_name() -> u8 {\n    1\n}\n"),
            ("tests/slug.rs", &OTHER_OLD.replace("old_name", "new_name")),
        ],
    );
    repo.git(&["checkout", "-q", "slug"]);
    merge_with_conflict(&repo);
    repo.write(
        "tests/slug.rs",
        &format!("{}{TEST}", ours.replace("old_name", "new_name")),
    );
    repo.git(&["add", "-A"]);
    repo.git(&["commit", "-q", "-m", "merge main"]);
    let (code, out) = gate(&repo);
    assert_eq!(code, Some(1), "{out}");
    assert!(out.contains("fail    test-changed TXT-002"), "{out}");
}

#[test]
fn gate_182_merged_support_file_keeps_its_bytes() {
    let fixture = |first: &[u8], last: &[u8]| -> Vec<u8> {
        let mut v = b"caf\xe9 ".to_vec();
        v.extend_from_slice(first);
        v.extend_from_slice(b"\n2\n3\n4\n5\n");
        v.extend_from_slice(last);
        v.push(b'\n');
        v
    };
    let write_bytes = |repo: &Repo, bytes: &[u8]| {
        let path = repo.path().join("tests/fixtures/name.txt");
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, bytes).unwrap();
    };
    let lib = "pub fn name() -> Vec<u8> {\n    vec![b'c', b'a', b'f', 0xe9]\n}\n";
    let repo = Repo::with_lib(&format!("{lib}\n{STUB}"));
    write_bytes(&repo, &fixture(b"a", b"end"));
    repo.commit("add the fixture");
    repo.branch("slug");
    repo.add_change("slug", &[("TXT-002", "Slugifies a title")]);
    let test = "#[test]
fn txt_002_slugifies_a_greeting() {
    let bytes = std::fs::read(\"tests/fixtures/name.txt\").unwrap();
    assert_eq!(bytes[..4].to_vec(), demo::name());
    assert_eq!(demo::slugify(\"  Hello,  World! \"), \"hello-world\");
}
";
    write_bytes(&repo, &fixture(b"b", b"end"));
    commit(&repo, "test(TXT-002): red", &[("tests/slug.rs", test)]);
    commit(
        &repo,
        "feat(TXT-002): green",
        &[("src/lib.rs", &format!("{lib}\n{CORRECT}"))],
    );
    repo.git(&["checkout", "-q", "main"]);
    write_bytes(&repo, &fixture(b"a", b"END"));
    repo.commit("feat: shout the end");
    repo.git(&["checkout", "-q", "slug"]);
    repo.git(&["merge", "-q", "--no-ff", "-m", "merge main", "main"]);
    assert_eq!(
        std::fs::read(repo.path().join("tests/fixtures/name.txt")).unwrap(),
        fixture(b"b", b"END")
    );
    let (code, out) = gate(&repo);
    assert!(!out.contains("test-weakened"), "{out}");
    assert_passes(code, &out);
}

#[test]
fn gate_183_binary_fixture_changed_by_the_base_is_skipped() {
    let write_bytes = |repo: &Repo, bytes: &[u8]| {
        let path = repo.path().join("tests/fixtures/logo.bin");
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, bytes).unwrap();
    };
    let repo = Repo::with_lib(STUB);
    write_bytes(&repo, b"\x89PNG\0\0\0\x01old");
    repo.commit("add the logo");
    repo.branch("slug");
    repo.add_change("slug", &[("TXT-002", "Slugifies a title")]);
    write_bytes(&repo, b"\x89PNG\0\0\0\x01ours");
    commit(&repo, "test(TXT-002): red", &[("tests/slug.rs", TEST)]);
    commit(&repo, "feat(TXT-002): green", &[("src/lib.rs", CORRECT)]);
    repo.git(&["checkout", "-q", "main"]);
    write_bytes(&repo, b"\x89PNG\0\0\0\x02new");
    repo.commit("feat: new logo");
    repo.git(&["checkout", "-q", "slug"]);
    merge_with_conflict(&repo);
    repo.git(&["checkout", "--theirs", "--", "tests/fixtures/logo.bin"]);
    repo.git(&["add", "-A"]);
    repo.git(&["commit", "-q", "-m", "merge main"]);
    let (code, out) = gate(&repo);
    assert!(!out.contains("merge-file"), "{out}");
    assert_passes(code, &out);
}

#[test]
fn gate_184_merged_file_is_replayed_in_working_tree_form() {
    let crlf = |lines: &[&str]| lines.iter().map(|l| format!("{l}\r\n")).collect::<String>();
    let repo = Repo::with_lib(STUB);
    commit(
        &repo,
        "add the fixtures",
        &[
            (".gitattributes", "*.txt eol=crlf\n"),
            ("tests/fixtures/expected.txt", &crlf(&["a", "z"])),
            (
                "tests/fixtures/input.txt",
                &crlf(&["a", "1", "2", "3", "z"]),
            ),
        ],
    );
    repo.branch("slug");
    repo.add_change("slug", &[("TXT-002", "Slugifies a title")]);
    let test = "#[test]
fn txt_002_slugifies_a_greeting() {
    let first = |p: &str| std::fs::read_to_string(p).unwrap().split('\\n').next().unwrap().to_string();
    assert_eq!(first(\"tests/fixtures/input.txt\"), first(\"tests/fixtures/expected.txt\"));
    assert_eq!(demo::slugify(\"  Hello,  World! \"), \"hello-world\");
}
";
    commit(
        &repo,
        "test(TXT-002): red",
        &[
            ("tests/slug.rs", test),
            (
                "tests/fixtures/input.txt",
                &crlf(&["a", "one", "2", "3", "z"]),
            ),
        ],
    );
    commit(&repo, "feat(TXT-002): green", &[("src/lib.rs", CORRECT)]);
    repo.git(&["checkout", "-q", "main"]);
    commit(
        &repo,
        "feat: spell out three",
        &[(
            "tests/fixtures/input.txt",
            &crlf(&["a", "1", "2", "three", "z"]),
        )],
    );
    repo.git(&["checkout", "-q", "slug"]);
    repo.git(&["merge", "-q", "--no-ff", "-m", "merge main", "main"]);
    commit(
        &repo,
        "chore: spell out two",
        &[(
            "tests/fixtures/input.txt",
            &crlf(&["a", "one", "two", "three", "z"]),
        )],
    );
    let (code, out) = gate(&repo);
    assert!(!out.contains("test-weakened"), "{out}");
    assert_passes(code, &out);
}

/// The end of a `test-weakened TXT-002` hint when the run has no CI variable set to `true`.
const RED_HINT_END: &str = "commit the change as `test(TXT-002): red`";

/// A branch whose green commit weakens TXT-002's test, so the replayed red test fails.
fn weakened_after_red() -> Repo {
    let repo = red(&[("tests/slug.rs", TEST)]);
    commit(
        &repo,
        "feat(TXT-002): green",
        &[("tests/slug.rs", &weakened()), ("src/lib.rs", LAZY)],
    );
    repo
}

/// The `fix:` line under `sj gate`'s `test-weakened TXT-002` finding, run with these variables.
fn weakened_fix(repo: &Repo, ci: Option<&str>, actions: Option<&str>) -> String {
    let (code, out) = gate_in(repo, ci, actions);
    assert_weakened(code, &out);
    out.lines()
        .skip_while(|l| !l.starts_with("fail    test-weakened TXT-002"))
        .skip(1)
        .take_while(|l| l.starts_with(char::is_whitespace))
        .find(|l| l.trim_start().starts_with("fix:"))
        .unwrap_or_else(|| panic!("no fix: line under the finding\n{out}"))
        .to_string()
}

/// What the hint gains when the run has `vars`, such as `CI=true`, set.
fn ci_hint_end(vars: &str) -> String {
    format!(
        "{RED_HINT_END}; this run set `{vars}`, which the replayed test sees: if it passes on \
         your machine, reproduce it with `{vars} sj gate --base <base>`"
    )
}

#[test]
fn gate_241_the_fix_line_names_the_ci_variable_and_how_to_set_it() {
    let repo = weakened_after_red();
    let fix = weakened_fix(&repo, None, Some("true"));
    assert!(fix.ends_with(&ci_hint_end("GITHUB_ACTIONS=true")), "{fix}");

    let fix = weakened_fix(&repo, None, None);
    assert!(fix.ends_with(RED_HINT_END), "{fix}");
}

#[test]
fn gate_242_both_ci_variables_are_named() {
    let repo = weakened_after_red();
    let fix = weakened_fix(&repo, Some("true"), Some("true"));
    assert!(
        fix.ends_with(&ci_hint_end("CI=true GITHUB_ACTIONS=true")),
        "{fix}"
    );
}

#[test]
fn gate_243_only_a_variable_set_to_true_is_named() {
    let repo = weakened_after_red();
    let fix = weakened_fix(&repo, Some("true"), Some("1"));
    assert!(fix.ends_with(&ci_hint_end("CI=true")), "{fix}");
}
