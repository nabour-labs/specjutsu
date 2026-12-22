//! LOOP-158, LOOP-159, LOOP-160, LOOP-161, LOOP-170, LOOP-171, LOOP-173 and LOOP-174 from specjutsu/changes/sj-usage:
//! `sj usage` reads Claude Code transcripts and prints token totals per stage, model and task.
//!
//! Fixtures follow the real Claude Code layout under `$CLAUDE_CONFIG_DIR/projects/`: a folder named
//! after the repo root's path (every char that is not an ASCII letter or digit replaced by `-`),
//! holding `<session>.jsonl` for the main conversation and
//! `<session>/subagents/agent-<id>.jsonl` plus `agent-<id>.meta.json` for a subagent.

use crate::support;

use std::path::PathBuf;

use assert_cmd::Command;
use support::Repo;
use tempfile::TempDir;

/// A git repo on `main` with a specjutsu.toml, plus an empty Claude config dir beside it.
struct Fixture {
    repo: Repo,
    claude: TempDir,
}

impl Fixture {
    fn new() -> Self {
        let repo = Repo {
            dir: tempfile::tempdir().unwrap(),
        };
        repo.git(&["init", "-q", "-b", "main"]);
        repo.write("specjutsu.toml", "schema = 1\n");
        repo.write("openspec/specs/.gitkeep", "");
        repo.commit("base");
        Fixture {
            repo,
            claude: tempfile::tempdir().unwrap(),
        }
    }

    /// The repo root as Claude Code records it in `cwd` (canonical: /var → /private/var on macOS).
    fn root(&self) -> PathBuf {
        real(self.repo.path())
    }

    /// The transcript folder Claude Code uses for this repo.
    fn project_dir(&self) -> PathBuf {
        let encoded: String = self
            .root()
            .to_string_lossy()
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
            .collect();
        self.claude.path().join("projects").join(encoded)
    }

    fn put(&self, rel: &str, content: &str) {
        let p = self.project_dir().join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, content).unwrap();
    }

    fn main_session(&self, session: &str, lines: &[String]) {
        self.put(&format!("{session}.jsonl"), &(lines.join("\n") + "\n"));
    }

    fn subagent(&self, session: &str, agent: &str, agent_type: &str, lines: &[String]) {
        self.subagent_described(session, agent, agent_type, "Red tests for task 1.1", lines);
    }

    /// A subagent dispatched with the given `description` in its meta file.
    fn subagent_described(
        &self,
        session: &str,
        agent: &str,
        agent_type: &str,
        description: &str,
        lines: &[String],
    ) {
        self.put(
            &format!("{session}/subagents/agent-{agent}.jsonl"),
            &(lines.join("\n") + "\n"),
        );
        self.put(
            &format!("{session}/subagents/agent-{agent}.meta.json"),
            &serde_json::json!({"agentType": agent_type, "description": description}).to_string(),
        );
    }

    fn usage(&self, args: &[&str]) -> std::process::Output {
        Command::cargo_bin("sj")
            .unwrap()
            .arg("usage")
            .args(args)
            .arg("--root")
            .arg(self.repo.path())
            .env("CLAUDE_CONFIG_DIR", self.claude.path())
            .output()
            .unwrap()
    }

    /// An assistant line on `feat/x` with the four token counts.
    fn assistant(&self, session: &str, id: &str, t: [u64; 4]) -> String {
        self.assistant_on("claude-opus-5-5", session, id, t)
    }

    /// An assistant line on `feat/x` from `model` with the four token counts.
    fn assistant_on(&self, model: &str, session: &str, id: &str, t: [u64; 4]) -> String {
        serde_json::json!({
            "type": "assistant",
            "sessionId": session,
            "cwd": self.root().to_string_lossy(),
            "gitBranch": "feat/x",
            "timestamp": "2026-12-01T10:00:00.000Z",
            "message": {
                "id": id,
                "model": model,
                "role": "assistant",
                "content": [{"type": "text", "text": "working"}],
                "usage": {
                    "input_tokens": t[0],
                    "output_tokens": t[1],
                    "cache_creation_input_tokens": t[2],
                    "cache_read_input_tokens": t[3],
                }
            }
        })
        .to_string()
    }

    /// A user line, which `sj usage` ignores (it is neither counted nor skipped).
    fn user(&self, session: &str, text: &str) -> String {
        serde_json::json!({
            "type": "user",
            "sessionId": session,
            "cwd": self.root().to_string_lossy(),
            "gitBranch": "feat/x",
            "timestamp": "2026-12-01T09:59:00.000Z",
            "message": {"role": "user", "content": text}
        })
        .to_string()
    }
}

/// A table's rows as whitespace-split fields: the lines after the header whose first field is
/// `first` (then `calls input output cache-write cache-read total`), up to and including the
/// `total` row.
fn table_rows(stdout: &str, first: &str) -> Vec<Vec<String>> {
    let mut lines = stdout.lines();
    let header = [
        first,
        "calls",
        "input",
        "output",
        "cache-write",
        "cache-read",
        "total",
    ];
    lines
        .by_ref()
        .find(|l| l.split_whitespace().eq(header.iter().copied()))
        .unwrap_or_else(|| panic!("no {first} table header in:\n{stdout}"));
    let mut rows = Vec::new();
    for line in lines {
        let fields: Vec<String> = line.split_whitespace().map(String::from).collect();
        if fields.is_empty() {
            break;
        }
        let is_total = fields[0] == "total";
        rows.push(fields);
        if is_total {
            break;
        }
    }
    rows
}

fn stage_rows(stdout: &str) -> Vec<Vec<String>> {
    table_rows(stdout, "stage")
}

fn row(fields: &[&str]) -> Vec<String> {
    fields.iter().map(|s| s.to_string()).collect()
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

fn assert_header(stdout: &str) {
    assert!(
        stdout
            .lines()
            .next()
            .is_some_and(|l| l.starts_with("usage")),
        "first line is the `usage` header:\n{stdout}"
    );
}

#[test]
fn loop_158_totals_per_stage() {
    let f = Fixture::new();
    f.main_session(
        "s1",
        &[
            f.user("s1", "start task 1.1"),
            f.assistant("s1", "msg_a", [10, 100, 1000, 5000]),
            f.user("s1", "continue"),
            f.assistant("s1", "msg_b", [20, 200, 2000, 10000]),
        ],
    );
    f.subagent(
        "s1",
        "a1",
        "sj-tests",
        &[
            f.user("s1", "sj-usage, task 1.1"),
            f.assistant("s1", "msg_c", [5, 50, 500, 2500]),
        ],
    );

    let out = f.usage(&["--branch", "feat/x"]);
    let stdout = text(&out.stdout);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert_header(&stdout);
    assert_eq!(
        stage_rows(&stdout),
        vec![
            row(&["main", "2", "30", "300", "3000", "15000", "18330"]),
            row(&["sj-tests", "1", "5", "50", "500", "2500", "3055"]),
            row(&["total", "3", "35", "350", "3500", "17500", "21385"]),
        ],
        "stdout:\n{stdout}"
    );
}

#[test]
fn loop_159_message_split_over_several_lines_counts_once() {
    let f = Fixture::new();
    let msg_1 = f.assistant("s1", "msg_1", [10, 100, 1000, 5000]);
    f.main_session(
        "s1",
        &[
            f.user("s1", "hello"),
            msg_1.clone(),
            msg_1.clone(),
            msg_1.clone(),
        ],
    );
    // A forked session repeats the same message line.
    f.main_session("s2", &[f.user("s2", "hello"), msg_1.clone()]);

    let out = f.usage(&["--branch", "feat/x"]);
    let stdout = text(&out.stdout);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert_eq!(
        stage_rows(&stdout),
        vec![
            row(&["main", "1", "10", "100", "1000", "5000", "6110"]),
            row(&["total", "1", "10", "100", "1000", "5000", "6110"]),
        ],
        "stdout:\n{stdout}"
    );
}

#[test]
fn loop_171_unreadable_line_does_not_block_the_report() {
    let f = Fixture::new();
    let mut bad_usage: serde_json::Value =
        serde_json::from_str(&f.assistant("s1", "msg_bad", [1, 2, 3, 4])).unwrap();
    bad_usage["message"]["usage"]["output_tokens"] = serde_json::json!("lots");
    f.main_session(
        "s1",
        &[
            f.user("s1", "hello"),
            f.assistant("s1", "msg_a", [10, 100, 1000, 5000]),
            "{this is not json".to_string(),
            bad_usage.to_string(),
            f.assistant("s1", "msg_b", [20, 200, 2000, 10000]),
        ],
    );

    let out = f.usage(&["--branch", "feat/x"]);
    let stdout = text(&out.stdout);
    let stderr = text(&out.stderr);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert_eq!(
        stage_rows(&stdout),
        vec![
            row(&["main", "2", "30", "300", "3000", "15000", "18330"]),
            row(&["total", "2", "30", "300", "3000", "15000", "18330"]),
        ],
        "stdout:\n{stdout}"
    );
    assert!(
        stderr.contains("skipped 2 unreadable transcript lines"),
        "stderr:\n{stderr}"
    );
}

#[test]
fn loop_160_totals_per_model() {
    let f = Fixture::new();
    f.main_session(
        "s1",
        &[
            f.user("s1", "hello"),
            f.assistant_on("claude-opus-5-5", "s1", "msg_a", [10, 100, 1000, 5000]),
            f.user("s1", "continue"),
            f.assistant_on("claude-haiku-5-5", "s1", "msg_b", [1, 2, 3, 4]),
            f.user("s1", "more"),
            f.assistant_on("claude-opus-5-5", "s1", "msg_c", [20, 200, 2000, 10000]),
        ],
    );

    let out = f.usage(&["--branch", "feat/x"]);
    let stdout = text(&out.stdout);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert_eq!(
        table_rows(&stdout, "model"),
        vec![
            row(&["claude-haiku-5-5", "1", "1", "2", "3", "4", "10"]),
            row(&[
                "claude-opus-5-5",
                "2",
                "30",
                "300",
                "3000",
                "15000",
                "18330"
            ]),
            row(&["total", "3", "31", "302", "3003", "15004", "18340"]),
        ],
        "stdout:\n{stdout}"
    );
}

#[test]
fn loop_161_totals_per_task_from_the_subagents_brief() {
    let f = Fixture::new();
    f.main_session(
        "s1",
        &[
            f.user("s1", "work on feat-x"),
            f.assistant("s1", "msg_main", [1, 10, 100, 1000]),
        ],
    );
    f.subagent_described(
        "s1",
        "a1",
        "sj-tests",
        "Write the failing tests",
        &[
            f.user(
                "s1",
                "You are writing the failing tests for one task of a specjutsu change: feat-x, task 2.1.",
            ),
            f.assistant("s1", "msg_tests", [2, 20, 200, 2000]),
        ],
    );
    f.subagent_described(
        "s1",
        "a2",
        "sj-review",
        "Review task 1.3",
        &[
            f.user("s1", "Review the diff against its scenarios."),
            f.assistant("s1", "msg_review", [3, 30, 300, 3000]),
        ],
    );

    let out = f.usage(&["--branch", "feat/x"]);
    let stdout = text(&out.stdout);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert_eq!(
        table_rows(&stdout, "task"),
        vec![
            row(&["1.3", "1", "3", "30", "300", "3000", "3333"]),
            row(&["2.1", "1", "2", "20", "200", "2000", "2222"]),
            row(&["-", "1", "1", "10", "100", "1000", "1111"]),
            row(&["total", "3", "6", "60", "600", "6000", "6666"]),
        ],
        "stdout:\n{stdout}"
    );
}

/// The LOOP-158 transcripts: two main-session calls and one `sj-tests` subagent call.
fn loop_158_transcripts(f: &Fixture) {
    f.main_session(
        "s1",
        &[
            f.user("s1", "start task 1.1"),
            f.assistant("s1", "msg_a", [10, 100, 1000, 5000]),
            f.user("s1", "continue"),
            f.assistant("s1", "msg_b", [20, 200, 2000, 10000]),
        ],
    );
    f.subagent(
        "s1",
        "a1",
        "sj-tests",
        &[
            f.user("s1", "sj-usage, task 1.1"),
            f.assistant("s1", "msg_c", [5, 50, 500, 2500]),
        ],
    );
}

#[test]
fn loop_172_json_report() {
    let f = Fixture::new();
    loop_158_transcripts(&f);

    let out = f.usage(&["--branch", "feat/x", "--json"]);
    let stdout = text(&out.stdout);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    let v: serde_json::Value = serde_json::from_str(stdout.trim())
        .unwrap_or_else(|e| panic!("stdout is not one JSON object ({e}):\n{stdout}"));
    assert!(v.is_object(), "stdout:\n{stdout}");
    assert_eq!(v["v"], serde_json::json!(1), "stdout:\n{stdout}");
    assert_eq!(v["change"], serde_json::Value::Null, "stdout:\n{stdout}");
    assert_eq!(
        v["branches"],
        serde_json::json!(["feat/x"]),
        "stdout:\n{stdout}"
    );
    assert_eq!(
        v["sessions"],
        serde_json::json!(["s1"]),
        "stdout:\n{stdout}"
    );
    assert_eq!(v["since"], serde_json::Value::Null, "stdout:\n{stdout}");
    assert_eq!(
        v["stages"],
        serde_json::json!([
            {"stage": "main", "calls": 2, "input": 30, "output": 300,
             "cache_write": 3000, "cache_read": 15000, "total": 18330},
            {"stage": "sj-tests", "calls": 1, "input": 5, "output": 50,
             "cache_write": 500, "cache_read": 2500, "total": 3055},
        ]),
        "stdout:\n{stdout}"
    );
    assert_eq!(
        v["total"],
        serde_json::json!({"calls": 3, "input": 35, "output": 350,
            "cache_write": 3500, "cache_read": 17500, "total": 21385}),
        "stdout:\n{stdout}"
    );
    assert_eq!(v["total"]["total"], serde_json::json!(21385));
    assert!(v["models"].is_array(), "stdout:\n{stdout}");
    assert!(v["tasks"].is_array(), "stdout:\n{stdout}");
    assert_eq!(v["skipped"], serde_json::json!(0), "stdout:\n{stdout}");
}

#[test]
fn loop_162_no_message_text_is_printed() {
    let f = Fixture::new();
    let secret = "SECRET-PROMPT-TEXT";
    let mut with_text: serde_json::Value =
        serde_json::from_str(&f.assistant("s1", "msg_a", [10, 100, 1000, 5000])).unwrap();
    with_text["message"]["content"] = serde_json::json!([{"type": "text", "text": secret}]);
    let mut with_tool: serde_json::Value =
        serde_json::from_str(&f.assistant("s1", "msg_b", [20, 200, 2000, 10000])).unwrap();
    with_tool["message"]["content"] = serde_json::json!([{
        "type": "tool_use",
        "id": "toolu_1",
        "name": "Bash",
        "input": {"command": format!("echo {secret}"), "description": secret}
    }]);
    f.main_session(
        "s1",
        &[
            f.user("s1", secret),
            with_text.to_string(),
            f.user("s1", "continue"),
            with_tool.to_string(),
        ],
    );

    for args in [
        &["--branch", "feat/x"][..],
        &["--branch", "feat/x", "--json"][..],
    ] {
        let out = f.usage(args);
        let stdout = text(&out.stdout);
        let stderr = text(&out.stderr);
        assert_eq!(out.status.code(), Some(0), "{args:?}: {out:?}");
        assert!(
            stdout.contains("18330"),
            "{args:?} reports the two calls:\n{stdout}"
        );
        assert!(!stdout.contains(secret), "{args:?} stdout:\n{stdout}");
        assert!(!stderr.contains(secret), "{args:?} stderr:\n{stderr}");
    }
}

/// Runs git in `dir` with a fixture identity, panicking on failure.
fn git_in(dir: &std::path::Path, args: &[&str]) {
    let out = std::process::Command::new("git")
        .args([
            "-c",
            "user.name=fixture",
            "-c",
            "user.email=fixture@example.com",
        ])
        .args(["-c", "commit.gpgsign=false"])
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

/// `path` canonicalized as Claude Code records it: without Windows' `\\?\` verbatim prefix.
fn real(path: &std::path::Path) -> PathBuf {
    let p = std::fs::canonicalize(path).unwrap();
    match p.to_str().and_then(|s| s.strip_prefix(r"\\?\")) {
        Some(rest) => PathBuf::from(rest),
        None => p,
    }
}

/// Claude Code's folder name for `path`: every char that is not an ASCII letter or digit is `-`.
fn encode(path: &std::path::Path) -> String {
    path.to_string_lossy()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect()
}

/// One main-session transcript in `projects/<encoded folder>`: a user line and one assistant
/// call on branch `a`, both recording `cwd`.
fn transcript_for(
    claude: &std::path::Path,
    folder: &std::path::Path,
    cwd: &std::path::Path,
    session: &str,
    id: &str,
    t: [u64; 4],
) {
    let user = serde_json::json!({
        "type": "user",
        "sessionId": session,
        "cwd": cwd.to_string_lossy(),
        "gitBranch": "a",
        "timestamp": "2026-12-01T09:59:00.000Z",
        "message": {"role": "user", "content": "hello"}
    });
    let assistant = serde_json::json!({
        "type": "assistant",
        "sessionId": session,
        "cwd": cwd.to_string_lossy(),
        "gitBranch": "a",
        "timestamp": "2026-12-01T10:00:00.000Z",
        "message": {
            "id": id,
            "model": "claude-opus-5-5",
            "role": "assistant",
            "content": [{"type": "text", "text": "working"}],
            "usage": {
                "input_tokens": t[0],
                "output_tokens": t[1],
                "cache_creation_input_tokens": t[2],
                "cache_read_input_tokens": t[3],
            }
        }
    });
    let dir = claude.join("projects").join(encode(folder));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join(format!("{session}.jsonl")),
        format!("{user}\n{assistant}\n"),
    )
    .unwrap();
}

#[test]
fn loop_170_only_this_repositorys_folders() {
    let tmp = tempfile::tempdir().unwrap();
    let base = real(tmp.path());
    let app = base.join("app");
    let worktree = app.join(".claude/worktrees/t1");
    let bench = base.join("app-bench");
    std::fs::create_dir_all(&app).unwrap();
    std::fs::create_dir_all(&bench).unwrap();
    git_in(&app, &["init", "-q", "-b", "main"]);
    std::fs::write(app.join("specjutsu.toml"), "schema = 1\n").unwrap();
    std::fs::create_dir_all(app.join("openspec/specs")).unwrap();
    std::fs::write(app.join("openspec/specs/.gitkeep"), "").unwrap();
    git_in(&app, &["add", "-A"]);
    git_in(&app, &["commit", "-q", "-m", "base"]);
    git_in(
        &app,
        &[
            "worktree",
            "add",
            "-q",
            "-b",
            "t1",
            &worktree.to_string_lossy(),
        ],
    );
    assert!(
        encode(&bench).starts_with(&encode(&app)),
        "the sibling's folder name starts with the repo's"
    );

    let claude = tempfile::tempdir().unwrap();
    transcript_for(
        claude.path(),
        &app,
        &app,
        "s-app",
        "msg_app",
        [1, 10, 100, 1000],
    );
    transcript_for(
        claude.path(),
        &worktree,
        &worktree,
        "s-wt",
        "msg_wt",
        [2, 20, 200, 2000],
    );
    transcript_for(
        claude.path(),
        &bench,
        &bench,
        "s-bench",
        "msg_bench",
        [4, 40, 400, 4000],
    );

    let out = Command::cargo_bin("sj")
        .unwrap()
        .args(["usage", "--branch", "a", "--root"])
        .arg(&app)
        .env("CLAUDE_CONFIG_DIR", claude.path())
        .output()
        .unwrap();
    let stdout = text(&out.stdout);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert_eq!(
        stage_rows(&stdout),
        vec![
            row(&["main", "2", "3", "30", "300", "3000", "3333"]),
            row(&["total", "2", "3", "30", "300", "3000", "3333"]),
        ],
        "the repo's and the worktree's calls, not app-bench's; stdout:\n{stdout}"
    );
}

impl Fixture {
    /// An assistant call in `session` on `branch` at `timestamp` with the four token counts.
    fn call(&self, session: &str, id: &str, branch: &str, timestamp: &str, t: [u64; 4]) -> String {
        let mut v: serde_json::Value =
            serde_json::from_str(&self.assistant(session, id, t)).unwrap();
        v["gitBranch"] = serde_json::json!(branch);
        v["timestamp"] = serde_json::json!(timestamp);
        v.to_string()
    }

    /// A call on `branch` at the default time.
    fn call_on(&self, session: &str, id: &str, branch: &str, t: [u64; 4]) -> String {
        self.call(session, id, branch, "2026-12-01T10:00:00.000Z", t)
    }

    /// `sj usage --json` with `args`, exiting 0, parsed.
    fn usage_json(&self, args: &[&str]) -> serde_json::Value {
        let mut all = args.to_vec();
        all.push("--json");
        let out = self.usage(&all);
        let stdout = text(&out.stdout);
        assert_eq!(out.status.code(), Some(0), "{all:?}: {out:?}");
        serde_json::from_str(stdout.trim())
            .unwrap_or_else(|e| panic!("{all:?}: stdout is not one JSON object ({e}):\n{stdout}"))
    }
}

#[test]
fn loop_165_each_message_counts_toward_its_own_branch() {
    let f = Fixture::new();
    f.main_session(
        "s1",
        &[
            f.user("s1", "start"),
            f.call_on("s1", "msg_a1", "a", [1, 0, 0, 0]),
            f.call_on("s1", "msg_a2", "a", [1, 0, 0, 0]),
            f.call_on("s1", "msg_b1", "b", [10, 0, 0, 0]),
            f.call_on("s1", "msg_b2", "b", [10, 0, 0, 0]),
            f.call_on("s1", "msg_b3", "b", [10, 0, 0, 0]),
        ],
    );

    let v = f.usage_json(&["--branch", "b"]);
    assert_eq!(v["total"]["calls"], serde_json::json!(3), "{v}");
    assert_eq!(v["total"]["input"], serde_json::json!(30), "{v}");
}

#[test]
fn loop_166_select_by_session_ord_with_the_branches() {
    let f = Fixture::new();
    f.main_session(
        "s1",
        &[
            f.user("s1", "go"),
            f.call_on("s1", "msg_s1", "a", [1, 0, 0, 0]),
        ],
    );
    f.subagent(
        "s1",
        "r1",
        "sj-review",
        &[
            f.user("s1", "Review the diff."),
            f.call_on("s1", "msg_s1_review", "a", [10, 0, 0, 0]),
        ],
    );
    f.main_session(
        "s2",
        &[
            f.user("s2", "go"),
            f.call_on("s2", "msg_s2", "a", [100, 0, 0, 0]),
        ],
    );
    f.main_session(
        "s3",
        &[
            f.user("s3", "go"),
            f.call_on("s3", "msg_s3", "b", [1000, 0, 0, 0]),
        ],
    );

    let v = f.usage_json(&["--session", "s1"]);
    assert_eq!(v["total"]["calls"], serde_json::json!(2), "{v}");
    assert_eq!(
        v["total"]["input"],
        serde_json::json!(11),
        "s1 and its subagent only: {v}"
    );
    assert_eq!(v["sessions"], serde_json::json!(["s1"]), "{v}");

    let v = f.usage_json(&["--session", "s1", "--branch", "b"]);
    assert_eq!(v["total"]["calls"], serde_json::json!(3), "{v}");
    assert_eq!(
        v["total"]["input"],
        serde_json::json!(1011),
        "s1, its subagent and s3, not s2: {v}"
    );
    assert_eq!(v["sessions"], serde_json::json!(["s1", "s3"]), "{v}");
}

#[test]
fn loop_167_the_current_branch_by_default() {
    let f = Fixture::new();
    f.repo.git(&["checkout", "-q", "-b", "feat/y"]);
    f.main_session(
        "s1",
        &[
            f.user("s1", "go"),
            f.call_on("s1", "msg_y1", "feat/y", [1, 0, 0, 0]),
            f.call_on("s1", "msg_main", "main", [100, 0, 0, 0]),
            f.call_on("s1", "msg_y2", "feat/y", [10, 0, 0, 0]),
        ],
    );

    let v = f.usage_json(&[]);
    assert_eq!(v["branches"], serde_json::json!(["feat/y"]), "{v}");
    assert_eq!(v["total"]["calls"], serde_json::json!(2), "{v}");
    assert_eq!(
        v["total"]["input"],
        serde_json::json!(11),
        "only feat/y: {v}"
    );
}

#[test]
fn loop_168_count_from_a_time_with_since() {
    let f = Fixture::new();
    f.main_session(
        "s1",
        &[
            f.user("s1", "go"),
            f.call("s1", "msg_early", "a", "2026-12-01T10:00:00Z", [1, 0, 0, 0]),
            f.call("s1", "msg_late", "a", "2026-12-01T12:00:00Z", [10, 0, 0, 0]),
        ],
    );

    let v = f.usage_json(&["--branch", "a", "--since", "2026-12-01T11:00:00Z"]);
    assert_eq!(v["total"]["calls"], serde_json::json!(1), "{v}");
    assert_eq!(
        v["total"]["input"],
        serde_json::json!(10),
        "the later call: {v}"
    );
}

#[test]
fn loop_169_nothing_selected() {
    let f = Fixture::new();
    f.main_session(
        "s1",
        &[
            f.user("s1", "go"),
            f.call_on("s1", "msg_a", "a", [1, 0, 0, 0]),
        ],
    );

    let out = f.usage(&["--branch", "empty"]);
    let stdout = text(&out.stdout);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(
        stdout.contains("no usage recorded for the selected work"),
        "stdout:\n{stdout}"
    );
}

#[test]
fn loop_231_an_unknown_session_is_an_error() {
    let f = Fixture::new();
    f.main_session(
        "s1",
        &[
            f.user("s1", "go"),
            f.call_on("s1", "msg_a", "a", [1, 0, 0, 0]),
        ],
    );
    let unknown = |id: &str| {
        format!(
            "error   no Claude Code session {id} in this repository's transcripts; check --session"
        )
    };
    let assert_refused = |args: &[&str], ids: &[&str]| {
        let out = f.usage(args);
        assert_eq!(out.status.code(), Some(1), "{args:?}: {out:?}");
        assert_eq!(text(&out.stdout), "", "{args:?}: {out:?}");
        let stderr = text(&out.stderr);
        let mut lines: Vec<&str> = stderr.lines().collect();
        lines.sort_unstable();
        let expected: Vec<String> = ids.iter().map(|id| unknown(id)).collect();
        assert_eq!(lines, expected, "{args:?}: {out:?}");
    };

    for args in [
        &["--session", "ghost"][..],
        &["--session", "s1", "--session", "ghost"],
        &["--session", "ghost", "--branch", "a"],
    ] {
        assert_refused(args, &["ghost"]);
        assert_refused(&[args, &["--json"]].concat(), &["ghost"]);
    }
    assert_refused(
        &["--session", "ghost", "--session", "ghoul"],
        &["ghost", "ghoul"],
    );
}

#[test]
fn loop_232_a_known_session_with_no_call_since_the_given_time_is_not_an_error() {
    let f = Fixture::new();
    f.main_session(
        "s1",
        &[
            f.user("s1", "go"),
            f.call("s1", "msg_a", "a", "2026-12-01T10:00:00Z", [1, 0, 0, 0]),
        ],
    );
    let args = ["--session", "s1", "--since", "2026-12-01T11:00:00Z"];

    let out = f.usage(&args);
    let stdout = text(&out.stdout);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(
        stdout.contains("no usage recorded for the selected work"),
        "stdout:\n{stdout}"
    );

    let v = f.usage_json(&args);
    assert_eq!(v["total"]["calls"], serde_json::json!(0), "{v}");
}

impl Fixture {
    /// An assistant call in `session` on `branch` whose content is a Bash `tool_use` running
    /// `command`, with the four token counts.
    fn ran(&self, session: &str, id: &str, branch: &str, command: &str, t: [u64; 4]) -> String {
        let mut v: serde_json::Value =
            serde_json::from_str(&self.call_on(session, id, branch, t)).unwrap();
        v["message"]["content"] = serde_json::json!([{
            "type": "tool_use",
            "id": format!("toolu_{id}"),
            "name": "Bash",
            "input": {"command": command, "description": "run sj"}
        }]);
        v.to_string()
    }
}

#[test]
fn loop_163_a_change_maps_to_the_branches_that_worked_on_it() {
    let f = Fixture::new();
    f.main_session(
        "s1",
        &[
            f.user("s1", "go"),
            f.ran(
                "s1",
                "msg_x1",
                "claude/feat-x-1",
                "sj next feat-x",
                [1, 0, 0, 0],
            ),
        ],
    );
    f.main_session(
        "s2",
        &[
            f.user("s2", "go"),
            f.ran(
                "s2",
                "msg_x2",
                "claude/feat-x-2",
                "sj task done feat-x 1.1",
                [10, 0, 0, 0],
            ),
        ],
    );
    f.main_session(
        "s3",
        &[
            f.user("s3", "go"),
            f.ran(
                "s3",
                "msg_main",
                "main",
                "sj spec new feat-x",
                [100, 0, 0, 0],
            ),
        ],
    );

    let v = f.usage_json(&["feat-x"]);
    assert_eq!(v["change"], serde_json::json!("feat-x"), "{v}");
    assert_eq!(
        v["branches"],
        serde_json::json!(["claude/feat-x-1", "claude/feat-x-2"]),
        "{v}"
    );
    assert_eq!(v["total"]["calls"], serde_json::json!(2), "{v}");
    assert_eq!(
        v["total"]["input"],
        serde_json::json!(11),
        "claude/feat-x-1 and claude/feat-x-2, not main: {v}"
    );

    let out = f.usage(&["feat-x"]);
    let stdout = text(&out.stdout);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    let header = stdout.lines().next().unwrap_or_default();
    assert!(header.starts_with("usage"), "stdout:\n{stdout}");
    assert!(
        header.contains("claude/feat-x-1") && header.contains("claude/feat-x-2"),
        "the header names both branches:\n{stdout}"
    );
}

#[test]
fn loop_164_an_unknown_change_is_an_error() {
    let f = Fixture::new();
    f.main_session(
        "s1",
        &[
            f.user("s1", "go"),
            f.ran(
                "s1",
                "msg_x1",
                "claude/feat-x-1",
                "sj next feat-x",
                [1, 0, 0, 0],
            ),
        ],
    );

    let out = f.usage(&["nope"]);
    let stderr = text(&out.stderr);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert!(
        stderr.contains("error   no Claude Code session ran sj for change nope; pass --branch"),
        "stderr:\n{stderr}"
    );
}

impl Fixture {
    /// A user line in `session` on `branch` with `text`.
    fn user_on(&self, session: &str, branch: &str, text: &str) -> String {
        let mut v: serde_json::Value = serde_json::from_str(&self.user(session, text)).unwrap();
        v["gitBranch"] = serde_json::json!(branch);
        v.to_string()
    }
}

#[test]
fn loop_173_only_sj_commands_not_sj_usage_tie_a_branch_to_a_change() {
    let f = Fixture::new();
    f.main_session(
        "s1",
        &[
            f.user_on("s1", "claude/other", "go"),
            f.ran(
                "s1",
                "msg_usage",
                "claude/other",
                "sj usage feat-x",
                [100, 0, 0, 0],
            ),
            f.ran(
                "s1",
                "msg_build",
                "claude/other",
                "cargo build --bin sj && echo feat-x",
                [1000, 0, 0, 0],
            ),
        ],
    );
    f.main_session(
        "s2",
        &[
            f.user_on("s2", "claude/feat-x-1", "go"),
            f.ran(
                "s2",
                "msg_next",
                "claude/feat-x-1",
                "cd app && sj next feat-x",
                [1, 0, 0, 0],
            ),
            f.call_on("s2", "msg_more", "claude/feat-x-1", [10, 0, 0, 0]),
        ],
    );

    let v = f.usage_json(&["feat-x"]);
    assert_eq!(v["branches"], serde_json::json!(["claude/feat-x-1"]), "{v}");
    assert_eq!(v["total"]["calls"], serde_json::json!(2), "{v}");
    assert_eq!(
        v["total"]["input"],
        serde_json::json!(11),
        "claude/feat-x-1 only, none on claude/other: {v}"
    );
}

#[test]
fn loop_174_a_subagents_brief_ties_its_branch_to_the_change() {
    let f = Fixture::new();
    f.main_session(
        "s1",
        &[
            f.user_on("s1", "claude/wt-7", "go"),
            f.call_on("s1", "msg_main", "claude/wt-7", [1, 0, 0, 0]),
        ],
    );
    f.subagent_described(
        "s1",
        "a1",
        "sj-implement",
        "Implement task 1.1",
        &[
            f.user_on(
                "s1",
                "claude/wt-7",
                "You are implementing one task of a specjutsu change: feat-x, task 1.1.",
            ),
            f.call_on("s1", "msg_impl", "claude/wt-7", [10, 0, 0, 0]),
        ],
    );
    f.main_session(
        "s2",
        &[
            f.user_on("s2", "claude/unrelated", "go"),
            f.call_on("s2", "msg_other", "claude/unrelated", [100, 0, 0, 0]),
        ],
    );

    let v = f.usage_json(&["feat-x"]);
    assert_eq!(v["branches"], serde_json::json!(["claude/wt-7"]), "{v}");
    assert_eq!(v["total"]["calls"], serde_json::json!(2), "{v}");
    assert_eq!(
        v["total"]["input"],
        serde_json::json!(11),
        "the subagent's and its session's messages on claude/wt-7: {v}"
    );
}
