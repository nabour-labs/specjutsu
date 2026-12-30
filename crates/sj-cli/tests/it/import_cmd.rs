//! `sj import speckit` CLI scenarios (specjutsu/changes/speckit-import).

use crate::support;

use std::collections::BTreeMap;
use std::path::Path;

use assert_cmd::Command;
use predicates::prelude::*;

fn copy(from: &Path, to: &Path) {
    for e in std::fs::read_dir(from).unwrap() {
        let e = e.unwrap();
        let dest = to.join(e.file_name());
        if e.path().is_dir() {
            std::fs::create_dir_all(&dest).unwrap();
            copy(&e.path(), &dest);
        } else {
            std::fs::copy(e.path(), dest).unwrap();
        }
    }
}

/// A git repository holding the Spec Kit fixture, committed.
fn repo() -> support::Repo {
    let repo = support::Repo::with_lib("");
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("../sj-core/tests/fixtures/speckit");
    copy(&fixture, repo.path());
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

fn status(repo: &support::Repo) -> String {
    repo.git(&["status", "--porcelain", "--untracked-files=all"])
}

#[test]
fn imp_001_dry_run_writes_nothing() {
    let repo = repo();
    import(repo.path(), &[])
        .assert()
        .success()
        .stdout(predicate::str::starts_with(
            "import: 2 features (dry run; --write converts them)\n",
        ))
        .stdout(predicate::str::contains(
            "\n001-chrome-ai-agent  finished  6 requirements, 5 scenarios, 3 gaps\n",
        ))
        .stdout(predicate::str::contains(
            "\n002-history  open  2 requirements, 1 scenario, 1 gap\n",
        ))
        .stdout(predicate::str::contains("gap FR-007 (no scenario)\n"))
        .stdout(predicate::str::contains(
            "principles .specify/memory/constitution.md → openspec/principles.md\n",
        ))
        .stdout(predicate::str::ends_with(
            "summary: 2 features, 8 requirements, 6 scenarios\n\
             unrecognised FR/AC lines: 0\n\
             IDs defined more than once: 0\n",
        ));
    assert_eq!(status(&repo), "");
}

#[test]
fn imp_002_write_creates_specs_and_an_archived_change() {
    let repo = repo();
    import(repo.path(), &["--write"])
        .assert()
        .success()
        .stdout(predicate::str::starts_with("import: wrote 2 features\n"));
    let root = repo.path();
    assert!(root
        .join("openspec/specs/001-chrome-ai-agent/spec.md")
        .is_file());
    let archive = root.join("openspec/changes/archive/2026-09-27-001-chrome-ai-agent");
    let src = root.join("specs/001-chrome-ai-agent");
    for (from, to) in [
        ("plan.md", "design.md"),
        ("research.md", "research.md"),
        ("data-model.md", "data-model.md"),
        ("quickstart.md", "quickstart.md"),
        ("contracts/api.md", "contracts/api.md"),
        ("checklists/requirements.md", "checklists/requirements.md"),
        ("tasks.md", "tasks.md"),
    ] {
        assert_eq!(
            std::fs::read(src.join(from)).unwrap(),
            std::fs::read(archive.join(to)).unwrap(),
            "{from}"
        );
    }
    assert!(archive.join("proposal.md").is_file());
}

#[test]
fn imp_003_an_open_feature_becomes_an_open_change() {
    let repo = repo();
    import(repo.path(), &["--write"]).assert().success();
    let change = repo.path().join("openspec/changes/002-history");
    assert_eq!(
        std::fs::read(change.join("tasks.md")).unwrap(),
        std::fs::read(repo.path().join("specs/002-history/tasks.md")).unwrap()
    );
    // The FR gap is an open question that `sj spec check` reports.
    Command::cargo_bin("sj")
        .unwrap()
        .args(["spec", "check", "002-history", "--root"])
        .arg(repo.path())
        .assert()
        .code(1)
        .stdout(predicate::str::contains(
            "clarify add a scenario for FR-001 (specs/002-history/spec.md:",
        ));
    // Open changes are listed with their task progress.
    Command::cargo_bin("sj")
        .unwrap()
        .args(["spec", "list", "--root"])
        .arg(repo.path())
        .assert()
        .success()
        .stdout("002-history  1/4 tasks  1 scenario\n");
}

#[test]
fn imp_006_sources_are_untouched_and_principles_kept() {
    let repo = repo();
    import(repo.path(), &["--write"]).assert().success();
    let root = repo.path();
    assert_eq!(
        std::fs::read(root.join("openspec/principles.md")).unwrap(),
        std::fs::read(root.join(".specify/memory/constitution.md")).unwrap()
    );
    for line in status(&repo).lines() {
        assert!(line.starts_with("?? openspec/"), "{line}");
    }
}

/// The `spec.md` of `001-token-expiry`: two acceptance items.
const TOKEN_SPEC: &str = "# Feature Specification: Token expiry\n\n\
    **Created**: 2026-09-27\n\n\
    ## User Scenarios & Testing\n\n\
    ### User Story 1 - Expire a token (Priority: P1)\n\n\
    Tokens expire.\n\n\
    **Acceptance Scenarios**:\n\n\
    1. **Given** a token, **When** it is checked at 200, **Then** it is expired\n\
    2. **Given** a token, **When** it is checked at 100, **Then** it is valid\n";

const TOKEN_CHANGE: &str = "specjutsu/changes/001-token-expiry";

/// A committed repository with the unfinished `specs/001-token-expiry/` and a constitution,
/// whose spec root is `specjutsu/`.
fn token_repo() -> support::Repo {
    let repo = support::Repo::with_lib("");
    repo.write("specjutsu.toml", "schema = 1\nspec_root = \"specjutsu\"\n");
    write_feature(
        &repo,
        "001-token-expiry",
        TOKEN_SPEC,
        "- [ ] T001 Expire tokens\n",
    );
    repo.write(".specify/memory/constitution.md", "# Constitution\n");
    repo.commit("spec kit project");
    repo
}

/// [`token_repo`] after `sj import speckit --write`, committed.
fn imported_token_repo() -> support::Repo {
    let repo = token_repo();
    output(repo.path(), &["--write"]);
    repo.commit("import");
    repo
}

fn has_line(out: &str, line: &str) -> bool {
    out.lines().any(|l| l == line)
}

const SKIPPED: &str = "skipped 001-token-expiry (already imported)";

#[test]
fn imp_041_an_import_with_nothing_new_writes_nothing() {
    let repo = imported_token_repo();
    let root = repo.path();

    for (args, first) in [
        (&["--write"][..], "import: wrote 0 features"),
        (
            &[][..],
            "import: 0 features (dry run; --write converts them)",
        ),
    ] {
        let out = output(root, args);
        assert!(has_line(&out, SKIPPED), "{args:?}:\n{out}");
        assert!(has_line(&out, first), "{args:?}:\n{out}");
        assert_eq!(status(&repo), "", "{args:?}");
    }

    // With --force nothing is skipped: the feature is converted again.
    let spec = root
        .join(TOKEN_CHANGE)
        .join("specs/001-token-expiry/spec.md");
    std::fs::write(&spec, "edited\n").unwrap();
    output(root, &["--write", "--force"]);
    assert_ne!(std::fs::read_to_string(&spec).unwrap(), "edited\n");
}

#[test]
fn imp_040_a_second_import_adds_only_the_new_feature() {
    let repo = token_repo();
    let root = repo.path();
    output(root, &["--write"]);
    let delta = format!("{TOKEN_CHANGE}/specs/001-token-expiry/spec.md");
    let converted = std::fs::read_to_string(root.join(delta)).unwrap();
    for id in ["TOKENEXPIRY-001", "TOKENEXPIRY-002"] {
        assert!(converted.contains(id), "{converted}");
    }
    let tasks = format!("{TOKEN_CHANGE}/tasks.md");
    let edited_tasks = "- [ ] T001 Expire tokens (TOKENEXPIRY-001, TOKENEXPIRY-002)\n";
    repo.write(&tasks, edited_tasks);
    repo.write("specjutsu/principles.md", "# Our rules\n");
    repo.commit("import, then edits");
    write_feature(
        &repo,
        "002-refresh",
        "# Feature Specification: Refresh\n\n\
         **Created**: 2026-09-28\n\n\
         ## User Scenarios & Testing\n\n\
         ### User Story 1 - Refresh a token (Priority: P1)\n\n\
         Tokens are refreshed.\n\n\
         **Acceptance Scenarios**:\n\n\
         1. **Given** an expired token, **When** it is refreshed, **Then** a new one is issued\n",
        "- [ ] T001 Refresh tokens\n",
    );
    repo.commit("a second feature");

    let run = import(root, &["--write"]).assert().success();
    let out = String::from_utf8(run.get_output().stdout.clone()).unwrap();
    let err = String::from_utf8(run.get_output().stderr.clone()).unwrap();
    assert!(has_line(&out, SKIPPED), "{out}");
    assert!(has_line(&out, "import: wrote 1 feature"), "{out}");
    assert!(
        out.lines().any(|l| l.starts_with("summary: 1 feature,")),
        "{out}"
    );
    assert!(!out.contains("already exist"), "{out}");
    assert!(!err.contains("already exist"), "{err}");

    let new = "specjutsu/changes/002-refresh/specs/002-refresh/spec.md";
    let new = std::fs::read_to_string(root.join(new)).unwrap();
    assert!(new.contains("#### Scenario: REFRESH-001 "), "{new}");
    // Only the new change appeared: the imported one and the principles are as committed.
    let status = status(&repo);
    for line in status.lines() {
        assert!(
            line.starts_with("?? specjutsu/changes/002-refresh/"),
            "{status}"
        );
    }
    assert_eq!(
        std::fs::read_to_string(root.join(&tasks)).unwrap(),
        edited_tasks
    );
    assert_eq!(
        std::fs::read_to_string(root.join("specjutsu/principles.md")).unwrap(),
        "# Our rules\n"
    );
}

#[test]
fn imp_042_a_feature_archived_since_its_import_is_still_skipped() {
    let repo = imported_token_repo();
    let root = repo.path();
    repo.write(
        &format!("{TOKEN_CHANGE}/tasks.md"),
        "- [x] T001 Expire tokens (TOKENEXPIRY-001, TOKENEXPIRY-002)\n",
    );
    Command::cargo_bin("sj")
        .unwrap()
        .args(["spec", "archive", "001-token-expiry", "--root"])
        .arg(root)
        .assert()
        .success();
    assert!(!root.join(TOKEN_CHANGE).exists());
    assert!(root
        .join("specjutsu/specs/001-token-expiry/spec.md")
        .is_file());
    let archived = std::fs::read_dir(root.join("specjutsu/changes/archive"))
        .unwrap()
        .filter(|e| {
            let name = e.as_ref().unwrap().file_name();
            name.to_string_lossy().ends_with("-001-token-expiry")
        })
        .count();
    assert_eq!(archived, 1);
    repo.commit("archive");

    let out = output(root, &["--write"]);
    assert!(has_line(&out, SKIPPED), "{out}");
    assert_eq!(status(&repo), "");
}

#[test]
fn imp_045_a_skipped_feature_whose_source_changed_is_named_as_such() {
    let repo = imported_token_repo();
    repo.write(
        "specs/001-token-expiry/spec.md",
        &format!(
            "{TOKEN_SPEC}3. **Given** a token, **When** it is checked at 150, **Then** it is valid\n"
        ),
    );
    repo.commit("an acceptance item");

    let out = output(repo.path(), &[]);
    let line = "skipped 001-token-expiry (already imported; its spec.md changed since)";
    assert!(has_line(&out, line), "{out}");
}

const HINT: &str = "hint    in each open change, name every scenario's ID in a task of tasks.md, \
    and give each gap a scenario or delete its requirement; sj verify lists what is left";

#[test]
fn imp_044_the_hint_follows_a_write_that_leaves_an_open_change() {
    let hinted = |out: &str| {
        out.lines()
            .any(|l| l.starts_with("hint    in each open change"))
    };

    // The fixture: an unfinished `002-history` and a finished `001-chrome-ai-agent`.
    let both = repo();
    let preview = output(both.path(), &[]);
    assert!(!hinted(&preview), "{preview}");
    let written = output(both.path(), &["--write"]);
    assert_eq!(written.lines().last(), Some(HINT), "{written}");

    // Importing again converts nothing, so no open change is left by this write.
    both.commit("import");
    let again = output(both.path(), &["--write"]);
    assert!(!hinted(&again), "{again}");

    let json = output(repo().path(), &["--write", "--json"]);
    assert!(!hinted(&json), "{json}");

    let finished = support::Repo::with_lib("");
    copy_feature(
        &finished,
        "001-chrome-ai-agent",
        "specs/001-chrome-ai-agent",
    );
    finished.commit("spec kit project");
    let out = output(finished.path(), &["--write"]);
    assert!(has_line(&out, "import: wrote 1 feature"), "{out}");
    assert!(!hinted(&out), "{out}");
}

/// Each scenario of a converted spec as its ID and the text of its WHEN step, ordered by ID.
fn ids_and_whens(spec: &str) -> Vec<(&str, &str)> {
    let mut found: Vec<(&str, &str)> = spec
        .split("#### Scenario: ")
        .skip(1)
        .map(|block| {
            let id = block.split_whitespace().next().unwrap_or_default();
            let when = block.lines().find_map(|l| l.strip_prefix("- **WHEN** "));
            (id, when.unwrap_or_else(|| panic!("no WHEN step:\n{spec}")))
        })
        .collect();
    found.sort_unstable();
    found
}

#[test]
fn imp_043_importing_again_with_force_keeps_the_ids_when_an_item_is_inserted() {
    let repo = imported_token_repo();
    let root = repo.path();
    let delta = root
        .join(TOKEN_CHANGE)
        .join("specs/001-token-expiry/spec.md");
    let before = std::fs::read_to_string(&delta).unwrap();
    assert_eq!(
        ids_and_whens(&before),
        [
            ("TOKENEXPIRY-001", "it is checked at 200"),
            ("TOKENEXPIRY-002", "it is checked at 100"),
        ]
    );
    // The new item goes between the two.
    let inserted = TOKEN_SPEC.replace(
        "2. **Given**",
        "2. **Given** a token, **When** it is checked at 150, **Then** it is valid\n3. **Given**",
    );
    repo.write("specs/001-token-expiry/spec.md", &inserted);
    repo.commit("an acceptance item");

    output(root, &["--write", "--force"]);

    let after = std::fs::read_to_string(&delta).unwrap();
    assert_eq!(
        ids_and_whens(&after),
        [
            ("TOKENEXPIRY-001", "it is checked at 200"),
            ("TOKENEXPIRY-002", "it is checked at 100"),
            ("TOKENEXPIRY-003", "it is checked at 150"),
        ],
        "{after}"
    );
}

#[test]
fn imp_001_json_lists_the_plan() {
    let repo = repo();
    let out = import(repo.path(), &["--json"])
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let v: serde_json::Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(v["features"][0]["name"], "001-chrome-ai-agent");
    assert_eq!(v["features"][0]["gaps"][2], "FR-007");
    assert_eq!(v["written"], false);
    assert_eq!(status(&repo), "");
}

/// Copy one feature folder of the Spec Kit fixture to `to`, relative to the repository.
fn copy_feature(repo: &support::Repo, feature: &str, to: &str) {
    let from = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../sj-core/tests/fixtures/speckit/specs")
        .join(feature);
    let dest = repo.path().join(to);
    std::fs::create_dir_all(&dest).unwrap();
    copy(&from, &dest);
}

#[test]
fn imp_012_the_import_reads_features_from_the_chosen_folder() {
    // A git repository named `app`, so the command runs from its parent with `--root app`.
    let parent = tempfile::tempdir().unwrap();
    let repo = support::Repo {
        dir: tempfile::Builder::new()
            .prefix("app")
            .rand_bytes(0)
            .tempdir_in(parent.path())
            .unwrap(),
    };
    repo.git(&["init", "-q", "-b", "main"]);
    repo.write("openspec/specs/.gitkeep", "");
    copy_feature(
        &repo,
        "001-chrome-ai-agent",
        "docs/specs/001-chrome-ai-agent",
    );
    copy_feature(&repo, "002-history", "specs/002-history");
    repo.commit("spec kit project");

    Command::cargo_bin("sj")
        .unwrap()
        .current_dir(parent.path())
        .args(["import", "speckit", "--root", "app"])
        .args(["--specs", "docs/specs", "--write"])
        .assert()
        .success();

    let app = parent.path().join("app");
    assert!(app
        .join("openspec/specs/001-chrome-ai-agent/spec.md")
        .is_file());
    assert!(app
        .join("openspec/changes/archive/2026-09-27-001-chrome-ai-agent/design.md")
        .is_file());
    let status = status(&repo);
    assert!(!status.contains("history"), "{status}");
    assert_eq!(repo.git(&["status", "--porcelain", "--", "docs/specs"]), "");
}

#[test]
fn imp_013_a_chosen_folder_without_features_is_an_error() {
    let repo = repo();
    // `docs` holds a numbered folder without a spec, and a feature one level too deep.
    repo.write("docs/001-notes/plan.md", "# Plan\n");
    copy_feature(
        &repo,
        "001-chrome-ai-agent",
        "docs/specs/001-chrome-ai-agent",
    );
    repo.commit("docs");
    for folder in ["docs/spec", "docs"] {
        import(repo.path(), &["--specs", folder, "--write"])
            .assert()
            .code(2)
            .stderr(predicate::str::contains(folder))
            .stderr(predicate::str::contains("unexpected argument").not());
        assert_eq!(status(&repo), "", "{folder}");
    }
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

#[test]
fn imp_018_the_per_file_list_is_printed_only_with_files() {
    let repo = support::Repo::with_lib("");
    copy_feature(&repo, "001-chrome-ai-agent", "specs/001-chrome-ai-agent");
    repo.write(".specify/memory/constitution.md", "# Constitution\n");
    repo.commit("spec kit project");
    let root = repo.path();
    let design = "  specs/001-chrome-ai-agent/plan.md → openspec/changes/archive/2026-09-27-001-chrome-ai-agent/design.md\n";
    let spec = "  → openspec/specs/001-chrome-ai-agent/spec.md\n";
    let file_line = |l: &&str| l.starts_with("  ") && l.contains('→');

    let plain = output(root, &[]);
    let files = output(root, &["--files"]);
    assert!(files.contains(design), "{files}");
    assert!(files.contains(spec), "{files}");
    assert!(!plain.contains(design), "{plain}");
    assert!(!plain.contains(spec), "{plain}");
    assert_eq!(plain.lines().find(file_line), None, "{plain}");
    for out in [&plain, &files] {
        for part in [
            "\n001-chrome-ai-agent  finished  6 requirements, 5 scenarios, 3 gaps\n",
            "gap FR-001 (no scenario)\n",
            "gap FR-002 (no scenario)\n",
            "gap FR-007 (no scenario)\n",
            "principles .specify/memory/constitution.md → openspec/principles.md\n",
            "summary: 1 feature",
            ", 6 requirements, 5 scenarios\n",
            "unrecognised FR/AC lines: 0\n",
            "IDs defined more than once: 0\n",
        ] {
            assert!(out.contains(part), "{part:?} missing from:\n{out}");
        }
    }
    // Apart from the file lines, the two runs print the same.
    let others: Vec<&str> = files.lines().filter(|l| !file_line(l)).collect();
    assert_eq!(others, plain.lines().collect::<Vec<_>>());

    assert_eq!(
        output(root, &["--json"]),
        output(root, &["--json", "--files"])
    );
    assert_eq!(status(&repo), "");

    let written = output(root, &["--write"]);
    assert_eq!(written.lines().find(file_line), None, "{written}");
    let summary = |out: &str| out[out.find("summary: ").expect("a summary")..].to_string();
    assert_eq!(summary(&written), summary(&plain));
}

/// A git repository holding these `specs/<folder>/spec.md` files, each given line by line.
fn specs_repo(specs: &[(&str, &[&str])]) -> support::Repo {
    let repo = support::Repo::with_lib("");
    for (folder, lines) in specs {
        repo.write(
            &format!("specs/{folder}/spec.md"),
            &format!("{}\n", lines.join("\n")),
        );
    }
    repo.commit("spec kit project");
    repo
}

/// A `spec.md` that defines `FR-001` in headings on lines 5 and 7.
const TWICE: &[&str] = &[
    "# Feature Specification: Portal",
    "",
    "**Status**: Draft",
    "",
    "### FR-001 Own leads only",
    "",
    "### FR-001 Every lead for a manager",
];

#[test]
fn imp_019_unrecognised_lines_are_listed_by_file_and_line() {
    let repo = specs_repo(&[(
        "001-portal",
        &[
            "# Feature Specification: Portal",
            "",
            "**Status**: Draft",
            "",
            "### FR-001 Own leads only",
            "",
            "A broker sees their own leads.",
            "",
            "**AC-001**: A broker sees only their leads.",
            "  - AC-002: A manager sees every lead.",
        ],
    )]);
    let out = output(repo.path(), &[]);
    let end = "unrecognised FR/AC lines: 3\n  \
               specs/001-portal/spec.md:5,9-10\n\
               IDs defined more than once: 0\n";
    assert!(out.ends_with(end), "{out}");
}

#[test]
fn imp_019_every_definition_form_is_listed() {
    let repo = specs_repo(&[
        (
            "001-portal",
            &[
                "# Feature Specification: Portal",
                "",
                "## Notes",
                "",
                "- [ ] FR-001: Brokers see their own leads.", // 5: unchecked box
                "- [x] **FR-002** Brokers see new leads.",    // 6: checked box, bold
                "* FR-003: Brokers can search leads.",        // 7
                "+ FR-004: Brokers can sort leads.",          // 8
                "1. FR-005: Brokers can export leads.",       // 9
                "",
                "FR-006 - Managers see every lead.", // 11: spaced dash
                "",
                "AC-001 (manager only): Every lead is listed.", // 13: note, colon
                "",
                "AC-002 (manager only) - Closed leads are listed.", // 15: note, dash
                "",
                "FR-007a: Brokers see the status of a lead.", // 17: lowercase suffix
                "",
                "~~~",
                "FR-008: An example line.", // 20: fenced, not listed
                "~~~",
                "",
                "**FR-009** Brokers see where a lead came from.", // 23: bold, after the fence
            ],
        ),
        (
            "002-other",
            &[
                "# Feature Specification: Other",
                "",
                "- [ ] FR-001: The other portal lists leads.", // 3
                "",
                "* AC-001: Leads are listed.", // 5
            ],
        ),
    ]);
    let out = output(repo.path(), &[]);
    let end = "unrecognised FR/AC lines: 12\n  \
               specs/001-portal/spec.md:5-9,11,13,15,17,23\n  \
               specs/002-other/spec.md:3,5\n\
               IDs defined more than once: 0\n";
    assert!(out.ends_with(end), "{out}");
}

#[test]
fn imp_020_used_lines_and_mentions_are_not_listed() {
    let mut lines = vec![
        "# Feature Specification: Portal",
        "",
        "## User Scenarios & Testing",
        "",
        "### User Story 1 - See my leads (Priority: P1)",
        "",
        "A broker sees their own leads.",
        "",
        "**Acceptance Scenarios**:",
        "",
        "1. **Given** a broker, **When** they open the portal, **Then** their leads appear (FR-001).",
        "",
        "## Requirements",
        "",
        "### Functional Requirements",
        "",
        "- **FR-001**: The portal MUST show a broker their own leads.",
        "",
        "## Assumptions",
        "",
        "- FR-001 and FR-002 are out of scope",
        "FR-003 applies here",
        "",
        "```",
        "- **FR-009:** An example line.",
        "```",
    ];
    let out = output(specs_repo(&[("001-portal", &lines)]).path(), &[]);
    // The FR and the acceptance item that names it are both imported.
    let counts = "\n001-portal  finished  2 requirements, 1 scenario, 0 gaps\n";
    assert!(out.contains(counts), "{out}");
    let end = "unrecognised FR/AC lines: 0\n\
               IDs defined more than once: 0\n";
    assert!(out.ends_with(end), "{out}");

    // Of the two table rows, only the one whose ID nothing else defines (line 33) is listed.
    lines.extend([
        "",
        "## Traceability",
        "",
        "| Requirement | Story |",
        "| --- | --- |",
        "| FR-001 | US1 |",
        "| FR-004 | US1 |",
    ]);
    assert_eq!(lines[32], "| FR-004 | US1 |");
    let out = output(specs_repo(&[("001-portal", &lines)]).path(), &[]);
    let end = "unrecognised FR/AC lines: 1\n  \
               specs/001-portal/spec.md:33\n\
               IDs defined more than once: 0\n";
    assert!(out.ends_with(end), "{out}");
}

#[test]
fn imp_021_an_id_defined_twice_in_a_feature_is_listed() {
    let repo = specs_repo(&[
        ("001-portal", TWICE),
        (
            "002-other",
            &[
                "# Feature Specification: Other",
                "",
                "## Requirements",
                "",
                "### Functional Requirements",
                "",
                "- **FR-001**: The other portal MUST list leads.",
            ],
        ),
    ]);
    let out = output(repo.path(), &[]);
    let end = "IDs defined more than once: 1\n  \
               FR-001 specs/001-portal/spec.md:5,7\n";
    assert!(out.ends_with(end), "{out}");
}

#[test]
fn imp_022_json_lists_unrecognised_lines_and_duplicate_ids() {
    let repo = specs_repo(&[("001-portal", TWICE)]);
    let v: serde_json::Value = serde_json::from_str(&output(repo.path(), &["--json"])).unwrap();
    let feature = &v["features"][0];
    assert_eq!(feature["unrecognised"], serde_json::json!([5, 7]));
    assert_eq!(
        feature["duplicates"],
        serde_json::json!([{"id": "FR-001", "lines": [5, 7]}])
    );
}

#[test]
fn imp_024_a_fenced_fr_line_is_not_a_requirement() {
    let repo = support::Repo::with_lib("");
    repo.write(
        "specs/001-sign-in/spec.md",
        "# Feature Specification: Sign in\n\n## Requirements\n\n### Functional Requirements\n\n\
         - **FR-001**: System MUST sign in.\n\n\
         ```markdown\n\
         - **FR-999**: An example.\n\
         ```\n",
    );
    repo.commit("spec kit feature with a fenced FR line");

    let out = import(repo.path(), &["--write"])
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let out = String::from_utf8(out).unwrap();
    assert!(out.contains("gap FR-001 (no scenario)\n"), "{out}");
    assert!(!out.contains("gap FR-999"), "{out}");

    let spec =
        std::fs::read_to_string(repo.path().join("openspec/specs/001-sign-in/spec.md")).unwrap();
    assert!(
        spec.contains("### Requirement: FR-001 System MUST sign in.\n"),
        "{spec}"
    );
    assert!(!spec.contains("FR-999"), "{spec}");
}

/// A `spec.md` with one acceptance scenario.
const EXPORT: &[&str] = &[
    "# Feature Specification: Export",
    "",
    "**Status**: Draft",
    "",
    "## User Scenarios & Testing",
    "",
    "### User Story 1 - Export my leads (Priority: P1)",
    "",
    "A broker exports their leads.",
    "",
    "**Acceptance Scenarios**:",
    "",
    "1. **Given** a broker, **When** they press Export, **Then** a file downloads.",
];

/// Stdout of a `sj spec show <item>` that succeeds.
fn show(repo: &support::Repo, item: &str) -> String {
    let out = Command::cargo_bin("sj")
        .unwrap()
        .args(["spec", "show", item, "--root"])
        .arg(repo.path())
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    String::from_utf8(out).unwrap()
}

/// The ID of the first scenario in the delta spec of the open change `name`.
fn first_scenario_id(repo: &support::Repo, name: &str) -> String {
    let path = format!("openspec/changes/{name}/specs/{name}/spec.md");
    let spec =
        std::fs::read_to_string(repo.path().join(&path)).unwrap_or_else(|e| panic!("{path}: {e}"));
    spec.lines()
        .find_map(|l| l.strip_prefix("#### Scenario: "))
        .and_then(|l| l.split(' ').next())
        .unwrap_or_else(|| panic!("no scenario in {path}:\n{spec}"))
        .to_string()
}

#[test]
fn imp_028_a_feature_is_found_by_its_numbered_name() {
    let repo = specs_repo(&[
        ("002-history", EXPORT),
        ("193-some-feature", EXPORT),
        ("20260101-120000-export", EXPORT),
    ]);
    // `002-history` and the export have no `tasks.md`, so they are finished.
    repo.write("specs/193-some-feature/tasks.md", "- [ ] T001 Export\n");
    repo.commit("an open task");
    // Read the plan first: an imported feature is skipped afterwards.
    let v: serde_json::Value = serde_json::from_str(&output(repo.path(), &["--json"])).unwrap();
    let names: Vec<&str> = v["features"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|f| f["name"].as_str())
        .collect();
    assert_eq!(
        names,
        ["002-history", "193-some-feature", "20260101-120000-export"]
    );
    output(repo.path(), &["--write"]);

    for name in ["193-some-feature", "002-history"] {
        let out = show(&repo, name);
        assert!(out.starts_with(&format!("change {name}  ")), "{out}");
    }
    assert_eq!(
        first_scenario_id(&repo, "193-some-feature"),
        "SOMEFEATURE-001"
    );
}

#[test]
fn imp_029_a_prefix_is_configured_under_the_numbered_name() {
    let repo = specs_repo(&[("193-some-feature", EXPORT)]);
    repo.write("specs/193-some-feature/tasks.md", "- [ ] T001 Export\n");
    repo.write(
        "specjutsu.toml",
        "schema = 1\nspec_root = \"openspec\"\n\n\
         [ids.prefixes]\n193-some-feature = \"SF\"\nsome-feature = \"OLD\"\n",
    );
    repo.commit("an open task and prefixes");
    output(repo.path(), &["--write"]);

    assert_eq!(first_scenario_id(&repo, "193-some-feature"), "SF-001");
}

const OPEN_TASK: &str = "- [ ] T002 Ship it\n";

/// Write `specs/<folder>/spec.md` and its `tasks.md`.
fn write_feature(repo: &support::Repo, folder: &str, spec: &str, tasks: &str) {
    repo.write(&format!("specs/{folder}/spec.md"), spec);
    repo.write(&format!("specs/{folder}/tasks.md"), tasks);
}

/// A `spec.md` whose title is followed by `header`.
fn headed(header: &str) -> String {
    format!("# Feature Specification: Portal\n\n{header}\n")
}

/// The `finished` value `sj import speckit --json` gives each feature, by name.
fn finished(root: &Path) -> BTreeMap<String, bool> {
    finished_with(root, &["--json"])
}

/// [`finished`] for an import run with `args`, which must include `--json`.
fn finished_with(root: &Path, args: &[&str]) -> BTreeMap<String, bool> {
    let v: serde_json::Value = serde_json::from_str(&output(root, args)).unwrap();
    v["features"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| {
            (
                f["name"].as_str().unwrap().to_string(),
                f["finished"].as_bool().unwrap(),
            )
        })
        .collect()
}

#[test]
fn imp_030_a_complete_feature_with_open_tasks_is_history() {
    let repo = support::Repo::with_lib("");
    write_feature(
        &repo,
        "001-portal",
        &headed("**Created**: 2026-09-27\n**Status**: Complete"),
        OPEN_TASK,
    );
    repo.commit("spec kit project");
    let root = repo.path();

    let out = output(root, &["--write"]);
    assert!(out.contains("\n001-portal  finished  "), "{out}");
    assert!(root.join("openspec/specs/001-portal/spec.md").is_file());
    assert!(!root.join("openspec/changes/001-portal").exists());
    let archived = root.join("openspec/changes/archive/2026-09-27-001-portal/tasks.md");
    assert_eq!(
        std::fs::read(archived).unwrap(),
        std::fs::read(root.join("specs/001-portal/tasks.md")).unwrap()
    );
}

#[test]
fn imp_031_every_done_word_and_header_form_finishes_a_feature() {
    let repo = support::Repo::with_lib("");
    // The status is on the first line, behind a BOM, in a file with CRLF line endings.
    write_feature(
        &repo,
        "001-completed",
        "\u{feff}**Status:** Completed\r\n\r\n# Feature Specification: Portal\r\n",
        OPEN_TASK,
    );
    for (folder, line) in [
        ("002-done", "**Status**: done"),
        ("003-implemented", "**Status**: ✅ Implemented (v1.2)"),
        ("004-shipped", "**Status**: **Shipped**"),
        ("005-released", "**Status**: Released - 2026-05-01"),
        ("006-dated", "**Status**: Completed 2026-05-01"),
        ("007-merged", "**Status**: MERGED."),
        // Any leading characters that are neither letters nor digits.
        ("008-check-mark", "**Status**: ✔️ Done"),
        ("009-emoji", "**Status**: 🚀 Shipped"),
        ("010-emphasis", "**Status**: _Implemented_"),
        // After the word, any character that is neither a letter nor a digit.
        ("011-dash", "**Status**: Done — v2"),
        ("012-comma", "**Status**: Complete, see notes"),
        ("013-semicolon", "**Status**: Merged; PR 12"),
        ("014-colon", "**Status**: Done: all of it"),
    ] {
        write_feature(&repo, folder, &headed(line), OPEN_TASK);
    }
    repo.commit("spec kit project");

    let want: BTreeMap<String, bool> = [
        "001-completed",
        "002-done",
        "003-implemented",
        "004-shipped",
        "005-released",
        "006-dated",
        "007-merged",
        "008-check-mark",
        "009-emoji",
        "010-emphasis",
        "011-dash",
        "012-comma",
        "013-semicolon",
        "014-colon",
    ]
    .map(|name| (name.to_string(), true))
    .into();
    assert_eq!(finished(repo.path()), want);
}

#[test]
fn imp_032_any_other_status_leaves_the_task_boxes_to_decide() {
    let repo = support::Repo::with_lib("");
    let mut want = BTreeMap::new();
    for (folder, header) in [
        ("001-draft", "**Status**: Draft"),
        ("002-in-progress", "**Status**: In Progress"),
        ("003-pending", "**Status**: Complete pending review"),
        ("004-negated", "**Status**: Not implemented"),
        ("005-choice", "**Status**: Draft | Complete"),
        ("006-unchecked", "**Status**: [ ] Done"),
        ("007-struck", "**Status**: ~~Done~~ Reopened"),
        ("008-partial", "**Status**: Done in part"),
        ("009-second", "**Status**: Draft\n**Status**: Done"),
        ("010-below", "## Notes\n\n**Status**: Done"),
        ("011-fenced", "```\n**Status**: Done\n```"),
        ("012-none", ""),
        // A letter or a digit before the done word, or after it.
        ("015-numbered", "**Status**: 2 Done"),
        ("016-checked-box", "**Status**: [x] Done"),
        ("017-longer-word", "**Status**: Completely"),
        ("018-count", "**Status**: Done 3 of 5"),
    ] {
        write_feature(&repo, folder, &headed(header), OPEN_TASK);
        want.insert(folder.to_string(), false);
    }
    // Imported with them: a done status, and a feature whose boxes are all checked.
    write_feature(
        &repo,
        "013-complete",
        &headed("**Status**: Complete"),
        OPEN_TASK,
    );
    write_feature(
        &repo,
        "014-checked",
        &headed("**Status**: Draft"),
        "- [x] T002 Ship it\n",
    );
    want.insert("013-complete".to_string(), true);
    want.insert("014-checked".to_string(), true);
    repo.commit("spec kit project");

    assert_eq!(finished(repo.path()), want);
}

#[test]
fn imp_037_a_colon_inside_the_bold_dates_the_archive() {
    let repo = support::Repo::with_lib("");
    write_feature(
        &repo,
        "001-portal",
        &headed("**Created:** 2026-05-01\n**Status:** Completed"),
        OPEN_TASK,
    );
    repo.commit("spec kit project");

    output(repo.path(), &["--write"]);
    let archived = "openspec/changes/archive/2026-05-01-001-portal/tasks.md";
    assert!(
        repo.path().join(archived).is_file(),
        "no {archived}:\n{}",
        status(&repo)
    );
}

#[test]
fn imp_033_history_imports_every_feature_as_finished() {
    let repo = support::Repo::with_lib("");
    write_feature(
        &repo,
        "001-portal",
        &headed("**Created**: 2026-09-27\n**Status**: In Progress"),
        OPEN_TASK,
    );
    write_feature(
        &repo,
        "002-history",
        &headed("**Created**: 2026-09-27"),
        "- [ ] T001 Store it\n- [ ] T002 List it\n- [ ] T003 Show it\n",
    );
    repo.write(
        "docs/specs/003-export/spec.md",
        &headed("**Created**: 2026-09-27"),
    );
    repo.write("docs/specs/003-export/tasks.md", OPEN_TASK);
    repo.commit("spec kit project");
    let root = repo.path();
    let names = ["001-portal", "002-history"];

    let preview = output(root, &["--history"]);
    for name in names {
        let line = format!("\n{name}  finished  ");
        assert!(preview.contains(&line), "{preview}");
    }
    assert_eq!(status(&repo), "");

    let want: BTreeMap<String, bool> = names.map(|name| (name.to_string(), true)).into();
    assert_eq!(finished_with(root, &["--history", "--json"]), want);
    assert_eq!(status(&repo), "");

    let chosen = output(root, &["--specs", "docs/specs", "--history"]);
    assert!(chosen.contains("\n003-export  finished  "), "{chosen}");
    assert_eq!(status(&repo), "");

    let written = output(root, &["--history", "--write"]);
    for name in names {
        let line = format!("\n{name}  finished  ");
        assert!(written.contains(&line), "{written}");
        let spec = format!("openspec/specs/{name}/spec.md");
        assert!(root.join(&spec).is_file(), "{spec}");
        let change = format!("openspec/changes/{name}");
        assert!(!root.join(&change).exists(), "{change}");
        let archived = format!("openspec/changes/archive/2026-09-27-{name}/tasks.md");
        assert_eq!(
            std::fs::read(root.join(&archived)).unwrap_or_else(|e| panic!("{archived}: {e}")),
            std::fs::read(root.join(format!("specs/{name}/tasks.md"))).unwrap(),
            "{archived}"
        );
    }
    Command::cargo_bin("sj")
        .unwrap()
        .args(["status", "--root"])
        .arg(root)
        .assert()
        .success()
        .stdout(predicate::str::contains("no open changes\n"));
}

/// The Spec Kit fixture, where the unfinished `002-history` has tasks with and without a
/// scenario, behind a BOM and with CRLF line endings, and the unfinished `003-export` has only
/// an open task that names one.
fn legacy_tasks_repo() -> support::Repo {
    let repo = repo();
    repo.write(
        "specs/002-history/tasks.md",
        "\u{feff}- [x] T001 Set up\r\n\
         - [ ] T002 [US1] Ship it\r\n\
         - [ ] T003 Cover HISTORY-001\r\n\
         - [ ] T004 Notes (no-scenario: docs)\r\n",
    );
    write_feature(
        &repo,
        "003-export",
        &format!("{}\n", EXPORT.join("\n")),
        "- [ ] T001 Cover EXPORT-001\n",
    );
    repo.commit("tasks with and without a scenario");
    repo
}

/// Every `legacy-tasks.txt` under `openspec/changes/`, by path relative to the repository.
fn legacy_lists(root: &Path) -> BTreeMap<String, String> {
    fn walk(root: &Path, dir: &Path, out: &mut BTreeMap<String, String>) {
        for e in std::fs::read_dir(dir).unwrap() {
            let p = e.unwrap().path();
            if p.is_dir() {
                walk(root, &p, out);
            } else if p
                .file_name()
                .is_some_and(|n| n.eq_ignore_ascii_case("legacy-tasks.txt"))
            {
                let rel = p.strip_prefix(root).unwrap().to_string_lossy();
                out.insert(rel.replace('\\', "/"), std::fs::read_to_string(&p).unwrap());
            }
        }
    }
    let mut out = BTreeMap::new();
    walk(root, &root.join("openspec/changes"), &mut out);
    out
}

#[test]
fn imp_038_imported_tasks_dont_fail_validate() {
    let repo = legacy_tasks_repo();
    let root = repo.path();
    output(root, &["--write"]);

    let list = "openspec/changes/002-history/legacy-tasks.txt";
    let lists = legacy_lists(root);
    assert_eq!(lists.keys().collect::<Vec<_>>(), [list]);
    assert_eq!(
        lists[list].lines().collect::<Vec<_>>(),
        ["T001 Set up", "T002 [US1] Ship it"]
    );
    assert_eq!(
        std::fs::read(root.join("openspec/changes/002-history/tasks.md")).unwrap(),
        std::fs::read(root.join("specs/002-history/tasks.md")).unwrap()
    );
    // The other features were imported: one unfinished without a list, one finished.
    for tasks in [
        "openspec/changes/003-export/tasks.md",
        "openspec/changes/archive/2026-09-27-001-chrome-ai-agent/tasks.md",
    ] {
        assert!(root.join(tasks).is_file(), "{tasks}");
    }
    Command::cargo_bin("sj")
        .unwrap()
        .args(["spec", "validate", "--root"])
        .arg(root)
        .assert()
        .stdout(predicate::str::starts_with("validate: "))
        .stdout(predicate::str::contains("task names no scenario").not());

    let migrated = legacy_tasks_repo();
    Command::cargo_bin("sj")
        .unwrap()
        .args(["migrate", "--from", "speckit", "--write", "--root"])
        .arg(migrated.path())
        .assert()
        .stdout(predicate::str::starts_with("migrate: wrote speckit\n"));
    assert_eq!(legacy_lists(migrated.path()), lists);
}

#[test]
fn imp_039_a_source_file_in_the_way_of_the_task_list_stops_the_import() {
    let open = repo();
    open.write("specs/002-history/Legacy-Tasks.txt", "my own notes\n");
    open.commit("an unfinished feature with its own Legacy-Tasks.txt");
    let runs: [&[&str]; 3] = [
        &["import", "speckit"],
        &["import", "speckit", "--write", "--force"],
        &["migrate", "--from", "speckit", "--write"],
    ];
    for run in runs {
        let out = Command::cargo_bin("sj")
            .unwrap()
            .args(run)
            .arg("--root")
            .arg(open.path())
            .assert()
            .code(2)
            .get_output()
            .stderr
            .clone();
        let err = String::from_utf8(out).unwrap().replace('`', "");
        assert!(
            err.contains("specs/002-history/Legacy-Tasks.txt"),
            "{run:?}: stderr does not name the source file: {err}"
        );
        assert_eq!(status(&open), "", "{run:?}");
    }

    // A finished feature gets no list, so its own file is copied like any other.
    let finished = repo();
    let notes = "my own notes\r\n";
    finished.write("specs/001-chrome-ai-agent/legacy-tasks.txt", notes);
    finished.commit("a finished feature with its own legacy-tasks.txt");
    output(finished.path(), &["--write"]);
    let archived = "openspec/changes/archive/2026-09-27-001-chrome-ai-agent/legacy-tasks.txt";
    assert_eq!(
        std::fs::read(finished.path().join(archived)).unwrap(),
        notes.as_bytes()
    );
}
