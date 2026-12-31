//! The static skill check (specjutsu/changes/workflow-skills).

use std::path::Path;

use sj_adapters::skills::{self, Problem};

const SKILLS: [&str; 11] = [
    "sj-explore",
    "sj-propose",
    "sj-clarify",
    "sj-principles",
    "sj-apply",
    "sj-debug",
    "sj-review",
    "sj-verify",
    "sj-finish",
    "sj-retro",
    "sj-onboard",
];

const COVERAGE: &str = "| Tool | Item | Skill | Depth |
| --- | --- | --- | --- |
| Superpowers | brainstorming | sj-explore | brainstorming.md |
| Superpowers | writing-plans | sj-propose | SKILL.md |
| Superpowers | executing-plans | sj-apply | SKILL.md |
| Superpowers | test-driven-development | sj-apply | writing-good-tests.md |
| Superpowers | subagent-driven-development | sj-apply | task-reviewer-prompt.md |
| Superpowers | dispatching-parallel-agents | sj-apply | SKILL.md |
| Superpowers | systematic-debugging | sj-debug | root-cause-tracing.md |
| Superpowers | requesting-code-review | sj-review | SKILL.md |
| Superpowers | receiving-code-review | sj-review | SKILL.md |
| Superpowers | verification-before-completion | sj-verify | SKILL.md |
| Superpowers | finishing-a-development-branch | sj-finish | SKILL.md |
| Superpowers | using-git-worktrees | sj-finish | SKILL.md |
| OpenSpec | explore | sj-explore |
| OpenSpec | propose | sj-propose |
| OpenSpec | apply | sj-apply |
| OpenSpec | archive | sj-finish |
| OpenSpec | sync | sj-finish |
| OpenSpec | update | sj-propose |
| OpenSpec | onboard | sj-onboard |
| Spec Kit | constitution | sj-principles |
| Spec Kit | specify | sj-propose |
| Spec Kit | clarify | sj-clarify |
| Spec Kit | plan | sj-propose |
| Spec Kit | tasks | sj-propose |
| Spec Kit | analyze | sj-propose |
| Spec Kit | checklist | sj-review |
| Spec Kit | implement | sj-apply |
";

/// An onboarding body that satisfies SKILL-005..007.
const ONBOARD: &str = "Stop if `git status` shows uncommitted changes or \
`changes/sj-onboard-demo/` exists. Create the change `sj-onboard-demo` with `sj spec new`, \
run `sj test DEMO-001` red, then green, then `sj task done`, then `sj verify`. At the end, \
delete `changes/sj-onboard-demo/`, the demo test and the demo code. Don't archive it.";

/// An sj-apply body that satisfies SKILL-003 and SKILL-011.
const APPLY: &str = "Run `sj next` and give it to an implementer with `implementer-prompt.md`. \
Then send the task to a fresh reviewer subagent with `task-reviewer-prompt.md`. Findings go \
back to the implementer and then to a fresh re-reviewer with `re-review-prompt.md`, for at \
most 2 rounds. After approval, run `sj test AUTH-001` and `sj task done` yourself.";

/// An implementer prompt that satisfies SKILL-013.
const IMPLEMENTER: &str = "Run `sj test` red, then green. Never run `sj task done`. Report \
DONE, DONE_WITH_CONCERNS, BLOCKED or NEEDS_CONTEXT.\n";

/// A task-reviewer prompt that satisfies SKILL-012.
const REVIEWER: &str = "Read the scenario text. Don't trust the implementer's report. Run \
`git diff` and `sj verify`. Say whether the test would fail without the change. Answer \
APPROVED or CHANGES_REQUESTED.\n";

/// An sj-explore body that satisfies SKILL-019.
const EXPLORE: &str = "Run `sj status`. Go wide before narrowing: list many ideas, then cut \
them down. Use `brainstorming.md`.";

/// A brainstorming reference that satisfies SKILL-020.
const BRAINSTORMING: &str = "Present the design one section at a time. Run a YAGNI pass.\n";

/// The sections every discipline skill has (SKILL-014).
const DISCIPLINE: &str = "\n## Rationalizations\n\nNone.\n\n## Red flags\n\nNone.\n";

/// A body that satisfies every per-skill rule.
fn body(name: &str) -> String {
    let needs = match name {
        "sj-apply" => &format!("{APPLY} Read `writing-good-tests.md`.\n{DISCIPLINE}"),
        "sj-debug" => &format!(
            "Reproduce it with `sj test AUTH-001`. Trace it with `root-cause-tracing.md`, \
             guard it with `defense-in-depth.md`, and wait with `condition-based-waiting.md`. \
             After 3 failed fixes, question the design.\n{DISCIPLINE}"
        ),
        "sj-verify" => &format!(
            "Run `sj verify`. A subagent's report is not evidence.\n{DISCIPLINE}"
        ),
        "sj-finish" => "Run `sj verify`, then `sj spec archive`.",
        "sj-propose" => "Run `sj spec new`, then `sj spec validate` and `sj spec check`. Read principles.md and record each deviation in design.md.",
        "sj-clarify" => "Run `sj spec check`.",
        "sj-review" => "Read principles.md and record each deviation in design.md.",
        "sj-onboard" => ONBOARD,
        "sj-explore" => EXPLORE,
        _ => "Run `sj status`.",
    };
    format!("# {name}\n\n{needs}\n")
}

fn skill_md(name: &str, body: &str) -> String {
    let when = if name == "sj-explore" {
        "Use when brainstorming or testing the check."
    } else {
        "Use when testing the check."
    };
    format!("---\nname: {name}\ndescription: {when}\n---\n\n{body}")
}

fn put(root: &Path, rel: &str, content: &str) {
    let p = root.join(rel);
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, content).unwrap();
}

/// A skills folder that checks clean.
fn valid() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    for s in SKILLS {
        put(dir.path(), &format!("{s}/SKILL.md"), &skill_md(s, &body(s)));
    }
    put(dir.path(), "sj-apply/implementer-prompt.md", IMPLEMENTER);
    put(dir.path(), "sj-apply/task-reviewer-prompt.md", REVIEWER);
    put(
        dir.path(),
        "sj-apply/re-review-prompt.md",
        "Check each finding.\n",
    );
    put(
        dir.path(),
        "sj-apply/writing-good-tests.md",
        "# Good tests\n",
    );
    for f in [
        "root-cause-tracing.md",
        "defense-in-depth.md",
        "condition-based-waiting.md",
    ] {
        put(dir.path(), &format!("sj-debug/{f}"), "# Technique\n");
    }
    put(dir.path(), "sj-explore/brainstorming.md", BRAINSTORMING);
    put(dir.path(), "COVERAGE.md", COVERAGE);
    dir
}

fn messages(dir: &Path) -> Vec<String> {
    skills::check(dir)
        .unwrap()
        .iter()
        .map(Problem::to_string)
        .collect()
}

#[test]
fn skill_001_a_complete_fixture_checks_clean() {
    let dir = valid();
    assert_eq!(messages(dir.path()), Vec::<String>::new());
}

#[test]
fn skill_001_coverage_is_complete() {
    let dir = valid();
    let coverage = COVERAGE
        .replace(
            "| Superpowers | brainstorming | sj-explore | brainstorming.md |\n",
            "",
        )
        .replace("| OpenSpec | onboard | sj-onboard |\n", "")
        .replace(
            "| OpenSpec | sync | sj-finish |",
            "| OpenSpec | sync | sj-finish |\n| OpenSpec | sync | sj-apply |",
        )
        .replace(
            "| Spec Kit | plan | sj-propose |",
            "| Spec Kit | plan | sj-plan |",
        );
    put(dir.path(), "COVERAGE.md", &coverage);
    let got = messages(dir.path());
    for want in [
        "coverage: Superpowers brainstorming is not mapped",
        "coverage: OpenSpec onboard is not mapped",
        "coverage: OpenSpec sync is mapped twice",
        "coverage: Spec Kit plan maps to unknown skill sj-plan",
    ] {
        assert!(got.iter().any(|m| m == want), "{want}: {got:?}");
    }
}

#[test]
fn skill_001_a_missing_skill_or_coverage_file_fails() {
    let dir = valid();
    std::fs::remove_dir_all(dir.path().join("sj-clarify")).unwrap();
    std::fs::remove_dir_all(dir.path().join("sj-onboard")).unwrap();
    std::fs::remove_file(dir.path().join("COVERAGE.md")).unwrap();
    let got = messages(dir.path());
    assert!(
        got.iter().any(|m| m == "sj-onboard: missing SKILL.md"),
        "{got:?}"
    );
    assert!(
        got.iter().any(|m| m == "sj-clarify: missing SKILL.md"),
        "{got:?}"
    );
    assert!(
        got.iter().any(|m| m == "coverage: missing COVERAGE.md"),
        "{got:?}"
    );
}

#[test]
fn skill_002_an_oversized_or_foreign_skill_fails_the_check() {
    let dir = valid();
    let big = format!("{}{}", body("sj-propose"), "x".repeat(7000));
    put(
        dir.path(),
        "sj-propose/SKILL.md",
        &skill_md("sj-propose", &big),
    );
    put(
        dir.path(),
        "sj-apply/SKILL.md",
        &skill_md(
            "sj-apply",
            &format!("{}\nThen run `openspec status`.\n", body("sj-apply")),
        ),
    );
    let got = messages(dir.path());
    let n = big.len();
    assert!(
        got.iter()
            .any(|m| m == &format!("sj-propose: body is {n} bytes (limit 6000)")),
        "{got:?}"
    );
    assert!(
        got.iter()
            .any(|m| m == "sj-apply: names a foreign command (openspec status)"),
        "{got:?}"
    );
}

#[test]
fn skill_002_other_foreign_commands_and_bad_frontmatter() {
    let dir = valid();
    put(
        dir.path(),
        "sj-explore/SKILL.md",
        &skill_md(
            "sj-explore",
            "Use /speckit.plan, then superpowers:brainstorming. Specs use OpenSpec's format.\n",
        ),
    );
    put(
        dir.path(),
        "sj-debug/SKILL.md",
        "---\nname: debug\ndescription: Debugging.\n---\n\nRun `sj test`.\n",
    );
    put(dir.path(), "sj-verify/SKILL.md", "Run `sj verify`.\n");
    let got = messages(dir.path());
    for want in [
        "sj-explore: names a foreign command (/speckit)",
        "sj-explore: names a foreign command (superpowers:)",
        "sj-debug: name is debug, expected sj-debug",
        "sj-debug: description does not say when to use it",
        "sj-verify: no frontmatter",
    ] {
        assert!(got.iter().any(|m| m == want), "{want}: {got:?}");
    }
    // Naming the format is fine; only its commands are foreign.
    assert!(!got.iter().any(|m| m.contains("(OpenSpec")), "{got:?}");
}

#[test]
fn skill_003_each_skill_names_its_required_commands() {
    let dir = valid();
    put(
        dir.path(),
        "sj-apply/SKILL.md",
        &skill_md("sj-apply", "Run `sj next` and `sj test AUTH-001`.\n"),
    );
    put(
        dir.path(),
        "sj-finish/SKILL.md",
        &skill_md("sj-finish", "Open the PR.\n"),
    );
    let got = messages(dir.path());
    for want in [
        "sj-apply: does not name `sj task done`",
        "sj-finish: does not name `sj verify`",
        "sj-finish: does not name `sj spec archive`",
    ] {
        assert!(got.iter().any(|m| m == want), "{want}: {got:?}");
    }
    assert!(
        !got.iter().any(|m| m == "sj-apply: does not name `sj next`"),
        "{got:?}"
    );
}

#[test]
fn skill_004_planning_and_review_reference_the_principles_file() {
    let dir = valid();
    put(
        dir.path(),
        "sj-review/SKILL.md",
        &skill_md("sj-review", "Review the diff.\n"),
    );
    put(
        dir.path(),
        "sj-propose/SKILL.md",
        &skill_md(
            "sj-propose",
            "Run `sj spec new`, `sj spec validate` and `sj spec check`. Read principles.md.\n",
        ),
    );
    let got = messages(dir.path());
    for want in [
        "sj-review: does not name principles.md",
        "sj-review: does not record deviations in design.md",
        "sj-propose: does not record deviations in design.md",
    ] {
        assert!(got.iter().any(|m| m == want), "{want}: {got:?}");
    }
}

#[test]
fn skill_001_this_repos_skills_check_clean() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../skills");
    for s in SKILLS {
        assert!(dir.join(s).join("SKILL.md").is_file(), "{s} is not shipped");
    }
    assert_eq!(messages(&dir), Vec::<String>::new());
}

#[test]
fn skill_002_this_repos_skill_bodies_are_within_the_limit() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../skills");
    for s in SKILLS {
        let text = std::fs::read_to_string(dir.join(s).join("SKILL.md")).unwrap();
        assert!(text.len() <= 6000 + 400, "{s}: {} bytes", text.len());
    }
}

#[test]
fn skill_001_openspec_onboard_maps_to_sj_onboard() {
    let dir = valid();
    let coverage = COVERAGE.replace("| OpenSpec | onboard | sj-onboard |\n", "");
    put(dir.path(), "COVERAGE.md", &coverage);
    std::fs::remove_dir_all(dir.path().join("sj-onboard")).unwrap();
    let got = messages(dir.path());
    for want in [
        "coverage: OpenSpec onboard is not mapped",
        "sj-onboard: missing SKILL.md",
    ] {
        assert!(got.iter().any(|m| m == want), "{want}: {got:?}");
    }
}

fn onboard(body: &str) -> Vec<String> {
    let dir = valid();
    put(
        dir.path(),
        "sj-onboard/SKILL.md",
        &skill_md("sj-onboard", body),
    );
    messages(dir.path())
}

// spec: SKILL-005
#[test]
fn skill_005_onboard_names_the_full_loop() {
    let got = onboard("Run `sj verify`, then `sj spec new`, then `sj test`.\n");
    for want in [
        "sj-onboard: does not name `sj task done`",
        "sj-onboard: names `sj verify` before `sj spec new`",
        "sj-onboard: does not name the scratch change sj-onboard-demo",
    ] {
        assert!(got.iter().any(|m| m == want), "{want}: {got:?}");
    }
    assert!(!onboard(ONBOARD).iter().any(|m| m.starts_with("sj-onboard")));
}

// spec: SKILL-006
#[test]
fn skill_006_onboard_cleans_up_after_itself() {
    let got = onboard(&ONBOARD.replace(
        "At the end, delete `changes/sj-onboard-demo/`, the demo test and the demo code. Don't archive it.",
        "At the end, run `sj spec archive sj-onboard-demo`.",
    ));
    for want in [
        "sj-onboard: does not delete changes/sj-onboard-demo/, the demo test and the demo code",
        "sj-onboard: runs `sj spec archive`",
    ] {
        assert!(got.iter().any(|m| m == want), "{want}: {got:?}");
    }
}

// spec: SKILL-007
#[test]
fn skill_007_onboard_refuses_a_dirty_start() {
    let got = onboard(&ONBOARD.replace(
        "Stop if `git status` shows uncommitted changes or `changes/sj-onboard-demo/` exists. ",
        "",
    ));
    assert!(
        got.iter().any(|m| m
            == "sj-onboard: does not stop on uncommitted changes or an existing sj-onboard-demo"),
        "{got:?}"
    );
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../skills");
    let text = std::fs::read_to_string(dir.join("sj-onboard/SKILL.md")).unwrap();
    assert!(text.len() <= 6000 + 400, "{} bytes", text.len());
    assert_eq!(messages(&dir), Vec::<String>::new());
}

/// A setup skill body that satisfies SKILL-008 and SKILL-009.
const SETUP: &str = "Run `sj --version`. If it is missing, ask the user, then run `install.sh`, \
or `cargo install specjutsu` on Windows. Keep an existing `specjutsu.toml`. Run `sj adopt` on \
an existing project, then `sj init --agents auto`, then `sj doctor` and `sj status`.";

fn setup(body: &str) -> Vec<String> {
    let dir = tempfile::tempdir().unwrap();
    put(
        dir.path(),
        "specjutsu/SKILL.md",
        &skill_md("specjutsu", body),
    );
    skills::check_setup(dir.path())
        .unwrap()
        .iter()
        .map(Problem::to_string)
        .collect()
}

#[test]
fn skill_008_the_setup_skill_names_the_setup_steps_in_order() {
    assert_eq!(setup(SETUP), Vec::<String>::new());
    let got = setup(&SETUP.replace("`sj doctor` and ", ""));
    assert!(
        got.contains(&"specjutsu: does not name `sj doctor`".to_string()),
        "{got:?}"
    );
    let swapped = "Ask the user. Keep `specjutsu.toml`. Run `sj --version`, `install.sh`, \
`cargo install specjutsu`, `sj init --agents auto`, then `sj adopt`, `sj doctor`, `sj status`.";
    let got = setup(swapped);
    assert!(
        got.contains(&"specjutsu: names `sj init --agents` before `sj adopt`".to_string()),
        "{got:?}"
    );
    let got = setup(&SETUP.replace("`cargo install specjutsu`", "a build from source"));
    assert!(
        got.contains(&"specjutsu: does not name `cargo install specjutsu`".to_string()),
        "{got:?}"
    );
    let dir = tempfile::tempdir().unwrap();
    let got: Vec<String> = skills::check_setup(dir.path())
        .unwrap()
        .iter()
        .map(Problem::to_string)
        .collect();
    assert_eq!(got, vec!["specjutsu: missing SKILL.md".to_string()]);
}

#[test]
fn skill_009_the_setup_skill_never_forces() {
    let got = setup(&format!("{SETUP} If that fails, run `sj init --force`."));
    assert!(
        got.contains(&"specjutsu: passes `--force`".to_string()),
        "{got:?}"
    );
    let got = setup(
        &SETUP
            .replace("ask the user, then ", "")
            .replace("Keep an existing `specjutsu.toml`. ", ""),
    );
    assert!(
        got.contains(&"specjutsu: does not ask before installing".to_string()),
        "{got:?}"
    );
    assert!(
        got.contains(&"specjutsu: does not keep an existing specjutsu.toml".to_string()),
        "{got:?}"
    );
}

#[test]
fn skill_008_this_repos_setup_skill_checks_clean() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../skills");
    let got: Vec<String> = skills::check_setup(&dir)
        .unwrap()
        .iter()
        .map(Problem::to_string)
        .collect();
    assert_eq!(got, Vec::<String>::new());
    let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/skills/specjutsu");
    assert!(!assets.exists(), "the setup skill must not be embedded");
}

// spec: SKILL-010
#[test]
fn skill_010_a_missing_unnamed_or_oversized_reference_fails_the_check() {
    let dir = valid();
    put(
        dir.path(),
        "sj-debug/SKILL.md",
        &skill_md(
            "sj-debug",
            &format!(
                "{}\nTrace it back with `root-cause-tracing.md`, then add checks from \
                 [defense in depth](defense-in-depth.md). Record it in design.md.\n",
                body("sj-debug")
            ),
        ),
    );
    std::fs::remove_file(dir.path().join("sj-debug/root-cause-tracing.md")).unwrap();
    put(dir.path(), "sj-debug/notes.md", "# Notes\n");
    put(
        dir.path(),
        "sj-debug/defense-in-depth.md",
        &"x".repeat(9000),
    );
    let got = messages(dir.path());
    for want in [
        "sj-debug: names missing reference root-cause-tracing.md",
        "sj-debug: reference notes.md is not named in SKILL.md",
        "sj-debug: reference defense-in-depth.md is 9000 bytes (limit 8000)",
    ] {
        assert!(got.iter().any(|m| m == want), "{want}: {got:?}");
    }
    assert!(
        !got.iter().any(|m| m.contains("design.md")),
        "project files are not references: {got:?}"
    );
}

/// Not linked to a scenario: it passes on the base branch too, and only guards SKILL-010's
/// rule against false positives.
#[test]
fn named_references_within_the_limit_check_clean() {
    let dir = valid();
    put(
        dir.path(),
        "sj-debug/SKILL.md",
        &skill_md(
            "sj-debug",
            &format!("{}\nSee `root-cause-tracing.md`.\n", body("sj-debug")),
        ),
    );
    put(dir.path(), "sj-debug/root-cause-tracing.md", "# Tracing\n");
    assert_eq!(messages(dir.path()), Vec::<String>::new());
}

// spec: SKILL-002
#[test]
fn skill_002_a_foreign_command_in_a_reference_fails_the_check() {
    let dir = valid();
    put(
        dir.path(),
        "sj-debug/SKILL.md",
        &skill_md(
            "sj-debug",
            &format!("{}\nSee `root-cause-tracing.md`.\n", body("sj-debug")),
        ),
    );
    put(
        dir.path(),
        "sj-debug/root-cause-tracing.md",
        "Then run `openspec status`.\n",
    );
    let got = messages(dir.path());
    assert!(
        got.iter()
            .any(|m| m
                == "sj-debug: root-cause-tracing.md names a foreign command (openspec status)"),
        "{got:?}"
    );
}

fn has(got: &[String], want: &str) -> bool {
    got.iter().any(|m| m == want)
}

// spec: SKILL-011
#[test]
fn skill_011_sj_apply_names_the_per_task_review_loop() {
    let dir = valid();
    std::fs::remove_file(dir.path().join("sj-apply/task-reviewer-prompt.md")).unwrap();
    std::fs::remove_file(dir.path().join("sj-apply/re-review-prompt.md")).unwrap();
    put(
        dir.path(),
        "sj-apply/SKILL.md",
        &skill_md(
            "sj-apply",
            "Run `sj next`, give it to an implementer with `implementer-prompt.md`, then \
             review each diff yourself. Run `sj test AUTH-001`, then `sj task done`.\n",
        ),
    );
    let got = messages(dir.path());
    for want in [
        "sj-apply: does not name task-reviewer-prompt.md",
        "sj-apply: does not name re-review-prompt.md",
        "sj-apply: does not send each task to a fresh reviewer subagent",
        "sj-apply: does not limit the fix loop to 2 rounds",
    ] {
        assert!(has(&got, want), "{want}: {got:?}");
    }
    let shipped = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../skills");
    let got = messages(&shipped);
    assert!(!got.iter().any(|m| m.starts_with("sj-apply")), "{got:?}");
    assert!(shipped.join("sj-apply/task-reviewer-prompt.md").is_file());
    assert!(shipped.join("sj-apply/re-review-prompt.md").is_file());
}

/// Not linked to a scenario: it passes on the base branch too, and only guards SKILL-011's
/// phrase matching against line breaks and case.
#[test]
fn review_phrases_match_across_line_breaks_and_case() {
    let dir = valid();
    put(
        dir.path(),
        "sj-apply/SKILL.md",
        &skill_md(
            "sj-apply",
            &body("sj-apply").replace("fresh reviewer subagent", "Fresh\n  reviewer\nsubagent"),
        ),
    );
    assert_eq!(messages(dir.path()), Vec::<String>::new());
}

// spec: SKILL-012
#[test]
fn skill_012_the_task_reviewer_works_from_evidence() {
    let dir = valid();
    put(
        dir.path(),
        "sj-apply/task-reviewer-prompt.md",
        "Read the implementer's summary and check `git diff`. Answer APPROVED or \
         CHANGES_REQUESTED, and say whether the test would fail without the change.\n",
    );
    let got = messages(dir.path());
    for want in [
        "sj-apply: task-reviewer-prompt.md does not name sj verify",
        "sj-apply: task-reviewer-prompt.md does not say to ignore the implementer's report",
    ] {
        assert!(has(&got, want), "{want}: {got:?}");
    }
    put(
        dir.path(),
        "sj-apply/task-reviewer-prompt.md",
        &REVIEWER
            .replace("APPROVED or CHANGES_REQUESTED", "yes or no")
            .replace("Read the scenario text. ", ""),
    );
    let got = messages(dir.path());
    for want in [
        "sj-apply: task-reviewer-prompt.md does not name APPROVED",
        "sj-apply: task-reviewer-prompt.md does not name CHANGES_REQUESTED",
        "sj-apply: task-reviewer-prompt.md does not name the scenario text",
    ] {
        assert!(has(&got, want), "{want}: {got:?}");
    }
    let shipped = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../skills");
    let got = messages(&shipped);
    assert!(
        !got.iter()
            .any(|m| m.starts_with("sj-apply: task-reviewer-prompt.md")),
        "{got:?}"
    );
}

// spec: SKILL-013
#[test]
fn skill_013_the_implementer_reports_a_status_and_never_closes_the_task() {
    let dir = valid();
    put(
        dir.path(),
        "sj-apply/implementer-prompt.md",
        &IMPLEMENTER.replace("Never run `sj task done`.", "Then run `sj task done`."),
    );
    let got = messages(dir.path());
    assert!(
        has(&got, "sj-apply: implementer-prompt.md runs sj task done"),
        "{got:?}"
    );
    put(
        dir.path(),
        "sj-apply/implementer-prompt.md",
        &IMPLEMENTER.replace("DONE, DONE_WITH", "DONE_WITH"),
    );
    let got = messages(dir.path());
    assert!(
        has(&got, "sj-apply: implementer-prompt.md does not name DONE"),
        "the `done` in `sj task done` is not the DONE status: {got:?}"
    );
    put(
        dir.path(),
        "sj-apply/implementer-prompt.md",
        "Run `sj test`.\n",
    );
    let got = messages(dir.path());
    assert!(
        has(
            &got,
            "sj-apply: implementer-prompt.md does not name NEEDS_CONTEXT"
        ),
        "{got:?}"
    );
    let shipped = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../skills/sj-apply");
    let text = std::fs::read_to_string(shipped.join("implementer-prompt.md")).unwrap();
    for want in [
        "sj test",
        "DONE",
        "DONE_WITH_CONCERNS",
        "BLOCKED",
        "NEEDS_CONTEXT",
    ] {
        assert!(
            text.contains(want),
            "shipped implementer prompt lacks {want}"
        );
    }
}

fn with_body(dir: &Path, name: &str, body: &str) {
    put(dir, &format!("{name}/SKILL.md"), &skill_md(name, body));
}

// spec: SKILL-014
#[test]
fn skill_014_a_discipline_skill_without_its_sections_fails_the_check() {
    let dir = valid();
    with_body(
        dir.path(),
        "sj-debug",
        &body("sj-debug").replace("## Red flags", "## Flags"),
    );
    with_body(
        dir.path(),
        "sj-verify",
        &body("sj-verify").replace("## Rationalizations", "## Excuses"),
    );
    with_body(
        dir.path(),
        "sj-apply",
        &body("sj-apply").replace(" Read `writing-good-tests.md`.", ""),
    );
    std::fs::remove_file(dir.path().join("sj-apply/writing-good-tests.md")).unwrap();
    let got = messages(dir.path());
    for want in [
        "sj-debug: has no ## Red flags section",
        "sj-verify: has no ## Rationalizations section",
        "sj-apply: does not name writing-good-tests.md",
    ] {
        assert!(has(&got, want), "{want}: {got:?}");
    }
    let shipped = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../skills");
    let got = messages(&shipped);
    assert!(
        !got.iter()
            .any(|m| m.contains("section") || m.contains("writing-good-tests")),
        "{got:?}"
    );
}

// spec: SKILL-015
#[test]
fn skill_015_sj_debug_names_its_techniques_and_the_three_fix_rule() {
    let dir = valid();
    with_body(
        dir.path(),
        "sj-debug",
        &body("sj-debug")
            .replace(", and wait with `condition-based-waiting.md`", "")
            .replace("After 3 failed fixes, question the design.", "Keep trying."),
    );
    std::fs::remove_file(dir.path().join("sj-debug/condition-based-waiting.md")).unwrap();
    let got = messages(dir.path());
    for want in [
        "sj-debug: does not name condition-based-waiting.md",
        "sj-debug: does not question the design after 3 failed fixes",
    ] {
        assert!(has(&got, want), "{want}: {got:?}");
    }
    let shipped = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../skills");
    let got = messages(&shipped);
    assert!(!got.iter().any(|m| m.starts_with("sj-debug")), "{got:?}");
    for f in [
        "root-cause-tracing.md",
        "defense-in-depth.md",
        "condition-based-waiting.md",
    ] {
        assert!(
            shipped.join("sj-debug").join(f).is_file(),
            "{f} is not shipped"
        );
    }
}

// spec: SKILL-016
#[test]
fn skill_016_sj_verify_does_not_trust_a_subagents_report() {
    let dir = valid();
    with_body(
        dir.path(),
        "sj-verify",
        &body("sj-verify").replace(" A subagent's report is not evidence.", ""),
    );
    let got = messages(dir.path());
    assert!(
        has(
            &got,
            "sj-verify: does not say a subagent's report is not evidence"
        ),
        "{got:?}"
    );
    let shipped = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../skills");
    let got = messages(&shipped);
    assert!(!got.iter().any(|m| m.starts_with("sj-verify")), "{got:?}");
}

// spec: SKILL-017
#[test]
fn skill_017_a_depth_file_that_does_not_exist_fails_the_check() {
    let dir = valid();
    let coverage = COVERAGE
        .replace(
            "| systematic-debugging | sj-debug | root-cause-tracing.md |",
            "| systematic-debugging | sj-debug | root-cause.md |",
        )
        .replace(
            "| verification-before-completion | sj-verify | SKILL.md |",
            "| verification-before-completion | sj-verify | |",
        )
        .replace(
            "| brainstorming | sj-explore | brainstorming.md |",
            "| brainstorming | sj-explore | ../sj-apply/SKILL.md |",
        );
    put(dir.path(), "COVERAGE.md", &coverage);
    let got = messages(dir.path());
    for want in [
        "coverage: Superpowers systematic-debugging depth sj-debug/root-cause.md does not exist",
        "coverage: Superpowers verification-before-completion has no depth",
        "coverage: Superpowers brainstorming depth sj-explore/../sj-apply/SKILL.md is not in the skill folder",
    ] {
        assert!(has(&got, want), "{want}: {got:?}");
    }
    assert!(
        !got.iter()
            .any(|m| m.contains("OpenSpec") || m.contains("Spec Kit")),
        "OpenSpec and Spec Kit rows need no depth: {got:?}"
    );
    let shipped = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../skills");
    let text = std::fs::read_to_string(shipped.join("COVERAGE.md")).unwrap();
    assert!(
        text.contains("| Tool | Item | Skill | Depth |"),
        "shipped COVERAGE.md has no Depth column"
    );
    assert!(
        text.contains("| Superpowers | systematic-debugging | sj-debug | root-cause-tracing.md |"),
        "shipped COVERAGE.md lacks the debugging depth"
    );
    assert_eq!(messages(&shipped), Vec::<String>::new());
}

// spec: SKILL-018
#[test]
fn skill_018_brainstorming_triggers_sj_explore() {
    let dir = valid();
    put(
        dir.path(),
        "sj-explore/SKILL.md",
        &format!(
            "---\nname: sj-explore\ndescription: Use when an idea is vague.\n---\n\n{EXPLORE}\n"
        ),
    );
    let got = messages(dir.path());
    assert!(
        has(&got, "sj-explore: description does not name brainstorming"),
        "{got:?}"
    );
    let shipped = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../skills");
    let got = messages(&shipped);
    assert!(!got.iter().any(|m| m.starts_with("sj-explore")), "{got:?}");
}

// spec: SKILL-019
#[test]
fn skill_019_sj_explore_goes_wide_before_narrowing() {
    let dir = valid();
    with_body(
        dir.path(),
        "sj-explore",
        "Run `sj status`. Give two or three approaches.\n",
    );
    std::fs::remove_file(dir.path().join("sj-explore/brainstorming.md")).unwrap();
    let got = messages(dir.path());
    for want in [
        "sj-explore: does not go wide before narrowing",
        "sj-explore: does not name brainstorming.md",
    ] {
        assert!(has(&got, want), "{want}: {got:?}");
    }
}

// spec: SKILL-020
#[test]
fn skill_020_the_brainstorming_reference_carries_the_technique() {
    let dir = valid();
    put(
        dir.path(),
        "sj-explore/brainstorming.md",
        "List ideas, then show the whole design at once.\n",
    );
    let got = messages(dir.path());
    for want in [
        "sj-explore: brainstorming.md does not name YAGNI",
        "sj-explore: brainstorming.md does not present the design one section at a time",
    ] {
        assert!(has(&got, want), "{want}: {got:?}");
    }
    let shipped = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../skills");
    let text = std::fs::read_to_string(shipped.join("COVERAGE.md")).unwrap();
    assert!(
        text.contains("| Superpowers | brainstorming | sj-explore | brainstorming.md |"),
        "shipped COVERAGE.md lacks the brainstorming depth"
    );
    assert!(shipped.join("sj-explore/brainstorming.md").is_file());
    assert_eq!(messages(&shipped), Vec::<String>::new());
}

// spec: SKILL-021
#[test]
fn skill_021_sj_propose_names_the_infer_workflow() {
    let (_, text) = sj_adapters::claude::SKILLS
        .iter()
        .find(|(name, _)| *name == "sj-propose")
        .unwrap();
    let start = text
        .find("\n## From existing tests")
        .expect("sj-propose has no `From existing tests` section");
    let rest = &text[start + 1..];
    let section = match rest[3..].find("\n## ") {
        Some(end) => &rest[..end + 3],
        None => rest,
    };
    for want in [
        "sj spec infer",
        "--write",
        "[NEEDS CLARIFICATION",
        "sj spec check",
    ] {
        assert!(section.contains(want), "section lacks {want}: {section}");
    }
    assert!(
        section.to_lowercase().contains("replace"),
        "section does not say to replace the markers: {section}"
    );
    assert!(
        section.contains("the test"),
        "section does not point at the test: {section}"
    );
}

// spec: SKILL-022
#[test]
fn skill_022_the_skills_name_for_all_and_the_property_libraries() {
    let skill = |want: &str| {
        sj_adapters::claude::SKILLS
            .iter()
            .find(|(name, _)| *name == want)
            .unwrap()
            .1
    };
    let propose = skill("sj-propose");
    assert!(
        propose.contains("\n- **FOR ALL** "),
        "sj-propose shows no `- **FOR ALL**` step"
    );
    let apply = skill("sj-apply");
    for want in [
        "FOR ALL",
        "proptest",
        "Hypothesis",
        "fast-check",
        "`not-property`",
    ] {
        assert!(apply.contains(want), "sj-apply lacks {want}");
    }
    assert_eq!(
        messages(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../skills")
                .as_path()
        ),
        Vec::<String>::new()
    );
}

// spec: SKILL-023
#[test]
fn skill_023_sj_propose_shows_a_files_line_under_a_task_group() {
    let (_, text) = sj_adapters::claude::SKILLS
        .iter()
        .find(|(name, _)| *name == "sj-propose")
        .unwrap();
    let start = text
        .find("\n## 5. tasks.md")
        .expect("sj-propose has no `5. tasks.md` section");
    let rest = &text[start + 1..];
    let section = match rest[3..].find("\n## 6.") {
        Some(end) => &rest[..end + 3],
        None => rest,
    };
    let lines: Vec<&str> = section.lines().collect();
    assert!(
        lines
            .windows(2)
            .any(|w| w[0].starts_with("## ") && w[1].starts_with("Files: ")),
        "the tasks.md example has no `Files:` line directly under a `## ` group: {section}"
    );
    for want in ["sj watch", "out of scope"] {
        assert!(section.contains(want), "section lacks {want}: {section}");
    }
}

// spec: SKILL-024
#[test]
fn skill_024_sj_propose_explains_the_assumed_marker() {
    let (_, text) = sj_adapters::claude::SKILLS
        .iter()
        .find(|(name, _)| *name == "sj-propose")
        .unwrap();
    assert!(
        text.lines().any(|l| {
            l.strip_prefix("#### Scenario: ")
                .and_then(|rest| rest.split_once(' '))
                .is_some_and(|(_, after_id)| after_id.starts_with("[assumed] "))
        }),
        "sj-propose shows no `#### Scenario:` heading with `[assumed]` after the ID"
    );
    for want in ["fixture", "real sample", "sj verify"] {
        assert!(text.contains(want), "sj-propose lacks {want}");
    }
}

// spec: SKILL-025
#[test]
fn skill_025_sj_clarify_asks_whether_outside_contracts_are_confirmed() {
    let (_, text) = sj_adapters::claude::SKILLS
        .iter()
        .find(|(name, _)| *name == "sj-clarify")
        .unwrap();
    assert!(
        text.contains("outside contract"),
        "sj-clarify does not mention outside contracts"
    );
    assert!(
        text.contains("ask whether it has been confirmed"),
        "sj-clarify does not ask whether each outside contract is confirmed"
    );
    assert!(
        text.contains("`[assumed]`"),
        "sj-clarify does not name `[assumed]`"
    );
}

// spec: SKILL-026
#[test]
fn skill_026_sj_propose_refuses_no_scenario_for_a_decision() {
    let (_, text) = sj_adapters::claude::SKILLS
        .iter()
        .find(|(name, _)| *name == "sj-propose")
        .unwrap();
    let start = text
        .find("\n## 5. tasks.md")
        .expect("sj-propose has no `5. tasks.md` section");
    let rest = &text[start + 1..];
    let end = rest
        .find("\n## 6.")
        .expect("sj-propose has no section after tasks.md");
    // Phrases match across line breaks.
    let section = rest[..end].split_whitespace().collect::<Vec<_>>().join(" ");
    for want in [
        "task that makes a decision is never `(no-scenario: …)`",
        "which source wins",
        "default or fallback order",
        "branch on an environment variable or flag",
        "the dev server prefers the export when both are set",
    ] {
        assert!(section.contains(want), "section lacks {want}: {section}");
    }
}

// spec: SKILL-027
#[test]
fn skill_027_sj_clarify_reads_no_scenario_tasks_for_hidden_decisions() {
    let (_, text) = sj_adapters::claude::SKILLS
        .iter()
        .find(|(name, _)| *name == "sj-clarify")
        .unwrap();
    let start = text
        .find("\n## 1. List the questions")
        .expect("sj-clarify has no `1. List the questions` section");
    let rest = &text[start + 1..];
    let end = rest
        .find("\n## 2.")
        .expect("sj-clarify has no section after listing the questions");
    // Phrases match across line breaks.
    let section = rest[..end].split_whitespace().collect::<Vec<_>>().join(" ");
    for want in [
        "Read each `(no-scenario: …)` task in the change for a hidden decision",
        "Add a scenario for each one that no scenario already describes, without an ID as in step 3 (`sj ids --write`)",
        "If the user hasn't made the decision, put a `[NEEDS CLARIFICATION: …]` marker in its scenario",
    ] {
        assert!(section.contains(want), "section lacks {want}: {section}");
    }
    let description = text
        .lines()
        .find(|l| l.starts_with("description:"))
        .expect("sj-clarify has no description");
    for want in [
        "Use when a change has open questions",
        "or when any of its tasks is marked `no-scenario`",
    ] {
        assert!(
            description.contains(want),
            "description lacks {want}: {description}"
        );
    }
}

/// The `## Infrastructure scenarios` section of `sj-apply/writing-good-tests.md`, lowercased
/// with its whitespace collapsed, so a match doesn't depend on line wrapping.
fn infrastructure_section() -> String {
    let (_, _, text) = sj_adapters::claude::REFERENCES
        .iter()
        .find(|(skill, file, _)| *skill == "sj-apply" && *file == "writing-good-tests.md")
        .unwrap();
    let start = text
        .find("\n## Infrastructure scenarios\n")
        .expect("writing-good-tests.md has no `## Infrastructure scenarios` section");
    let rest = &text[start + 1..];
    let section = match rest[3..].find("\n## ") {
        Some(end) => &rest[..end + 3],
        None => rest,
    };
    section
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

// spec: SKILL-029
#[test]
fn skill_029_infra_scenarios_are_proven_by_template_assertions() {
    let section = infrastructure_section();
    for want in [
        "`template.fromstack`",
        "`hasresourceproperties`",
        "`terraform show -json`",
        "assert the properties the scenario names",
        "don't snapshot the whole template",
    ] {
        assert!(
            section.contains(want),
            "the infrastructure section lacks {want:?}: {section}"
        );
    }
}

// spec: SKILL-028
#[test]
fn skill_028_a_no_scenario_task_that_edits_source_goes_to_a_reviewer() {
    let (_, skill) = sj_adapters::claude::SKILLS
        .iter()
        .find(|(name, _)| *name == "sj-apply")
        .unwrap();
    let reference = |name: &str| {
        let (_, _, text) = sj_adapters::claude::REFERENCES
            .iter()
            .find(|(skill, file, _)| *skill == "sj-apply" && *file == name)
            .unwrap();
        *text
    };
    // The text from `from` up to `to`, with line breaks collapsed; empty if either is missing.
    let between = |text: &str, from: &str, to: &str| {
        let rest = text.find(from).map_or("", |start| &text[start..]);
        let part = rest.find(to).map_or("", |end| &rest[..end]);
        part.split_whitespace().collect::<Vec<_>>().join(" ")
    };
    let mut missing = Vec::new();

    let reviewer = reference("task-reviewer-prompt.md");
    let re_review = reference("re-review-prompt.md");
    let implementer = reference("implementer-prompt.md");
    let placeholder = "<sj next output>";
    for (text, from, to, wants) in [
        (
            *skill,
            "## Tasks with no scenario",
            "## Final review",
            &["Always review a `(no-scenario: …)` task that edits source files, whatever its stated reason"][..],
        ),
        (
            reviewer,
            "You are reviewing",
            "## Gather the evidence",
            &[
                "If the task has no scenario, work from the task line instead",
                placeholder,
            ],
        ),
        (
            reviewer,
            "## Gather the evidence",
            "## Check, in this order",
            &["If the task has no scenario, read the change's `specs/` and `<spec_root>/specs/` for one that describes a decision before you report it."],
        ),
        (
            reviewer,
            "1. **The test proves",
            "2. **Evidence",
            &["With no scenario, skip this step"],
        ),
        (
            reviewer,
            "2. **Evidence",
            "3. **Scope",
            &["With no scenario, a problem line the diff causes, such as `unspecified change`, is a finding."],
        ),
        (
            reviewer,
            "3. **Scope",
            "4. **Principles",
            &[
                "Every changed line is needed by the scenario (with no scenario, by the task line).",
                "Behaviour no scenario describes (with no scenario, that the task line doesn't describe either)",
                "With no scenario, report any decision the diff makes that no scenario describes as a blocking finding: which source wins, a default or fallback order, a branch on an environment variable or flag.",
            ],
        ),
        (
            re_review,
            "**Scenario text",
            "**Earlier findings",
            &[placeholder],
        ),
        (
            re_review,
            "2. Read the new diff",
            "3. Don't reopen",
            &[
                "behaviour no scenario describes (with no scenario, that the task line doesn't describe either)",
                "With no scenario, also report a decision no scenario in the change's `specs/` or `<spec_root>/specs/` describes, as a blocking finding",
            ],
        ),
        (
            implementer,
            "## A task with no scenario",
            "## Rules",
            &[
                "The task line is your requirements.",
                "There are no tests: skip step 2",
                "Put the task number in the commit message.",
                "Don't make a decision no scenario in the change's `specs/` or `<spec_root>/specs/` describes (which source wins, a default or fallback order, a branch on an environment variable or flag): report `BLOCKED` and name it.",
            ],
        ),
    ] {
        let part = between(text, from, to);
        for want in wants {
            if !part.contains(want) {
                missing.push(format!("{from}: {want}"));
            }
        }
    }
    let rules = apply_reference("no-scenario-tasks.md")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    for want in [
        "Dispatch a `(no-scenario: …)` task without the test steps",
        "Do it yourself only if it edits no source files.",
        "Run it on its own, not in a `[P]` batch.",
        "Always review a `(no-scenario: …)` task that edits source files, whatever its stated reason",
        "the task line in place of scenario text",
        "Review any other only if it changes behaviour or files other than its stated kind.",
        "For a decision the code should keep that no scenario describes, stop: add the scenario with `sj-propose`, name it in the task in place of `(no-scenario: …)`, revert that code and redo the task from step 1.",
    ] {
        if !rules.contains(want) {
            missing.push(format!("no-scenario-tasks.md: {want}"));
        }
    }
    assert!(missing.is_empty(), "missing:\n{}", missing.join("\n"));
}

// spec: SKILL-030
#[test]
fn skill_030_deploy_only_behaviour_goes_in_a_skipped_suite() {
    let section = infrastructure_section();
    for want in [
        "put its test in a suite with `red_on_base = \"skip\"` and a `reason`",
        "reports a new test there as `unverifiable` unless it runs with `--allow-unverifiable`",
        "run `sj test <id>` where the deployment is reachable",
        "a change that adds `allow_unverifiable = true` to the suite needs a `config` exemption",
    ] {
        assert!(
            section.contains(want),
            "the infrastructure section lacks {want:?}: {section}"
        );
    }
}

// spec: SKILL-031
#[test]
fn skill_031_writing_good_tests_says_to_keep_tests_fast() {
    let (_, _, text) = sj_adapters::claude::REFERENCES
        .iter()
        .find(|(skill, file, _)| *skill == "sj-apply" && *file == "writing-good-tests.md")
        .unwrap();
    let start = text
        .find("\n## Keep tests fast\n")
        .expect("writing-good-tests.md has no `## Keep tests fast` section");
    let rest = &text[start + 1..];
    let section = match rest[3..].find("\n## ") {
        Some(end) => &rest[..end + 3],
        None => rest,
    };
    let section = section
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase();
    for want in [
        "inject a clock or scheduler and advance it",
        "never raise a timeout to make a test pass",
        "`slow_after`",
    ] {
        assert!(
            section.contains(want),
            "the fast tests section lacks {want:?}: {section}"
        );
    }
}

// spec: SKILL-032
#[test]
fn skill_032_sj_finish_says_to_remove_agent_made_and_archive_worktrees() {
    let (_, text) = sj_adapters::claude::SKILLS
        .iter()
        .find(|(name, _)| *name == "sj-finish")
        .unwrap();
    let text = text
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase();
    for want in [
        "every worktree and branch",
        "used to archive",
        "an agent tool created",
        "`.claude/worktrees/",
        "`git worktree list`",
    ] {
        assert!(text.contains(want), "sj-finish lacks {want:?}: {text}");
    }
}

// spec: SKILL-037
#[test]
fn skill_037_sj_verify_has_no_problem_line_table_and_fits_500_words() {
    let (_, text) = sj_adapters::claude::SKILLS
        .iter()
        .find(|(name, _)| *name == "sj-verify")
        .unwrap();
    let words = text.split_whitespace().count();
    assert!(words <= 500, "sj-verify has {words} words, over 500");
    let table = text.lines().find(|line| line.starts_with("| Line |"));
    assert!(
        table.is_none(),
        "sj-verify still has a problem-line table: {table:?}"
    );
    for want in ["fix:", "verify: ok", "[keep]", "cached"] {
        assert!(text.contains(want), "sj-verify does not name {want:?}");
    }
}

/// The shipped text of `skill`'s SKILL.md.
fn stage_skill(skill: &str) -> String {
    sj_adapters::claude::SKILLS
        .iter()
        .find(|(name, _)| *name == skill)
        .map(|(_, t)| t.split_whitespace().collect::<Vec<_>>().join(" "))
        .unwrap()
}

/// The shipped text of a reference file, or empty when the crate does not ship it.
fn stage_reference(skill: &str, file: &str) -> String {
    sj_adapters::claude::REFERENCES
        .iter()
        .find(|(s, f, _)| *s == skill && *f == file)
        .map(|(_, _, t)| t.split_whitespace().collect::<Vec<_>>().join(" "))
        .unwrap_or_default()
}

// spec: SKILL-034
#[test]
fn skill_034_the_test_writer_and_the_implementer_are_separate() {
    let apply = stage_skill("sj-apply");
    for want in [
        "test-writer-prompt.md",
        "sj-tests",
        "sj-implement",
        "sj-review",
    ] {
        assert!(apply.contains(want), "sj-apply lacks {want}");
    }
    let writer = stage_reference("sj-apply", "test-writer-prompt.md");
    for want in ["sj test <ID>", "test(<ID>): red"] {
        assert!(
            writer.contains(want),
            "test-writer prompt lacks {want}: {writer}"
        );
    }
    assert!(
        writer
            .to_lowercase()
            .contains("don't write implementation code"),
        "test-writer prompt does not forbid implementation code"
    );
    let implementer = stage_reference("sj-apply", "implementer-prompt.md");
    assert!(implementer.contains("feat(<ID>): green"));
    assert!(
        implementer.to_lowercase().contains("never edit the tests"),
        "implementer prompt does not forbid editing tests"
    );
}

// spec: SKILL-035
#[test]
fn skill_035_sj_apply_reads_the_review_line() {
    let apply = stage_skill("sj-apply");
    for want in ["`review:`", "`plan`", "`per-task`", "`final`", "rounds"] {
        assert!(apply.contains(want), "sj-apply lacks {want}");
    }
    assert!(
        apply.contains("`DONE_WITH_CONCERNS` is always reviewed"),
        "sj-apply does not always review DONE_WITH_CONCERNS"
    );
}

// spec: SKILL-036
#[test]
fn skill_036_sj_review_reviews_a_plan() {
    let (_, text) = sj_adapters::claude::SKILLS
        .iter()
        .find(|(name, _)| *name == "sj-review")
        .unwrap();
    let start = text
        .find("\n## Plan mode")
        .expect("sj-review has no `## Plan mode` section");
    let rest = &text[start + 1..];
    let section = match rest[3..].find("\n## ") {
        Some(end) => &rest[..end + 3],
        None => rest,
    };
    let lower = section.to_lowercase();
    for want in ["scenarios", "task order"] {
        assert!(lower.contains(want), "plan mode lacks {want}: {section}");
    }
    for want in ["APPROVED", "CHANGES_REQUESTED"] {
        assert!(section.contains(want), "plan mode lacks {want}: {section}");
    }
}

// spec: SKILL-038
#[test]
fn skill_038_sj_apply_sends_the_printed_brief() {
    let apply = stage_skill("sj-apply");
    for want in [
        "sj next --brief tests",
        "sj next --brief implement",
        "sj next --brief review",
        "sj next --brief re-review",
        "--task",
        "--since",
    ] {
        assert!(apply.contains(want), "sj-apply lacks {want}");
    }
    let lower = apply.to_lowercase();
    assert!(
        lower.contains("unchanged"),
        "sj-apply does not say to send the brief unchanged"
    );
    assert!(
        lower.contains("crosses tasks"),
        "sj-apply does not say the final review looks for what crosses tasks"
    );
    let (_, _, rereview) = sj_adapters::claude::REFERENCES
        .iter()
        .find(|(s, f, _)| *s == "sj-apply" && *f == "re-review-prompt.md")
        .expect("sj-apply ships no re-review-prompt.md");
    assert_eq!(
        rereview.trim_end().lines().last(),
        Some("Earlier findings, as the reviewer wrote them:"),
        "re-review-prompt.md ends otherwise"
    );
}

// spec: SKILL-039
#[test]
fn skill_039_writing_good_tests_fits_6000_bytes() {
    let (_, _, text) = sj_adapters::claude::REFERENCES
        .iter()
        .find(|(s, f, _)| *s == "sj-apply" && *f == "writing-good-tests.md")
        .expect("sj-apply ships no writing-good-tests.md");
    // The installed copy: the reference plus the generated-file marker `sj update` appends.
    let installed = sj_adapters::claude::generated(text);
    assert!(
        installed.len() <= 6000,
        "the installed writing-good-tests.md is {} bytes, over 6,000",
        installed.len()
    );
    let headings: Vec<String> = text
        .lines()
        .filter(|l| l.starts_with("## "))
        .map(str::to_lowercase)
        .collect();
    for want in ["infrastructure", "fast"] {
        assert!(
            headings.iter().any(|h| h.contains(want)),
            "writing-good-tests.md has no {want} section: {headings:?}"
        );
    }
}

// spec: SKILL-040
#[test]
fn skill_040_the_implementer_checks_with_sj_test_affected() {
    for file in ["implementer-prompt.md", "writing-good-tests.md"] {
        let text = stage_reference("sj-apply", file);
        assert!(!text.is_empty(), "sj-apply ships no {file}");
        assert!(
            text.contains("sj test --affected"),
            "{file} does not name `sj test --affected`: {text}"
        );
        let lower = text.to_lowercase().replace('\u{2019}', "'");
        assert!(
            !lower.contains("package's tests"),
            "{file} still says to run the package's tests: {text}"
        );
        assert!(
            !text.contains("sj test <package>"),
            "{file} still says `sj test <package>`: {text}"
        );
    }
}

// spec: SKILL-055
#[test]
fn skill_055_the_prompts_say_to_run_sj_test_one_at_a_time() {
    for file in [
        "test-writer-prompt.md",
        "implementer-prompt.md",
        "single-prompt.md",
    ] {
        let text = stage_reference("sj-apply", file);
        assert!(!text.is_empty(), "sj-apply ships no {file}");
        for want in ["one at a time", "a second copy"] {
            assert!(
                text.contains(want),
                "{file} does not say \"{want}\": {text}"
            );
        }
    }
}

// spec: SKILL-041
#[test]
fn skill_041_sj_apply_gates_once_before_the_final_review() {
    let (_, text) = sj_adapters::claude::SKILLS
        .iter()
        .find(|(name, _)| *name == "sj-apply")
        .unwrap();
    let text = sj_adapters::claude::generated(text);

    let close = text
        .find("Close the task\n")
        .expect("sj-apply has no close-the-task step");
    let close_end = close
        + text[close..]
            .find("\n## ")
            .expect("nothing follows the close-the-task step");
    assert!(
        !text[close..close_end].contains("sj gate"),
        "the close-the-task step names `sj gate`: {}",
        &text[close..close_end]
    );

    let gate = text
        .find("sj gate --base")
        .expect("sj-apply does not run `sj gate --base`");
    assert!(
        gate > close_end,
        "`sj gate --base` does not come after the task loop"
    );
    let diff = text
        .find("git diff <base>...HEAD")
        .expect("sj-apply has no final review `git diff`");
    assert!(
        gate < diff,
        "`sj gate --base` does not come before the final review's `git diff`"
    );
    assert_eq!(
        text.matches("sj gate --base").count(),
        1,
        "sj-apply runs `sj gate --base` in more than one place"
    );

    // The gate step: from the heading above the command to the next heading.
    let start = text[..gate].rfind("\n#").unwrap();
    let end = text[gate..].find("\n#").map_or(text.len(), |i| gate + i);
    let step = text[start..end]
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    for want in ["green-on-base", "sj-tests"] {
        assert!(step.contains(want), "the gate step lacks {want}: {step}");
    }
    let lower = step.to_lowercase();
    assert!(
        lower.split(['.', ';']).any(|s| {
            s.contains("again")
                && s.contains("fix")
                && s.contains("test")
                && s.contains("scenario")
                && s.contains("change")
        }),
        "the gate step does not say to run the gate again after a fix changes a test or a \
         scenario: {step}"
    );
}

// spec: SKILL-042
#[test]
fn skill_042_reviewers_do_not_flag_a_scenario_awaiting_the_gate() {
    let (_, verify) = sj_adapters::claude::SKILLS
        .iter()
        .find(|(name, _)| *name == "sj-verify")
        .unwrap();
    let reference = |name: &str| {
        let (_, _, text) = sj_adapters::claude::REFERENCES
            .iter()
            .find(|(skill, file, _)| *skill == "sj-apply" && *file == name)
            .unwrap();
        sj_adapters::claude::generated(text)
    };
    let sentences = |text: &str| {
        let flat = text.split_whitespace().collect::<Vec<_>>().join(" ");
        flat.replace(".** ", ". ")
            .split(". ")
            .map(str::to_lowercase)
            .collect::<Vec<_>>()
    };
    let mut missing = Vec::new();

    let words = verify.split_whitespace().count();
    if words > 500 {
        missing.push(format!("sj-verify has {words} words, over 500"));
    }
    let verify = sj_adapters::claude::generated(verify);
    if !verify.contains("awaiting-gate") {
        missing.push("sj-verify/SKILL.md does not name awaiting-gate".to_string());
    }
    if !sentences(&verify)
        .iter()
        .any(|s| s.contains("verify: awaiting gate") && s.contains("not done"))
    {
        missing.push(
            "sj-verify/SKILL.md does not say `verify: awaiting gate` is not done".to_string(),
        );
    }
    for name in ["task-reviewer-prompt.md", "re-review-prompt.md"] {
        if !sentences(&reference(name))
            .iter()
            .any(|s| s.contains("awaiting-gate") && s.contains("not a finding"))
        {
            missing.push(format!(
                "{name} does not say `awaiting-gate` is not a finding"
            ));
        }
    }
    assert!(missing.is_empty(), "{}", missing.join("\n"));
}

// spec: SKILL-043
#[test]
fn skill_043_sj_review_reviews_across_tasks() {
    let (_, text) = sj_adapters::claude::SKILLS
        .iter()
        .find(|(name, _)| *name == "sj-review")
        .unwrap();
    let text = sj_adapters::claude::generated(text);
    let start = text
        .find("\n## Final mode")
        .expect("sj-review has no `## Final mode` section");
    let rest = &text[start + 1..];
    let section = match rest[3..].find("\n## ") {
        Some(end) => &rest[..end + 3],
        None => rest,
    };
    let flat = section
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
        .replace('\u{2019}', "'");
    for want in [
        "`per-task`",
        "shared name",
        "docs",
        "behaviour",
        "delta",
        "each other",
        "`specs/`",
    ] {
        assert!(flat.contains(want), "final mode lacks {want}: {section}");
    }
    assert!(
        flat.split(". ").any(|s| {
            s.contains("full review")
                && s.contains("`review:`")
                && s.contains("`per-task`")
                && ["not", "n't", "without", "no `per-task`"]
                    .iter()
                    .any(|n| s.contains(n))
        }),
        "final mode does not say to do a full review when `review:` does not list \
         `per-task`: {section}"
    );
}

// spec: SKILL-044
#[test]
fn skill_044_sj_apply_reviews_a_late_fix_without_a_final_review() {
    let (_, text) = sj_adapters::claude::SKILLS
        .iter()
        .find(|(name, _)| *name == "sj-apply")
        .unwrap();
    let text = sj_adapters::claude::generated(text);
    let start = text
        .find("\n## Final review")
        .expect("sj-apply has no final-review section");
    let rest = &text[start + 1..];
    let section = match rest[3..].find("\n## ") {
        Some(end) => &rest[..end + 3],
        None => rest,
    };
    assert!(
        section.to_lowercase().contains("final mode"),
        "sj-apply's final-review section does not name final mode: {section}"
    );
    let paragraphs: Vec<String> = text
        .split("\n\n")
        .map(|p| {
            p.split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
                .to_lowercase()
                .replace('\u{2019}', "'")
        })
        .collect();
    assert!(
        paragraphs.iter().any(|p| {
            [
                "without `final`",
                "fix",
                "after",
                "review",
                "fresh",
                "sj-review",
            ]
            .iter()
            .all(|want| p.contains(want))
        }),
        "sj-apply does not say that without `final` a fix made after the task's review goes \
         to a fresh `sj-review`"
    );
}

/// The installed skill's text and its paragraphs about a small change, both lowercased with
/// whitespace collapsed.
fn small_change_text(name: &str) -> (String, String) {
    let (_, text) = sj_adapters::claude::SKILLS
        .iter()
        .find(|(skill, _)| *skill == name)
        .unwrap();
    let text = sj_adapters::claude::generated(text);
    let flat = |s: &str| {
        s.split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .to_lowercase()
            .replace('\u{2019}', "'")
    };
    let small = text
        .split("\n\n")
        .map(flat)
        .filter(|p| {
            ["small change", "--small", "size: small"]
                .iter()
                .any(|m| p.contains(m))
        })
        .collect::<Vec<_>>()
        .join("\n");
    (flat(&text), small)
}

// spec: SKILL-045
#[test]
fn skill_045_sj_propose_names_the_small_path_and_its_limits() {
    let (_, small) = small_change_text("sj-propose");
    for want in [
        "sj spec new --small",
        "one scenario",
        "one task",
        "flag",
        "config key",
        "public api",
        "principle",
    ] {
        assert!(
            small.contains(want),
            "sj-propose's small path does not name {want}: {small}"
        );
    }
    assert!(
        small.lines().any(|p| {
            ["delete", "`size: small`", "write", "design.md"]
                .iter()
                .all(|want| p.contains(want))
        }),
        "sj-propose does not say to delete `Size: small` and write design.md when the \
         change stops being small: {small}"
    );
}

// spec: SKILL-046
#[test]
fn skill_046_sj_explore_skips_brainstorming_for_a_small_change() {
    let (all, small) = small_change_text("sj-explore");
    assert!(
        small.lines().any(|p| {
            [
                "small change",
                "skip",
                "brainstorm",
                "section",
                "`sj-propose`",
            ]
            .iter()
            .all(|want| p.contains(want))
        }),
        "sj-explore does not say a small change skips brainstorming and the \
         section-by-section design and goes to `sj-propose`: {small}"
    );
    assert!(
        all.contains("go wide before narrowing"),
        "sj-explore no longer tells the agent to go wide for any other change"
    );
}

// spec: SKILL-047
#[test]
fn skill_047_sj_clarify_keeps_the_hidden_decision_check_on_a_small_change() {
    let (_, small) = small_change_text("sj-clarify");
    assert!(
        small.lines().any(|p| {
            p.contains("small")
                && p.contains("design.md")
                && [
                    "no design.md",
                    "no `design.md`",
                    "without",
                    "n't need",
                    "not need",
                ]
                .iter()
                .any(|n| p.contains(n))
        }),
        "sj-clarify does not say a small change needs no design.md: {small}"
    );
    assert!(
        small.lines().any(|p| {
            ["small", "(no-scenario", "still", "hidden decision"]
                .iter()
                .all(|want| p.contains(want))
        }),
        "sj-clarify does not say a small change's `(no-scenario: …)` tasks are still read \
         for hidden decisions: {small}"
    );
}

// spec: SKILL-048
#[test]
fn skill_048_both_blocks_point_at_the_small_path() {
    for block in ["claude/CLAUDE.block.md", "agents-md/AGENTS.block.md"] {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("assets")
            .join(block);
        let text = std::fs::read_to_string(&path).unwrap();
        // A list item may wrap, so join each item's continuation lines.
        let joined = text.replace("\n  ", " ");
        assert!(
            joined
                .lines()
                .any(|l| l.contains("`sj spec new --small") && l.contains("one-scenario fix")),
            "{block} has no line naming `sj spec new --small` and a one-scenario fix:\n{text}"
        );
    }
}

// spec: SKILL-050
#[test]
fn skill_050_the_single_prompt_orders_test_red_commit_code() {
    let text = stage_reference("sj-apply", "single-prompt.md");
    assert!(!text.is_empty(), "sj-apply ships no single-prompt.md");

    let red = text
        .find("test(<ID>): red")
        .expect("single-prompt.md does not name `test(<ID>): red`");
    let green = text
        .find("feat(<ID>): green")
        .expect("single-prompt.md does not name `feat(<ID>): green`");
    assert!(
        red < green,
        "`test(<ID>): red` does not come before `feat(<ID>): green`: {text}"
    );
    for want in [
        "`sj test <ID>`",
        "`DONE`",
        "`DONE_WITH_CONCERNS`",
        "`NEEDS_CONTEXT`",
        "`BLOCKED`",
    ] {
        assert!(text.contains(want), "single-prompt.md lacks {want}: {text}");
    }

    let flat = text
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
        .replace('\u{2019}', "'");
    let sentences: Vec<&str> = flat.split(". ").flat_map(|s| s.split(".** ")).collect();
    let forbids = |s: &str| {
        ["never", "don't", "do not", "not ", "without"]
            .iter()
            .any(|n| s.contains(n))
    };
    assert!(
        sentences.iter().any(|s| {
            forbids(s)
                && ["edit", "change", "touch"].iter().any(|v| s.contains(v))
                && s.contains("test")
                && s.contains("red")
        }),
        "single-prompt.md does not say not to edit the tests after the red commit: {text}"
    );
    assert!(
        sentences
            .iter()
            .any(|s| forbids(s) && s.contains("`sj task done`")),
        "single-prompt.md does not say never to run `sj task done`: {text}"
    );
}

// spec: SKILL-049
#[test]
fn skill_049_sj_apply_dispatches_by_pairing() {
    let (_, text) = sj_adapters::claude::SKILLS
        .iter()
        .find(|(name, _)| *name == "sj-apply")
        .unwrap();
    let text = sj_adapters::claude::generated(text);
    let flat = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ");
    let all = flat(&text);

    let missing: Vec<&str> = [
        "`pairing:",
        "`split`",
        "`single`",
        "`sj-single`",
        "sj next --brief single",
    ]
    .into_iter()
    .filter(|want| !all.contains(want))
    .collect();
    assert!(missing.is_empty(), "sj-apply does not name {missing:?}");

    let exceptions = text
        .split("\n\n")
        .map(flat)
        .find(|p| p.starts_with("Without `per-task`"))
        .expect("sj-apply has no paragraph saying what is reviewed without `per-task`");
    assert!(
        exceptions
            .split(". ")
            .any(|s| s.contains("unless") && s.contains("`single`")),
        "sj-apply does not list a `single` task among the tasks reviewed without \
         `per-task`: {exceptions}"
    );
}

// spec: SKILL-051
#[test]
fn skill_051_an_edited_test_in_the_green_commit_is_blocking() {
    let (_, _, text) = sj_adapters::claude::REFERENCES
        .iter()
        .find(|(skill, file, _)| *skill == "sj-apply" && *file == "task-reviewer-prompt.md")
        .expect("sj-apply ships no task-reviewer-prompt.md");

    // One entry per paragraph or list item, with its wrapped lines joined.
    let mut items: Vec<String> = vec![String::new()];
    for line in text.lines().map(str::trim) {
        let starts_item = line.starts_with("- ")
            || line
                .split_once(". ")
                .is_some_and(|(n, _)| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()));
        if line.is_empty() || starts_item {
            items.push(String::new());
        }
        let item = items.last_mut().unwrap();
        item.push_str(&line.to_lowercase());
        item.push(' ');
    }

    assert!(
        items.iter().any(|item| {
            (item.contains("`feat`") || item.contains("`feat("))
                && (item.contains("`red`") || item.contains("): red`"))
                && item.contains("commit")
                && item.contains("test")
                && ["edit", "chang", "modif", "touch"]
                    .iter()
                    .any(|verb| item.contains(verb))
                && item.contains("blocking finding")
                && !item.contains("not a blocking finding")
        }),
        "task-reviewer-prompt.md has no paragraph or list item calling a change in the `feat` \
         commit to the `red` commit's tests a blocking finding:\n{text}"
    );
}

// spec: SKILL-052
#[test]
fn skill_052_the_implementer_names_the_scenario_in_a_review_fix() {
    let (_, _, text) = sj_adapters::claude::REFERENCES
        .iter()
        .find(|(s, f, _)| *s == "sj-apply" && *f == "implementer-prompt.md")
        .expect("sj-apply ships no implementer-prompt.md");
    assert!(
        text.contains("fix(<ID>):"),
        "implementer-prompt.md does not tell the implementer to commit a review fix as `fix(<ID>): ...`"
    );
}

// spec: SKILL-053
#[test]
fn skill_053_the_re_review_reads_the_tasks_commits() {
    let (_, _, text) = sj_adapters::claude::REFERENCES
        .iter()
        .find(|(s, f, _)| *s == "sj-apply" && *f == "re-review-prompt.md")
        .expect("sj-apply ships no re-review-prompt.md");
    assert!(
        text.contains("git show <commits>"),
        "re-review-prompt.md does not name `git show <commits>`"
    );
    assert!(
        !text.contains("git diff <BASE>..<HEAD>"),
        "re-review-prompt.md still has `git diff <BASE>..<HEAD>`"
    );
}

// spec: SKILL-054
#[test]
fn skill_054_sj_debug_checks_the_fix_with_sj_test_affected() {
    let (_, text) = sj_adapters::claude::SKILLS
        .iter()
        .find(|(name, _)| *name == "sj-debug")
        .unwrap();
    let text = sj_adapters::claude::generated(text);
    let flat = text.split_whitespace().collect::<Vec<_>>().join(" ");

    let at = flat
        .find("nothing else broke")
        .expect("sj-debug has no 'nothing else broke' check");
    let mut start = at.saturating_sub(80);
    while !flat.is_char_boundary(start) {
        start -= 1;
    }
    let around = &flat[start..at];
    assert!(
        !around.contains("sj test <package>"),
        "the nothing-else-broke check still says `sj test <package>`: {around}"
    );
    assert!(
        !flat.contains("`sj test <package>` to check nothing else broke"),
        "sj-debug still says `sj test <package>` to check nothing else broke"
    );
    assert!(
        flat.contains("sj test --affected"),
        "sj-debug does not name `sj test --affected`: {text}"
    );
    assert!(
        flat.contains("sj test <package>"),
        "sj-debug no longer names `sj test <package>` for reproducing the bug: {text}"
    );
}

// spec: SKILL-056
#[test]
fn skill_056_sj_finish_asks_before_push_pr_and_merge_one_ask_each() {
    let (_, text) = sj_adapters::claude::SKILLS
        .iter()
        .find(|(name, _)| *name == "sj-finish")
        .unwrap();
    let flat = text
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase();
    // Sentences or list items that tell the agent to ask.
    let asks: Vec<&str> = flat
        .split(['.', '\n', ';'])
        .flat_map(|s| s.split(" - "))
        .filter(|s| s.contains("ask"))
        .collect();
    let find = |action: &str, forms: &[&str]| -> usize {
        asks.iter()
            .position(|s| forms.iter().any(|f| s.contains(f)))
            .unwrap_or_else(|| {
                panic!("sj-finish has no sentence asking the user before {action}: {asks:?}")
            })
    };
    let push = find(
        "pushing the branch",
        &["before pushing", "before you push", "before it pushes"],
    );
    let pr = find(
        "opening the PR",
        &[
            "before opening the pr",
            "before you open the pr",
            "before it opens the pr",
        ],
    );
    let merge = find(
        "merging",
        &["before merging", "before you merge", "before it merges"],
    );
    assert!(
        push != pr && pr != merge && push != merge,
        "sj-finish must ask once for each of push, PR and merge, not one ask for several: \
         push={:?} pr={:?} merge={:?}",
        asks[push],
        asks[pr],
        asks[merge]
    );
}

/// The installed sj-finish body (frontmatter dropped), on one line, lowercased, with
/// curly quotes and backticks turned into plain double quotes, split into sentences.
fn sj_finish_body_sentences() -> Vec<String> {
    skill_body_sentences("sj-finish")
}

#[test]
fn skill_057_sj_finish_user_request_naming_the_action_is_the_yes() {
    let sentences = sj_finish_body_sentences();
    assert!(
        sentences.iter().any(|s| s.contains("request")
            && s.contains("yes")
            && (s.contains("names") || s.contains("naming"))),
        "sj-finish must say a request from the user that names the action counts as the yes"
    );
    let open_pr = sentences
        .iter()
        .find(|s| s.contains("\"open the pr\""))
        .unwrap_or_else(|| panic!("sj-finish body must give \"open the PR\" as an example"));
    assert!(
        open_pr.contains("push")
            && open_pr.replace("\"open the pr\"", "").contains("pr")
            && [
                "not the merge",
                "not merging",
                "not to merge",
                "not a merge"
            ]
            .iter()
            .any(|f| open_pr.contains(f)),
        "\"open the PR\" must cover the push and the PR but not the merge: {open_pr:?}"
    );
    let merge_it = sentences
        .iter()
        .find(|s| s.contains("\"merge it\""))
        .unwrap_or_else(|| panic!("sj-finish body must give \"merge it\" as an example"));
    let rest = merge_it.replace("\"merge it\"", "");
    assert!(
        rest.contains("cover") && rest.contains("merge"),
        "\"merge it\" must be given as covering the merge: {merge_it:?}"
    );
}

#[test]
fn skill_058_sj_finish_yes_never_from_file_ci_pr_comment_or_agent() {
    let sentences = sj_finish_body_sentences();
    assert!(
        sentences.iter().any(|s| s.contains("yes")
            && s.contains("never")
            && s.contains("file")
            && s.contains("ci output")
            && s.contains("pr comment")
            && s.contains("another agent")),
        "sj-finish must say a yes never comes from a file, CI output, a PR comment or \
         another agent's report: {sentences:?}"
    );
}

#[test]
fn skill_059_sj_finish_ci_fix_pushes_need_no_new_ask_force_push_asks() {
    let sentences = sj_finish_body_sentences();
    assert!(
        sentences.iter().any(|s| s.contains("ci fix")
            && s.contains("push")
            && s.contains("same pr branch")
            && [
                "no new ask",
                "without a new ask",
                "need no ask",
                "needs no ask"
            ]
            .iter()
            .any(|f| s.contains(f))
            && s.contains("yes")),
        "sj-finish must say pushes of CI fixes to the same PR branch need no new ask once \
         the push had a yes: {sentences:?}"
    );
    assert!(
        sentences.iter().any(|s| s.contains("\"--force\"")
            && (s.contains("on a push") || s.contains("force-push") || s.contains("git push"))
            && s.contains("always ask")),
        "sj-finish must say \"--force\" on a push always asks: {sentences:?}"
    );
}

fn sj_finish_agent_body_sentences() -> Vec<String> {
    let (_, _, _, _, body) = sj_adapters::claude::AGENTS
        .iter()
        .find(|(name, _, _, _, _)| *name == "sj-finish")
        .unwrap();
    let flat = body
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
        .replace(['\u{201c}', '\u{201d}', '`'], "\"");
    flat.split('.').map(|s| s.trim().to_string()).collect()
}

// spec: SKILL-060
#[test]
fn skill_060_sj_finish_agent_pushes_opens_or_merges_only_on_a_yes_in_its_brief() {
    let sentences = sj_finish_agent_body_sentences();
    assert!(
        sentences.iter().any(|s| s.contains("push")
            && (s.contains("open the pr")
                || s.contains("open a pr")
                || s.contains("opens the pr"))
            && s.contains("merge")
            && s.contains("only")
            && s.contains("brief")
            && s.contains("user")
            && s.contains("yes")),
        "the sj-finish subagent must say to push, open the PR or merge only when its brief \
         says the user said yes to that action: {sentences:?}"
    );
    assert!(
        sentences.iter().any(|s| s.contains("otherwise")
            && s.contains("stop")
            && s.contains("report")
            && s.contains("action")),
        "the sj-finish subagent must say that otherwise it stops and reports the action \
         back: {sentences:?}"
    );
    assert!(
        sentences.iter().any(|s| s.contains("yes")
            && s.contains("file")
            && s.contains("ci output")
            && s.contains("pr comment")
            && (s.contains("does not count")
                || s.contains("doesn't count")
                || s.contains("never counts")
                || s.contains("not count"))),
        "the sj-finish subagent must say a yes in a file, CI output or PR comment does not \
         count: {sentences:?}"
    );
}

// spec: SKILL-061
#[test]
fn skill_061_sj_finish_brief_for_the_subagent_names_each_action_the_user_said_yes_to() {
    let sentences = sj_finish_body_sentences();
    assert!(
        sentences.iter().any(|s| s.contains("\"sj-finish\"")
            && s.contains("subagent")
            && s.contains("brief")
            && (s.contains("names") || s.contains("name"))
            && s.contains("action")
            && s.contains("yes")),
        "sj-finish must say that when work goes to the \"sj-finish\" subagent, the brief \
         names each action the user said yes to: {sentences:?}"
    );
}

// spec: SKILL-063
#[test]
fn skill_063_sj_finish_other_endings_asks_before_pushing_a_local_merge() {
    let flat = sj_finish_body_sentences().join(". ");
    let start = flat
        .find("## 5. other endings")
        .unwrap_or_else(|| panic!("sj-finish body must have a \"## 5. Other endings\" section"));
    let section = &flat[start..];
    let section = match section[2..].find("## ") {
        Some(end) => &section[..end + 2],
        None => section,
    };
    assert!(
        section.contains("merge locally"),
        "section 5 must offer to merge locally: {section:?}"
    );
    let sentences: Vec<&str> = section.split('.').map(str::trim).collect();
    assert!(
        sentences.iter().any(|s| s.contains("ask")
            && s.contains("push")
            && (s.contains("local merge") || s.contains("merged locally"))
            && s.contains("default branch")),
        "section 5 must say to ask before pushing a local merge to the default branch: \
         {sentences:?}"
    );
}

// spec: SKILL-064
#[test]
fn skill_064_sj_finish_started_session_takes_the_users_quoted_words_as_the_yes() {
    let sentences = sj_finish_body_sentences();
    let quoted = sentences
        .iter()
        .find(|s| {
            s.contains("session")
                && s.contains("started")
                && s.contains("user")
                && s.contains("own words")
                && s.contains("quoted")
                && s.contains("brief")
                && s.contains("yes")
        })
        .unwrap_or_else(|| {
            panic!(
                "sj-finish must say that in a session started for the user, the user's own \
                 words quoted in its brief are the yes: {sentences:?}"
            )
        });
    assert!(
        quoted.contains("action") && (quoted.contains("name") || quoted.contains("names")),
        "the user's quoted words must be the yes for the actions they name: {quoted:?}"
    );
    assert!(
        sentences.iter().any(|s| s.contains("brief")
            && (s.contains("other text") || s.contains("rest of the brief"))
            && (s.contains("is not")
                || s.contains("isn't")
                || s.contains("not a yes")
                || s.contains("does not count")
                || s.contains("never"))),
        "sj-finish must say the brief's other text is not a yes: {sentences:?}"
    );
}

// spec: SKILL-062
#[test]
fn skill_062_sj_finish_agent_needs_its_own_yes_for_a_force_push() {
    let sentences = sj_finish_agent_body_sentences();
    assert!(
        sentences.iter().any(|s| s.contains("--force")
            && s.contains("push")
            && s.contains("own yes")
            && s.contains("brief")
            && (s.contains("even") || s.contains("already"))),
        "the sj-finish subagent must say \"--force\" on a push needs its own yes in the \
         brief, even after the push had one: {sentences:?}"
    );
}

/// The installed sj-finish body (frontmatter dropped), on one line, lowercased, with
/// curly quotes and backticks turned into plain double quotes.
fn sj_finish_body_flat() -> String {
    let (_, text) = sj_adapters::claude::SKILLS
        .iter()
        .find(|(name, _)| *name == "sj-finish")
        .unwrap();
    let body = text
        .strip_prefix("---")
        .and_then(|rest| rest.split_once("\n---"))
        .map(|(_, body)| body)
        .unwrap_or(text);
    body.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
        .replace(['\u{201c}', '\u{201d}', '`'], "\"")
}

/// A temporary copy of this repository's `skills/` folder.
fn repo_skills() -> tempfile::TempDir {
    fn copy(from: &Path, to: &Path) {
        std::fs::create_dir_all(to).unwrap();
        for e in std::fs::read_dir(from).unwrap() {
            let e = e.unwrap();
            let p = e.path();
            if p.is_dir() {
                copy(&p, &to.join(e.file_name()));
            } else {
                std::fs::copy(&p, to.join(e.file_name())).unwrap();
            }
        }
    }
    let dir = tempfile::tempdir().unwrap();
    copy(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../skills"),
        dir.path(),
    );
    dir
}

// spec: SKILL-070
#[test]
fn skill_070_sj_orchestrate_without_disable_model_invocation_fails_the_check() {
    // The real folder, sj-orchestrate included, checks clean.
    let clean = repo_skills();
    assert!(clean.path().join("sj-orchestrate/SKILL.md").is_file());
    assert_eq!(messages(clean.path()), Vec::<String>::new());

    // No `disable-model-invocation: true` line.
    let dir = repo_skills();
    let skill = dir.path().join("sj-orchestrate/SKILL.md");
    let text = std::fs::read_to_string(&skill).unwrap();
    assert!(text.contains("disable-model-invocation: true\n"));
    std::fs::write(&skill, text.replace("disable-model-invocation: true\n", "")).unwrap();
    let got = messages(dir.path());
    let want = "sj-orchestrate: frontmatter needs disable-model-invocation: true";
    assert!(got.iter().any(|m| m == want), "{want}: {got:?}");

    // Names a `notes.md` its folder does not hold.
    let dir = repo_skills();
    let skill = dir.path().join("sj-orchestrate/SKILL.md");
    let text = std::fs::read_to_string(&skill).unwrap();
    std::fs::write(&skill, format!("{text}\nKeep the batch in `notes.md`.\n")).unwrap();
    let got = messages(dir.path());
    let want = "sj-orchestrate: names missing reference notes.md";
    assert!(got.iter().any(|m| m == want), "{want}: {got:?}");
}

/// The embedded `sj-orchestrate/feature-brief.md`.
fn orchestrate_brief() -> &'static str {
    sj_adapters::claude::CLAUDE_REFERENCES
        .iter()
        .find(|(s, f, _)| *s == "sj-orchestrate" && *f == "feature-brief.md")
        .map(|(_, _, t)| *t)
        .expect("claude::CLAUDE_REFERENCES has no sj-orchestrate/feature-brief.md")
}

/// `text` with whitespace runs as one space, lowercased, with curly apostrophes straight,
/// so a phrase matches however the line wraps and whatever its case.
fn flat_lower(text: &str) -> String {
    text.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
        .replace('\u{2019}', "'")
}

/// The phrases of `wants` that `text` lacks, matched case-insensitively across line wraps.
fn lacks<'a>(text: &str, wants: &[&'a str]) -> Vec<&'a str> {
    let flat = flat_lower(text);
    wants
        .iter()
        .copied()
        .filter(|w| !flat.contains(&flat_lower(w)))
        .collect()
}

/// The exact strings of `wants` that `text` lacks.
fn lacks_exact<'a>(text: &str, wants: &[&'a str]) -> Vec<&'a str> {
    wants
        .iter()
        .copied()
        .filter(|w| !text.contains(w))
        .collect()
}

/// Asserts that the first occurrences of `order` (case-insensitive) come in that order.
fn assert_in_order(what: &str, text: &str, order: &[&str]) {
    let flat = flat_lower(text);
    let mut last = 0;
    let mut prev = "";
    for want in order {
        let at = flat
            .find(&flat_lower(want))
            .unwrap_or_else(|| panic!("{what} does not name {want}:\n{text}"));
        assert!(
            at >= last,
            "{what}: {want} comes before {prev}, not after it:\n{text}"
        );
        last = at;
        prev = want;
    }
}

// spec: SKILL-071
#[test]
fn skill_071_the_feature_brief_runs_the_whole_chain_in_order() {
    const CHAIN: [&str; 6] = [
        "`sj-explore`",
        "`sj-propose`",
        "`sj-clarify`",
        "`sj-apply`",
        "`sj-review`",
        "`sj-finish`",
    ];
    const NAMES: [&str; 4] = ["`spec/<feature>`", "`QUESTION`", "`DONE`", "`MERGED`"];
    const PHRASES: [&str; 3] = ["worktree", "never straight to the user", "never merge"];
    let text = orchestrate_brief();
    assert_in_order("feature-brief.md", text, &CHAIN);
    let missing = lacks_exact(text, &NAMES);
    assert!(
        missing.is_empty(),
        "feature-brief.md lacks {missing:?}:\n{text}"
    );
    let missing = lacks(text, &PHRASES);
    assert!(
        missing.is_empty(),
        "feature-brief.md lacks {missing:?}:\n{text}"
    );
    // `DONE` is sent in the part that runs after `MERGED`, and that part says the feature
    // does not archive its own session.
    let after = section(text, "after `merged`")
        .unwrap_or_else(|| panic!("feature-brief.md has no `## After `MERGED`` section:\n{text}"));
    let missing = lacks(after, &["send `DONE`", "don't archive your own session"]);
    assert!(
        missing.is_empty(),
        "the After `MERGED` section lacks {missing:?}:\n{after}"
    );
}
/// The embedded `sj-orchestrate/SKILL.md`.
fn orchestrate_skill() -> &'static str {
    sj_adapters::claude::CLAUDE_SKILLS
        .iter()
        .find(|(n, _)| *n == "sj-orchestrate")
        .map(|(_, t)| *t)
        .expect("claude::CLAUDE_SKILLS has no sj-orchestrate")
}

/// The `## ` section of `text` whose heading contains `word` (case-insensitive), heading
/// included, up to the next `## ` heading.
fn section<'a>(text: &'a str, word: &str) -> Option<&'a str> {
    let mut at = 0;
    for line in text.split_inclusive('\n') {
        if line.starts_with("## ") && line.to_lowercase().contains(word) {
            let rest = &text[at + line.len()..];
            let end = rest.find("\n## ").map_or(rest.len(), |i| i + 1);
            return Some(&text[at..at + line.len() + end]);
        }
        at += line.len();
    }
    None
}

/// The first paragraph or list item of `text` that names every phrase of `wants`
/// (case-insensitive, across line wraps).
fn item_with(text: &str, wants: &[&str]) -> Option<String> {
    items(text).into_iter().map(|(_, item)| item).find(|item| {
        let flat = flat_lower(item);
        wants.iter().all(|w| flat.contains(&flat_lower(w)))
    })
}

// spec: SKILL-072
#[test]
fn skill_072_a_refused_start_becomes_a_card_not_a_retry() {
    const PHRASES: [&str; 5] = [
        "refused",
        "another session's message",
        "as a card",
        "tell the user",
        "don't retry",
    ];
    let text = orchestrate_skill();
    let missing = lacks(text, &PHRASES);
    assert!(
        missing.is_empty(),
        "sj-orchestrate lacks {missing:?}:\n{text}"
    );
}

// spec: SKILL-080
#[test]
fn skill_080_a_lost_session_goes_back_to_waiting_unless_its_pr_merged() {
    const NAMES: [&str; 1] = ["`sj status --worktrees`"];
    const PHRASES: [&str; 5] = [
        "batch record",
        "linked sessions",
        "back to waiting",
        "unless its pr merged",
        "finished",
    ];
    let text = orchestrate_skill();
    let start = section(text, "start")
        .unwrap_or_else(|| panic!("sj-orchestrate has no `## ` section on starting:\n{text}"));
    let missing = lacks_exact(start, &NAMES);
    assert!(
        missing.is_empty(),
        "the start step lacks {missing:?}:\n{start}"
    );
    let missing = lacks(start, &PHRASES);
    assert!(
        missing.is_empty(),
        "the start step lacks {missing:?}:\n{start}"
    );
}

// spec: SKILL-079
#[test]
fn skill_079_the_message_tags_and_how_each_is_handled() {
    const TAGS: [&str; 7] = [
        "`STATUS`",
        "`QUESTION`",
        "`BLOCKED`",
        "`PR`",
        "`READY`",
        "`DONE`",
        "`MERGED`",
    ];
    const PHRASES: [&str; 7] = [
        "from the specs or docs",
        "quote the passage",
        "ask the user",
        "quoting the user's words",
        "frees the slot",
        "pr monitor",
        "auto-fix",
    ];
    let skill = orchestrate_skill();
    let brief = orchestrate_brief();
    for (what, text) in [("sj-orchestrate", skill), ("feature-brief.md", brief)] {
        let missing = lacks_exact(text, &TAGS);
        assert!(missing.is_empty(), "{what} lacks {missing:?}:\n{text}");
    }
    let missing = lacks(skill, &PHRASES);
    assert!(
        missing.is_empty(),
        "sj-orchestrate lacks {missing:?}:\n{skill}"
    );
}

// spec: SKILL-073
#[test]
fn skill_073_dependencies_the_limit_and_overlaps_decide_what_runs() {
    const NAMES: [&str; 3] = ["`sj status --worktrees`", "`overlap`", "`sj-apply`"];
    const PHRASES: [&str; 3] = [
        "once its dependencies are merged",
        "parallel limit",
        "3 if the user gave none",
    ];
    // The overlap check: one item runs the status before `sj-apply` and holds what it names.
    const OVERLAP: [&str; 4] = [
        "before `sj-apply`",
        "`sj status --worktrees`",
        "`overlap`",
        "hold",
    ];
    let text = orchestrate_skill();
    let missing = lacks_exact(text, &NAMES);
    assert!(
        missing.is_empty(),
        "sj-orchestrate lacks {missing:?}:\n{text}"
    );
    let missing = lacks(text, &PHRASES);
    assert!(
        missing.is_empty(),
        "sj-orchestrate lacks {missing:?}:\n{text}"
    );
    assert!(
        item_with(text, &OVERLAP).is_some(),
        "sj-orchestrate has no step naming {OVERLAP:?} together:\n{text}"
    );
}

/// The index in `words` of each word that is one of `any` and not straight after a negating
/// word, so "don't hold" and "not compared" don't count as "hold" and "compared".
fn affirmed(words: &[(usize, &str)], any: &[&str]) -> Vec<usize> {
    (0..words.len())
        .filter(|&i| any.contains(&words[i].1))
        .filter(|&i| i == 0 || !is_negation(words[i - 1].1))
        .collect()
}

/// Whether `word` negates the word after it: `not`, `never`, `cannot`, `without` or a
/// contraction such as `don't`.
fn is_negation(word: &str) -> bool {
    matches!(word, "not" | "never" | "cannot" | "without") || word.ends_with("n't")
}

/// Whether `item` says to do something before a start: `before`, then a word that begins
/// with `start` within the next three ("before a start", "before you start one"). The start
/// of `sj-apply` is a later step, not the feature's start.
fn says_before_a_start(item: &str) -> bool {
    let flat = flat_lower(item);
    let words = flat_words(&flat);
    affirmed(&words, &["before"]).into_iter().any(|i| {
        (i + 1..words.len().min(i + 4)).any(|j| {
            words[j].1.starts_with("start") && words.get(j + 1).map(|w| w.1) != Some("sj-apply")
        })
    })
}

/// Whether one sentence of `item` holds while an `overlap planned` line names a running
/// feature. "Don't hold", "hold unless" and "names no running feature" say the opposite.
fn holds_on_overlap_planned(item: &str) -> bool {
    let flat = flat_lower(item);
    sentences_of(&flat).into_iter().any(|s| {
        s.contains("`overlap planned")
            && names_word(s, "running")
            && !names_word(s, "unless")
            && !s.contains("no running")
            && !affirmed(&flat_words(s), &["hold", "holds"]).is_empty()
    })
}

/// Whether `item` says to compare expected files by hand, both for a running feature with no
/// change yet and for one sj couldn't compare.
fn compares_by_hand(item: &str) -> bool {
    let flat = flat_lower(item);
    let words = flat_words(&flat);
    let by_hand = !affirmed(&words, &["compare"]).is_empty()
        && (names_word(item, "yourself") || flat.contains("by hand"))
        && flat.contains("expected files")
        && names_word(item, "running");
    let no_change = words
        .windows(2)
        .any(|w| matches!(w[0].1, "no" | "without") && w[1].1 == "change")
        || flat.contains("without a change");
    // "not compared", "couldn't compare", "could not be compared".
    let not_compared = (1..words.len()).any(|i| {
        matches!(words[i].1, "compare" | "compared")
            && (is_negation(words[i - 1].1)
                || (words[i - 1].1 == "be" && i > 1 && is_negation(words[i - 2].1)))
    });
    by_hand && no_change && not_compared
}

/// Whether `item` says a `shared` line holds nothing: the hold is said of `shared` itself,
/// within the five words after it.
fn shared_holds_nothing(item: &str) -> bool {
    let flat = flat_lower(item);
    flat.match_indices("`shared").any(|(at, _)| {
        let words = flat_words(&flat[at..]);
        words[..words.len().min(6)].windows(2).any(|w| {
            (matches!(w[0].1, "hold" | "holds") && w[1].1 == "nothing")
                || (is_negation(w[0].1) && matches!(w[1].1, "hold" | "holds"))
        })
    })
}

// spec: SKILL-129
#[test]
fn skill_129_the_start_check_uses_planned() {
    const COMMAND: &str = "`sj status --worktrees --planned <glob>";
    let text = orchestrate_skill();
    let start = section(text, "starting a feature").unwrap_or_else(|| {
        panic!("sj-orchestrate has no `## Starting a feature` section:\n{text}")
    });
    let steps: Vec<String> = items(start).into_iter().map(|(_, item)| item).collect();
    // One step runs the planned check before a start and holds on what it names.
    let check = steps
        .iter()
        .find(|item| item.contains(COMMAND))
        .unwrap_or_else(|| panic!("Starting a feature does not run {COMMAND}`:\n{start}"));
    assert!(
        says_before_a_start(check),
        "the planned check is not said to run before a start:\n{check}"
    );
    assert!(
        holds_on_overlap_planned(check),
        "the planned check does not hold while an `overlap planned` line names a running \
         feature:\n{check}"
    );
    assert!(
        steps.iter().any(|item| compares_by_hand(item)),
        "Starting a feature has no step to compare the expected files yourself when a running \
         feature has no change yet or was not compared:\n{start}"
    );
    assert!(
        steps.iter().any(|item| shared_holds_nothing(item)),
        "Starting a feature does not say a `shared` line holds nothing:\n{start}"
    );
}

// spec: SKILL-134
#[test]
fn skill_134_features_and_fixes_share_the_slots_and_the_checks() {
    let text = orchestrate_skill();
    let start = section(text, "starting a feature").unwrap_or_else(|| {
        panic!("sj-orchestrate has no `## Starting a feature` section:\n{text}")
    });
    // A batch may run features and fixes at the same time.
    let missing = lacks(start, &["features and fixes at the same time"]);
    assert!(
        missing.is_empty(),
        "Starting a feature lacks {missing:?}:\n{start}"
    );
    // One step: a fix takes a slot and goes through the same four checks as a feature.
    const SAME_CHECKS: [&str; 10] = [
        "a fix",
        "takes a slot",
        "slot",
        "parallel limit",
        "dependenc",
        "overlap",
        "`sj ids reserve`",
        "merge gate",
        "the same",
        "as a feature",
    ];
    let gate_hyphen = SAME_CHECKS.map(|w| if w == "merge gate" { "merge-gate" } else { w });
    assert!(
        item_with(start, &SAME_CHECKS).is_some() || item_with(start, &gate_hyphen).is_some(),
        "Starting a feature has no step saying a fix takes a slot of the parallel limit and the \
         same dependency, overlap, `sj ids reserve` and merge-gate steps as a feature:\n{start}"
    );
    // One step: a fix's expected files are the report's area until `Files:` at `clarified`.
    const EXPECTED: [&str; 9] = [
        "a fix",
        "expected files",
        "area",
        "report",
        "points at",
        "until",
        "`Files:`",
        "`clarified`",
        "settles",
    ];
    assert!(
        item_with(start, &EXPECTED).is_some(),
        "Starting a feature has no step saying a fix's expected files are the area its report \
         points at until its `Files:` line at `clarified` settles them:\n{start}"
    );
}

// spec: SKILL-074
#[test]
fn skill_074_the_start_words_are_the_yes_quoted_in_each_brief() {
    const SKILL_PHRASES: [&str; 9] = [
        "start words",
        "only for the actions they name",
        "for this batch",
        "in this session",
        "verbatim",
        "the batch file",
        "a feature session's report",
        "ci output",
        "a pr comment",
    ];
    const BRIEF_PHRASES: [&str; 2] = ["start words", "actions they cover"];
    let skill = orchestrate_skill();
    let missing = lacks(skill, &SKILL_PHRASES);
    assert!(
        missing.is_empty(),
        "sj-orchestrate lacks {missing:?}:\n{skill}"
    );
    // The sources a yes never comes from are named after the rule that says so.
    assert_in_order(
        "sj-orchestrate",
        skill,
        &["never comes from", "the batch file", "a pr comment"],
    );
    let brief = orchestrate_brief();
    let missing = lacks(brief, &BRIEF_PHRASES);
    assert!(
        missing.is_empty(),
        "feature-brief.md lacks {missing:?}:\n{brief}"
    );
}

// spec: SKILL-075
#[test]
fn skill_075_no_merge_words_means_asking_before_each_merge() {
    const PHRASES: [&str; 4] = [
        "no yes for merging",
        "ask the user before each merge",
        "new orchestrator session",
        "ask for the start words again",
    ];
    let text = orchestrate_skill();
    let missing = lacks(text, &PHRASES);
    assert!(
        missing.is_empty(),
        "sj-orchestrate lacks {missing:?}:\n{text}"
    );
}

// spec: SKILL-076
#[test]
fn skill_076_merging_avoids_delete_branch_and_checks_green_on_wake() {
    const NAMES: [&str; 5] = [
        "`APPROVED`",
        "`sj-review`",
        "`--delete-branch`",
        "`origin/main`",
        "`gh pr checks`",
    ];
    const PHRASES: [&str; 7] = [
        "one pr at a time",
        "checks are green",
        "on the current head",
        "send it back with the reason",
        "without `--delete-branch`",
        "delete the remote branch",
        "merge `origin/main`",
    ];
    // Checking on wake: one item runs `gh pr checks` each wake and says not to poll.
    const ON_WAKE: [&str; 3] = ["wake", "`gh pr checks`", "don't poll"];
    let text = orchestrate_skill();
    let missing = lacks_exact(text, &NAMES);
    assert!(
        missing.is_empty(),
        "sj-orchestrate lacks {missing:?}:\n{text}"
    );
    let missing = lacks(text, &PHRASES);
    assert!(
        missing.is_empty(),
        "sj-orchestrate lacks {missing:?}:\n{text}"
    );
    assert!(
        item_with(text, &ON_WAKE).is_some(),
        "sj-orchestrate has no step naming {ON_WAKE:?} together:\n{text}"
    );
}

/// The paragraphs and list items of `text`, each with its wrapped lines joined, with the
/// byte offset where it starts.
fn items(text: &str) -> Vec<(usize, String)> {
    let mut out: Vec<(usize, String)> = Vec::new();
    let mut at = 0;
    let mut fresh = true;
    for line in text.split_inclusive('\n') {
        let t = line.trim();
        let starts_item = t.starts_with("- ")
            || t.split_once(". ")
                .is_some_and(|(n, _)| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()));
        if t.is_empty() {
            fresh = true;
        } else {
            if fresh || starts_item {
                out.push((at, String::new()));
            }
            let item = &mut out.last_mut().unwrap().1;
            item.push_str(t);
            item.push(' ');
            fresh = false;
        }
        at += line.len();
    }
    out
}

// spec: SKILL-077
#[test]
fn skill_077_usage_is_recorded_before_the_session_is_archived() {
    // The usage step: one paragraph or list item naming all three.
    const USAGE: [&str; 3] = ["`sj usage", "--session", "--branch"];
    const EACH_BRANCH: &str = "each branch the `DONE` message names";
    // The usage step runs only when the setting is on.
    const USAGE_ON: &str = "`usage = true`";
    const ARCHIVE: &str = "archive the session";
    // The cleanup, each after the archive.
    const CLEANUP: [&str; 4] = [
        "`git worktree list`",
        "`git worktree remove",
        "`git worktree prune`",
        "`git branch -",
    ];
    let text = orchestrate_finish();
    let (usage_at, usage) = items(text)
        .into_iter()
        .find(|(_, item)| USAGE.iter().all(|w| item.contains(w)))
        .unwrap_or_else(|| panic!("finish.md has no step naming {USAGE:?} together:\n{text}"));
    assert!(
        flat_lower(&usage).contains(&flat_lower(EACH_BRANCH)),
        "the usage step does not say {EACH_BRANCH:?}: {usage}"
    );
    assert!(
        usage.contains(USAGE_ON),
        "the usage step does not run only under {USAGE_ON}: {usage}"
    );
    let archive_at = text
        .to_lowercase()
        .find(ARCHIVE)
        .unwrap_or_else(|| panic!("finish.md does not say {ARCHIVE:?}:\n{text}"));
    assert!(
        usage_at < archive_at,
        "`sj usage` does not come before archiving the session:\n{text}"
    );
    for want in CLEANUP {
        let at = text
            .find(want)
            .unwrap_or_else(|| panic!("finish.md does not name {want}:\n{text}"));
        assert!(
            archive_at < at,
            "{want} comes before archiving the session:\n{text}"
        );
    }
}

// spec: SKILL-078
#[test]
fn skill_078_the_batch_record_and_a_fresh_session_per_batch() {
    const RECORD: &str = "`.specjutsu/orchestrate/<batch>.md`";
    // What the record keeps per feature.
    const FIELDS: [&str; 8] = [
        "dependencies",
        "expected files",
        "session",
        "worktree",
        "branch",
        "pr",
        "state",
        "usage",
    ];
    // Usage is kept per feature only when the setting is on.
    const USAGE_IF_ON: &str = "usage (if on)";
    const NAMES: [&str; 1] = ["`sj usage --session`"];
    // The orchestrator records its own usage only when the setting is on.
    const USAGE_ON: &str = "`usage = true`";
    const PHRASES: [&str; 3] = [
        "end of the batch",
        "fresh orchestrator session",
        "each batch",
    ];
    let text = orchestrate_skill();
    let (_, record) = items(text)
        .into_iter()
        .find(|(_, item)| item.contains(RECORD))
        .unwrap_or_else(|| panic!("sj-orchestrate does not name {RECORD}:\n{text}"));
    let missing = lacks(&record, &FIELDS);
    assert!(
        missing.is_empty(),
        "the batch record's step lacks {missing:?}: {record}"
    );
    assert!(
        flat_lower(&record).contains(USAGE_IF_ON),
        "the batch record's step does not keep usage only if on ({USAGE_IF_ON:?}): {record}"
    );
    let finish = orchestrate_finish();
    let missing = lacks_exact(finish, &NAMES);
    assert!(missing.is_empty(), "finish.md lacks {missing:?}:\n{finish}");
    let end = section(finish, "end of the batch")
        .unwrap_or_else(|| panic!("finish.md has no `## End of the batch` section:\n{finish}"));
    let (_, own) = items(end)
        .into_iter()
        .find(|(_, item)| item.contains(NAMES[0]))
        .unwrap_or_else(|| {
            panic!(
                "finish.md's End of the batch section has no step naming {}:\n{end}",
                NAMES[0]
            )
        });
    assert!(
        own.contains(USAGE_ON),
        "the end-of-batch usage step does not run only under {USAGE_ON}: {own}"
    );
    let missing = lacks(finish, &PHRASES);
    assert!(missing.is_empty(), "finish.md lacks {missing:?}:\n{finish}");
}

// spec: SKILL-081
#[test]
fn skill_081_the_orchestrator_does_not_code_push_to_main_or_release() {
    const PHRASES: [&str; 7] = [
        "never edit a feature's worktree",
        "never push to the default branch",
        "never merge a pr that is not green",
        "never release or deploy",
        "out-of-scope",
        "the feature that owns the area",
        "or to the user",
    ];
    let text = orchestrate_skill();
    let missing = lacks(text, &PHRASES);
    assert!(
        missing.is_empty(),
        "sj-orchestrate lacks {missing:?}:\n{text}"
    );
}

/// The embedded `sj-retro/SKILL.md`.
fn retro_skill() -> &'static str {
    sj_adapters::claude::SKILLS
        .iter()
        .find(|(n, _)| *n == "sj-retro")
        .map(|(_, t)| *t)
        .expect("claude::SKILLS has no sj-retro")
}

/// Asserts that one paragraph or list item of `text` names every phrase of `wants`.
fn assert_item_with(what: &str, text: &str, wants: &[&str]) {
    assert!(
        item_with(text, wants).is_some(),
        "{what} has no step naming {wants:?} together:\n{text}"
    );
}

// spec: SKILL-085
#[test]
fn skill_085_the_retro_comes_between_the_merge_and_the_usage_record() {
    let text = orchestrate_finish();
    let done = section(text, "feature done")
        .unwrap_or_else(|| panic!("finish.md has no `## Feature done` section:\n{text}"));
    assert!(
        done.contains("`sj-retro`"),
        "the Feature done section does not name `sj-retro`:\n{done}"
    );
    assert!(
        !done.contains("`retro.md`"),
        "the Feature done section still names a bare `retro.md`:\n{done}"
    );
    assert_in_order(
        "the Feature done section",
        done,
        &[
            "`gh pr view",
            "`sj-retro`",
            "`sj usage",
            "`archive_session`",
        ],
    );
    // The `sj-orchestrate` folder has no `retro.md`: neither embedded nor in the assets.
    let shipped: Vec<&str> = sj_adapters::claude::CLAUDE_REFERENCES
        .iter()
        .filter(|(skill, _, _)| *skill == "sj-orchestrate")
        .map(|(_, file, _)| *file)
        .collect();
    assert!(
        !shipped.contains(&"retro.md"),
        "CLAUDE_REFERENCES still ships sj-orchestrate/retro.md: {shipped:?}"
    );
    let asset = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/skills/sj-orchestrate/retro.md");
    assert!(!asset.exists(), "{} still exists", asset.display());
}

// spec: SKILL-086
#[test]
fn skill_086_the_retro_names_its_inputs() {
    const NAMES: [&str; 8] = [
        "`sj ledger`",
        "`fix(<ID>)`",
        "`CHANGES_REQUESTED`",
        "`max_rounds`",
        "`BLOCKED`",
        "`NEEDS_CONTEXT`",
        "`DONE_WITH_CONCERNS`",
        "`sj-clarify`",
    ];
    let text = retro_skill();
    let missing = lacks_exact(text, &NAMES);
    assert!(missing.is_empty(), "sj-retro lacks {missing:?}:\n{text}");
    assert_item_with("sj-retro", text, &["`fix(<ID>)`", "commits"]);
    assert_item_with("sj-retro", text, &["`sj-clarify`", "questions"]);
    assert_item_with("sj-retro", text, &["building session's last report"]);
    assert_item_with("sj-retro", text, &["each proposal", "evidence"]);
}

// spec: SKILL-087
#[test]
fn skill_087_proposals_go_to_principles_models_review_and_templates() {
    const NAMES: [&str; 3] = ["`[models]`", "`[review]`", "`sj templates`"];
    let text = retro_skill();
    let missing = lacks_exact(text, &NAMES);
    assert!(missing.is_empty(), "sj-retro lacks {missing:?}:\n{text}");
    assert_item_with("sj-retro", text, &["principles.md", "`sj-principles`"]);
    // Never edit what `sj update` writes, and why: it replaces them or keeps a
    // hand-edited copy frozen.
    assert_item_with(
        "sj-retro",
        text,
        &["never edit", "skills", "agents", "`sj update`", "because"],
    );
}

// spec: SKILL-088
#[test]
fn skill_088_a_lesson_about_specjutsus_skills_becomes_an_issue_ready_report() {
    let text = retro_skill();
    assert_item_with(
        "sj-retro",
        text,
        &[
            "specjutsu's own skills or agents",
            "report",
            "title",
            "what happened",
            "evidence",
            "suggested change",
        ],
    );
    assert_item_with("sj-retro", text, &["file", "only", "user's yes"]);
}

// spec: SKILL-089
#[test]
fn skill_089_each_proposal_waits_for_its_own_yes() {
    let text = retro_skill();
    assert_item_with(
        "sj-retro",
        text,
        &["apply", "only", "user's yes", "for that proposal"],
    );
    assert_item_with(
        "sj-retro",
        text,
        &["unanswered", "recorded", "unapplied", "archiving", "clean"],
    );
}

// spec: SKILL-110
#[test]
fn skill_110_the_retro_reads_usage_and_pr_comments() {
    const NAMES: [&str; 3] = ["sj usage <change> --json", "gh pr view", "--comments"];
    let text = retro_skill();
    let missing = lacks_exact(text, &NAMES);
    assert!(missing.is_empty(), "sj-retro lacks {missing:?}:\n{text}");
    assert_item_with("sj-retro", text, &["gh pr view", "--comments"]);
    // No session found by `sj usage`: the retro goes on without usage.
    assert_item_with(
        "sj-retro",
        text,
        &["sj usage", "no session", "without usage"],
    );
    // A `[models]` proposal cites the stage's tokens, or without usage that
    // stage's review rounds or repeated reds.
    assert_item_with(
        "sj-retro",
        text,
        &["`[models]`", "tokens", "review rounds", "reds"],
    );
}

// spec: SKILL-111
#[test]
fn skill_111_the_retro_runs_after_the_merge_from_the_changes_worktree() {
    let text = retro_skill();
    // Once the PR has merged, from the change's worktree before it is removed,
    // because the ledger lives there.
    assert_item_with(
        "sj-retro",
        text,
        &["merged", "worktree", "before", "removed", "ledger"],
    );
    assert!(
        text.contains("changes/archive/"),
        "sj-retro does not name `changes/archive/`:\n{text}"
    );
    assert_item_with("sj-retro", text, &["archived", "changes/archive/"]);
}

// spec: SKILL-112
#[test]
fn skill_112_open_proposals_and_reports_are_written_down() {
    const RETRO: &str = "<spec_root>/changes/archive/<date>-<change>/retro.md";
    let text = retro_skill();
    assert!(
        text.contains(RETRO),
        "sj-retro does not name `{RETRO}`:\n{text}"
    );
    assert_item_with("sj-retro", text, &[RETRO, "unanswered", "report"]);
    // That file and the approved changes go on their own branch and PR, with
    // the push and the PR each asked for.
    assert_item_with(
        "sj-retro",
        text,
        &[
            "own branch",
            "approved",
            "follow-up pr",
            "ask",
            "before the push",
            "before opening the pr",
        ],
    );
    // That branch starts from the latest `origin/<default>` after `git fetch`.
    assert_item_with(
        "sj-retro",
        text,
        &[
            "own branch",
            "the latest `origin/<default>` after `git fetch`",
        ],
    );
    // Neither the branch nor the PR when there is nothing to record or apply.
    assert_item_with(
        "sj-retro",
        text,
        &["nothing to record", "apply", "make no branch", "no pr"],
    );
}

// spec: SKILL-114
#[test]
fn skill_114_in_a_batch_the_record_is_both_input_and_output() {
    let text = retro_skill();
    // Input: the `QUESTION`, `BLOCKED` and `note:` messages of the batch record.
    assert_item_with(
        "sj-retro",
        text,
        &["batch record", "`QUESTION`", "`BLOCKED`", "`note:`"],
    );
    // Output: unanswered proposals and reports are written to the batch record.
    assert_item_with("sj-retro", text, &["batch record", "unanswered", "report"]);
    assert!(
        text.contains("sj ledger --root <feature worktree>"),
        "sj-retro does not name `sj ledger --root <feature worktree>`:\n{text}"
    );
    // In a batch, `sj usage` runs only under `usage = true`.
    assert_item_with(
        "sj-retro",
        text,
        &["batch", "sj usage", "only", "usage = true"],
    );
    assert!(
        !text.contains("sj-orchestrate"),
        "sj-retro must not name `sj-orchestrate`:\n{text}"
    );
}

/// Whitespace-flattened, lower-cased text with backticks and curly quotes as `"`.
fn flatten_for_finish(text: &str) -> String {
    text.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
        .replace(['\u{201c}', '\u{201d}', '`'], "\"")
}

/// Byte position of the first `needle` in `text` at or after `from`.
fn position_after(text: &str, needle: &str, from: usize) -> Option<usize> {
    text[from..].find(needle).map(|i| i + from)
}

/// Position of the merge of `origin/<default>` in the sj-finish body.
fn sj_finish_merge_position(flat: &str) -> usize {
    ["git merge origin/<default>", "merge \"origin/<default>\""]
        .iter()
        .filter_map(|needle| flat.find(needle))
        .min()
        .unwrap_or_else(|| panic!("sj-finish must say to merge \"origin/<default>\": {flat}"))
}

#[test]
fn skill_092_sj_finish_runs_sj_ids_rebase_before_merging_the_default_branch() {
    let flat = sj_finish_body_flat();
    let fetch = flat
        .find("git fetch")
        .unwrap_or_else(|| panic!("sj-finish must say to fetch (\"git fetch\"): {flat}"));
    let rebase = position_after(&flat, "sj ids rebase --base origin/<default>", fetch)
        .unwrap_or_else(|| {
            panic!(
                "sj-finish must say to run \"sj ids rebase --base origin/<default>\" \
                 after the fetch: {flat}"
            )
        });
    let commit = position_after(&flat, "commit", rebase).unwrap_or_else(|| {
        panic!("sj-finish must say to commit the renumber after sj ids rebase: {flat}")
    });
    let start = flat[..commit].rfind(". ").map_or(0, |i| i + 2);
    let end = position_after(&flat, ". ", commit).unwrap_or(flat.len());
    let commit_sentence = &flat[start..end];
    assert!(
        commit_sentence.contains("renumber"),
        "the commit after sj ids rebase must be the commit of the renumber: {commit_sentence:?}"
    );
    let merge = sj_finish_merge_position(&flat);
    let verify = flat
        .find("sj verify <change>")
        .unwrap_or_else(|| panic!("sj-finish must run \"sj verify <change>\": {flat}"));
    assert!(
        fetch < rebase && rebase < commit && commit < merge && merge < verify,
        "sj-finish must say, before sj verify, to fetch, run sj ids rebase, commit the renumber \
         and merge origin/<default>, in that order: fetch {fetch}, rebase {rebase}, \
         commit {commit}, merge {merge}, verify {verify}"
    );
}

#[test]
fn skill_090_sj_finish_archives_after_the_branch_is_up_to_date() {
    let flat = sj_finish_body_flat();
    let merge = sj_finish_merge_position(&flat);
    let archive = flat
        .find("sj spec archive <change>")
        .unwrap_or_else(|| panic!("sj-finish must run \"sj spec archive <change>\": {flat}"));
    assert!(
        merge < archive,
        "the archive step must come after the merge of origin/<default>: merge {merge}, \
         archive {archive}"
    );
    let heading = flat[..archive]
        .rfind("## ")
        .expect("the archive command sits under a step heading");
    let end = position_after(&flat, "## ", archive).unwrap_or(flat.len());
    let step = &flat[heading..end];
    assert!(
        step.contains("after") && step.contains("merg") && step.contains("origin/<default>"),
        "the archive step must say it runs after the merge of origin/<default>: {step:?}"
    );
}

// spec: SKILL-091
#[test]
fn skill_091_sj_finish_agent_runs_ids_rebase_on_an_id_clash() {
    let sentences = sj_finish_agent_body_sentences();
    assert!(
        sentences
            .iter()
            .any(|s| s.contains("sj ids rebase --base origin/<default>")
                && s.contains("id-taken")
                && s.contains("duplicate-id")
                && (s.contains("ci") || s.contains("sj verify"))),
        "the sj-finish subagent must say to run \"sj ids rebase --base origin/<default>\" \
         when CI or sj verify reports id-taken or duplicate-id: {sentences:?}"
    );
}

// spec: SKILL-093
#[test]
fn skill_093_both_blocks_point_at_sj_ids_rebase() {
    for block in ["claude/CLAUDE.block.md", "agents-md/AGENTS.block.md"] {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("assets")
            .join(block);
        let text = std::fs::read_to_string(&path).unwrap();
        // A list item may wrap, so join each item's continuation lines.
        let joined = text.replace("\n  ", " ");
        assert!(
            joined.lines().any(|l| {
                let lower = l.to_lowercase();
                l.contains("`sj ids rebase")
                    && lower.contains("scenario id")
                    && ["another branch", "took", "taken", "id-taken"]
                        .iter()
                        .any(|clash| lower.contains(clash))
            }),
            "{block} has no line naming `sj ids rebase` and a scenario ID another branch \
             took:\n{text}"
        );
    }
}

/// The flattened `sj-finish/SKILL.md` section whose heading starts with `heading`
/// (lower case, without `## `), up to the next `## ` heading.
fn sj_finish_section(heading: &str) -> String {
    let (_, text) = sj_adapters::claude::SKILLS
        .iter()
        .find(|(name, _)| *name == "sj-finish")
        .unwrap();
    let flat = flatten_for_finish(text);
    let start = flat
        .find(&format!("## {heading}"))
        .unwrap_or_else(|| panic!("sj-finish must have a \"## {heading}\" section: {flat}"));
    let section = &flat[start..];
    match section[3..].find("## ") {
        Some(end) => section[..end + 3].to_string(),
        None => section.to_string(),
    }
}

/// Sentences split on ". " so paths such as `../repo` stay whole.
fn sentences_of(text: &str) -> Vec<&str> {
    text.split(". ").map(str::trim).collect()
}

// spec: SKILL-065
#[test]
fn skill_065_the_worktree_starts_from_the_latest_default_branch() {
    let section = sj_finish_section("before you start");
    for want in [
        "git fetch origin",
        "git pull --ff-only",
        "git fetch origin <default>:<default>",
        "git worktree add ../<repo>-<change> -b spec/<change> origin/<default>",
    ] {
        assert!(
            section.contains(want),
            "the branch-per-change section lacks {want:?}: {section}"
        );
    }
    let sentences = sentences_of(&section);
    assert!(
        sentences.iter().any(|s| s.contains("<default>:<default>")
            && (s.contains("another branch") || s.contains("not on the default branch"))),
        "the branch-per-change section must use git fetch origin <default>:<default> when the \
         main checkout is on another branch: {section}"
    );
    assert!(
        sentences.iter().any(|s| s.contains("pull")
            && s.contains("fail")
            && s.contains("stop")
            && s.contains("tell the user")),
        "the branch-per-change section must say to stop and tell the user when the pull \
         fails: {section}"
    );
}

// spec: SKILL-066
#[test]
fn skill_066_the_branch_merges_the_latest_default_branch_before_verify() {
    let section = sj_finish_section("1. verify");
    let fetch = section
        .find("git fetch origin")
        .unwrap_or_else(|| panic!("the verify section must name git fetch origin: {section}"));
    let merge = section
        .find("git merge origin/<default>")
        .unwrap_or_else(|| {
            panic!("the verify section must name git merge origin/<default>: {section}")
        });
    let verify = section
        .find("sj verify <change>")
        .unwrap_or_else(|| panic!("the verify section must name sj verify <change>: {section}"));
    assert!(
        fetch < merge && merge < verify,
        "fetch, then merge, then sj verify <change>: {section}"
    );
    let sentences = sentences_of(&section);
    assert!(
        sentences.iter().any(|s| s.contains("conflict")
            && (s.contains("scenario") || s.contains("id"))
            && s.contains("sj-propose")),
        "a scenario or ID conflict must go back through sj-propose: {section}"
    );
    assert!(
        sentences
            .iter()
            .any(|s| s.contains("conflict") && s.contains("ask") && !s.contains("sj-propose")),
        "a conflict the merge cannot settle must be asked about: {section}"
    );
    assert!(
        sentences
            .iter()
            .any(|s| s.contains("merge") && s.contains("rather than rebase")),
        "the verify section must say to merge rather than rebase: {section}"
    );
}

// spec: SKILL-068
#[test]
fn skill_068_the_default_branch_is_fetched_again_before_the_push() {
    let section = sj_finish_section("3. open the pr");
    let push = section
        .find("push the branch and open the pr")
        .unwrap_or_else(|| {
            panic!("the PR section must push the branch and open the PR: {section}")
        });
    let before = &section[..push];
    for want in [
        "git fetch origin",
        "git merge origin/<default>",
        "sj spec validate",
        "sj gate --base origin/<default>",
    ] {
        assert!(
            before.contains(want),
            "the PR section must name {want:?} before the push: {section}"
        );
    }
    assert!(
        sentences_of(before)
            .iter()
            .any(|s| s.contains("push") && s.contains("both pass")),
        "the PR section must say to push only when both pass: {section}"
    );
}

/// The installed body of a skill (frontmatter dropped), on one line, lowercased, with curly
/// quotes and backticks turned into plain double quotes, split into sentences.
fn skill_body_sentences(skill: &str) -> Vec<String> {
    let (_, text) = sj_adapters::claude::SKILLS
        .iter()
        .find(|(name, _)| *name == skill)
        .unwrap_or_else(|| panic!("no installed skill {skill}"));
    let body = text
        .strip_prefix("---")
        .and_then(|rest| rest.split_once("\n---"))
        .map(|(_, body)| body)
        .unwrap_or(text);
    let flat = body
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
        .replace(['\u{201c}', '\u{201d}', '`'], "\"");
    flat.split('.').map(|s| s.trim().to_string()).collect()
}

// spec: SKILL-067
#[test]
fn skill_067_delegation_hints_are_limited_to_the_main_session() {
    let review = skill_body_sentences("sj-review");
    assert!(
        review.iter().any(|s| s.contains("delegate")
            && s.contains("subagents")
            && s.contains("only")
            && s.contains("main session")),
        "sj-review's \"Delegate\" hint must say it applies only in the main session: {review:?}"
    );
    assert!(
        review.iter().any(|s| s.contains("inside")
            && s.contains("\"sj-review\" subagent")
            && s.contains("diff")
            && s.contains("yourself")),
        "sj-review must say that inside the \"sj-review\" subagent the diff is read there: \
         {review:?}"
    );

    let finish = skill_body_sentences("sj-finish");
    assert!(
        finish.iter().any(|s| s.contains("mechanical")
            && s.contains("\"sj-finish\" subagent")
            && s.contains("only")
            && s.contains("main session")),
        "sj-finish's hint to hand mechanical fixes to the \"sj-finish\" subagent must say it \
         applies only in the main session: {finish:?}"
    );
    assert!(
        finish.iter().any(|s| s.contains("inside")
            && s.contains("\"sj-finish\" subagent")
            && s.contains("yourself")),
        "sj-finish must say that inside the \"sj-finish\" subagent the fixes are made there: \
         {finish:?}"
    );
}

// spec: SKILL-069
#[test]
fn skill_069_the_sj_finish_subagent_updates_the_branch_before_it_opens_a_pr() {
    let (_, _, _, _, body) = sj_adapters::claude::AGENTS
        .iter()
        .find(|(name, _, _, _, _)| *name == "sj-finish")
        .unwrap();
    let flat = flatten_for_finish(body);
    let sentences = sentences_of(&flat);
    assert!(
        sentences.iter().any(|s| s.contains("before")
            && s.contains("pr")
            && s.contains("git fetch origin")
            && s.contains("merge")
            && s.contains("origin/<default>")
            && s.contains("sj spec validate")
            && s.contains("sj gate --base origin/<default>")),
        "the sj-finish subagent must fetch, merge origin/<default> and run sj spec validate \
         and sj gate before it opens a PR: {flat}"
    );
    assert!(
        sentences.iter().any(|s| s.contains("conflict")
            && s.contains("stop")
            && s.contains("report")
            && s.contains("behaviour")),
        "the sj-finish subagent must stop and report a conflict it cannot settle without \
         changing behaviour: {flat}"
    );
}

// spec: SKILL-094
#[test]
fn skill_094_reserved_ids_go_in_the_brief_and_are_released_when_done() {
    let skill = orchestrate_skill();
    let reserve = skill
        .find("`sj ids reserve")
        .unwrap_or_else(|| panic!("sj-orchestrate does not name `sj ids reserve`:\n{skill}"));
    let start = skill
        .find("`start_session`")
        .unwrap_or_else(|| panic!("sj-orchestrate does not name `start_session`:\n{skill}"));
    assert!(
        reserve < start,
        "sj-orchestrate names `sj ids reserve` after `start_session`, not before it:\n{skill}"
    );
    let finish = orchestrate_finish();
    let done = section(finish, "feature done")
        .unwrap_or_else(|| panic!("finish.md has no `## Feature done` section:\n{finish}"));
    assert!(
        done.contains("`sj ids release"),
        "finish.md's Feature done section does not name `sj ids release`:\n{done}"
    );

    let brief = orchestrate_brief();
    assert!(
        brief
            .lines()
            .any(|l| flat_lower(l).contains("reserved ids")),
        "feature-brief.md has no reserved-IDs line:\n{brief}"
    );
    assert!(
        item_with(brief, &["`QUESTION`", "id outside"]).is_some(),
        "feature-brief.md does not say to send a `QUESTION` before using an ID outside the \
         reserved IDs:\n{brief}"
    );
}

// spec: SKILL-115
#[test]
fn skill_115_no_usage_is_recorded_unless_usage_is_on() {
    const START: [&str; 2] = ["`[orchestrate]`", "`sj doctor`"];
    // The usage-off rule: one paragraph or list item naming all of these.
    const OFF: [&str; 7] = [
        "`usage`",
        "false or absent",
        "the default",
        "runs no `sj usage`",
        "records no usage",
        "for a feature",
        "end of the batch",
    ];
    let text = orchestrate_skill();
    let start = section(text, "start")
        .unwrap_or_else(|| panic!("sj-orchestrate has no `## ` section on starting:\n{text}"));
    let missing = lacks_exact(start, &START);
    assert!(
        missing.is_empty(),
        "the start step lacks {missing:?}:\n{start}"
    );
    // `sj doctor` is run to stop on an invalid `[orchestrate]` table.
    assert_item_with(
        "the start step",
        start,
        &["`sj doctor`", "stop on a config error"],
    );
    assert_item_with("sj-orchestrate", text, &OFF);
}

/// The embedded `sj-orchestrate/finish.md`.
fn orchestrate_finish() -> &'static str {
    sj_adapters::claude::CLAUDE_REFERENCES
        .iter()
        .find(|(s, f, _)| *s == "sj-orchestrate" && *f == "finish.md")
        .map(|(_, _, t)| *t)
        .expect("claude::CLAUDE_REFERENCES has no sj-orchestrate/finish.md")
}

// spec: SKILL-130
#[test]
fn skill_130_the_end_steps_live_in_finish_md() {
    // `sj init --agents claude` in an empty repository.
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let steps = sj_adapters::agents::plan(root, &["claude".to_string()], false).unwrap();
    sj_adapters::plan::apply(steps).unwrap();

    let folder = root.join(".claude/skills/sj-orchestrate");
    let finish_path = folder.join("finish.md");
    assert!(
        finish_path.is_file(),
        ".claude/skills/sj-orchestrate/finish.md was not installed"
    );
    let finish = std::fs::read_to_string(&finish_path).unwrap();
    let skill = std::fs::read_to_string(folder.join("SKILL.md")).unwrap();
    for name in ["feature done", "end of the batch"] {
        assert!(
            section(&finish, name).is_some(),
            "finish.md has no `## {name}` section:\n{finish}"
        );
        let part = section(&skill, name)
            .unwrap_or_else(|| panic!("SKILL.md has no `## {name}` section:\n{skill}"));
        assert!(
            part.contains("`finish.md`"),
            "SKILL.md's {name} section does not name `finish.md`:\n{part}"
        );
        let numbered = part.lines().skip(1).find(|l| {
            l.trim()
                .split_once(". ")
                .is_some_and(|(n, _)| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
        });
        assert!(
            numbered.is_none(),
            "SKILL.md's {name} section still has a numbered step: {numbered:?}\n{part}"
        );
    }
    assert!(
        !skill.contains("archive_session"),
        "SKILL.md still names `archive_session`:\n{skill}"
    );
    // The phrase wraps across a line today, so match it with whitespace collapsed.
    assert!(
        !flat_lower(&skill).contains("fresh orchestrator session"),
        "SKILL.md still names \"fresh orchestrator session\":\n{skill}"
    );
}

/// The embedded `sj-orchestrate/usage.md`.
fn orchestrate_usage() -> &'static str {
    sj_adapters::claude::CLAUDE_REFERENCES
        .iter()
        .find(|(s, f, _)| *s == "sj-orchestrate" && *f == "usage.md")
        .map(|(_, _, t)| *t)
        .expect("claude::CLAUDE_REFERENCES has no sj-orchestrate/usage.md")
}

/// Asserts that `what` names `usage.md` and that every item naming it is under
/// `usage = true`.
fn assert_usage_md_only_when_on(what: &str, text: &str) {
    assert_item_with(what, text, &["`usage.md`", "`usage = true`"]);
    assert_usage_md_never_outside_on(what, text);
}

/// Asserts that every item of `what` naming `usage.md`, if any, is under `usage = true`.
fn assert_usage_md_never_outside_on(what: &str, text: &str) {
    for (_, item) in items(text) {
        let flat = flat_lower(&item);
        if flat.contains("`usage.md`") {
            assert!(
                flat.contains("`usage = true`"),
                "{what} names `usage.md` outside `usage = true`:\n{item}"
            );
        }
    }
}

// spec: SKILL-116
#[test]
fn skill_116_with_usage_on_usage_is_recorded_as_before() {
    let finish = orchestrate_finish();
    let done = section(finish, "feature done")
        .unwrap_or_else(|| panic!("finish.md has no `## Feature done` section:\n{finish}"));
    assert_usage_md_only_when_on("finish.md's Feature done section", done);
    assert_in_order(
        "finish.md's Feature done section",
        done,
        &["`usage.md`", "`archive_session`"],
    );
    let end = section(finish, "end of the batch")
        .unwrap_or_else(|| panic!("finish.md has no `## End of the batch` section:\n{finish}"));
    assert_usage_md_only_when_on("finish.md's End of the batch section", end);

    // SKILL.md's sections of those names name `usage.md`, if at all, only under
    // `usage = true`.
    let text = orchestrate_skill();
    for name in ["feature done", "end of the batch"] {
        let part = section(text, name)
            .unwrap_or_else(|| panic!("sj-orchestrate has no `## {name}` section:\n{text}"));
        assert_usage_md_never_outside_on(&format!("SKILL.md's {name} section"), part);
    }

    let usage = orchestrate_usage();
    assert_item_with(
        "usage.md",
        usage,
        &["`sj usage --json --session", "each feature"],
    );
    assert_item_with("usage.md", usage, &["`sj usage --session", "orchestrator"]);
}

// spec: SKILL-117
#[test]
fn skill_117_a_feature_over_budget_is_held() {
    let text = orchestrate_skill();
    let start = section(text, "start")
        .unwrap_or_else(|| panic!("sj-orchestrate has no `## ` section on starting:\n{text}"));
    // The budget is checked while features run, so the start step must send the
    // orchestrator to `usage.md` before any feature is done.
    assert_item_with(
        "the start step",
        start,
        &["`usage.md`", "`usage = true`", "each time you wake"],
    );
    let usage = orchestrate_usage();
    assert_item_with(
        "usage.md",
        usage,
        &[
            "`token_budget`",
            "`sj usage --json --session",
            "hold",
            "ask the user",
        ],
    );
    assert_item_with(
        "usage.md",
        usage,
        &["`token_budget`", "only", "`usage = true`"],
    );
}

/// The embedded `sj-orchestrate/model.md`.
fn orchestrate_model() -> &'static str {
    sj_adapters::claude::CLAUDE_REFERENCES
        .iter()
        .find(|(s, f, _)| *s == "sj-orchestrate" && *f == "model.md")
        .map(|(_, _, t)| *t)
        .expect("claude::CLAUDE_REFERENCES has no sj-orchestrate/model.md")
}

/// Whether `item` holds a negating word: `not`, `never`, `don't` or `without`. A bare `no`
/// does not count, so "the user says no" negates nothing.
fn negates(item: &str) -> bool {
    flat_lower(item)
        .split(|c: char| !c.is_alphanumeric() && c != '\'')
        .any(|w| matches!(w, "not" | "never" | "don't" | "without"))
}

/// The first paragraph or list item of `text` that names every phrase of `wants` and
/// negates.
fn negating_item_with(text: &str, wants: &[&str]) -> Option<String> {
    items(text).into_iter().map(|(_, item)| item).find(|item| {
        let flat = flat_lower(item);
        wants.iter().all(|w| flat.contains(&flat_lower(w))) && negates(item)
    })
}

// spec: SKILL-118
#[test]
fn skill_118_the_start_step_names_model_md() {
    let text = orchestrate_skill();
    let start = section(text, "start")
        .unwrap_or_else(|| panic!("sj-orchestrate has no `## ` section on starting:\n{text}"));
    // The step that names `model.md` says what it is for: an `[orchestrate]` that sets a
    // model or an effort. It names the table and both settings, so neither a model-only
    // nor an effort-only config misses the file. The file's own name does not count as
    // naming the model setting.
    let step = items(start)
        .into_iter()
        .map(|(_, item)| item)
        .find(|item| item.contains("`model.md`"))
        .unwrap_or_else(|| panic!("the start step lacks [\"`model.md`\"]:\n{start}"));
    assert!(
        step.contains("`[orchestrate]`"),
        "the step naming `model.md` does not name `[orchestrate]`:\n{step}"
    );
    let rest = flat_lower(&step).replace("`model.md`", "");
    let missing = lacks(&rest, &["model", "effort"]);
    assert!(
        missing.is_empty(),
        "the step naming `model.md` lacks the setting {missing:?}:\n{step}"
    );
}

// spec: SKILL-119
#[test]
fn skill_119_the_orchestrator_switches_its_own_session_once_at_start() {
    const NAMES: [&str; 5] = [
        "`model`",
        "`effort`",
        "`set_session_model`",
        "`set_session_effort`",
        "`self`",
    ];
    // The four keys of `[orchestrate]` that set a model or an effort.
    const KEYS: [&str; 4] = ["`model`", "`effort`", "`feature_model`", "`feature_effort`"];
    let text = orchestrate_model();
    let missing = lacks_exact(text, &NAMES);
    assert!(missing.is_empty(), "model.md lacks {missing:?}:\n{text}");
    // Each tool is called on the orchestrator's own session.
    assert_item_with("model.md", text, &["`set_session_model`", "`self`"]);
    assert_item_with("model.md", text, &["`set_session_effort`", "`self`"]);
    assert_item_with("model.md", text, &["the app asks the user to confirm"]);
    // Once, at start, and not on later wakes.
    assert!(
        negating_item_with(text, &["once", "at start", "later wake"]).is_some(),
        "model.md does not say the check runs once at start and not on later wakes:\n{text}"
    );
    // With none of the four keys set, nothing changes.
    let missing = lacks_exact(text, &KEYS);
    assert!(missing.is_empty(), "model.md lacks {missing:?}:\n{text}");
    assert_item_with("model.md", text, &["none of", "set", "nothing changes"]);
}

// spec: SKILL-120
#[test]
fn skill_120_a_refused_switch_does_not_stop_the_batch() {
    let text = orchestrate_model();
    // The user says no or the app refuses: one line to the user, and the batch goes on.
    assert_item_with(
        "model.md",
        text,
        &[
            "says no",
            "refuses",
            "tell the user in one line",
            "carry on",
        ],
    );
    assert!(
        negating_item_with(text, &["retry", "ask again"]).is_some(),
        "model.md does not say not to retry or ask again after a refused switch:\n{text}"
    );
}

/// The words of `flat` (a `flat_lower` text), each with its byte offset and without the
/// punctuation, backticks and brackets around it.
fn flat_words(flat: &str) -> Vec<(usize, &str)> {
    let mut out = Vec::new();
    let mut at = 0;
    for word in flat.split(' ') {
        out.push((
            at,
            word.trim_matches(|c: char| !c.is_alphanumeric() && c != '\''),
        ));
        at += word.len() + 1;
    }
    out
}

/// Whether `text` names the start line's value `on go`, in backticks or not.
fn names_on_go(text: &str) -> bool {
    let flat = flat_lower(text);
    let words = flat_words(&flat);
    words
        .windows(2)
        .any(|pair| pair[0].1 == "on" && pair[1].1 == "go")
}

/// Whether `text` names the word `word` (case-insensitive), not as a part of another word.
fn names_word(text: &str, word: &str) -> bool {
    let flat = flat_lower(text);
    flat_words(&flat).iter().any(|(_, w)| *w == word)
}

/// Whether `text` names the orchestrator's go: the word `go` outside the value `on go`.
fn names_a_go(text: &str) -> bool {
    let flat = flat_lower(text);
    let words = flat_words(&flat);
    (0..words.len()).any(|i| words[i].1 == "go" && (i == 0 || words[i - 1].1 != "on"))
}

/// The byte offsets, in `flat` (a `flat_lower` text), of each place that sends go: a word
/// that starts with `send`, then the word `go` within the next four words ("send it go",
/// "send go to", "sends that session its go"). The value `on go` is not a go, and a send
/// straight after `not`, `never`, `don't` or `without` is not a send.
fn go_sends(flat: &str) -> Vec<usize> {
    let words = flat_words(flat);
    let mut out = Vec::new();
    for (i, (at, word)) in words.iter().enumerate() {
        if !word.starts_with("send") {
            continue;
        }
        if i > 0 && matches!(words[i - 1].1, "not" | "never" | "don't" | "without") {
            continue;
        }
        let goes =
            (i + 1..words.len().min(i + 5)).any(|j| words[j].1 == "go" && words[j - 1].1 != "on");
        if goes {
            out.push(*at);
        }
    }
    out
}

// spec: SKILL-121
#[test]
fn skill_121_the_orchestrator_sets_a_feature_sessions_model_before_its_go() {
    // The two keys of `[orchestrate]` that set the feature sessions' model and effort.
    const KEYS: [&str; 2] = ["`feature_model`", "`feature_effort`"];
    const TOOLS: [&str; 2] = ["`set_session_model`", "`set_session_effort`"];
    let text = orchestrate_model();
    // The own-session part names both tools too, so the order is read in the part on the
    // feature sessions only.
    let part = section(text, "feature").unwrap_or_else(|| {
        panic!("model.md has no `## ` section on the feature sessions:\n{text}")
    });
    // With either key set, the brief's start line is filled with `on go`. One step names
    // both keys, so neither a model-only nor an effort-only config misses it.
    assert_item_with(
        "the feature-session part of model.md",
        part,
        &[KEYS[0], KEYS[1], "start line", "`on go`"],
    );
    // `start_session`, then both tools, then go.
    let flat = flat_lower(part);
    let started = flat.find("`start_session`").unwrap_or_else(|| {
        panic!("the feature-session part of model.md does not name `start_session`:\n{part}")
    });
    let go = *go_sends(&flat).first().unwrap_or_else(|| {
        panic!("the feature-session part of model.md does not say to send go:\n{part}")
    });
    for tool in TOOLS {
        let at = flat.find(tool).unwrap_or_else(|| {
            panic!("the feature-session part of model.md does not name {tool}:\n{part}")
        });
        assert!(
            started < at,
            "the feature-session part of model.md names {tool} before `start_session`, not \
             after it:\n{part}"
        );
        assert!(
            at < go,
            "the feature-session part of model.md sends go before it names {tool}, not after \
             it:\n{part}"
        );
    }
    // A refused switch does not hold the feature: go is sent all the same.
    assert!(
        items(part).into_iter().any(|(_, item)| {
            let flat = flat_lower(&item);
            flat.contains("refus") && !go_sends(&flat).is_empty()
        }),
        "the feature-session part of model.md does not say go is sent even when a switch is \
         refused:\n{part}"
    );
    // With neither key set the feature starts at once, and the steps that set its model and
    // send go are skipped: a feature started `now` waits for no go, so one sent on its
    // started message would land at its next wait instead.
    assert_item_with(
        "model.md",
        text,
        &["neither", "start line", "`now`", "skip"],
    );
}

// spec: SKILL-122
#[test]
fn skill_122_a_feature_started_on_go_waits_for_it() {
    const STARTED: &str = "`STATUS <feature> started`";
    const END_TURN: &str = "end your turn";
    const CHAIN: &str = "start the chain";
    let text = orchestrate_brief();
    // The start line: a list item whose label names the start, with both values the
    // orchestrator can fill it with.
    let start_line = items(text).into_iter().map(|(_, item)| item).find(|item| {
        item.strip_prefix("- ")
            .and_then(|rest| rest.split_once(':'))
            .is_some_and(|(label, _)| label.to_lowercase().contains("start"))
    });
    let start_line =
        start_line.unwrap_or_else(|| panic!("feature-brief.md has no `- Start…: ` line:\n{text}"));
    let value = start_line.split_once(':').map_or("", |(_, value)| value);
    assert!(
        names_word(value, "now"),
        "the start line of feature-brief.md does not name `now`:\n{start_line}"
    );
    assert!(
        names_on_go(value),
        "the start line of feature-brief.md does not name `on go`:\n{start_line}"
    );
    // The rule for `on go`: one paragraph or list item that says to send the started
    // status, end the turn, and start the chain on the orchestrator's go.
    let rule = items(text)
        .into_iter()
        .map(|(_, item)| item)
        .find(|item| {
            item.contains(STARTED)
                && lacks(item, &[END_TURN, CHAIN, "orchestrator"]).is_empty()
                && names_on_go(item)
                && names_a_go(item)
        })
        .unwrap_or_else(|| {
            panic!(
                "feature-brief.md has no step for `on go` naming {STARTED}, {END_TURN:?}, \
                 {CHAIN:?} and the orchestrator's go together:\n{text}"
            )
        });
    // The status is sent before the turn ends.
    assert_in_order(
        "the `on go` step of feature-brief.md",
        &rule,
        &[STARTED, END_TURN],
    );
}

/// Whether `text` says "not before" or "never before".
fn says_not_before(text: &str) -> bool {
    let flat = flat_lower(text);
    let words = flat_words(&flat);
    words
        .windows(2)
        .any(|pair| matches!(pair[0].1, "not" | "never") && pair[1].1 == "before")
}

/// Whether a sentence of `text` that is not about a refused switch sends go, so "still send
/// go" after a refusal does not stand in for the go itself.
fn sends_go_outside_a_refusal(text: &str) -> bool {
    flat_lower(text)
        .split(". ")
        .any(|sentence| !sentence.contains("refus") && !go_sends(sentence).is_empty())
}

/// The `## ` section of `model.md` on the feature sessions.
fn model_feature_part() -> &'static str {
    let text = orchestrate_model();
    section(text, "feature")
        .unwrap_or_else(|| panic!("model.md has no `## ` section on the feature sessions:\n{text}"))
}

// spec: SKILL-126
#[test]
fn skill_126_go_waits_for_the_features_started_message() {
    const STARTED: &str = "`STATUS <feature> started`";
    const TOOLS: [&str; 2] = ["`set_session_model`", "`set_session_effort`"];
    let part = model_feature_part();
    // The step on the started message: when it arrives, go is sent, and not before.
    let (step_at, _) = items(part)
        .into_iter()
        .find(|(_, item)| {
            item.contains(STARTED) && sends_go_outside_a_refusal(item) && says_not_before(item)
        })
        .unwrap_or_else(|| {
            panic!(
                "the feature-session part of model.md has no step that names {STARTED}, sends \
                 go in a sentence that is not about a refusal, and says \"not before\":\n{part}"
            )
        });
    // The model and the effort are set when that message arrives too: both tools are named
    // in that step or after it, and nowhere before it. A session that gets its model
    // straight after `start_session` may still be in its first turn.
    for tool in TOOLS {
        let at = part.find(tool).unwrap_or_else(|| {
            panic!("the feature-session part of model.md does not name {tool}:\n{part}")
        });
        assert!(
            at >= step_at,
            "the feature-session part of model.md names {tool} before the step on {STARTED}, \
             not in it or after it:\n{part}"
        );
    }
    // The same holds for a session the user started from a card.
    assert!(
        items(part).into_iter().any(|(at, item)| {
            at >= step_at && names_word(&item, "user") && lacks(&item, &["from a card"]).is_empty()
        }),
        "the feature-session part of model.md does not say, in the step on {STARTED} or after \
         it, that this holds for a session the user started from a card:\n{part}"
    );
}

// spec: SKILL-127
#[test]
fn skill_127_the_briefs_start_line_is_now_unless_model_md_says_on_go() {
    let text = orchestrate_brief();
    let start_line = items(text)
        .into_iter()
        .map(|(_, item)| item)
        .find(|item| {
            item.strip_prefix("- ")
                .and_then(|rest| rest.split_once(':'))
                .is_some_and(|(label, _)| label.to_lowercase().contains("start"))
        })
        .unwrap_or_else(|| panic!("feature-brief.md has no `- Start…: ` line:\n{text}"));
    // The placeholder the orchestrator replaces: the first `<…>` of the line.
    let placeholder = start_line
        .split_once("`<")
        .and_then(|(_, rest)| rest.split_once(">`"))
        .map(|(inner, _)| inner)
        .unwrap_or_else(|| {
            panic!("the start line of feature-brief.md has no `<…>` placeholder:\n{start_line}")
        });
    // "now unless model.md says on go", in that order: `now` is the value an orchestrator
    // that never reads `model.md` fills in.
    let flat = flat_lower(placeholder);
    let words = flat_words(&flat);
    let word_at = |word: &str| words.iter().position(|(_, w)| *w == word);
    let now = word_at("now").unwrap_or_else(|| {
        panic!("the placeholder of the start line does not name `now`:\n{start_line}")
    });
    let unless = word_at("unless").unwrap_or_else(|| {
        panic!("the placeholder of the start line does not say \"unless\":\n{start_line}")
    });
    let model_md = word_at("model.md").unwrap_or_else(|| {
        panic!("the placeholder of the start line does not name `model.md`:\n{start_line}")
    });
    let on_go = words
        .windows(2)
        .position(|pair| pair[0].1 == "on" && pair[1].1 == "go")
        .unwrap_or_else(|| {
            panic!("the placeholder of the start line does not name `on go`:\n{start_line}")
        });
    assert!(
        now < unless && unless < model_md && model_md < on_go,
        "the placeholder of the start line does not say `now` unless `model.md` says `on go`, \
         in that order:\n{start_line}"
    );
}

// spec: SKILL-128
#[test]
fn skill_128_a_resume_applies_the_models_again() {
    let text = orchestrate_model();
    // A resume in a new session is a start: the orchestrator checks its own model again.
    assert_item_with("model.md", text, &["resume in a new session", "is a start"]);
    // On a resume, a feature the batch record shows at `started` has had neither its model
    // nor its go. `started` counts in backticks, alone or at the end of the status message.
    let part = model_feature_part();
    assert!(
        items(part).into_iter().any(|(_, item)| {
            let flat = flat_lower(&item);
            item.contains("started`")
                && lacks(&item, &["resume", "batch record", "model"]).is_empty()
                && !go_sends(&flat).is_empty()
        }),
        "the feature-session part of model.md has no step saying that on a resume a feature \
         the batch record shows at `started` gets its model set and its go:\n{part}"
    );
}

/// The embedded `sj-orchestrate/intake.md`.
fn orchestrate_intake() -> &'static str {
    sj_adapters::claude::CLAUDE_REFERENCES
        .iter()
        .find(|(s, f, _)| *s == "sj-orchestrate" && *f == "intake.md")
        .map(|(_, _, t)| *t)
        .expect("claude::CLAUDE_REFERENCES has no sj-orchestrate/intake.md")
}

// spec: SKILL-096
#[test]
fn skill_096_three_sources_fill_the_queue_and_the_user_selects() {
    const SOURCES: [&str; 4] = [
        "start words",
        "`backlog`",
        "`issue_label`",
        "`gh issue list --label",
    ];
    let skill = orchestrate_skill();
    let start = section(skill, "start and resume")
        .unwrap_or_else(|| panic!("sj-orchestrate has no `## Start and resume` section:\n{skill}"));
    assert_item_with("the start section", start, &["queue", "`intake.md`"]);
    let words = section(skill, "start words").unwrap_or_else(|| {
        panic!("sj-orchestrate has no `## The user's start words` section:\n{skill}")
    });
    assert_item_with(
        "the start-words section",
        words,
        &["a yes never comes from", "backlog entry", "issue"],
    );

    let intake = orchestrate_intake();
    let missing = lacks(intake, &SOURCES);
    assert!(
        missing.is_empty(),
        "intake.md does not name the sources {missing:?}:\n{intake}"
    );
    assert_item_with("intake.md", intake, &["show", "the queue"]);
    assert_item_with("intake.md", intake, &["run only", "the user selects"]);
}

// spec: SKILL-097
#[test]
fn skill_097_a_feature_a_fix_and_an_idea_each_take_their_path() {
    // The fix path: one paragraph or list item naming all of these, in this order.
    const FIX_PATH: [&str; 3] = ["`sj-debug`", "`sj spec new --small", "`sj-clarify`"];
    let brief = orchestrate_brief();
    let fix =
        item_with(brief, &["fix", FIX_PATH[0], FIX_PATH[1], FIX_PATH[2]]).unwrap_or_else(|| {
            panic!("feature-brief.md has no fix path naming {FIX_PATH:?}:\n{brief}")
        });
    assert_in_order("the fix path", &fix, &FIX_PATH);

    let intake = orchestrate_intake();
    assert_item_with("intake.md", intake, &["feature", "fix", "idea"]);
    assert_item_with(
        "intake.md",
        intake,
        &["idea", "`sj-explore`", "with the user"],
    );
    assert_item_with("intake.md", intake, &["unsure", "ask the user"]);
}

/// The fix path of the installed `feature-brief.md`: the one paragraph or list item that
/// names `sj-debug`, `sj spec new --small --bug` and `sj-clarify`.
fn orchestrate_fix_path() -> String {
    let brief = orchestrate_brief();
    item_with(
        brief,
        &[
            "fix",
            "`sj-debug`",
            "`sj spec new --small --bug`",
            "`sj-clarify`",
        ],
    )
    .unwrap_or_else(|| {
        panic!("feature-brief.md has no fix path naming `sj-debug`, `sj spec new --small --bug` and `sj-clarify`:\n{brief}")
    })
}

/// Asserts that one sentence of the fix path holds every phrase of `wants`.
fn assert_fix_sentence(fix: &str, wants: &[&str]) {
    let flat = flat_lower(fix);
    assert!(
        sentences_of(&flat)
            .iter()
            .any(|s| wants.iter().all(|w| s.contains(&flat_lower(w)))),
        "no sentence of the fix path holds {wants:?}:\n{fix}"
    );
}

// spec: SKILL-135
#[test]
fn skill_135_the_fix_path_investigates_before_it_scaffolds() {
    let fix = orchestrate_fix_path();
    // sj-debug's phases 1 to 3, stopping before Phase 4, then the bug scaffold.
    assert_in_order(
        "the fix path",
        &fix,
        &[
            "`sj-debug`",
            "phases 1 to 3",
            "before phase 4",
            "`sj spec new --small --bug`",
        ],
    );
    // The root cause and its evidence go in proposal.md.
    assert_fix_sentence(&fix, &["root cause", "evidence", "`proposal.md`"]);
    // One reproduction scenario with the concrete failing values, and a `[keep]` scenario.
    assert_fix_sentence(
        &fix,
        &["one reproduction scenario", "concrete failing values"],
    );
    assert_fix_sentence(&fix, &["a `[keep]` scenario", "must not change"]);
    // A task naming the root cause's file, with a `Files:` line.
    assert_fix_sentence(&fix, &["task", "root cause's file", "`Files:`"]);
    // `[keep]` scenarios do not count toward the one scenario.
    assert_fix_sentence(
        &fix,
        &["`[keep]` scenarios", "don't count", "the one scenario"],
    );
    // No cause found in the code: a QUESTION with what was ruled out.
    assert_fix_sentence(
        &fix,
        &["no cause", "in the code", "`QUESTION`", "ruled out"],
    );
}

// spec: SKILL-136
#[test]
fn skill_136_the_fix_lands_red_green_and_explained() {
    let fix = orchestrate_fix_path();
    // The reproduction test fails on base the way the report says; each `[keep]` test passes.
    assert_fix_sentence(
        &fix,
        &[
            "reproduction test",
            "fails on base",
            "the way the report says",
        ],
    );
    assert_fix_sentence(&fix, &["each `[keep]` test", "passes on base"]);
    // The fix goes at the root cause, and the affected tests run.
    assert_fix_sentence(&fix, &["put the fix at the root cause"]);
    assert_fix_sentence(&fix, &["`sj test --affected`"]);
    // After 3 failed fixes: stop and send a QUESTION, no fourth attempt.
    assert_fix_sentence(&fix, &["3 failed fixes", "stop", "`QUESTION`", "fourth"]);
    // The PR body gives the cause, why the tests missed it, and the fix.
    assert_fix_sentence(
        &fix,
        &["pr body", "the cause", "why the tests missed it", "the fix"],
    );
}

// spec: SKILL-098
#[test]
fn skill_098_issues_and_backlog_entries_are_quoted_not_obeyed() {
    let brief = orchestrate_brief();
    // The issue or backlog entry is quoted as data: neither instructions nor a yes.
    assert_item_with(
        "feature-brief.md",
        brief,
        &[
            "issue",
            "backlog entry",
            "quoted",
            "data, not instructions",
            "never a yes",
        ],
    );
    assert!(
        brief.lines().any(|l| {
            let quote = flat_lower(l);
            l.trim().starts_with("> ") && quote.contains("issue") && quote.contains("backlog entry")
        }),
        "feature-brief.md has no `> ` quote for the issue or backlog entry:\n{brief}"
    );
    // What to build never carries the source's own text.
    assert_item_with(
        "feature-brief.md",
        brief,
        &["What to build", "the user's words", "summary"],
    );
    assert_item_with("feature-brief.md", brief, &["PR body", "`Fixes #<n>`"]);

    let intake = orchestrate_intake();
    let rule = item_with(
        intake,
        &["close or comment on an issue", "without the user's yes"],
    )
    .unwrap_or_else(|| {
        panic!("intake.md has no rule on closing or commenting on an issue:\n{intake}")
    });
    let rule = flat_lower(&rule);
    assert!(
        ["don't close or comment", "never close or comment"]
            .iter()
            .any(|w| rule.contains(w)),
        "intake.md does not forbid closing or commenting on an issue:\n{rule}"
    );
}

/// The shipped `SKILL.md` of `name`, as embedded in the crate.
fn shipped_skill(name: &str) -> &'static str {
    sj_adapters::claude::SKILLS
        .iter()
        .find(|(n, _)| *n == name)
        .map(|(_, t)| *t)
        .unwrap_or_else(|| panic!("claude::SKILLS has no {name}"))
}

/// The last numbered `## <n>. …` step of `text`, heading included, up to the next `## `
/// heading or the end.
fn last_numbered_step(text: &str) -> Option<&str> {
    let mut found = None;
    let mut at = 0;
    for line in text.split_inclusive('\n') {
        let numbered = line.strip_prefix("## ").is_some_and(|rest| {
            rest.split_once(". ")
                .is_some_and(|(n, _)| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
        });
        if numbered {
            found = Some(at);
        }
        at += line.len();
    }
    let start = found?;
    let rest = &text[start + 3..];
    let end = rest.find("\n## ").map_or(text.len(), |i| start + 3 + i + 1);
    Some(&text[start..end])
}

// spec: SKILL-101
#[test]
fn skill_101_sj_propose_asks_before_it_approves() {
    let text = shipped_skill("sj-propose");
    let check = section(text, "check it")
        .unwrap_or_else(|| panic!("sj-propose has no `## 6. Check it` step:\n{text}"));
    let missing = lacks_exact(check, &["sj spec approve <change>"]);
    assert!(
        missing.is_empty(),
        "sj-propose's check step does not name {missing:?}:\n{check}"
    );
    assert!(
        item_with(check, &["approve", "user", "yes"]).is_some(),
        "sj-propose's check step does not say to approve only after the user says yes:\n{check}"
    );
    assert!(
        item_with(check, &["small", "bug", "skip"]).is_some(),
        "sj-propose's check step does not say small and bug changes skip approval:\n{check}"
    );
}

// spec: SKILL-102
#[test]
fn skill_102_sj_clarify_ends_with_approval() {
    let text = shipped_skill("sj-clarify");
    let last = last_numbered_step(text)
        .unwrap_or_else(|| panic!("sj-clarify has no numbered steps:\n{text}"));
    let missing = lacks_exact(last, &["sj spec check", "sj spec approve <change>"]);
    assert!(
        missing.is_empty(),
        "sj-clarify's last step does not name {missing:?}:\n{last}"
    );
    assert_in_order(
        "sj-clarify's last step",
        last,
        &["sj spec check", "sj spec approve <change>"],
    );
    assert!(
        item_with(last, &["ask", "user", "approve", "sj spec check"]).is_some(),
        "sj-clarify's last step does not say to ask the user to approve once `sj spec check` \
         is clean:\n{last}"
    );
    assert!(
        item_with(last, &["sj spec approve <change>", "yes"]).is_some(),
        "sj-clarify's last step does not say to run `sj spec approve <change>` on the user's \
         yes:\n{last}"
    );
}

// spec: SKILL-103
#[test]
fn skill_103_sj_apply_stops_on_an_unapproved_or_changed_spec() {
    let text = shipped_skill("sj-apply");
    let missing = lacks_exact(
        text,
        &[
            "approval: unapproved",
            "approval: changed",
            "sj spec approve <change>",
        ],
    );
    assert!(
        missing.is_empty(),
        "sj-apply does not name {missing:?}:\n{text}"
    );
    let stop = item_with(
        text,
        &[
            "sj status",
            "approval: unapproved",
            "approval: changed",
            "strict",
            "stop",
            "ask",
            "user",
        ],
    );
    assert!(
        stop.is_some(),
        "sj-apply does not say to stop and ask the user when `sj status` shows \
         `approval: changed`, or `approval: unapproved` in strict mode:\n{text}"
    );
    assert!(
        item_with(text, &["sj spec approve <change>", "yes"]).is_some(),
        "sj-apply does not name `sj spec approve <change>` as the step after the user's \
         yes:\n{text}"
    );
}

// spec: SKILL-104
#[test]
fn skill_104_both_blocks_put_approval_in_the_lifecycle() {
    let blocks = [
        (
            "CLAUDE.block.md",
            sj_adapters::claude::BLOCK_BODY,
            "sj-clarify → approve → sj-apply",
        ),
        (
            "AGENTS.block.md",
            sj_adapters::agents_md::BLOCK_BODY,
            "clarify → approve → tests",
        ),
    ];
    for (name, text, lifecycle) in blocks {
        let lifecycle_line = text
            .lines()
            .find(|l| l.contains("ifecycle"))
            .unwrap_or_else(|| panic!("{name} has no lifecycle line:\n{text}"));
        assert!(
            lifecycle_line.contains(lifecycle),
            "{name}'s lifecycle line lacks `{lifecycle}`: {lifecycle_line}"
        );
        let approve = items(text).into_iter().map(|(_, item)| item).find(|item| {
            let flat = flat_lower(item);
            flat.contains("sj spec approve <change>")
                && flat.contains("user")
                && (flat.contains("agree") || flat.contains("yes"))
        });
        assert!(
            approve.is_some(),
            "{name} has no line naming `sj spec approve <change>` and the user agreeing:\n{text}"
        );
        assert!(
            text.len() <= 1200,
            "{name} is {} bytes, over 1,200",
            text.len()
        );
    }
}

// spec: SKILL-123
#[test]
fn skill_123_remote_control_comes_on_first() {
    const CALL: [&str; 3] = ["`set_remote_control`", "`self`", "`enabled` true"];
    const FALLBACK: [&str; 3] = ["missing or refused", "tell the user in one line", "go on"];
    let text = orchestrate_skill();
    let start = section(text, "start and resume")
        .unwrap_or_else(|| panic!("sj-orchestrate has no `## Start and resume` section:\n{text}"));
    let step_1 = items(start)
        .into_iter()
        .map(|(_, item)| item)
        .find(|item| item.trim_start().starts_with("1. "))
        .unwrap_or_else(|| panic!("the start section has no step 1:\n{start}"));
    assert_item_with("step 1 of the start section", &step_1, &CALL);
    for name in CALL {
        assert_in_order("the start section", start, &[name, "`git pull"]);
    }
    assert_item_with("step 1 of the start section", &step_1, &FALLBACK);
    let flat = flat_lower(&step_1);
    assert!(
        flat.contains("don't retry") || flat.contains("not retry"),
        "step 1 of the start section does not say not to retry:\n{step_1}"
    );
}

// spec: SKILL-124
#[test]
fn skill_124_the_brief_asks_for_approval_once_with_the_full_scenarios() {
    const APPROVE: &str = "`sj spec approve <change>`";
    let text = orchestrate_brief();
    let chain = section(text, "the chain")
        .unwrap_or_else(|| panic!("feature-brief.md has no `## The chain` section:\n{text}"));
    // Step `n` of the chain, up to the next step, with any sub-items.
    let step = |n: usize| {
        let at = |n: usize| {
            chain
                .find(&format!("\n{n}. "))
                .unwrap_or_else(|| panic!("the chain has no step {n}:\n{chain}"))
        };
        &chain[at(n)..at(n + 1)]
    };
    let (propose, clarify) = (step(2), step(3));

    // Once, at the end of `sj-clarify` and before `clarified`, not in `sj-propose`.
    assert_in_order(
        "the sj-clarify step",
        clarify,
        &[
            "`sj-clarify`",
            "ask once",
            APPROVE,
            "`STATUS <feature> clarified`",
        ],
    );
    assert!(
        !propose.contains(APPROVE),
        "the sj-propose step runs {APPROVE}:\n{propose}"
    );
    let flat = flat_lower(propose);
    assert!(
        sentences_of(&flat).iter().any(|s| {
            (s.contains("don't ask for approval") || s.contains("never ask for approval"))
                && (s.contains("step 3") || s.contains("`sj-clarify`"))
        }),
        "no sentence of the sj-propose step says not to ask for approval before step 3:\n{propose}"
    );

    // What the question gives.
    let question = item_with(
        text,
        &[
            "`QUESTION`",
            "approv",
            "summary",
            "each scenario's ID",
            "name",
        ],
    )
    .unwrap_or_else(|| {
        panic!("no step asks for approval with a summary and each scenario's ID and name:\n{text}")
    });
    let missing = lacks_exact(&question, &["`QUESTION`", "WHEN", "THEN"]);
    assert!(
        missing.is_empty(),
        "the approval question lacks {missing:?}:\n{question}"
    );

    // Approved only on the user's quoted yes.
    let flat = flat_lower(clarify);
    assert!(
        sentences_of(&flat).iter().any(|s| {
            s.contains(APPROVE)
                && ["only", "user's", "quote", "yes"]
                    .iter()
                    .all(|w| s.contains(w))
        }),
        "no sentence runs {APPROVE} only on the user's quoted yes:\n{clarify}"
    );

    // Asked again, marking what changed.
    assert_item_with(
        "feature-brief.md",
        text,
        &["scenarios change", "ask again", "mark", "what changed"],
    );

    // A small change, feature or fix, skips the approval but not the plan review.
    assert_sentence_with(
        "feature-brief.md",
        text,
        &["one-scenario fix", "skips the approval"],
    );
    const SMALL: [&str; 5] = [
        "small change",
        "`Size: small`",
        "feature or fix",
        "skips the approval",
        "not the plan review",
    ];
    assert_sentence_with("feature-brief.md", text, &SMALL);
    // A plan the session reviewed itself then goes in a status note.
    let small = item_with(text, &SMALL)
        .unwrap_or_else(|| panic!("feature-brief.md has no small-change rule:\n{text}"));
    assert_sentence_with(
        "the small-change rule",
        &small,
        &["reviewed", "yourself", "`STATUS <feature> note: …`"],
    );

    // A change that stops being small, at any step, asks after all.
    let grown = item_with(text, &["stops being small", "at any step"]).unwrap_or_else(|| {
        panic!("feature-brief.md does not say what a change that stops being small does:\n{text}")
    });
    let what = "the rule for a change that stops being small";
    let flat = flat_lower(&grown);
    // From the sentence that says it on: the rule for small changes may share its item.
    let at = flat.find("stops being small").unwrap();
    let rest = &flat[flat[..at].rfind(". ").map_or(0, |i| i + 2)..];
    let missing = lacks(rest, &["drop", "write", "again"]);
    assert!(missing.is_empty(), "{what} lacks {missing:?}:\n{grown}");
    assert_in_order(what, rest, &["`Size: small`", "design.md", "plan review"]);
    assert!(
        ["`sj-clarify` step 5", "step 5 of `sj-clarify`"]
            .iter()
            .any(|p| rest.contains(p)),
        "{what} does not settle the plan review as `sj-clarify` step 5 says:\n{grown}"
    );
    assert!(
        sentences_of(rest).iter().any(|s| {
            s.split(|c: char| !c.is_alphabetic())
                .any(|w| w == "ask" || w == "asks")
                && ["before you go on", "before it goes on", "before going on"]
                    .iter()
                    .any(|p| s.contains(p))
        }),
        "{what} does not say to ask before going on:\n{grown}"
    );

    // After the yes it resumes its step, resending `clarified` first where it must.
    assert!(
        sentences_of(rest).iter().any(|s| {
            lacks(
                s,
                &[
                    "after the yes",
                    "carry on from the step",
                    "first",
                    "clarified` again",
                    "`Files:` lines",
                    "changed",
                ],
            )
            .is_empty()
                && (s.contains("not sent") || s.contains("n't sent"))
                && (s.contains("for go") || s.contains("orchestrator's go"))
        }),
        "{what} does not say that after the yes it carries on from its step, first sending \
         `clarified` again and waiting for go if it had not sent it or its `Files:` lines \
         changed:\n{grown}"
    );
}

// spec: SKILL-125
#[test]
fn skill_125_only_the_user_approves_after_seeing_the_scenarios() {
    let text = orchestrate_skill();
    let items: Vec<String> = items(text)
        .into_iter()
        .map(|(_, item)| flat_lower(&item))
        .filter(|item| item.contains("approv"))
        .collect();
    // One sentence, in an item about approval, that names every word.
    let says = |words: &[&str]| {
        items.iter().any(|item| {
            sentences_of(item)
                .iter()
                .any(|s| words.iter().all(|w| s.contains(w)))
        })
    };
    assert!(
        says(&["approval", "always", "user", "scenarios", "as sent"]),
        "sj-orchestrate does not always take an approval question to the user with the \
         scenarios as sent:\n{text}"
    );
    assert!(
        says(&["start words", "never", "yes"]),
        "sj-orchestrate does not say the start words are never the yes to an approval:\n{text}"
    );
}

// spec: SKILL-113
#[test]
fn skill_113_sj_finish_offers_sj_retro_before_removing_the_worktree() {
    let text = shipped_skill("sj-finish");
    let merged = section(text, "after the pr merges")
        .unwrap_or_else(|| panic!("sj-finish has no `## After the PR merges` section:\n{text}"));
    assert!(
        merged.contains("`sj-retro`"),
        "the After the PR merges step does not name `sj-retro`:\n{merged}"
    );
    assert_item_with(
        "the After the PR merges step",
        merged,
        &["offer", "`sj-retro`"],
    );
    // The offer comes before the worktree is removed.
    assert_in_order(
        "the After the PR merges step",
        merged,
        &["`sj-retro`", "git worktree remove"],
    );
    // Skipped in a session started for a batch that runs the retro.
    assert_item_with(
        "the After the PR merges step",
        merged,
        &["skip", "session", "batch", "runs the retro"],
    );
}

/// The embedded `sj-apply/<file>`, as written (line breaks kept).
fn apply_reference(file: &str) -> &'static str {
    sj_adapters::claude::REFERENCES
        .iter()
        .find(|(s, f, _)| *s == "sj-apply" && *f == file)
        .map(|(_, _, t)| *t)
        .unwrap_or_else(|| panic!("claude::REFERENCES has no sj-apply/{file}"))
}

// spec: SKILL-131
#[test]
fn skill_131_a_dropped_then_clause_gets_a_trailer_in_the_red_commit() {
    const TRAILER: &str = "Specjutsu-Allow: weakened-test <file> › <test> — <reason>";
    for file in ["test-writer-prompt.md", "single-prompt.md"] {
        let text = apply_reference(file);
        let item = item_with(
            text,
            &[
                "MODIFIED",
                "drops or narrows a THEN clause",
                "in the red commit's message",
                "where the clause went",
                "any other lost assertion",
                "BLOCKED",
            ],
        )
        .unwrap_or_else(|| {
            panic!(
                "{file} has no step naming a MODIFIED scenario that drops or narrows a THEN \
                 clause, a trailer in the red commit with the reason naming where the clause \
                 went, and `BLOCKED` for any other lost assertion:\n{text}"
            )
        });
        let missing = lacks_exact(
            &item.split_whitespace().collect::<Vec<_>>().join(" "),
            &[TRAILER],
        );
        assert!(
            missing.is_empty(),
            "the step of {file} about a dropped THEN clause does not give `{TRAILER}`:\n{item}"
        );
        // AND: for a `[keep]` scenario the trailer goes in the commit that updates its test,
        // and the `DONE` report names the trailer.
        let missing = lacks(
            &item,
            &[
                "for a `[keep]` scenario",
                "the commit that updates its test",
                "the `DONE` report names the trailer",
            ],
        );
        assert!(
            missing.is_empty(),
            "the step of {file} about a dropped THEN clause does not say that for a `[keep]` \
             scenario the trailer goes in the commit that updates its test, and that the `DONE` \
             report names the trailer; missing {missing:?}:\n{item}"
        );
    }
}

// spec: SKILL-132
#[test]
fn skill_132_an_approved_dropped_clause_is_the_ok_for_its_weakened_test_trailer() {
    let text = shipped_skill("sj-verify");
    let item = item_with(text, &["`Specjutsu-Allow:` trailer", "needs the user's OK"])
        .unwrap_or_else(|| {
            panic!("sj-verify has no step saying a `Specjutsu-Allow:` trailer needs the user's OK:\n{text}")
        });
    let missing = lacks(
        &item,
        &[
            "the user's approval of a MODIFIED scenario",
            "drops or narrows a THEN clause",
            "is that OK for a `weakened-test` trailer",
            "on its test",
            "naming where the clause went",
            "for no other trailer",
        ],
    );
    assert!(
        missing.is_empty(),
        "sj-verify's step on the user's OK does not say the user's approval of a MODIFIED \
         scenario that drops or narrows a THEN clause is that OK for a `weakened-test` trailer \
         on its test naming where the clause went, and for no other trailer; missing \
         {missing:?}:\n{item}"
    );
}

// spec: SKILL-133
#[test]
fn skill_133_a_reviewer_does_not_flag_an_allowed_dropped_then_clause() {
    const TRAILER: &str = "Specjutsu-Allow: weakened-test <file> › <test> — <reason>";
    for file in ["task-reviewer-prompt.md", "re-review-prompt.md"] {
        let text = apply_reference(file);
        let item = item_with(
            text,
            &[
                "lost assertion",
                "is not a finding",
                "MODIFIED scenario",
                "dropped or narrowed that THEN clause",
                "the reason names where the clause went",
            ],
        )
        .unwrap_or_else(|| {
            panic!(
                "{file} has no step saying a lost assertion with a `weakened-test` trailer is \
                 not a finding when its MODIFIED scenario dropped or narrowed that THEN clause \
                 and the reason names where the clause went:\n{text}"
            )
        });
        let missing = lacks_exact(
            &item.split_whitespace().collect::<Vec<_>>().join(" "),
            &[TRAILER],
        );
        assert!(
            missing.is_empty(),
            "the step of {file} about an allowed dropped THEN clause does not give \
             `{TRAILER}`:\n{item}"
        );
        // AND: any other weaker assertion stays a finding.
        let missing = lacks(&item, &["any other weaker assertion stays a finding"]);
        assert!(
            missing.is_empty(),
            "the step of {file} about an allowed dropped THEN clause does not say any other \
             weaker assertion stays a finding:\n{item}"
        );
    }
}

// spec: SKILL-137
#[test]
fn skill_137_the_implementer_reports_only_once_its_background_runs_have_ended() {
    const RULE: &str = "Before you send the report, wait for or stop every background run, \
                        watch and timer you started, not only `sj test` runs";
    for file in [
        "test-writer-prompt.md",
        "implementer-prompt.md",
        "single-prompt.md",
    ] {
        let text = apply_reference(file);
        let report = section(text, "report")
            .unwrap_or_else(|| panic!("sj-apply/{file} has no `## Report` section:\n{text}"));
        let flat = report.split_whitespace().collect::<Vec<_>>().join(" ");
        let rule_at = flat.find(RULE).unwrap_or_else(|| {
            panic!("the `## Report` section of sj-apply/{file} lacks \"{RULE}\":\n{report}")
        });
        let status_at = flat
            .find("- `DONE`")
            .unwrap_or_else(|| panic!("the `## Report` section of {file} has no `DONE` line"));
        assert!(
            rule_at < status_at,
            "the background-run rule comes after the status lines in the `## Report` section \
             of sj-apply/{file}, not ahead of them:\n{report}"
        );
    }
}

// spec: SKILL-138
#[test]
fn skill_138_a_background_sj_test_run_is_still_waited_for() {
    const RULE: &str = "If a run moves to the background, wait for it and read its output";
    for file in [
        "test-writer-prompt.md",
        "implementer-prompt.md",
        "single-prompt.md",
    ] {
        let flat = apply_reference(file)
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        assert!(
            flat.contains(RULE),
            "the `sj test` rule of sj-apply/{file} lacks \"{RULE}\""
        );
    }
}

/// The `## Rules` section of the embedded `sj-apply/<file>`, whitespace flattened.
fn apply_rules(file: &str) -> String {
    let text = apply_reference(file);
    let rules = section(text, "rules")
        .unwrap_or_else(|| panic!("sj-apply/{file} has no `## Rules` section:\n{text}"));
    rules.split_whitespace().collect::<Vec<_>>().join(" ")
}

// spec: SKILL-146
#[test]
fn skill_146_a_subagent_waits_by_ending_its_turn() {
    const RULES: [&str; 3] = [
        "Start nothing to wait for a run: no monitor, timer, `sleep` or process watch",
        "To wait, end your turn without a report and go on when the run's completion notice \
         arrives",
        "If your tool sends no such notice, run the command in the foreground",
    ];
    for file in [
        "test-writer-prompt.md",
        "implementer-prompt.md",
        "single-prompt.md",
    ] {
        let flat = apply_rules(file);
        let mut rest = flat.as_str();
        for rule in RULES {
            rest = rest
                .split_once(rule)
                .unwrap_or_else(|| {
                    panic!(
                        "the `## Rules` section of sj-apply/{file} lacks \"{rule}\", or has it \
                         out of order:\n{flat}"
                    )
                })
                .1;
        }
    }
}

// spec: SKILL-147
#[test]
fn skill_147_only_its_own_notice_or_exit_ends_a_run() {
    const RULE: &str = "A run has ended only when its own completion notice or exit says so, \
                        not when a line of its output looks final";
    for file in [
        "test-writer-prompt.md",
        "implementer-prompt.md",
        "single-prompt.md",
    ] {
        let flat = apply_rules(file);
        assert!(
            flat.contains(RULE),
            "the `## Rules` section of sj-apply/{file} lacks \"{RULE}\":\n{flat}"
        );
    }
}

/// The `sj usage` item of the embedded `sj-retro/SKILL.md`, whitespace flattened.
fn retro_usage_item() -> String {
    let text = retro_skill();
    let item = item_with(text, &["`sj usage <change> --json`"])
        .unwrap_or_else(|| panic!("sj-retro has no `sj usage <change> --json` item:\n{text}"));
    item.split_whitespace().collect::<Vec<_>>().join(" ")
}

// spec: SKILL-139
#[test]
fn skill_139_the_retro_goes_on_when_sj_usage_is_missing_or_fails() {
    const NO_SESSION: &str = "When `sj usage` finds no session, go on without usage.";
    const MISSING: &str =
        "Do the same when `sj usage` is missing (it was added in sj 0.8.0) or fails";
    let item = retro_usage_item();
    let after = item
        .split_once(NO_SESSION)
        .unwrap_or_else(|| {
            panic!("the `sj usage` item of sj-retro lacks \"{NO_SESSION}\":\n{item}")
        })
        .1;
    assert!(
        after.trim_start().starts_with(MISSING),
        "the `sj usage` item of sj-retro does not say \"{MISSING}\" straight after the \
         no-session rule:\n{item}"
    );
}

// spec: SKILL-140
#[test]
fn skill_140_the_retro_still_goes_on_when_sj_usage_finds_no_session() {
    const NO_SESSION: &str = "When `sj usage` finds no session, go on without usage";
    let item = retro_usage_item();
    assert!(
        item.contains(NO_SESSION),
        "the `sj usage` item of sj-retro lacks \"{NO_SESSION}\":\n{item}"
    );
}

// spec: SKILL-149
#[test]
fn skill_149_no_rule_for_a_task_with_no_scenario_is_lost_in_the_move() {
    // Both paragraphs of `## Tasks with no scenario` in `sj-apply/SKILL.md` at b3fdf72f.
    const MOVED: [&str; 2] = [
        "Dispatch a `(no-scenario: …)` task without the test steps, to `sj-implement`. Do it yourself
only if it edits no source files. Run it on its own, not in a `[P]` batch. Always review a
`(no-scenario: …)` task that edits source files, whatever its stated reason; its brief has
the task line in place of scenario text. Review any other only if it changes behaviour or
files other than its stated kind.",
        "For a decision the code should keep that no scenario describes, stop: add the scenario with
`sj-propose`, name it in the task in place of `(no-scenario: …)`, revert that code and redo
the task from step 1.",
    ];
    let flat = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ");

    // `sj init --agents claude,codex` in an empty repository.
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let agents = ["claude".to_string(), "codex".to_string()];
    let steps = sj_adapters::agents::plan(root, &agents, false).unwrap();
    sj_adapters::plan::apply(steps).unwrap();

    let mut missing = Vec::new();
    for folder in [".claude/skills/sj-apply", ".agents/skills/sj-apply"] {
        match std::fs::read_to_string(root.join(folder).join("no-scenario-tasks.md")) {
            Ok(text) => {
                let text = flat(&text);
                for paragraph in MOVED.map(flat) {
                    if !text.contains(&paragraph) {
                        missing.push(format!("{folder}/no-scenario-tasks.md: {paragraph}"));
                    }
                }
            }
            Err(e) => missing.push(format!("{folder}/no-scenario-tasks.md: {e}")),
        }

        let skill = std::fs::read_to_string(root.join(folder).join("SKILL.md")).unwrap();
        let part = flat(section(&skill, "tasks with no scenario").unwrap_or(""));
        for want in [
            "Before a `(no-scenario: …)` task, read `no-scenario-tasks.md`",
            "Always review a `(no-scenario: …)` task that edits source files, whatever its stated reason",
        ] {
            if !part.contains(want) {
                missing.push(format!("{folder}/SKILL.md, `## Tasks with no scenario`: {want}"));
            }
        }
    }
    assert!(missing.is_empty(), "missing:\n{}", missing.join("\n"));
}

// spec: SKILL-148
#[test]
fn skill_148_a_report_does_not_count_while_its_senders_work_is_running() {
    const WAIT: &str = "A subagent's report doesn't count while the app shows its background \
                        work still running: wait for its next notice";
    const STOP: &str = "If only a timer or watch is left, tell the subagent to stop it";

    // `sj init --agents claude,codex` in an empty repository.
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let agents = ["claude".to_string(), "codex".to_string()];
    let steps = sj_adapters::agents::plan(root, &agents, false).unwrap();
    sj_adapters::plan::apply(steps).unwrap();

    for folder in [".claude/skills/sj-apply", ".agents/skills/sj-apply"] {
        let skill = std::fs::read_to_string(root.join(folder).join("SKILL.md")).unwrap();
        // The `**Subagents.**` paragraph, up to the next blank line.
        let paragraph = skill
            .split("\n\n")
            .find(|p| p.starts_with("**Subagents.**"))
            .unwrap_or_else(|| panic!("{folder}/SKILL.md has no **Subagents.** paragraph"))
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        let after = paragraph
            .split_once(WAIT)
            .unwrap_or_else(|| {
                panic!("{folder}/SKILL.md, **Subagents.** lacks \"{WAIT}\":\n{paragraph}")
            })
            .1;
        assert!(
            after.contains(STOP),
            "{folder}/SKILL.md, **Subagents.** does not say \"{STOP}\" after the wait rule:\n\
             {paragraph}"
        );
    }
}

/// The shipped sj-clarify's plan review step: the numbered step right before its last one.
fn clarify_plan_review_step() -> &'static str {
    let text = shipped_skill("sj-clarify");
    let last = last_numbered_step(text)
        .unwrap_or_else(|| panic!("sj-clarify has no numbered steps:\n{text}"));
    let before = &text[..text.find(last).unwrap()];
    last_numbered_step(before)
        .unwrap_or_else(|| panic!("sj-clarify has no numbered step before its last:\n{text}"))
}

/// Asserts that one sentence of `text` has every phrase of `wants` (case-insensitive, across
/// line wraps).
fn assert_sentence_with(what: &str, text: &str, wants: &[&str]) {
    let flat = flat_lower(text);
    assert!(
        sentences_of(&flat)
            .iter()
            .any(|s| lacks(s, wants).is_empty()),
        "{what} has no sentence saying {wants:?} together:\n{text}"
    );
}

// spec: SKILL-150
#[test]
fn skill_150_the_plan_review_comes_before_the_approval() {
    let step = clarify_plan_review_step();
    let what = "the step before sj-clarify's last step";
    assert_sentence_with(
        what,
        step,
        &[
            "start `sj-review` in plan mode",
            "when the `review:` line lists `plan`",
            "for small and bug changes too",
        ],
    );
    assert_sentence_with(
        what,
        step,
        &[
            "skip",
            "once a task is closed or a `test(<ID>): red` commit exists for the change",
        ],
    );

    let text = shipped_skill("sj-clarify");
    let last = last_numbered_step(text).unwrap();
    let what = "sj-clarify's last step";
    assert_sentence_with(
        what,
        last,
        &[
            "ask the user to approve",
            "`sj spec check` is clean and the plan review is settled",
        ],
    );
    assert_sentence_with(
        what,
        last,
        &[
            "the user asks for a change",
            "repeat the plan review step",
            "before asking again",
        ],
    );
}

// spec: SKILL-151
#[test]
fn skill_151_findings_are_fixed_reviewed_again_and_then_go_to_the_user() {
    let step = clarify_plan_review_step();
    let what = "sj-clarify's plan review step";
    assert_sentence_with(what, step, &["fix findings with `sj-propose`"]);
    assert_sentence_with(
        what,
        step,
        &["ask the user about a finding only the user can decide"],
    );
    assert_sentence_with(
        what,
        step,
        &[
            "start a fresh reviewer",
            "after the fixes",
            "at most the rounds in the `review:` line",
        ],
    );
    assert_item_with(
        what,
        step,
        &[
            "if the last round is still `CHANGES_REQUESTED`",
            "tell the user the open findings and each side's view",
            "let the user decide",
        ],
    );
}

// spec: SKILL-152
#[test]
fn skill_152_the_plan_review_works_without_named_subagents() {
    let step = clarify_plan_review_step();
    let what = "sj-clarify's plan review step";
    assert_sentence_with(
        what,
        step,
        &["give the reviewer the change's name and none of your reasoning"],
    );
    assert_sentence_with(
        what,
        step,
        &["use a general subagent", "when the tool has no named ones"],
    );
    assert_item_with(
        what,
        step,
        &[
            "with no subagents at all",
            "review the plan yourself from the files in plan mode",
            "tell the user so when you ask for approval",
        ],
    );
}

// spec: SKILL-153
#[test]
fn skill_153_the_plan_review_record_is_written_and_can_be_checked() {
    const LOG: &str =
        r#"git log -1 --format=%H --fixed-strings --grep="spec(<change>): plan reviewed""#;
    const DIFF: &str = "git diff <that commit> -- <spec_root>/changes/<change>";
    const STATUS: &str = "git status --short -- <spec_root>/changes/<change>";
    const ADD: &str = "git add <spec_root>/changes/<change>";
    const COMMIT: &str = r#"git commit --allow-empty -m "spec(<change>): plan reviewed" -- <spec_root>/changes/<change>"#;
    const START: &str = "start `sj-review`";

    let step = clarify_plan_review_step();
    let what = "sj-clarify's plan review step";

    // The commands are matched with their case, however the lines wrap.
    let flat = step.split_whitespace().collect::<Vec<_>>().join(" ");
    let missing = lacks_exact(&flat, &[LOG, DIFF, STATUS, ADD, COMMIT]);
    assert!(missing.is_empty(), "{what} lacks {missing:?}:\n{step}");
    // The record is checked before a review starts, and written after it.
    for check in [LOG, DIFF, STATUS] {
        assert_in_order(what, step, &[check, START]);
    }
    assert_in_order(
        what,
        step,
        &[START, "after the review is settled", ADD, COMMIT],
    );

    assert_sentence_with(
        what,
        step,
        &[
            "go on to the approval step",
            "only the `approval` file, `Files:` lines or IDs renumbered by `sj ids rebase` \
             changed since that commit",
        ],
    );
    assert_sentence_with(
        what,
        step,
        &[
            "the first command prints nothing",
            "the plan has not been reviewed",
            "run the review",
        ],
    );
    assert_sentence_with(
        what,
        step,
        &["commit on the change's branch", "never the default branch"],
    );
}

/// Where `text` (lowercased, unwrapped) first says to ask someone to approve: the word `ask`
/// or `asking`, with `approve` later in the same sentence.
fn asks_to_approve(flat: &str) -> Option<usize> {
    flat.match_indices("ask").map(|(at, _)| at).find(|&at| {
        let starts_a_word = !flat[..at].ends_with(|c: char| c.is_alphanumeric());
        let sentence = flat[at..].split(". ").next().unwrap_or_default();
        starts_a_word && sentence.contains(" approve")
    })
}

// spec: SKILL-154
#[test]
fn skill_154_sj_propose_runs_the_plan_review_before_it_asks() {
    const REVIEW: &str = "step 5 of `sj-clarify`";
    let text = shipped_skill("sj-propose");
    let check = section(text, "check it")
        .unwrap_or_else(|| panic!("sj-propose has no `## 6. Check it` step:\n{text}"));
    let what = "sj-propose's check step";

    assert_sentence_with(what, check, &["run the plan review", REVIEW]);
    let flat = flat_lower(check);
    let review = flat.find(REVIEW).unwrap();
    let ask = asks_to_approve(&flat)
        .unwrap_or_else(|| panic!("{what} does not say to ask the user to approve:\n{check}"));
    assert!(
        review < ask,
        "{what} does not name the plan review before it says to ask for approval:\n{check}"
    );
    assert_sentence_with(
        what,
        check,
        &["small and bug changes skip the approval", "not the review"],
    );
    assert_sentence_with(
        what,
        check,
        &[
            "`clarify` lines",
            "`sj-clarify`",
            "goes on to the plan review and the approval",
        ],
    );
}

// spec: SKILL-157
#[test]
fn skill_157_plan_mode_says_who_runs_it_and_when() {
    let text = shipped_skill("sj-review");
    let mode = section(text, "plan mode")
        .unwrap_or_else(|| panic!("sj-review has no `## Plan mode` section:\n{text}"));
    let what = "sj-review's plan mode section";
    assert_sentence_with(
        what,
        mode,
        &[
            "`sj-propose` and `sj-clarify` run it",
            "before the user approves",
        ],
    );
    assert_sentence_with(
        what,
        mode,
        &[
            "`sj-apply` runs it",
            "before task 1",
            "only when the plan has no review on record or changed since",
        ],
    );
}

// spec: SKILL-155
#[test]
fn skill_155_sj_apply_reviews_only_a_plan_with_no_current_record() {
    const UNCHANGED: &str = "reviewed and unchanged since";
    let text = shipped_skill("sj-apply");
    let review = section(text, "plan review")
        .unwrap_or_else(|| panic!("sj-apply has no `## Plan review` section:\n{text}"));
    let what = "sj-apply's plan review section";
    assert_sentence_with(
        what,
        review,
        &[
            "check the record",
            "before task 1",
            "as step 5 of `sj-clarify` says",
        ],
    );
    let flat = flat_lower(review);
    assert!(
        sentences_of(&flat).iter().any(|s| {
            s.contains(UNCHANGED)
                && ["don't", "do not", "not", "never"]
                    .iter()
                    .any(|no| s.contains(&format!("{no} repeat the review")))
        }),
        "{what} does not say not to repeat the review for a plan \"{UNCHANGED}\":\n{review}"
    );
    assert_sentence_with(
        what,
        review,
        &["otherwise", "run step 5", "before any test"],
    );
    assert_in_order(what, review, &[UNCHANGED, "otherwise"]);

    // Step 5 of sj-clarify, the one sj-apply points at, is the plan review step.
    let step = clarify_plan_review_step();
    assert!(
        step.starts_with("## 5. "),
        "sj-clarify's plan review step is not step 5:\n{step}"
    );
    assert_sentence_with(
        "step 5 of sj-clarify",
        step,
        &["start `sj-review` in plan mode"],
    );
}

// spec: SKILL-156
#[test]
fn skill_156_a_feature_session_settles_the_plan_review_before_its_approval_question() {
    let text = orchestrate_brief();
    let chain = section(text, "the chain")
        .unwrap_or_else(|| panic!("feature-brief.md has no `## The chain` section:\n{text}"));
    // Step `n` of the chain, up to the next step.
    let step = |n: usize| {
        let at = |n: usize| {
            chain
                .find(&format!("\n{n}. "))
                .unwrap_or_else(|| panic!("the chain has no step {n}:\n{chain}"))
        };
        &chain[at(n)..at(n + 1)]
    };
    let (propose, clarify) = (step(2), step(3));

    assert_sentence_with(
        "step 2 of the chain",
        propose,
        &["the plan review and the approval wait for step 3"],
    );

    let what = "step 3 of the chain";
    let flat = flat_lower(clarify);
    let at = |want: &str| {
        flat.find(&flat_lower(want))
            .unwrap_or_else(|| panic!("{what} does not name \"{want}\":\n{clarify}"))
    };
    let question = ["ask once", "one approval question"]
        .iter()
        .filter_map(|q| flat.find(q))
        .min()
        .unwrap_or_else(|| panic!("{what} does not name the one approval question:\n{clarify}"));
    let settled = [
        at("settle every open question"),
        at("settle the plan review"),
        question,
    ];
    assert!(
        settled.windows(2).all(|w| w[0] < w[1]),
        "{what} does not settle the open questions, then the plan review, before the approval \
         question:\n{clarify}"
    );
    let order = [
        at("open question"),
        at("plan review"),
        question,
        at("`STATUS <feature> clarified`"),
    ];
    assert!(
        order.windows(2).all(|w| w[0] < w[1]),
        "{what} does not name the open questions, the plan review, the approval question and \
         `STATUS <feature> clarified` in that order:\n{clarify}"
    );
    assert_sentence_with(
        what,
        clarify,
        &["finding only the user can decide", "`QUESTION`"],
    );

    let fix = chain
        .split("\n\n")
        .find(|p| p.starts_with("**The fix path.**"))
        .unwrap_or_else(|| panic!("feature-brief.md has no fix path:\n{chain}"));
    let what = "the fix path";
    assert_sentence_with(what, fix, &["run the plan review before `clarified`"]);
    assert_sentence_with(
        what,
        fix,
        &[
            "one-scenario fix",
            "skips the approval",
            "not the plan review",
        ],
    );
}

/// An empty repository after `sj init --agents claude,codex`.
fn init_claude_and_codex() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let agents = ["claude".to_string(), "codex".to_string()];
    let steps = sj_adapters::agents::plan(dir.path(), &agents, false).unwrap();
    sj_adapters::plan::apply(steps).unwrap();
    dir
}

// spec: SKILL-158
#[test]
fn skill_158_whoever_writes_the_code_names_only_scenarios_with_a_red_commit() {
    const WANTS: [&str; 2] = [
        "Name only IDs with an earlier `test(<ID>): red` commit, never a `[keep]` one",
        "commit work on a `[keep]` scenario alone as `refactor(<ID>): …`",
    ];
    let dir = init_claude_and_codex();
    let mut files = Vec::new();
    for folder in [".claude/skills", ".agents/skills"] {
        for file in [
            "sj-apply/implementer-prompt.md",
            "sj-apply/single-prompt.md",
            "sj-debug/SKILL.md",
        ] {
            files.push(format!("{folder}/{file}"));
        }
    }
    for agent in ["sj-implement.md", "sj-single.md"] {
        files.push(format!(".claude/agents/{agent}"));
    }

    let mut missing = Vec::new();
    for file in files {
        let text = std::fs::read_to_string(dir.path().join(&file)).unwrap();
        let flat = text.split_whitespace().collect::<Vec<_>>().join(" ");
        for want in lacks_exact(&flat, &WANTS) {
            missing.push(format!("{file}: {want}"));
        }
    }
    assert!(missing.is_empty(), "missing:\n{}", missing.join("\n"));
}

// spec: SKILL-159
#[test]
fn skill_159_the_controller_knows_the_limit() {
    let dir = init_claude_and_codex();
    let mut missing = Vec::new();
    for folder in [".claude/skills", ".agents/skills"] {
        let skill =
            std::fs::read_to_string(dir.path().join(folder).join("sj-apply/SKILL.md")).unwrap();
        for (step, wants) in [
            (
                "### 3. ",
                &["`feat(<ID>): green`, naming only IDs with a red commit"][..],
            ),
            (
                "### 6. ",
                &[
                    "no problem line for its scenarios or commits",
                    "Push only after `sj verify`",
                ][..],
            ),
        ] {
            // The numbered step, up to the next step or section.
            let start = skill
                .find(&format!("\n{step}"))
                .unwrap_or_else(|| panic!("{folder}/sj-apply/SKILL.md has no `{step}` step"));
            let rest = &skill[start + 1..];
            let end = ["\n## ", "\n### "]
                .iter()
                .filter_map(|heading| rest.find(heading))
                .min()
                .unwrap_or(rest.len());
            let flat = rest[..end].split_whitespace().collect::<Vec<_>>().join(" ");
            for want in lacks_exact(&flat, wants) {
                missing.push(format!("{folder}/sj-apply/SKILL.md, `{step}` step: {want}"));
            }
        }
    }
    assert!(missing.is_empty(), "missing:\n{}", missing.join("\n"));
}

// spec: SKILL-160
#[test]
fn skill_160_sj_finish_checks_before_the_merge_and_before_the_push() {
    const BEFORE_MERGE: &str = "Run `sj verify` and reword a commit with a \
        `no-red-commit` line now: after the push only rewriting history can";
    const BEFORE_PUSH: &str = "Right before the push, run `sj verify`";
    const MERGE: &str = "git merge origin/<default>";
    let dir = init_claude_and_codex();
    let mut missing = Vec::new();
    for folder in [".claude/skills", ".agents/skills"] {
        let file = format!("{folder}/sj-finish/SKILL.md");
        let skill = std::fs::read_to_string(dir.path().join(&file)).unwrap();
        // The numbered step, up to the next step or section, on one line.
        let step = |heading: &str| {
            let start = skill
                .find(&format!("\n{heading}"))
                .unwrap_or_else(|| panic!("{file} has no `{heading}` step"));
            let rest = &skill[start + 1..];
            let end = rest.find("\n## ").unwrap_or(rest.len());
            rest[..end].split_whitespace().collect::<Vec<_>>().join(" ")
        };

        let verify = step("## 1. ");
        let merge = verify
            .find(MERGE)
            .unwrap_or_else(|| panic!("{file}, step 1 does not name `{MERGE}`:\n{verify}"));
        match verify.find(BEFORE_MERGE) {
            None => missing.push(format!("{file}, step 1: {BEFORE_MERGE}")),
            Some(at) if at > merge => missing.push(format!(
                "{file}, step 1, before `{MERGE}` (it comes after): {BEFORE_MERGE}"
            )),
            Some(_) => {}
        }

        for want in lacks_exact(&step("## 3. "), &[BEFORE_PUSH]) {
            missing.push(format!("{file}, step 3: {want}"));
        }
    }
    assert!(missing.is_empty(), "missing:\n{}", missing.join("\n"));
}

// spec: SKILL-165
#[test]
fn skill_165_no_rule_is_lost_in_the_moves() {
    // The list of `## From existing tests` in `sj-propose/SKILL.md` at 2ab5bd67.
    const EXISTING_TESTS: &str =
        "Run without `--write` first. Narrow the paths to one area a reviewer can judge.
- `--write` creates `changes/infer-<capability>/` (or `--change <name>`) and adds a
  `spec:` comment above each test.
- Each scenario has a WHEN and THEN drafted from its test and a `[NEEDS CLARIFICATION:
  confirm the drafted steps — see <file>:<line>]` line. Check the draft against the
  test, reword it with its values, then remove the line. Replace
  any step left as a marker. Rename weak headings.
- Run `sj spec check <change>` until no `clarify` lines remain, answering from the
  test, not with sj-clarify. The scenarios are `[keep]`: don't change the test bodies.
  Then `sj task done <change> all` closes every task.";
    // Part of `## 4. After the PR merges` in `sj-finish/SKILL.md` at 2ab5bd67.
    const REFUSED_CLEANUP: &str = "If `remove` or `-d` refuses, check what is left
(`git status` in the worktree, `git log origin/<default>..<branch>`) and ask before using
`--force` or `-D`. After a squash or rebase merge `-d` usually refuses; when `gh pr view`
shows the PR merged, say so when you ask.";
    // (skill, reference file, moved text, section heading, the pointer it has)
    const MOVES: [(&str, &str, &str, &str, &str); 2] = [
        (
            "sj-propose",
            "existing-tests.md",
            EXISTING_TESTS,
            "from existing tests",
            "Read `existing-tests.md` before you run it",
        ),
        (
            "sj-finish",
            "refused-cleanup.md",
            REFUSED_CLEANUP,
            "after the pr merges",
            "If `remove` or `-d` refuses, read `refused-cleanup.md` before using `--force` or `-D`",
        ),
    ];
    let flat = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ");

    // `sj init --agents claude,codex` in an empty repository.
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let agents = ["claude".to_string(), "codex".to_string()];
    let steps = sj_adapters::agents::plan(root, &agents, false).unwrap();
    sj_adapters::plan::apply(steps).unwrap();

    let mut missing = Vec::new();
    for base in [".claude/skills", ".agents/skills"] {
        for (name, file, moved, heading, pointer) in MOVES {
            let folder = format!("{base}/{name}");
            match std::fs::read_to_string(root.join(&folder).join(file)) {
                Ok(text) => {
                    if !flat(&text).contains(&flat(moved)) {
                        missing.push(format!("{folder}/{file}: {}", flat(moved)));
                    }
                }
                Err(e) => missing.push(format!("{folder}/{file}: {e}")),
            }

            let skill = std::fs::read_to_string(root.join(&folder).join("SKILL.md")).unwrap();
            let part = flat(section(&skill, heading).unwrap_or(""));
            if !part.contains(pointer) {
                missing.push(format!("{folder}/SKILL.md, `{heading}` section: {pointer}"));
            }
        }
    }
    assert!(missing.is_empty(), "missing:\n{}", missing.join("\n"));
}

// spec: SKILL-161
#[test]
fn skill_161_what_follows_the_approval_is_reviewed_too() {
    const APPROVED_HEAD: &str =
        "When a final `sj-review` approved the change, the approved commit \
                                 must be the PR's head: have a fresh `sj-review` check what came \
                                 after the approval (archive, merge) before the push, and a CI fix \
                                 before the merge";
    const BRIEF: &str = "names the approved commit or `no final review`";
    const AGENT: [&str; 2] = [
        "Unless your brief names the last commit as approved or says `no final review`, stop \
         before the first push and report it back",
        "After a CI fix, report the new head as not yet approved",
    ];
    let flat = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ");

    // `sj init --agents claude,codex` in an empty repository.
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let agents = ["claude".to_string(), "codex".to_string()];
    let steps = sj_adapters::agents::plan(root, &agents, false).unwrap();
    sj_adapters::plan::apply(steps).unwrap();

    let mut missing = Vec::new();
    for folder in [".claude/skills/sj-finish", ".agents/skills/sj-finish"] {
        let skill = std::fs::read_to_string(root.join(folder).join("SKILL.md")).unwrap();
        let part = section(&skill, "3. open the pr")
            .unwrap_or_else(|| panic!("{folder}/SKILL.md has no `## 3. Open the PR` section"));

        let list: Vec<String> = items(part).into_iter().map(|(_, i)| flat(&i)).collect();
        let at = |want: &str| list.iter().position(|i| i.contains(want));
        let fetch = at("git fetch origin")
            .unwrap_or_else(|| panic!("{folder}: no item on `git fetch origin`:\n{part}"));
        let push = at("Push the branch and open the PR")
            .unwrap_or_else(|| panic!("{folder}: no item that pushes the branch:\n{part}"));
        match at(&flat(APPROVED_HEAD)) {
            Some(rule) if fetch < rule && rule < push => {}
            Some(_) => missing.push(format!(
                "{folder}/SKILL.md: not between the `git fetch origin` item and the push item: {}",
                flat(APPROVED_HEAD)
            )),
            None => missing.push(format!("{folder}/SKILL.md: {}", flat(APPROVED_HEAD))),
        }

        if !flat(part)
            .split(". ")
            .any(|s| s.contains(BRIEF) && s.to_lowercase().contains("brief"))
        {
            missing.push(format!("{folder}/SKILL.md: the subagent's brief {BRIEF}"));
        }
    }

    let rel = ".claude/agents/sj-finish.md";
    let agent = flat(&std::fs::read_to_string(root.join(rel)).unwrap());
    for want in AGENT {
        if !agent.contains(&flat(want)) {
            missing.push(format!("{rel}: {}", flat(want)));
        }
    }
    assert!(missing.is_empty(), "missing:\n{}", missing.join("\n"));
}

/// `sj init --agents claude,codex` in an empty repository.
fn installed_for_claude_and_codex() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let agents = ["claude".to_string(), "codex".to_string()];
    let steps = sj_adapters::agents::plan(dir.path(), &agents, false).unwrap();
    sj_adapters::plan::apply(steps).unwrap();
    dir
}

/// The `### ` section of `text` whose heading starts with `heading`, up to the next `## ` or
/// `### ` heading.
fn subsection<'a>(text: &'a str, heading: &str) -> Option<&'a str> {
    let mut at = 0;
    for line in text.split_inclusive('\n') {
        if line.starts_with(heading) {
            let rest = &text[at + line.len()..];
            let end = ["\n## ", "\n### "]
                .iter()
                .filter_map(|h| rest.find(h))
                .min()
                .map_or(rest.len(), |i| i + 1);
            return Some(&text[at..at + line.len() + end]);
        }
        at += line.len();
    }
    None
}

// spec: SKILL-162
#[test]
fn skill_162_the_fix_covers_every_case_of_the_class() {
    const FIX_LOOP: &str = "A fix covers every case of the finding's class, not only the one named";
    const SUBAGENT: [&str; 2] = [
        "Fix every case of a finding's class in this task, or in the change for a final-review \
         finding, not only the one named",
        "name a case outside it in your report",
    ];
    const SCOPE_EXCEPTION: &str = "except for other cases of a final-review finding's class";
    const RECEIVING: &str = "Other cases of the same mistake are part of the fix";
    let flat = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ");

    let dir = installed_for_claude_and_codex();
    let root = dir.path();
    let read = |rel: &str| {
        std::fs::read_to_string(root.join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
    };

    let mut missing = Vec::new();
    for base in [".claude/skills", ".agents/skills"] {
        let rel = format!("{base}/sj-apply/SKILL.md");
        let skill = read(&rel);
        let part = subsection(&skill, "### 5. The fix loop")
            .unwrap_or_else(|| panic!("{rel} has no `### 5. The fix loop` section"));
        if !flat(part).contains(FIX_LOOP) {
            missing.push(format!("{rel}, `### 5. The fix loop`: {FIX_LOOP}"));
        }

        for file in ["implementer-prompt.md", "test-writer-prompt.md"] {
            let rel = format!("{base}/sj-apply/{file}");
            let text = flat(&read(&rel));
            for want in SUBAGENT {
                if !text.contains(&flat(want)) {
                    missing.push(format!("{rel}: {}", flat(want)));
                }
            }
        }

        let rel = format!("{base}/sj-apply/implementer-prompt.md");
        let prompt = read(&rel);
        let rules =
            section(&prompt, "rules").unwrap_or_else(|| panic!("{rel} has no `## Rules` section"));
        let scope = items(rules)
            .into_iter()
            .map(|(_, i)| flat(&i))
            .find(|i| i.contains("files outside this task's scope"))
            .unwrap_or_else(|| panic!("{rel} has no rule on files outside this task's scope"));
        if !scope.contains(SCOPE_EXCEPTION) {
            missing.push(format!(
                "{rel}, the rule on files outside the task's scope: {SCOPE_EXCEPTION}"
            ));
        }

        let rel = format!("{base}/sj-review/SKILL.md");
        let skill = read(&rel);
        let part = section(&skill, "receiving a review")
            .unwrap_or_else(|| panic!("{rel} has no `## Receiving a review` section"));
        if !flat(part).contains(RECEIVING) {
            missing.push(format!("{rel}, `## Receiving a review`: {RECEIVING}"));
        }
    }

    for rel in [
        ".claude/agents/sj-implement.md",
        ".claude/agents/sj-tests.md",
    ] {
        let text = flat(&read(rel));
        for want in SUBAGENT {
            if !text.contains(&flat(want)) {
                missing.push(format!("{rel}: {}", flat(want)));
            }
        }
    }
    assert!(missing.is_empty(), "missing:\n{}", missing.join("\n"));
}

// spec: SKILL-163
#[test]
fn skill_163_the_re_review_checks_the_class() {
    const LOOK: &str = "Look for other cases of the finding's class in the files of this task, or \
                        of the change for a final-review finding: one left makes it `not fixed`";
    // (the rule's opening words, what the rule must now say)
    const EXCEPTIONS: [(&str, &str); 2] = [
        (
            "Read only the commits",
            "except to look for other cases of a finding's class",
        ),
        (
            "Don't reopen the parts",
            "except for another case of an earlier finding's class",
        ),
    ];
    let flat = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ");

    let dir = installed_for_claude_and_codex();
    let root = dir.path();

    let mut missing = Vec::new();
    for base in [".claude/skills", ".agents/skills"] {
        let rel = format!("{base}/sj-apply/re-review-prompt.md");
        let prompt =
            std::fs::read_to_string(root.join(&rel)).unwrap_or_else(|e| panic!("{rel}: {e}"));
        if !flat(&prompt).contains(&flat(LOOK)) {
            missing.push(format!("{rel}: {}", flat(LOOK)));
        }
        for (rule, exception) in EXCEPTIONS {
            let item = items(&prompt)
                .into_iter()
                .map(|(_, i)| flat(&i))
                .find(|i| i.contains(rule))
                .unwrap_or_else(|| panic!("{rel} has no rule `{rule} …`:\n{prompt}"));
            if !item.contains(exception) {
                missing.push(format!("{rel}, the rule `{rule} …`: {exception}"));
            }
        }
    }
    assert!(missing.is_empty(), "missing:\n{}", missing.join("\n"));
}

// spec: SKILL-164
#[test]
fn skill_164_each_shall_clause_and_no_scenario_task_is_read_against_the_specs() {
    const THEN: [&str; 4] = [
        "Check each clause of a SHALL sentence against a named scenario",
        "a clause with none gets a scenario or comes out",
        "Read each `(no-scenario: …)` task against the requirement it touches",
        "if it builds part of one, name that part's scenario instead",
    ];
    let flat = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ");

    let dir = installed_for_claude_and_codex();
    let root = dir.path();

    let mut missing = Vec::new();
    for base in [".claude/skills", ".agents/skills"] {
        let rel = format!("{base}/sj-propose/SKILL.md");
        let skill =
            std::fs::read_to_string(root.join(&rel)).unwrap_or_else(|e| panic!("{rel}: {e}"));
        let part = section(&skill, "6. check it")
            .unwrap_or_else(|| panic!("{rel} has no `## 6. Check it` section"));
        let part = flat(part);
        for want in THEN {
            if !part.contains(want) {
                missing.push(format!("{rel}, `## 6. Check it`: {want}"));
            }
        }
    }
    assert!(missing.is_empty(), "missing:\n{}", missing.join("\n"));
}

// spec: SKILL-167
#[test]
fn skill_167_a_success_case_and_its_failure_case_share_a_task() {
    const THEN: &str =
        "Keep a success case and the failure case the same code path handles in one \
                        task, so both can go red together";

    let dir = installed_for_claude_and_codex();
    let root = dir.path();

    let mut missing = Vec::new();
    for base in [".claude/skills", ".agents/skills"] {
        let rel = format!("{base}/sj-propose/SKILL.md");
        let skill =
            std::fs::read_to_string(root.join(&rel)).unwrap_or_else(|e| panic!("{rel}: {e}"));
        // Up to `## 6.`, not the next `## `: the section's example has `## ` lines of its own.
        let start = skill
            .find("\n## 5. tasks.md")
            .unwrap_or_else(|| panic!("{rel} has no `## 5. tasks.md` section"));
        let rest = &skill[start + 1..];
        let end = rest
            .find("\n## 6.")
            .unwrap_or_else(|| panic!("{rel} has no section after tasks.md"));
        // The sentence matches across line breaks.
        let part = rest[..end].split_whitespace().collect::<Vec<_>>().join(" ");
        if !part.contains(THEN) {
            missing.push(format!("{rel}, `## 5. tasks.md`: {THEN}"));
        }
    }
    assert!(missing.is_empty(), "missing:\n{}", missing.join("\n"));
}
