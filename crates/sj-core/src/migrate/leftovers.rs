//! The files that still name a tool being replaced: its commands, skills, packages and removed
//! folders, which stop working after the migration.

use std::path::Path;

use regex::Regex;

use super::{plural, Tool};
use crate::git::Git;

/// What a line must hold to name `tool`.
fn pattern(tool: Tool) -> Regex {
    let pattern = match tool {
        Tool::OpenSpec => concat!(
            r"/opsx\b|@fission-ai/openspec\b|(?:^|[^\w-])openspec(?:",
            r"-(?:explore|propose|onboard|sync-specs",
            r"|(?:new|continue|apply|ff|update|verify|archive|bulk-archive)-change)",
            r"| (?:init|update|list|view|validate|show|archive|status|instructions|templates",
            r"|schemas|new|config|completion|feedback|--version|-V|--help|-h)",
            r")(?:$|[^\w-])",
        ),
        Tool::SpecKit => concat!(
            r"/speckit(?:$|[^\w-])|\bspeckit[-.](?:git-",
            r"|(?:constitution|specify|clarify|plan|tasks|analyze|implement|checklist",
            r"|taskstoissues)(?:$|[^\w-]))",
            r"|\.specify/|\bspecify (?:init|check)(?:$|[^\w-])|\bspecify-cli\b",
            r"|\bgithub/spec-kit\b",
        ),
        Tool::Superpowers => r"\bsuperpowers(?::\w|@)|\bdocs/superpowers\b",
    };
    Regex::new(pattern).expect("a leftover pattern is valid")
}

fn name(tool: Tool) -> &'static str {
    match tool {
        Tool::OpenSpec => "OpenSpec",
        Tool::SpecKit => "Spec Kit",
        Tool::Superpowers => "Superpowers",
    }
}

/// The `review` line for `path` holding `text`: the first line naming one of `tools`, how many
/// do and which tools they name. `None` when no line does.
fn review(path: &str, text: &str, tools: &[(Tool, Regex)]) -> Option<String> {
    let mut first = None;
    let mut count = 0;
    let mut named = vec![false; tools.len()];
    for (i, line) in text.lines().enumerate() {
        let mut hit = false;
        for ((_, re), named) in tools.iter().zip(&mut named) {
            if re.is_match(line) {
                *named = true;
                hit = true;
            }
        }
        if hit {
            first.get_or_insert(i + 1);
            count += 1;
        }
    }
    let first = first?;
    let mut names: Vec<&str> = tools
        .iter()
        .zip(named)
        .filter(|(_, named)| *named)
        .map(|((tool, _), _)| name(*tool))
        .collect();
    let mut who = names.pop()?.to_string();
    if !names.is_empty() {
        who = format!("{} or {who}", names.join(", "));
    }
    let verb = if count == 1 { "names" } else { "name" };
    Some(format!(
        "review {path}:{first} ({} {verb} {who})",
        plural(count, "line")
    ))
}

/// The text of a regular file; `None` for a symbolic link, a missing or unreadable file and
/// one that isn't UTF-8.
pub(super) fn text_on_disk(path: &Path) -> Option<String> {
    if !path.symlink_metadata().ok()?.is_file() {
        return None;
    }
    std::fs::read_to_string(path).ok()
}

/// One `review` line, sorted by path, for each file git tracks or would track that names one of
/// `tools`. `read` gives a file's text by its path relative to `root`. Specs and changes under
/// `spec_root` aren't instructions, and with Superpowers `docs/superpowers/` is listed as kept.
pub(super) fn scan(
    root: &Path,
    spec_root: &Path,
    tools: &[Tool],
    read: impl Fn(&str) -> Option<String>,
) -> Vec<String> {
    let mut left_out = vec![spec_root.join("specs"), spec_root.join("changes")];
    if tools.contains(&Tool::Superpowers) {
        left_out.push(root.join("docs").join("superpowers"));
    }
    let tools: Vec<(Tool, Regex)> = tools.iter().map(|t| (*t, pattern(*t))).collect();
    // A migration already written must not fail here, so a failed listing lists nothing.
    Git::new(root)
        .files()
        .unwrap_or_default()
        .iter()
        .filter(|f| !left_out.iter().any(|d| root.join(f).starts_with(d)))
        .filter_map(|f| review(f, &read(f)?, &tools))
        .collect()
}
