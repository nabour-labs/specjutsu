//! The Claude-only `sj-orchestrate` skill (specjutsu/changes/add-sj-orchestrate).

use std::path::Path;

use sj_adapters::claude::{self, CLAUDE_REFERENCES, CLAUDE_SKILLS};

/// The embedded source of `file` in the Claude-only skill `skill`.
fn embedded(skill: &str, file: &str) -> &'static str {
    if file == "SKILL.md" {
        CLAUDE_SKILLS
            .iter()
            .find(|(s, _)| *s == skill)
            .map(|(_, src)| *src)
            .unwrap_or_else(|| panic!("{skill} is not in CLAUDE_SKILLS"))
    } else {
        CLAUDE_REFERENCES
            .iter()
            .find(|(s, f, _)| *s == skill && *f == file)
            .map(|(_, _, src)| *src)
            .unwrap_or_else(|| panic!("{skill}/{file} is not in CLAUDE_REFERENCES"))
    }
}

// spec: ADAPT-115
#[test]
fn adapt_115_the_claude_adapter_installs_sj_orchestrate() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    std::fs::write(root.join("CLAUDE.md"), "# Project\n").unwrap();
    // The first run installs the adapter; the second is `sj update` on a Claude project.
    claude::install(root, false).unwrap();
    claude::install(root, false).unwrap();

    let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/skills/sj-orchestrate");
    for file in ["SKILL.md", "feature-brief.md"] {
        let rel = format!(".claude/skills/sj-orchestrate/{file}");
        let path = root.join(&rel);
        assert!(path.is_file(), "{rel} was not installed");
        let installed = std::fs::read_to_string(&path).unwrap();
        let source = embedded("sj-orchestrate", file);
        // The embedded copy is the crate's asset file, byte for byte.
        let asset = std::fs::read_to_string(assets.join(file)).unwrap();
        assert_eq!(source, asset, "embedded {file} differs from its asset");
        // The installed file is that copy, byte for byte, with the generated-file marker.
        assert_eq!(claude::strip_generated(&installed), source, "{rel}");
        assert_eq!(installed, claude::generated(source), "{rel}");
    }
}

/// Every file under `dir`, recursively, as a path relative to `root`.
fn files(root: &Path, dir: &Path, out: &mut Vec<String>) {
    for e in std::fs::read_dir(dir).unwrap() {
        let p = e.unwrap().path();
        if p.is_dir() {
            files(root, &p, out);
        } else {
            let rel = p.strip_prefix(root).unwrap().to_string_lossy();
            out.push(rel.replace('\\', "/"));
        }
    }
}

// spec: ADAPT-116
#[test]
fn adapt_116_shared_skills_and_other_tools_never_get_sj_orchestrate() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let agents: Vec<String> = [
        "claude",
        "codex",
        "gemini",
        "antigravity",
        "cursor",
        "copilot",
        "windsurf",
        "kiro",
    ]
    .map(String::from)
    .to_vec();
    // The first run installs the adapters; the second is `sj update`.
    for _ in 0..2 {
        let steps = sj_adapters::agents::plan(root, &agents, false).unwrap();
        sj_adapters::plan::apply(steps).unwrap();
    }

    // Claude Code's own copy has it, so the checks below are not vacuous.
    assert!(root
        .join(".claude/skills/sj-orchestrate/SKILL.md")
        .is_file());

    let mut shared: Vec<String> = std::fs::read_dir(root.join(".agents/skills"))
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|n| n.starts_with("sj-"))
        .collect();
    shared.sort();
    let mut eleven: Vec<String> = claude::SKILLS.iter().map(|(n, _)| n.to_string()).collect();
    eleven.sort();
    assert_eq!(eleven.len(), 11, "{eleven:?}");
    assert_eq!(
        shared, eleven,
        ".agents/skills holds the eleven sj-* skills"
    );
    assert!(
        shared.contains(&"sj-retro".to_string()),
        ".agents/skills has no sj-retro: {shared:?}"
    );
    assert!(!shared.contains(&"sj-orchestrate".to_string()));

    // No file outside `.claude/` names it. `CLAUDE.md` is Claude Code's own instruction
    // file, whose block names it (ADAPT-119), so it is left out here.
    let mut all = Vec::new();
    files(root, root, &mut all);
    let named: Vec<&String> = all
        .iter()
        .filter(|rel| !rel.starts_with(".claude/") && rel.as_str() != "CLAUDE.md")
        .filter(|rel| {
            rel.contains("sj-orchestrate")
                || std::fs::read(root.join(rel.as_str()))
                    .is_ok_and(|b| String::from_utf8_lossy(&b).contains("sj-orchestrate"))
        })
        .collect();
    assert!(
        named.is_empty(),
        "files outside .claude/ name sj-orchestrate: {named:?}"
    );
}

// spec: ADAPT-117
#[test]
fn adapt_117_the_global_claude_install_has_it_too() {
    // A temporary home folder; the real one is never touched.
    let home = tempfile::tempdir().unwrap();
    let home = home.path();
    // Codex beside Claude Code, so `~/.agents/skills/` exists and the check below means something.
    let agents: Vec<String> = ["claude", "codex"].map(String::from).to_vec();
    sj_adapters::plan::apply(sj_adapters::global::plan(home, &agents, false).unwrap()).unwrap();

    let skill = home.join(".claude/skills/sj-orchestrate/SKILL.md");
    assert!(
        skill.is_file(),
        "~/.claude/skills/sj-orchestrate/SKILL.md was not installed"
    );
    assert_eq!(
        std::fs::read_to_string(&skill).unwrap(),
        claude::generated(embedded("sj-orchestrate", "SKILL.md"))
    );

    let shared = home.join(".agents/skills");
    assert!(shared.join("sj-apply/SKILL.md").is_file());
    assert!(
        !shared.join("sj-orchestrate").exists(),
        "~/.agents/skills/ has sj-orchestrate"
    );
}

// spec: ADAPT-118
#[test]
fn adapt_118_a_hand_edited_sj_orchestrate_is_kept_an_unedited_one_removed() {
    use sj_adapters::claude::Change;

    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    std::fs::write(root.join("CLAUDE.md"), "# Project\n").unwrap();
    claude::install(root, false).unwrap();

    let rel = ".claude/skills/sj-orchestrate/SKILL.md";
    let skill = root.join(rel);
    let brief = root.join(".claude/skills/sj-orchestrate/feature-brief.md");
    let edited = "# My own orchestrator\n";
    std::fs::write(&skill, edited).unwrap();

    // `sj update` keeps the edited file and names it as kept.
    let changes = claude::install(root, false).unwrap();
    assert!(changes.contains(&Change::Kept(rel.into())), "{changes:?}");
    assert_eq!(std::fs::read_to_string(&skill).unwrap(), edited);

    // `sj update --force` replaces it.
    let changes = claude::install(root, true).unwrap();
    assert!(
        changes.contains(&Change::Updated(rel.into())),
        "{changes:?}"
    );
    assert_eq!(
        std::fs::read_to_string(&skill).unwrap(),
        claude::generated(embedded("sj-orchestrate", "SKILL.md"))
    );

    // Removing the adapter keeps an edited SKILL.md and removes the unedited feature-brief.md.
    std::fs::write(&skill, edited).unwrap();
    let changes = claude::remove(root).unwrap();
    assert!(changes.contains(&Change::Kept(rel.into())), "{changes:?}");
    assert_eq!(std::fs::read_to_string(&skill).unwrap(), edited);
    assert!(
        changes.contains(&Change::Removed(
            ".claude/skills/sj-orchestrate/feature-brief.md".into()
        )),
        "{changes:?}"
    );
    assert!(
        !brief.exists(),
        "the unedited feature-brief.md was not removed"
    );
}

/// The specjutsu block in `text`, markers included.
fn block_in(text: &str) -> &str {
    let b = text.find(claude::BEGIN).expect("no specjutsu block");
    let e = text[b..]
        .find(claude::END)
        .expect("unterminated specjutsu block")
        + b;
    &text[b..e + claude::END.len()]
}

// spec: ADAPT-119
#[test]
fn adapt_119_only_the_claude_md_block_names_sj_orchestrate() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let agents: Vec<String> = ["claude", "agents-md"].map(String::from).to_vec();
    // The first run installs the adapters; the second is `sj update`.
    for _ in 0..2 {
        let steps = sj_adapters::agents::plan(root, &agents, false).unwrap();
        sj_adapters::plan::apply(steps).unwrap();
    }

    let claude_md = std::fs::read_to_string(root.join("CLAUDE.md")).unwrap();
    let also: Vec<&str> = block_in(&claude_md)
        .lines()
        .filter(|l| l.trim_start_matches("- ").starts_with("Also:"))
        .collect();
    assert_eq!(
        also.len(),
        1,
        "the CLAUDE.md block has one Also: line: {also:?}"
    );
    assert!(
        also[0].contains("sj-orchestrate"),
        "the CLAUDE.md block's Also: line does not name sj-orchestrate: {}",
        also[0]
    );

    let agents_md = std::fs::read_to_string(root.join("AGENTS.md")).unwrap();
    let block = block_in(&agents_md);
    assert!(
        !block.contains("sj-orchestrate"),
        "the AGENTS.md block names sj-orchestrate:\n{block}"
    );
}

/// `text` with every run of whitespace collapsed to one space, since the files wrap.
fn flat(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The body of the `## heading` section of `text`, up to the next `## ` heading.
fn section<'a>(text: &'a str, heading: &str) -> &'a str {
    let marker = format!("## {heading}\n");
    let start = text
        .find(&marker)
        .unwrap_or_else(|| panic!("usage.md has no `## {heading}` section"))
        + marker.len();
    let rest = &text[start..];
    let end = rest.find("\n## ").map_or(rest.len(), |i| i + 1);
    &rest[..end]
}

/// The flattened list items (`- ...` with their wrapped lines) of a section.
fn items(section: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for line in section.lines() {
        if line.starts_with("- ") || line.starts_with("* ") {
            out.push(line[2..].to_string());
        } else if !line.trim().is_empty() {
            if let Some(last) = out.last_mut() {
                last.push(' ');
                last.push_str(line);
            }
        }
    }
    out.iter().map(|i| flat(i)).collect()
}

// spec: SKILL-143
#[test]
fn skill_143_the_batch_goes_on_when_sj_usage_is_missing_or_fails() {
    let text = embedded("sj-orchestrate", "usage.md");
    let body = flat(section(text, "Without usage"));
    assert!(
        body.contains(
            "When `sj usage` is missing (it was added in sj 0.8.0) or fails, carry on without usage"
        ),
        "the section does not say to carry on without usage: {body}"
    );

    let list = items(section(text, "Without usage"));
    let item = |name: &str| -> &String {
        list.iter()
            .find(|i| i.replace('*', "").starts_with(name))
            .unwrap_or_else(|| panic!("no `{name}` item in `## Without usage`: {list:?}"))
    };
    for (name, phrase) in [
        (
            "Each feature",
            "write `no usage` in the batch record and archive the session as usual",
        ),
        (
            "The token budget",
            "with a `token_budget`, tell the user once in the batch that it can't be checked, hold no feature for it, and go on",
        ),
        (
            "The end of the batch",
            "show the totals you have, name what has no usage, and finish the batch",
        ),
    ] {
        assert!(
            item(name).contains(phrase),
            "the `{name}` item does not say `{phrase}`: {}",
            item(name)
        );
    }
}

// spec: SKILL-144
#[test]
fn skill_144_a_feature_over_budget_is_still_held_when_sj_usage_works() {
    let text = embedded("sj-orchestrate", "usage.md");
    let body = flat(section(text, "The token budget"));
    for phrase in [
        "Hold a feature whose total passes `token_budget`",
        "Send go only on the user's answer",
    ] {
        assert!(
            body.contains(phrase),
            "`## The token budget` does not say `{phrase}`: {body}"
        );
    }
}

// spec: SKILL-166
#[test]
fn skill_166_one_unknown_session_does_not_turn_usage_off_for_the_batch() {
    let text = embedded("sj-orchestrate", "usage.md");
    let body = flat(section(text, "Without usage"));
    let at = |phrase: &str| -> usize {
        body.find(phrase)
            .unwrap_or_else(|| panic!("`## Without usage` does not say `{phrase}`: {body}"))
    };

    // The last of SKILL-143's rules for a missing or failing `sj usage` ends here.
    let rules = at("show the totals you have, name what has no usage, and finish the batch");
    let unknown = at(
        "The error `no Claude Code session <id>` is not such a failure: only that session is unknown, perhaps because it has just started",
    );
    assert!(
        unknown > rules,
        "the unknown-session error comes before the rules for a missing or failing `sj usage`: {body}"
    );

    at("On a budget check, name its feature to the user once in the batch, don't hold it, keep checking the others, and try it again the next time you wake");
    at("Write `no usage` for a session only if it is still unknown when you record its usage");
}
