//! IMP-045..050 (specjutsu/changes/add-import-baseline): `sj import speckit --write --baseline`.

use std::path::Path;

use assert_cmd::Command;

use crate::shared_support::{config, AUTH_SPEC};
use crate::support::Repo;

const BASELINE: &str = "openspec/trace-baseline.txt";
const TRAILER: &str = "commit with the trailer: Specjutsu-Exempt: config — adopt trace baseline";

/// A test that covers `PORTAL-001`.
const SIGNS_IN: &str = "#[test]\nfn portal_001_signs_in() {}\n";

/// Write `specs/<folder>/spec.md` with `items` acceptance scenarios.
fn feature(repo: &Repo, folder: &str, items: usize) {
    let mut spec = format!(
        "# Feature Specification: {folder}\n\n## User Scenarios & Testing\n\n\
         ### User Story 1 - Sign in (Priority: P1)\n\nA broker signs in.\n\n\
         **Acceptance Scenarios**:\n\n"
    );
    for n in 1..=items {
        spec.push_str(&format!(
            "{n}. **Given** a broker {n}, **When** they sign in, **Then** their leads appear.\n"
        ));
    }
    repo.write(&format!("specs/{folder}/spec.md"), &spec);
}

fn tasks(repo: &Repo, folder: &str, tasks: &str) {
    repo.write(&format!("specs/{folder}/tasks.md"), tasks);
}

/// A committed cargo project with a finished `specs/001-portal/` holding one acceptance item.
fn portal() -> Repo {
    let repo = Repo::with_lib("");
    feature(&repo, "001-portal", 1);
    repo.commit("spec kit project");
    repo
}

fn import(root: &Path, args: &[&str]) -> Command {
    let mut c = Command::cargo_bin("sj").unwrap();
    c.args(["import", "speckit"])
        .args(args)
        .arg("--root")
        .arg(root);
    c
}

/// The standard output of a successful import.
fn output(root: &Path, args: &[&str]) -> String {
    let out = import(root, args)
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    String::from_utf8(out).unwrap()
}

fn json(root: &Path, args: &[&str]) -> serde_json::Value {
    serde_json::from_str(&output(root, args)).unwrap()
}

/// Standard error, with `/`, of an import that exits 2.
fn refused(root: &Path, args: &[&str]) -> String {
    let out = import(root, args)
        .assert()
        .code(2)
        .get_output()
        .stderr
        .clone();
    let err = String::from_utf8(out).unwrap().replace('\\', "/");
    assert!(!err.contains("unexpected argument"), "{args:?}: {err}");
    err
}

fn status(repo: &Repo) -> String {
    repo.git(&["status", "--porcelain", "--untracked-files=all"])
}

fn baseline(repo: &Repo) -> String {
    std::fs::read_to_string(repo.path().join(BASELINE))
        .unwrap_or_else(|e| panic!("{BASELINE}: {e}"))
}

/// Where `line` is in `out`, which must hold it as a whole line.
fn line_at(out: &str, line: &str) -> usize {
    out.lines()
        .position(|l| l == line)
        .unwrap_or_else(|| panic!("no line {line:?} in:\n{out}"))
}

#[test]
fn imp_045_the_baseline_covers_finished_features_and_orphans() {
    let repo = Repo::with_lib("");
    feature(&repo, "001-portal", 2);
    feature(&repo, "002-history", 1);
    tasks(&repo, "002-history", "- [ ] T001 Ship it\n");
    repo.write("openspec/specs/auth/spec.md", AUTH_SPEC);
    repo.write(
        "tests/portal.rs",
        &format!("{SIGNS_IN}#[test]\nfn portal_009_old() {{}}\n"),
    );
    repo.commit("spec kit project");

    let out = output(repo.path(), &["--write", "--baseline"]);
    assert_eq!(
        baseline(&repo),
        "gap PORTAL-002\norphan PORTAL-009 tests/portal.rs portal_009_old\n"
    );
    let added = line_at(
        &out,
        "baseline: 2 entries added, 2 in total → openspec/trace-baseline.txt",
    );
    let trailer = line_at(&out, TRAILER);
    let summary = out
        .lines()
        .position(|l| l.starts_with("summary: "))
        .unwrap_or_else(|| panic!("no summary in:\n{out}"));
    assert!(added < trailer && trailer < summary, "{out}");

    let trace = Command::cargo_bin("sj")
        .unwrap()
        .args(["trace", "--root"])
        .arg(repo.path())
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let trace = String::from_utf8(trace).unwrap();
    let mut gaps: Vec<&str> = trace
        .lines()
        .filter(|l| l.starts_with("gap "))
        .filter_map(|l| l.split_whitespace().nth(1))
        .collect();
    gaps.sort_unstable();
    assert_eq!(gaps, ["AUTH-001", "HISTORY-001"], "{trace}");
}

#[test]
fn imp_045_an_orphan_in_a_file_the_import_copies_is_accepted() {
    let repo = portal();
    repo.write(
        "specs/001-portal/contracts/c.rs",
        "#[test]\nfn portal_009_old() {}\n",
    );
    repo.commit("a contract test");

    output(repo.path(), &["--write", "--baseline"]);

    let trace = Command::cargo_bin("sj")
        .unwrap()
        .args(["trace", "--root"])
        .arg(repo.path())
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let trace = String::from_utf8(trace).unwrap();
    let new: Vec<&str> = trace.lines().filter(|l| l.starts_with("orphan ")).collect();
    assert!(new.is_empty(), "{trace}\n{}", baseline(&repo));
    // The source file and the copy the import wrote of it.
    let accepted = baseline(&repo)
        .lines()
        .filter(|l| l.starts_with("orphan PORTAL-009 "))
        .count();
    assert_eq!(accepted, 2, "{}", baseline(&repo));
}

#[test]
fn imp_046_lines_already_in_the_baseline_are_kept() {
    let repo = portal();
    repo.write("openspec/specs/auth/spec.md", AUTH_SPEC);
    repo.write(BASELINE, "gap OLD-001\ngap AUTH-001\n");
    repo.commit("a baseline");

    let out = output(repo.path(), &["--write", "--baseline"]);
    assert_eq!(
        baseline(&repo),
        "gap AUTH-001\ngap OLD-001\ngap PORTAL-001\n"
    );
    line_at(
        &out,
        "baseline: 1 entry added, 3 in total → openspec/trace-baseline.txt",
    );
}

#[test]
fn imp_047_a_refused_baseline_writes_nothing() {
    // Without `--write`.
    let repo = portal();
    let err = refused(repo.path(), &["--baseline"]);
    assert!(err.contains("--write"), "{err}");
    assert_eq!(status(&repo), "");

    // A baseline with a line that is no entry.
    let repo = portal();
    repo.write(BASELINE, "bogus\n");
    repo.commit("a bad baseline");
    let err = refused(repo.path(), &["--write", "--baseline"]);
    assert!(err.contains("trace-baseline.txt"), "{err}");
    assert!(err.contains("line 1"), "{err}");
    assert_eq!(status(&repo), "");

    // Shared specs in a folder that isn't there.
    let repo = portal();
    repo.write(
        "specjutsu.toml",
        &config("path = \"missing-contract\"\ncapabilities = [\"auth\"]\n"),
    );
    repo.commit("a missing shared folder");
    let err = refused(repo.path(), &["--write", "--baseline"]);
    assert!(err.contains("missing-contract"), "{err}");
    assert_eq!(status(&repo), "");

    // A test file with no read permission.
    #[cfg(unix)]
    {
        use std::fs::{set_permissions, Permissions};
        use std::os::unix::fs::PermissionsExt;

        let repo = portal();
        repo.write("tests/portal.rs", SIGNS_IN);
        repo.commit("a test");
        let test = repo.path().join("tests/portal.rs");
        set_permissions(&test, Permissions::from_mode(0o000)).unwrap();
        let err = refused(repo.path(), &["--write", "--baseline"]);
        // Readable again, so git can compare it.
        set_permissions(&test, Permissions::from_mode(0o644)).unwrap();
        assert!(err.contains("tests/portal.rs"), "{err}");
        assert_eq!(status(&repo), "");
    }
}

#[test]
fn imp_048_json_carries_the_baseline_counts() {
    let repo = portal();
    let v = json(repo.path(), &["--write", "--baseline", "--json"]);
    assert_eq!(v["baseline"], serde_json::json!({"added": 1, "entries": 1}));

    let copy = portal();
    let v = json(copy.path(), &["--write", "--force", "--json"]);
    assert_eq!(v.get("baseline"), None, "{v}");

    let tested = portal();
    tested.write("tests/portal.rs", SIGNS_IN);
    tested.commit("a test");
    let v = json(tested.path(), &["--write", "--baseline", "--json"]);
    assert_eq!(v["baseline"], serde_json::json!({"added": 0, "entries": 0}));
}

#[test]
fn imp_049_with_nothing_to_add_the_file_is_left_alone() {
    let old = "gap OLD-002\ngap OLD-001\n";
    for before in [Some(old), None] {
        let repo = portal();
        repo.write("tests/portal.rs", SIGNS_IN);
        if let Some(text) = before {
            repo.write(BASELINE, text);
        }
        repo.commit("a test");

        let out = output(repo.path(), &["--write", "--baseline"]);
        line_at(&out, "baseline: nothing to add");
        assert!(!out.contains("commit with the trailer"), "{out}");
        assert!(!out.contains("Specjutsu-Exempt"), "{out}");
        match before {
            Some(text) => assert_eq!(baseline(&repo), text),
            None => assert!(!repo.path().join(BASELINE).exists(), "{}", status(&repo)),
        }
    }
}

#[test]
fn imp_050_a_re_import_is_refused() {
    /// A repository whose one feature was imported with `--write`, and committed.
    fn imported(folder: &str, open_tasks: bool) -> Repo {
        let repo = Repo::with_lib("");
        feature(&repo, folder, 1);
        if open_tasks {
            tasks(&repo, folder, "- [ ] T001 Ship it\n");
        }
        repo.commit("spec kit project");
        output(repo.path(), &["--write"]);
        repo.commit("import");
        repo
    }

    let finished = imported("001-portal", false);
    let unfinished = imported("002-history", true);
    let since_finished = imported("002-history", true);
    tasks(&since_finished, "002-history", "- [x] T001 Ship it\n");
    since_finished.commit("every task checked");

    let change = "openspec/changes/002-history/specs/002-history/spec.md";
    for (repo, existing) in [
        (&finished, "openspec/specs/001-portal/spec.md"),
        (&unfinished, change),
        (&since_finished, change),
    ] {
        let err = refused(repo.path(), &["--write", "--force", "--baseline"]);
        assert!(err.contains(existing), "{existing}: {err}");
        assert_eq!(status(repo), "", "{existing}");
    }

    // A target that isn't a feature's spec doesn't make it a re-import.
    let repo = Repo::with_lib("");
    feature(&repo, "001-portal", 1);
    repo.write(".specify/memory/constitution.md", "# Constitution\n");
    repo.write("openspec/principles.md", "# Principles\n");
    repo.commit("spec kit project with principles");
    output(repo.path(), &["--write", "--force", "--baseline"]);
    assert_eq!(baseline(&repo), "gap PORTAL-001\n");
}

/// A repository whose one feature was imported with `--write`, and committed.
fn imported_before(folder: &str, open_tasks: bool) -> Repo {
    let repo = Repo::with_lib("");
    feature(&repo, folder, 1);
    if open_tasks {
        tasks(&repo, folder, "- [ ] T001 Ship it\n");
    }
    repo.commit("spec kit project");
    output(repo.path(), &["--write"]);
    repo.commit("import");
    repo
}

/// Without `--force`, a new finished feature beside one imported before doesn't let the
/// baseline be written: the import is refused, naming `existing`.
fn refused_without_force(folder: &str, open_tasks: bool, existing: &str) {
    let repo = imported_before(folder, open_tasks);
    feature(&repo, "003-billing", 1);
    repo.commit("a new feature");
    assert_eq!(status(&repo), "", "{existing}");

    let err = refused(repo.path(), &["--write", "--baseline"]);
    assert!(err.contains(existing), "{existing}: {err}");
    assert_eq!(status(&repo), "", "{existing}");
    assert!(!repo.path().join(BASELINE).exists(), "{existing}");
    for converted in ["openspec/specs/003-billing", "openspec/changes/003-billing"] {
        assert!(!repo.path().join(converted).exists(), "{converted}");
    }
}

#[test]
fn imp_050_a_finished_re_import_is_refused_without_force() {
    refused_without_force("001-portal", false, "openspec/specs/001-portal/spec.md");
}

#[test]
fn imp_050_an_open_re_import_is_refused_without_force() {
    refused_without_force(
        "002-history",
        true,
        "openspec/changes/002-history/specs/002-history/spec.md",
    );
}
