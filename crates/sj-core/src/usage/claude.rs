//! Claude Code transcripts: in each of this repository's project folders (see
//! [`ClaudeCode::folders`]), `<session>.jsonl` for the main conversation and
//! `<session>/subagents/agent-<id>.jsonl` with `agent-<id>.meta.json` for a subagent.

use std::collections::{BTreeSet, HashSet};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use anyhow::Result;
use regex::Regex;
use serde_json::Value;

use super::{Call, Loaded, Source, Tokens};

/// Claude Code's transcripts under one `projects` folder.
pub struct ClaudeCode {
    pub projects: PathBuf,
}

impl ClaudeCode {
    /// `$CLAUDE_CONFIG_DIR/projects`, else `<home>/.claude/projects`.
    pub fn from_env() -> Option<Self> {
        let config = std::env::var_os("CLAUDE_CONFIG_DIR")
            .filter(|d| !d.is_empty())
            .map(PathBuf::from)
            .or_else(|| sj_adapters::global::home().map(|h| h.join(".claude")))?;
        Some(ClaudeCode {
            projects: config.join("projects"),
        })
    }
}

/// The folder name Claude Code gives a working directory: every char that is not an ASCII letter
/// or digit becomes `-`.
pub fn encode(path: &Path) -> String {
    path.to_string_lossy()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect()
}

impl Source for ClaudeCode {
    fn load(&self, root: &Path) -> Result<Loaded> {
        std::fs::metadata(root)?;
        let root = canon(root);
        let mut reader = Reader::default();
        for dir in self.folders(&root) {
            read_folder(&mut reader, &dir);
        }
        Ok(reader.loaded)
    }
}

impl ClaudeCode {
    /// This repository's project folders: those named for the repository root or a worktree (or
    /// starting with that name and `-`) whose first recorded `cwd` lies in the root or a worktree.
    fn folders(&self, root: &Path) -> Vec<PathBuf> {
        let trees = worktrees(root);
        let prefixes: Vec<String> = trees.iter().map(|t| encode(t)).collect();
        let Ok(entries) = std::fs::read_dir(&self.projects) else {
            return Vec::new();
        };
        let mut dirs: Vec<PathBuf> = entries
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.is_dir())
            .filter(|p| {
                let Some(name) = p.file_name().map(|n| n.to_string_lossy().into_owned()) else {
                    return false;
                };
                prefixes.iter().any(|pre| {
                    name == *pre
                        || name
                            .strip_prefix(pre.as_str())
                            .is_some_and(|rest| rest.starts_with('-'))
                })
            })
            .filter(|p| {
                first_cwd(p).is_some_and(|cwd| {
                    let cwd = canon(&cwd);
                    trees.iter().any(|t| cwd.starts_with(t))
                })
            })
            .collect();
        dirs.sort();
        dirs
    }
}

/// The repository root (the main worktree) and every worktree `git worktree list` reports, with
/// `root` itself; just `root` when git can't list them.
fn worktrees(root: &Path) -> Vec<PathBuf> {
    let mut trees: Vec<PathBuf> = crate::git::Git::new(root)
        .run(&["worktree", "list", "--porcelain"])
        .map(|out| {
            out.lines()
                .filter_map(|l| l.strip_prefix("worktree "))
                .map(|p| canon(Path::new(p)))
                .collect()
        })
        .unwrap_or_default();
    if !trees.contains(&root.to_path_buf()) {
        trees.push(root.to_path_buf());
    }
    trees
}

/// `path` canonicalized where possible, without Windows' `\\?\` verbatim prefix, which Claude
/// Code's folder names and recorded `cwd`s don't carry.
fn canon(path: &Path) -> PathBuf {
    let p = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    match p.to_str().and_then(|s| s.strip_prefix(r"\\?\")) {
        Some(rest) if !rest.starts_with("UNC") => PathBuf::from(rest),
        _ => p,
    }
}

/// The first string `cwd` the folder's transcripts record: main transcripts first, then
/// subagents'.
fn first_cwd(dir: &Path) -> Option<PathBuf> {
    let mut sessions = subagent_sessions(dir);
    sessions.sort();
    let subagents = sessions
        .iter()
        .flat_map(|s| sorted_files(&dir.join(s).join("subagents"), "jsonl"));
    sorted_files(dir, "jsonl")
        .into_iter()
        .chain(subagents)
        .find_map(|(file, _)| {
            let text = std::fs::read_to_string(file).ok()?;
            text.lines().find_map(|l| {
                let v = serde_json::from_str::<Value>(l).ok()?;
                v.get("cwd")?.as_str().map(PathBuf::from)
            })
        })
}

/// Reads one project folder's main and subagent transcripts into `reader`.
fn read_folder(reader: &mut Reader, dir: &Path) {
    let mut sessions: Vec<String> = sorted_files(dir, "jsonl")
        .into_iter()
        .map(|(_, s)| s)
        .chain(subagent_sessions(dir))
        .collect();
    sessions.sort();
    sessions.dedup();
    for session in sessions {
        if let Ok(text) = std::fs::read_to_string(dir.join(format!("{session}.jsonl"))) {
            reader.read(&text, &session, "main", None);
        }
        let subagents = dir.join(&session).join("subagents");
        for (agent, name) in sorted_files(&subagents, "jsonl") {
            let Ok(text) = std::fs::read_to_string(&agent) else {
                continue;
            };
            let meta = read_meta(&subagents.join(format!("{name}.meta.json")));
            let field = |k: &str| meta.as_ref()?.get(k)?.as_str().map(String::from);
            let stage = field("agentType").unwrap_or_else(|| "subagent".to_string());
            let brief = brief(&text);
            let task = brief
                .as_ref()
                .map(|(_, t)| t.clone())
                .or_else(|| description_task(&field("description")?));
            reader.read(&text, &session, &stage, task.as_deref());
            if let Some((change, _)) = brief {
                for branch in line_branches(&text) {
                    reader.saw(&change, &branch);
                }
            }
        }
    }
}

/// The files in `dir` with extension `ext`, sorted, with their stems.
fn sorted_files(dir: &Path, ext: &str) -> Vec<(PathBuf, String)> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut files: Vec<(PathBuf, String)> = entries
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.is_file() && p.extension().is_some_and(|e| e == ext))
        .filter_map(|p| {
            let stem = p.file_stem()?.to_string_lossy().into_owned();
            Some((p, stem))
        })
        .collect();
    files.sort();
    files
}

/// The session folders that hold a `subagents` folder.
fn subagent_sessions(dir: &Path) -> Vec<String> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    entries
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.join("subagents").is_dir())
        .filter_map(|p| Some(p.file_name()?.to_string_lossy().into_owned()))
        .collect()
}

fn read_meta(meta: &Path) -> Option<Value> {
    serde_json::from_str(&std::fs::read_to_string(meta).ok()?).ok()
}

/// The change and task number of the first `<change>, task <N>` in the first user line's message
/// content.
fn brief(text: &str) -> Option<(String, String)> {
    static RE: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"([\w.-]+), task (\d+(?:\.\d+)*)").unwrap());
    let first = text
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .find(|v| v.get("type").and_then(Value::as_str) == Some("user"))?;
    let content = first.get("message")?.get("content")?;
    let prompt = match content {
        Value::String(s) => s.clone(),
        Value::Array(blocks) => blocks
            .iter()
            .filter(|b| b.get("type").and_then(Value::as_str) == Some("text"))
            .filter_map(|b| b.get("text")?.as_str())
            .collect::<Vec<_>>()
            .join("\n"),
        _ => return None,
    };
    let c = RE.captures(&prompt)?;
    Some((c[1].to_string(), c[2].to_string()))
}

/// The branches the transcript's lines record.
fn line_branches(text: &str) -> BTreeSet<String> {
    text.lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .filter_map(|v| v.get("gitBranch")?.as_str().map(String::from))
        .collect()
}

/// The words after `sj` in each `sj` step of each `Bash` command an assistant line runs: the change
/// names it may name. A step is split on `;`, `&&`, `||`, `|` and newlines, and is an `sj` step when
/// its first word is `sj` or a path to it; `sj usage` steps don't count.
fn sj_words(v: &Value) -> Vec<String> {
    static STEP: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"&&|\|\||[;|\n]").unwrap());
    if v.get("type").and_then(Value::as_str) != Some("assistant") {
        return Vec::new();
    }
    let Some(blocks) = v
        .get("message")
        .and_then(|m| m.get("content"))
        .and_then(Value::as_array)
    else {
        return Vec::new();
    };
    blocks
        .iter()
        .filter(|b| b.get("type").and_then(Value::as_str) == Some("tool_use"))
        .filter(|b| b.get("name").and_then(Value::as_str) == Some("Bash"))
        .filter_map(|b| b.get("input")?.get("command")?.as_str())
        .flat_map(|cmd| STEP.split(cmd))
        .flat_map(|step| {
            let words: Vec<&str> = step
                .split(|c: char| c.is_whitespace() || c == '"' || c == '\'')
                .filter(|w| !w.is_empty())
                .collect();
            match words.as_slice() {
                [first, rest @ ..] if is_sj(first) && rest.first() != Some(&"usage") => {
                    rest.iter().map(|w| w.to_string()).collect()
                }
                _ => Vec::new(),
            }
        })
        .collect()
}

/// `sj` or `sj.exe`, alone or as the last part of a path.
fn is_sj(word: &str) -> bool {
    let name = word.rsplit(['/', '\\']).next().unwrap_or(word);
    name == "sj" || name == "sj.exe"
}

/// `task <N>` in a dispatch description.
fn description_task(description: &str) -> Option<String> {
    static RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\btask (\d+(?:\.\d+)*)").unwrap());
    Some(RE.captures(description)?[1].to_string())
}

#[derive(Default)]
struct Reader {
    loaded: Loaded,
    seen: HashSet<String>,
}

impl Reader {
    fn saw(&mut self, change: &str, branch: &str) {
        self.loaded
            .change_branches
            .entry(change.to_string())
            .or_default()
            .insert(branch.to_string());
    }

    fn read(&mut self, text: &str, session: &str, stage: &str, task: Option<&str>) {
        self.loaded.sessions.insert(session.to_string());
        for line in text.lines().filter(|l| !l.trim().is_empty()) {
            let Ok(v) = serde_json::from_str::<Value>(line) else {
                self.loaded.skipped += 1;
                continue;
            };
            if let Some(branch) = v.get("gitBranch").and_then(Value::as_str) {
                for word in sj_words(&v) {
                    self.saw(&word, branch);
                }
            }
            match parse_line(&v, session, stage, task) {
                Line::Call(call) => {
                    if let Some(id) = &call.message_id {
                        if !self.seen.insert(id.clone()) {
                            continue;
                        }
                    }
                    self.loaded.calls.push(call);
                }
                Line::Ignored => {}
                Line::Unreadable => self.loaded.skipped += 1,
            }
        }
    }
}

enum Line {
    Call(Call),
    Ignored,
    Unreadable,
}

fn parse_line(v: &Value, session: &str, stage: &str, task: Option<&str>) -> Line {
    if v.get("type").and_then(Value::as_str) != Some("assistant") {
        return Line::Ignored;
    }
    let Some(message) = v.get("message") else {
        return Line::Ignored;
    };
    let Some(usage) = message.get("usage").and_then(Value::as_object) else {
        return Line::Ignored;
    };
    let field = |k: &str| match usage.get(k) {
        None => Some(0),
        Some(n) => n.as_u64(),
    };
    let (Some(input), Some(output), Some(cache_write), Some(cache_read)) = (
        field("input_tokens"),
        field("output_tokens"),
        field("cache_creation_input_tokens"),
        field("cache_read_input_tokens"),
    ) else {
        return Line::Unreadable;
    };
    Line::Call(Call {
        session: session.to_string(),
        branch: v.get("gitBranch").and_then(Value::as_str).map(String::from),
        time: v
            .get("timestamp")
            .and_then(Value::as_str)
            .and_then(|t| chrono::DateTime::parse_from_rfc3339(t).ok()),
        message_id: message.get("id").and_then(Value::as_str).map(String::from),
        model: message
            .get("model")
            .and_then(Value::as_str)
            .map(String::from),
        stage: stage.to_string(),
        task: task.map(String::from),
        tokens: Tokens {
            input,
            output,
            cache_write,
            cache_read,
        },
    })
}
