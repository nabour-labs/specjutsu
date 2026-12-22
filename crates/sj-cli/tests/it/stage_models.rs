//! Stage models in the Claude Code adapter (specjutsu/changes/stage-models).

use std::path::Path;

use assert_cmd::Command;
use predicates::prelude::*;

fn sj(root: &Path, args: &[&str]) -> Command {
    let mut c = Command::cargo_bin("sj").unwrap();
    c.current_dir(root)
        .env_remove("CLAUDE_PROJECT_DIR")
        .env("HOME", root.join("home"))
        .args(args);
    c
}

fn project(extra: &str) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(
        dir.path().join("specjutsu.toml"),
        format!("schema = 1\nmode = \"guided\"\n{extra}"),
    )
    .unwrap();
    dir
}

fn read(root: &Path, rel: &str) -> String {
    std::fs::read_to_string(root.join(rel)).unwrap()
}

/// The frontmatter lines of a generated file.
fn front(root: &Path, rel: &str) -> Vec<String> {
    let text = read(root, rel);
    let rest = text.strip_prefix("---\n").expect("no frontmatter");
    let end = rest.find("\n---\n").expect("frontmatter not closed");
    rest[..end].lines().map(str::to_string).collect()
}

fn has_line(lines: &[String], want: &str) -> bool {
    lines.iter().any(|l| l == want)
}

fn has_key(lines: &[String], key: &str) -> bool {
    lines.iter().any(|l| l.starts_with(&format!("{key}:")))
}

const AGENTS: [&str; 5] = [
    "sj-tests",
    "sj-implement",
    "sj-single",
    "sj-review",
    "sj-finish",
];

// spec: ADAPT-080
#[test]
fn adapt_080_each_stage_gets_an_agent_with_its_model() {
    let dir = project(
        "\n[models]\ntests = { model = \"opus\", effort = \"medium\" }\nimplement = { model = \"sonnet\" }\n",
    );
    let root = dir.path();
    sj(root, &["init", "--agents", "claude"]).assert().success();
    let tests = front(root, ".claude/agents/sj-tests.md");
    for want in ["name: sj-tests", "model: opus", "effort: medium"] {
        assert!(has_line(&tests, want), "{want}: {tests:?}");
    }
    let implement = front(root, ".claude/agents/sj-implement.md");
    assert!(has_line(&implement, "model: sonnet"), "{implement:?}");
    assert!(!has_key(&implement, "effort"), "{implement:?}");
    assert!(root.join(".claude/agents/sj-review.md").is_file());
    assert!(root.join(".claude/agents/sj-finish.md").is_file());
}

// spec: ADAPT-106
#[test]
fn adapt_106_the_single_agent_runs_on_the_tests_model() {
    let dir = project(
        "\n[models]\ntests = { model = \"opus\", effort = \"medium\" }\nimplement = { model = \"sonnet\" }\n",
    );
    let root = dir.path();
    sj(root, &["init", "--agents", "claude"]).assert().success();
    let rel = ".claude/agents/sj-single.md";
    assert!(root.join(rel).is_file(), "{rel} was not generated");
    let single = front(root, rel);
    for want in ["name: sj-single", "model: opus", "effort: medium"] {
        assert!(has_line(&single, want), "{want}: {single:?}");
    }
}

// spec: ADAPT-088
#[test]
fn adapt_088_the_agents_name_the_brief_and_forbid_sleep_polling() {
    let dir = project("");
    let root = dir.path();
    sj(root, &["init", "--agents", "claude"]).assert().success();
    for a in ["sj-tests", "sj-implement", "sj-review"] {
        let text = read(root, &format!(".claude/agents/{a}.md"));
        assert!(
            text.contains("sj next --brief"),
            "{a} lacks `sj next --brief`: {text}"
        );
        assert!(text.contains("sleep"), "{a} lacks `sleep`: {text}");
        assert!(
            !text.contains("-prompt.md"),
            "{a} names a -prompt.md file: {text}"
        );
    }
}

// spec: ADAPT-081
#[test]
fn adapt_081_a_stage_left_out_runs_on_its_balanced_model() {
    let dir = project("");
    let root = dir.path();
    sj(root, &["init", "--agents", "claude"]).assert().success();
    let implement = front(root, ".claude/agents/sj-implement.md");
    assert!(
        has_line(&implement, "model: claude-sonnet-5-6"),
        "{implement:?}"
    );
    assert!(has_line(&implement, "effort: medium"), "{implement:?}");
    let review = front(root, ".claude/agents/sj-review.md");
    assert!(has_line(&review, "model: claude-opus-5-6"), "{review:?}");
    assert!(has_line(&review, "effort: medium"), "{review:?}");
}

// spec: ADAPT-127
#[test]
fn adapt_127_a_stage_set_to_inherit_runs_on_the_sessions_model() {
    let dir = project("\n[models]\nreview = { model = \"inherit\" }\n");
    let root = dir.path();
    sj(root, &["init", "--agents", "claude"]).assert().success();
    let review = front(root, ".claude/agents/sj-review.md");
    assert!(has_line(&review, "model: inherit"), "{review:?}");
    assert!(!has_key(&review, "effort"), "{review:?}");
    let implement = front(root, ".claude/agents/sj-implement.md");
    assert!(
        has_line(&implement, "model: claude-sonnet-5-6"),
        "{implement:?}"
    );
    assert!(has_line(&implement, "effort: medium"), "{implement:?}");
}

// spec: ADAPT-128
#[test]
fn adapt_128_a_stage_left_out_puts_its_balanced_model_on_its_skills() {
    let dir = project("");
    let root = dir.path();
    sj(root, &["init", "--agents", "claude"]).assert().success();
    let explore = front(root, ".claude/skills/sj-explore/SKILL.md");
    assert!(has_line(&explore, "model: claude-opus-5-6"), "{explore:?}");
    assert!(has_line(&explore, "effort: high"), "{explore:?}");
    let verify = front(root, ".claude/skills/sj-verify/SKILL.md");
    assert!(has_line(&verify, "model: claude-sonnet-5-6"), "{verify:?}");
    assert!(has_line(&verify, "effort: low"), "{verify:?}");
}

// spec: ADAPT-129
#[test]
fn adapt_129_a_stage_set_to_inherit_writes_no_skill_model_line() {
    let dir = project(
        "\n[models]\nexplore = { model = \"inherit\", effort = \"high\" }\nreview = { model = \"inherit\" }\n",
    );
    let root = dir.path();
    sj(root, &["init", "--agents", "claude"]).assert().success();
    let explore = front(root, ".claude/skills/sj-explore/SKILL.md");
    assert!(has_line(&explore, "effort: high"), "{explore:?}");
    assert!(!has_key(&explore, "model"), "{explore:?}");
    let review = front(root, ".claude/skills/sj-review/SKILL.md");
    assert!(!has_key(&review, "model"), "{review:?}");
    assert!(!has_key(&review, "effort"), "{review:?}");
}

// spec: ADAPT-082
#[test]
fn adapt_082_removing_the_adapter_removes_unedited_agents() {
    let dir = project("");
    let root = dir.path();
    sj(root, &["init", "--agents", "claude"]).assert().success();
    let rel = ".claude/agents/sj-tests.md";
    let edited = format!("{}\nOur own note.\n", read(root, rel));
    std::fs::write(root.join(rel), &edited).unwrap();
    sj(root, &["init", "--remove-agents", "claude"])
        .assert()
        .success();
    assert!(!root.join(".claude/agents/sj-implement.md").exists());
    assert_eq!(read(root, rel), edited);
}

const EXPLORE_OPUS: &str = "\n[models]\nexplore = { model = \"opus\", effort = \"high\" }\n";

// spec: ADAPT-083
#[test]
fn adapt_083_the_explore_model_goes_on_the_planning_skills() {
    let dir = project(EXPLORE_OPUS);
    let root = dir.path();
    sj(root, &["init", "--agents", "claude,codex"])
        .assert()
        .success();
    for s in ["sj-explore", "sj-propose", "sj-clarify"] {
        let f = front(root, &format!(".claude/skills/{s}/SKILL.md"));
        assert!(has_line(&f, "model: opus"), "{s}: {f:?}");
        assert!(has_line(&f, "effort: high"), "{s}: {f:?}");
    }
    let apply = front(root, ".claude/skills/sj-apply/SKILL.md");
    assert!(!has_key(&apply, "model") && !has_key(&apply, "effort"));
    let shared = front(root, ".agents/skills/sj-explore/SKILL.md");
    assert!(!has_key(&shared, "model") && !has_key(&shared, "effort"));
}

// spec: ADAPT-084
#[test]
fn adapt_084_sj_update_follows_a_model_change() {
    let dir = project(EXPLORE_OPUS);
    let root = dir.path();
    sj(root, &["init", "--agents", "claude,codex"])
        .assert()
        .success();
    let toml = read(root, "specjutsu.toml").replace("\"opus\"", "\"sonnet\"");
    std::fs::write(root.join("specjutsu.toml"), toml).unwrap();
    sj(root, &["update"])
        .assert()
        .success()
        .stdout(predicate::str::contains(
            "updated .claude/skills/sj-explore/SKILL.md",
        ));
    let f = front(root, ".claude/skills/sj-explore/SKILL.md");
    assert!(has_line(&f, "model: sonnet"), "{f:?}");
    sj(root, &["update"])
        .assert()
        .success()
        .stdout(predicate::str::contains("adapters up to date"));
}

/// Every file under `dir`, with its bytes, sorted by path.
fn snapshot(dir: &Path) -> Vec<(String, Vec<u8>)> {
    let mut out = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(&d).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() {
                stack.push(p);
            } else {
                out.push((p.display().to_string(), std::fs::read(&p).unwrap()));
            }
        }
    }
    out.sort();
    out
}

// spec: ADAPT-085
#[test]
fn adapt_085_an_invalid_config_stops_sj_update() {
    let dir = project("");
    let root = dir.path();
    sj(root, &["init", "--agents", "claude"]).assert().success();
    let before = snapshot(&root.join(".claude"));
    let toml = format!(
        "{}\n[models]\nexplore = {{ model = \"opus\" }}\n\n[review]\nper_task = false\nfinal = false\n",
        read(root, "specjutsu.toml")
    );
    std::fs::write(root.join("specjutsu.toml"), toml).unwrap();
    sj(root, &["update"])
        .assert()
        .failure()
        .stderr(predicate::str::contains(
            "[review] per_task and final cannot both be false",
        ));
    assert_eq!(snapshot(&root.join(".claude")), before);
}

/// The `tools:` lines in a frontmatter.
fn tools_lines(lines: &[String]) -> Vec<&String> {
    lines.iter().filter(|l| l.starts_with("tools:")).collect()
}

// spec: ADAPT-107
#[test]
fn adapt_107_the_reviewer_gets_no_edit_tools() {
    let dir = project("");
    let root = dir.path();
    sj(root, &["init", "--agents", "claude"]).assert().success();
    let f = front(root, ".claude/agents/sj-review.md");
    assert!(
        has_line(
            &f,
            "tools: Read, Grep, Glob, Bash, Skill, Monitor, TaskStop"
        ),
        "{f:?}"
    );
    let tools = tools_lines(&f);
    assert_eq!(tools.len(), 1, "{f:?}");
    let names: Vec<&str> = tools[0]["tools:".len()..]
        .split(',')
        .map(str::trim)
        .collect();
    for banned in ["Edit", "Write", "NotebookEdit"] {
        assert!(!names.contains(&banned), "{banned} in {names:?}");
    }
}

// spec: ADAPT-108
#[test]
fn adapt_108_the_writers_get_edit_tools() {
    let dir = project("");
    let root = dir.path();
    sj(root, &["init", "--agents", "claude"]).assert().success();
    for a in ["sj-tests", "sj-single", "sj-implement", "sj-finish"] {
        let f = front(root, &format!(".claude/agents/{a}.md"));
        assert!(
            has_line(
                &f,
                "tools: Read, Grep, Glob, Edit, Write, Bash, Skill, Monitor, TaskStop"
            ),
            "{a}: {f:?}"
        );
        assert_eq!(tools_lines(&f).len(), 1, "{a}: {f:?}");
    }
}

// spec: ADAPT-109
#[test]
fn adapt_109_no_agent_can_start_subagents_or_call_mcp_tools() {
    let dir = project("\n[models]\nreview = { model = \"opus\", effort = \"high\" }\n");
    let root = dir.path();
    sj(root, &["init", "--agents", "claude"]).assert().success();
    for a in AGENTS {
        let f = front(root, &format!(".claude/agents/{a}.md"));
        let tools = tools_lines(&f);
        assert_eq!(tools.len(), 1, "{a}: {f:?}");
        let at = f.iter().position(|l| l.starts_with("tools:")).unwrap();
        assert!(at > 0, "{a}: {f:?}");
        assert!(f[at - 1].starts_with("description:"), "{a}: {f:?}");
        let names: Vec<&str> = tools[0]["tools:".len()..]
            .split(',')
            .map(str::trim)
            .collect();
        for banned in ["Agent", "Task"] {
            assert!(!names.contains(&banned), "{a}: {banned} in {names:?}");
        }
        assert!(
            !names.iter().any(|n| n.starts_with("mcp__")),
            "{a}: mcp tool in {names:?}"
        );
        if a == "sj-review" {
            assert_eq!(
                f.get(at + 1).map(String::as_str),
                Some("model: opus"),
                "{f:?}"
            );
            assert_eq!(
                f.get(at + 2).map(String::as_str),
                Some("effort: high"),
                "{f:?}"
            );
        }
    }
}

// spec: ADAPT-110
#[test]
fn adapt_110_sj_update_adds_the_tools_line_and_keeps_hand_edited_agents() {
    let dir = project("");
    let root = dir.path();
    sj(root, &["init", "--agents", "claude"]).assert().success();

    // sj-review.md as an older sj wrote it: no tools line, a marker that matches.
    let review = ".claude/agents/sj-review.md";
    let text = read(root, review);
    let body = sj_adapters::claude::strip_generated(&text);
    assert!(body.contains("\ntools: "), "{body}");
    let old: String = body
        .lines()
        .filter(|l| !l.starts_with("tools:"))
        .map(|l| format!("{l}\n"))
        .collect();
    std::fs::write(root.join(review), sj_adapters::claude::generated(&old)).unwrap();
    assert!(!has_key(&front(root, review), "tools"));

    // sj-tests.md edited by hand to add an MCP tool.
    let tests = ".claude/agents/sj-tests.md";
    let text = read(root, tests);
    let line = text
        .lines()
        .find(|l| l.starts_with("tools:"))
        .expect("no tools line")
        .to_string();
    let edited_line = format!("{line}, mcp__github__*");
    std::fs::write(root.join(tests), text.replacen(&line, &edited_line, 1)).unwrap();
    let edited = read(root, tests);

    // A kept hand-edited file makes `sj update` exit 1 (ADAPT-004); the scenario
    // is about the output and the files, so the exit code is not asserted here.
    sj(root, &["update"])
        .assert()
        .stdout(predicate::str::contains(
            "updated .claude/agents/sj-review.md",
        ))
        .stdout(predicate::str::contains(
            "modified .claude/agents/sj-tests.md (kept; sj update --force replaces it)",
        ));
    let f = front(root, review);
    assert!(
        has_line(
            &f,
            "tools: Read, Grep, Glob, Bash, Skill, Monitor, TaskStop"
        ),
        "{f:?}"
    );
    assert_eq!(read(root, tests), edited);
    assert!(has_line(&front(root, tests), &edited_line));

    let before = snapshot(root);
    sj(root, &["update"])
        .assert()
        .stdout(predicate::str::contains("updated").not());
    assert_eq!(snapshot(root), before);
}

// spec: ADAPT-130
#[test]
fn adapt_130_the_agent_files_say_how_to_wait() {
    let dir = project("");
    let root = dir.path();
    sj(root, &["init", "--agents", "claude"]).assert().success();
    let wanted = [
        "Start nothing to wait for a run: no monitor, timer, `sleep` or process watch. \
         End your turn without a report and go on when the run's completion notice arrives",
        "in the foreground with a timeout long enough",
    ];
    let mut misses = Vec::new();
    for a in ["sj-tests", "sj-implement", "sj-single", "sj-review"] {
        let rel = format!(".claude/agents/{a}.md");
        // The files are wrapped, so compare with the line breaks flattened.
        let text = read(root, &rel)
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        for want in wanted {
            if !text.contains(want) {
                misses.push(format!("{rel} lacks \"{want}\""));
            }
        }
    }
    assert!(misses.is_empty(), "{}", misses.join("\n"));
}

// spec: ADAPT-131
#[test]
fn adapt_131_the_reviewers_description_names_its_three_callers() {
    let dir = project("");
    let root = dir.path();
    sj(root, &["init", "--agents", "claude"]).assert().success();
    let lines = front(root, ".claude/agents/sj-review.md");
    let description = lines
        .iter()
        .find(|l| l.starts_with("description:"))
        .unwrap_or_else(|| panic!("sj-review.md has no description: line: {lines:?}"));
    assert!(
        description.ends_with("Dispatched by sj-propose, sj-clarify, sj-apply and sj-finish."),
        "{description}"
    );
}
