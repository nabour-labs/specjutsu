//! DIST-010..024 from specjutsu/changes/public-repo-census. `scripts/census/count.sh`
//! counts the public repositories that use specjutsu and refuses a doubtful count, run against
//! the stub `gh` in `tests/fixtures/census/bin`. `scripts/census/publish.sh` keeps one row per day
//! on the `sj-census` branch, run against a local bare repository as `origin`.
//! `.github/workflows/census.yml` runs both daily: it is read, and its steps are run against the
//! stubs in `tests/fixtures/census/workflow`. The scripts are shell and run on Linux and macOS
//! only. `/bin/bash` is bash 3.2 on macOS, the oldest they must run on.

#![cfg(unix)]

use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

/// What a specjutsu config holds, as far as the census cares.
const CONFIG: &str = "schema = 1\nspec_root = \"specjutsu\"\n";

/// The repository the census runs in, as GitHub Actions names it.
const OURS: (&str, &str) = ("GITHUB_REPOSITORY", "nabour-labs/specjutsu");

/// The search results and repository files the stub `gh` answers from.
struct GitHub {
    dir: tempfile::TempDir,
    results: Vec<Value>,
}

impl GitHub {
    fn new() -> Self {
        GitHub {
            dir: tempfile::tempdir().unwrap(),
            results: Vec::new(),
        }
    }

    /// The search finds `path` in the public repository `repo`, and the file holds `content`.
    fn public(&mut self, repo: &str, path: &str, content: &str) {
        self.add(repo, path, content, false);
    }

    /// The same in a private repository.
    fn private(&mut self, repo: &str, path: &str, content: &str) {
        self.add(repo, path, content, true);
    }

    fn add(&mut self, repo: &str, path: &str, content: &str, private: bool) {
        let file = self.dir.path().join("files").join(repo).join(path);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, content).unwrap();
        let name = Path::new(path).file_name().unwrap().to_str().unwrap();
        let owner = repo.split('/').next().unwrap();
        self.results.push(json!({
            "name": name,
            "path": path,
            "repository": {
                "full_name": repo,
                "private": private,
                "fork": false,
                "owner": { "login": owner },
            },
        }));
    }

    /// Write one of the files that make the stub `gh` misbehave.
    fn stub(&self, name: &str, content: &str) {
        let file = self.dir.path().join(name);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, content).unwrap();
    }

    /// The search still finds `path` in `repo`, but the file is no longer there.
    fn delete(&self, repo: &str, path: &str) {
        std::fs::remove_file(self.dir.path().join("files").join(repo).join(path)).unwrap();
    }

    /// Whether `count.sh` has called `gh`.
    fn called(&self) -> bool {
        self.dir.path().join("calls").exists()
    }

    /// Run `count.sh` with the stub `gh` first on PATH. Of the variables that name our own
    /// owners, hold the token or say this is GitHub Actions, only those in `env` are set.
    fn count(&self, args: &[&str], env: &[(&str, &str)]) -> Output {
        std::fs::write(
            self.dir.path().join("search.json"),
            serde_json::to_string(&self.results).unwrap(),
        )
        .unwrap();
        let crate_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let path = format!(
            "{}:{}",
            crate_dir.join("tests/fixtures/census/bin").display(),
            std::env::var("PATH").unwrap()
        );
        Command::new("/bin/bash")
            .arg(crate_dir.join("../../scripts/census/count.sh"))
            .args(args)
            .env("PATH", path)
            .env("CENSUS_STUB_DIR", self.dir.path())
            .env_remove("GITHUB_REPOSITORY")
            .env_remove("CENSUS_OWN_OWNERS")
            .env_remove("GITHUB_ACTIONS")
            .env_remove("GH_TOKEN")
            .envs(env.iter().copied())
            .stdin(Stdio::null())
            .output()
            .unwrap()
    }
}

fn stdout(out: &Output) -> String {
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn stderr(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

fn both(out: &Output) -> String {
    format!("{}{}", stdout(out), stderr(out))
}

/// `count.sh` exited 1, gave `reason` on stderr and printed no count.
fn assert_refuses(out: &Output, reason: &str) {
    assert_eq!(out.status.code(), Some(1), "{}", both(out));
    assert!(
        stderr(out).contains(reason),
        "no `{reason}` on stderr:\n{}",
        both(out)
    );
    assert!(!stdout(out).contains("total="), "{}", both(out));
}

/// The search finds our own config and `acme/web`'s.
fn ours_and_acme() -> GitHub {
    let mut github = GitHub::new();
    github.public("nabour-labs/specjutsu", "specjutsu.toml", CONFIG);
    github.public("acme/web", "specjutsu.toml", CONFIG);
    github
}

/// `count.sh` exited 0 and printed each of `lines` as a whole line.
fn assert_prints(out: &Output, lines: &[&str]) {
    assert_eq!(out.status.code(), Some(0), "{}", both(out));
    for line in lines {
        assert!(
            stdout(out).lines().any(|l| l == *line),
            "no line `{line}` in:\n{}",
            both(out)
        );
    }
}

#[test]
fn dist_010_each_repository_is_counted_once_and_split_by_owner() {
    let mut github = GitHub::new();
    github.public("acme/web", "specjutsu.toml", CONFIG);
    github.public("acme/web", "apps/api/specjutsu.toml", CONFIG);
    github.public("nabour-labs/specjutsu", "specjutsu.toml", CONFIG);
    github.public("jdoe/tool", "specjutsu.toml", CONFIG);
    // No token is given, so the harness must clear `GITHUB_ACTIONS` and `GH_TOKEN`: with CI's
    // `GITHUB_ACTIONS=true` and no token, `count.sh` stops before it counts (DIST-019).
    let out = github.count(&[], &[OURS, ("CENSUS_OWN_OWNERS", "JDoe")]);
    assert_prints(&out, &["total=3 own=2 external=1"]);
}

#[test]
fn dist_011_a_file_that_isnt_a_specjutsu_config_is_not_counted() {
    let mut github = GitHub::new();
    github.public("nabour-labs/specjutsu", "specjutsu.toml", CONFIG);
    github.public("acme/web", "specjutsu.toml", "name = \"something else\"\n");
    github.public("beta/app", "specjutsu.toml.example", CONFIG);
    github.public("gamma/cli", "specjutsu.toml", "schema=1\n");
    // Run without CI's token check (DIST-019): the harness clears `GITHUB_ACTIONS` and
    // `GH_TOKEN`, so which files are counted doesn't depend on where the test runs.
    let out = github.count(&[], &[OURS]);
    assert_prints(&out, &["total=2 own=1 external=1"]);
}

#[test]
fn dist_012_repository_names_are_printed_only_with_list() {
    let mut github = GitHub::new();
    github.public("nabour-labs/specjutsu", "specjutsu.toml", CONFIG);
    github.public("acme/web", "specjutsu.toml", CONFIG);

    let out = github.count(&[], &[]);
    assert_prints(&out, &["total=2 own=1 external=1"]);
    assert!(!both(&out).contains("acme/web"), "{}", both(&out));

    let out = github.count(&["--list"], &[]);
    assert_prints(
        &out,
        &[
            "total=2 own=1 external=1",
            "own nabour-labs/specjutsu",
            "external acme/web",
        ],
    );
}

#[test]
fn dist_012_a_network_failure_names_no_repository() {
    let github = ours_and_acme();
    github.stub("errors/repos/acme/web/contents/specjutsu.toml", "network");
    let out = github.count(&[], &[OURS]);
    assert_eq!(out.status.code(), Some(1), "{}", both(&out));
    assert!(!stdout(&out).contains("total="), "{}", both(&out));
    assert!(!both(&out).contains("acme/web"), "{}", both(&out));
}

#[test]
fn dist_013_results_past_the_first_page_are_counted() {
    let mut github = GitHub::new();
    // 150 public repositories; ours is the 121st, so on the second page of 100.
    for i in 0..150 {
        let repo = if i == 120 {
            OURS.1.to_string()
        } else {
            format!("org-{i:03}/app")
        };
        github.public(&repo, "specjutsu.toml", CONFIG);
    }
    // Paging needs no token from the stub `gh`. The harness clears `GITHUB_ACTIONS` and
    // `GH_TOKEN`, or CI's token check (DIST-019) would stop `count.sh` before the first page.
    let out = github.count(&[], &[OURS]);
    assert_prints(&out, &["total=150 own=1 external=149"]);
}

#[test]
fn dist_024_a_private_repository_is_neither_counted_nor_named() {
    let mut github = GitHub::new();
    github.public("nabour-labs/specjutsu", "specjutsu.toml", CONFIG);
    github.public("acme/web", "specjutsu.toml", CONFIG);
    github.private("acme/secret", "specjutsu.toml", CONFIG);
    // The harness clears `GITHUB_ACTIONS` and `GH_TOKEN`: CI's token check (DIST-019) would
    // otherwise refuse the run, and nothing would show that the private name is left out.
    let out = github.count(&["--list"], &[OURS]);
    assert_prints(&out, &["total=2 own=1 external=1"]);
    assert!(!both(&out).contains("acme/secret"), "{}", both(&out));
}

#[test]
fn dist_014_an_incomplete_search_is_refused() {
    let github = ours_and_acme();
    github.stub("incomplete", "1");
    let out = github.count(&[], &[OURS]);
    assert_refuses(&out, "search returned incomplete results");

    // The same when only a later page of the answer says so.
    let mut github = ours_and_acme();
    for i in 0..100 {
        github.public(&format!("org-{i:03}/app"), "specjutsu.toml", CONFIG);
    }
    github.stub("incomplete", "2");
    let out = github.count(&[], &[OURS]);
    assert_refuses(&out, "search returned incomplete results");
}

#[test]
fn dist_015_a_failed_request_is_refused() {
    // The search request fails, then a later read: our own file is read before `acme/web`'s.
    for endpoint in ["search/code", "repos/acme/web/contents/specjutsu.toml"] {
        let github = ours_and_acme();
        github.stub(&format!("errors/{endpoint}"), "403");
        for args in [&[][..], &["--list"]] {
            let out = github.count(args, &[OURS]);
            assert_refuses(&out, "HTTP 403");
            assert!(!both(&out).contains("acme/web"), "{}", both(&out));
        }
    }
}

#[test]
fn dist_016_more_results_than_search_can_return_are_refused() {
    let github = ours_and_acme();
    github.stub("total_count", "1001");
    let out = github.count(&[], &[OURS]);
    assert_refuses(&out, "more than 1000 results");
}

#[test]
fn dist_017_a_search_that_misses_our_own_config_is_refused() {
    let mut github = GitHub::new();
    github.public("acme/web", "specjutsu.toml", CONFIG);
    let out = github.count(&[], &[OURS]);
    assert_refuses(&out, "search did not find nabour-labs/specjutsu");
}

#[test]
fn dist_018_a_stale_search_result_is_skipped() {
    let mut github = GitHub::new();
    github.public("nabour-labs/specjutsu", "specjutsu.toml", CONFIG);
    github.public("gone/repo", "specjutsu.toml", CONFIG);
    github.public("acme/web", "specjutsu.toml", CONFIG);
    github.delete("gone/repo", "specjutsu.toml");
    for args in [&[][..], &["--list"]] {
        let out = github.count(args, &[OURS]);
        assert_prints(&out, &["total=2 own=1 external=1"]);
        assert!(!both(&out).contains("gone/repo"), "{}", both(&out));
    }
}

#[test]
fn dist_019_a_missing_token_is_named() {
    let github = ours_and_acme();
    let out = github.count(&[], &[OURS, ("GITHUB_ACTIONS", "true"), ("GH_TOKEN", "")]);
    assert_refuses(&out, "set the CENSUS_TOKEN secret");
    assert!(!github.called(), "count.sh called gh:\n{}", both(&out));
}

/// Keep the machine's git config, hooks and identity from `command`, as on a bare runner.
fn isolate<'a>(command: &'a mut Command, home: &Path) -> &'a mut Command {
    for name in [
        "GIT_DIR",
        "GIT_WORK_TREE",
        "GIT_INDEX_FILE",
        "GIT_AUTHOR_NAME",
        "GIT_AUTHOR_EMAIL",
        "GIT_COMMITTER_NAME",
        "GIT_COMMITTER_EMAIL",
        "EMAIL",
        "CENSUS_DATE",
    ] {
        command.env_remove(name);
    }
    command
        .env("HOME", home)
        .env("XDG_CONFIG_HOME", home)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        // Never guess an identity from the machine: a commit needs one that is given.
        .env("GIT_CONFIG_COUNT", "1")
        .env("GIT_CONFIG_KEY_0", "user.useConfigOnly")
        .env("GIT_CONFIG_VALUE_0", "true")
        .stdin(Stdio::null())
}

/// A bare `origin` whose `main` holds one commit, and no `sj-census` branch.
struct Remote {
    dir: tempfile::TempDir,
}

impl Remote {
    fn new() -> Self {
        let remote = Remote {
            dir: tempfile::tempdir().unwrap(),
        };
        let root = remote.dir.path();
        remote.git(root, &["init", "-q", "--bare", "-b", "main", "origin.git"]);
        remote.git(root, &["clone", "-q", "origin.git", "seed"]);
        let seed = root.join("seed");
        std::fs::write(seed.join("README.md"), "# specjutsu\n").unwrap();
        remote.git(&seed, &["add", "."]);
        remote.git(
            &seed,
            &[
                "-c",
                "user.name=t",
                "-c",
                "user.email=t@example.com",
                "commit",
                "-qm",
                "init",
            ],
        );
        remote.git(&seed, &["push", "-q", "origin", "HEAD:main"]);
        remote
    }

    fn git(&self, dir: &Path, args: &[&str]) -> String {
        let mut git = Command::new("git");
        git.arg("-C").arg(dir).args(args);
        let out = isolate(&mut git, self.dir.path()).output().unwrap();
        assert!(out.status.success(), "git {args:?}: {}", both(&out));
        stdout(&out)
    }

    /// Run git in `origin` itself.
    fn origin(&self, args: &[&str]) -> String {
        self.git(&self.dir.path().join("origin.git"), args)
    }

    /// A fresh clone of `main` only, as the daily workflow checks it out.
    fn checkout(&self, name: &str) -> PathBuf {
        let root = self.dir.path();
        self.git(
            root,
            &["clone", "-q", "--single-branch", "origin.git", name],
        );
        root.join(name)
    }

    /// `publish.sh <total> <own> <external>`, to run from the root of the clone `work`.
    fn publish_sh(&self, work: &Path, counts: [&str; 3]) -> Command {
        let script =
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../scripts/census/publish.sh");
        let mut command = Command::new("/bin/bash");
        command.arg(script).args(counts).current_dir(work);
        isolate(&mut command, self.dir.path());
        command
    }

    /// `publish.sh <total> <own> <external>` on `date` succeeds.
    fn publish(&self, work: &Path, date: &str, counts: [&str; 3]) {
        let out = self
            .publish_sh(work, counts)
            .env("CENSUS_DATE", date)
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(0), "{}", both(&out));
    }

    fn census(&self) -> String {
        self.origin(&["show", "sj-census:census.csv"])
    }

    fn commits(&self) -> String {
        self.origin(&["rev-list", "--count", "sj-census"])
            .trim()
            .to_string()
    }
}

#[test]
fn dist_020_the_first_run_creates_the_branch() {
    let remote = Remote::new();
    let work = remote.checkout("work");
    let main = remote.origin(&["rev-parse", "main"]);

    remote.publish(&work, "2026-12-23", ["3", "2", "1"]);

    assert_eq!(remote.commits(), "1");
    assert_eq!(
        remote.origin(&["ls-tree", "-r", "--name-only", "sj-census"]),
        "census.csv\n"
    );
    assert_eq!(
        remote.census(),
        "date,total,own,external\n2026-12-23,3,2,1\n"
    );
    assert_eq!(remote.origin(&["rev-parse", "main"]), main);
    assert_eq!(remote.git(&work, &["rev-parse", "HEAD"]), main);
    assert_eq!(
        remote.git(&work, &["status", "--porcelain"]),
        "",
        "work tree was touched"
    );
}

#[test]
fn dist_020_without_census_date_the_row_has_todays_utc_date() {
    let remote = Remote::new();
    let work = remote.checkout("work");
    let utc = |format: &str| {
        let out = Command::new("date").args(["-u", format]).output().unwrap();
        stdout(&out).trim().to_string()
    };
    // A time zone whose date differs from the UTC date now: UTC+14 or UTC-12.
    let zone = if utc("+%H").parse::<u32>().unwrap() >= 10 {
        "XXX-14"
    } else {
        "XXX+12"
    };

    let before = utc("+%F");
    let out = remote
        .publish_sh(&work, ["3", "2", "1"])
        .env("TZ", zone)
        .output()
        .unwrap();
    let after = utc("+%F");

    assert_eq!(out.status.code(), Some(0), "{}", both(&out));
    let census = remote.census();
    assert!(
        [before, after]
            .iter()
            .any(|day| census == format!("date,total,own,external\n{day},3,2,1\n")),
        "not dated today in UTC:\n{census}"
    );
}

#[test]
fn dist_021_a_later_day_adds_a_row() {
    let remote = Remote::new();
    remote.publish(&remote.checkout("day-1"), "2026-12-23", ["3", "2", "1"]);

    remote.publish(&remote.checkout("day-2"), "2026-12-24", ["4", "2", "2"]);

    assert_eq!(
        remote.census(),
        "date,total,own,external\n2026-12-23,3,2,1\n2026-12-24,4,2,2\n"
    );
}

#[test]
fn dist_022_a_second_run_on_the_same_day_replaces_the_row() {
    let remote = Remote::new();
    let work = remote.checkout("work");
    // An earlier day's row, which replacing a later day's row must keep.
    remote.publish(&work, "2026-12-22", ["2", "2", "0"]);
    remote.publish(&work, "2026-12-23", ["3", "2", "1"]);
    let tip = remote.origin(&["rev-parse", "sj-census"]);

    remote.publish(&work, "2026-12-23", ["3", "2", "1"]);
    assert_eq!(
        remote.origin(&["rev-parse", "sj-census"]),
        tip,
        "the repeat added a commit"
    );

    remote.publish(&work, "2026-12-23", ["4", "2", "2"]);
    assert_eq!(
        remote.census(),
        "date,total,own,external\n2026-12-22,2,2,0\n2026-12-23,4,2,2\n"
    );
}

/// The block YAML that workflows are written in, read as JSON: mappings, lists, `|` and `>`
/// blocks, and one-line scalars, all kept as strings.
struct Yaml {
    lines: Vec<String>,
    at: usize,
}

impl Yaml {
    /// The indent and text of the next line that holds something.
    fn peek(&mut self) -> Option<(usize, String)> {
        while let Some(line) = self.lines.get(self.at) {
            let text = line.trim_start();
            if !text.is_empty() && !text.starts_with('#') {
                return Some((line.len() - text.len(), text.trim_end().to_string()));
            }
            self.at += 1;
        }
        None
    }

    /// The list or mapping whose lines start at `indent`.
    fn node(&mut self, indent: usize) -> Value {
        if self.peek().is_some_and(|(_, text)| text.starts_with("- ")) {
            self.list(indent)
        } else {
            self.map(indent)
        }
    }

    fn list(&mut self, indent: usize) -> Value {
        let mut items = Vec::new();
        while let Some((at, text)) = self.peek() {
            if at != indent || !text.starts_with("- ") {
                break;
            }
            let item = text[2..].trim_start();
            if item.ends_with(':') || item.contains(": ") {
                // A mapping that starts on the dash's line: read it with the dash blanked.
                let inner = indent + text.len() - item.len();
                self.lines[self.at] = format!("{}{item}", " ".repeat(inner));
                items.push(self.map(inner));
            } else {
                items.push(Value::String(scalar(item)));
                self.at += 1;
            }
        }
        Value::Array(items)
    }

    fn map(&mut self, indent: usize) -> Value {
        let mut map = serde_json::Map::new();
        while let Some((at, text)) = self.peek() {
            if at != indent || text.starts_with("- ") {
                break;
            }
            let (key, rest) = text
                .split_once(": ")
                .or_else(|| text.strip_suffix(':').map(|key| (key, "")))
                .unwrap_or_else(|| panic!("line {} isn't `key: value`: {text}", self.at + 1));
            let rest = rest.trim();
            self.at += 1;
            let value = if rest.starts_with('|') || rest.starts_with('>') {
                self.block(indent, rest.starts_with('>'))
            } else if rest.is_empty() || rest.starts_with('#') {
                match self.peek() {
                    Some((at, next)) if at > indent || (at == indent && next.starts_with("- ")) => {
                        self.node(at)
                    }
                    _ => Value::Null,
                }
            } else {
                Value::String(scalar(rest))
            };
            map.insert(scalar(key), value);
        }
        Value::Object(map)
    }

    /// The lines of a `|` block, or a `>` block, under a key at `indent`.
    fn block(&mut self, indent: usize, folded: bool) -> Value {
        let mut text = Vec::new();
        let mut margin = None;
        while let Some(line) = self.lines.get(self.at) {
            if !line.trim().is_empty() {
                let at = line.len() - line.trim_start().len();
                if at <= indent {
                    break;
                }
                margin.get_or_insert(at);
            }
            text.push(line.get(margin.unwrap_or(0)..).unwrap_or("").to_string());
            self.at += 1;
        }
        Value::String(text.join(if folded { " " } else { "\n" }))
    }
}

/// A one-line scalar without its quotes or trailing comment.
fn scalar(text: &str) -> String {
    for quote in ['"', '\''] {
        if let Some(rest) = text.strip_prefix(quote) {
            return rest.split(quote).next().unwrap().to_string();
        }
    }
    text.split(" #").next().unwrap().trim_end().to_string()
}

/// `.github/workflows/census.yml`, read.
fn census_workflow() -> Value {
    let file = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../.github/workflows/census.yml");
    let text = std::fs::read_to_string(&file)
        .unwrap_or_else(|e| panic!("can't read {}: {e}", file.display()));
    let lines = text.lines().map(String::from).collect();
    Yaml { lines, at: 0 }.node(0)
}

fn only_job(workflow: &Value) -> &Value {
    let jobs = workflow["jobs"]
        .as_object()
        .expect("census.yml has no jobs");
    assert_eq!(jobs.len(), 1, "these tests run a workflow of one job");
    jobs.values().next().unwrap()
}

/// What the job sets for `key`, or else the workflow.
fn setting<'a>(workflow: &'a Value, key: &str) -> &'a Value {
    match &only_job(workflow)[key] {
        Value::Null => &workflow[key],
        value => value,
    }
}

/// `text` with each `${{ }}` replaced. The secret `NAME` is `value-of-NAME`.
fn expand(text: &str, known: &BTreeMap<String, String>) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some((before, after)) = rest.split_once("${{") {
        let (name, after) = after.split_once("}}").expect("unclosed ${{");
        let name = name.trim();
        out.push_str(before);
        if let Some(secret) = name.strip_prefix("secrets.") {
            out.push_str(&format!("value-of-{secret}"));
        } else if let Some(value) = known.get(name) {
            out.push_str(value);
        } else {
            // An output that no step has set is empty.
            assert!(name.starts_with("steps."), "can't evaluate `{name}`");
        }
        rest = after;
    }
    out + rest
}

/// Run the workflow's job as a GitHub runner would, with stubs for the census scripts once it
/// has checked out the repository. The stub `count.sh` prints `total=3 own=2 external=1`, or
/// exits `count_exit` if that isn't 0. Returns one line for each call of a stub, in order.
fn run_workflow(workflow: &Value, count_exit: &str) -> Vec<String> {
    let dir = tempfile::tempdir().unwrap();
    let file = |name: &str| dir.path().join(name);
    let job = only_job(workflow);
    let mut known = BTreeMap::from([
        ("github.repository".to_string(), OURS.1.to_string()),
        (
            "github.token".to_string(),
            "value-of-github.token".to_string(),
        ),
    ]);
    let mut exported = Vec::new();
    let mut failed = false;
    for step in job["steps"].as_array().expect("the job has no steps") {
        let condition = step["if"].as_str().unwrap_or("");
        let after_failure = ["always()", "failure()", "!cancelled()"]
            .iter()
            .any(|check| condition.contains(check));
        if (failed && !after_failure) || (!failed && condition.contains("failure()")) {
            continue;
        }
        if let Some(action) = step["uses"].as_str() {
            if action.starts_with("actions/checkout@") {
                std::fs::create_dir(file("scripts")).unwrap();
                let stubs = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                    .join("tests/fixtures/census/workflow");
                std::os::unix::fs::symlink(stubs, file("scripts/census")).unwrap();
            }
            continue;
        }

        let mut env = Vec::new();
        for level in [&workflow["env"], &job["env"]] {
            env.extend(level.as_object().into_iter().flatten());
        }
        let mut env: Vec<(String, String)> = env
            .into_iter()
            .map(|(name, value)| (name.clone(), expand(value.as_str().unwrap_or(""), &known)))
            .collect();
        env.extend(exported.iter().cloned());
        for (name, value) in step["env"].as_object().into_iter().flatten() {
            env.push((name.clone(), expand(value.as_str().unwrap_or(""), &known)));
        }

        let shell = step["shell"]
            .as_str()
            .or_else(|| job["defaults"]["run"]["shell"].as_str())
            .or_else(|| workflow["defaults"]["run"]["shell"].as_str());
        let options: &[&str] = match shell {
            Some("bash") => &["--noprofile", "--norc", "-eo", "pipefail"],
            _ => &["-e"],
        };
        let run = step["run"]
            .as_str()
            .expect("a step with no `uses` or `run`");
        std::fs::write(file("step.sh"), expand(run, &known)).unwrap();
        for name in ["output", "env", "summary"] {
            std::fs::write(file(name), "").unwrap();
        }
        let out = Command::new("bash")
            .args(options)
            .arg(file("step.sh"))
            .current_dir(dir.path())
            .env_remove("BASH_ENV")
            .env_remove("GH_TOKEN")
            .env_remove("CENSUS_OWN_OWNERS")
            .env("GITHUB_ACTIONS", "true")
            .env("GITHUB_REPOSITORY", OURS.1)
            .env("GITHUB_OUTPUT", file("output"))
            .env("GITHUB_ENV", file("env"))
            .env("GITHUB_STEP_SUMMARY", file("summary"))
            .env("RUNNER_TEMP", dir.path())
            .env("CENSUS_STUB_LOG", file("log"))
            .env("CENSUS_STUB_EXIT", count_exit)
            .envs(env)
            .stdin(Stdio::null())
            .output()
            .unwrap();

        let written = |name: &str| {
            std::fs::read_to_string(file(name))
                .unwrap()
                .lines()
                .filter_map(|line| line.split_once('='))
                .map(|(key, value)| (key.to_string(), value.to_string()))
                .collect::<Vec<_>>()
        };
        exported.extend(written("env"));
        if let Some(id) = step["id"].as_str() {
            for (key, value) in written("output") {
                known.insert(format!("steps.{id}.outputs.{key}"), value);
            }
        }
        if !out.status.success() && step["continue-on-error"] != "true" {
            failed = true;
        }
    }
    let log = std::fs::read_to_string(file("log")).unwrap_or_default();
    log.lines().map(String::from).collect()
}

#[test]
fn dist_023_the_workflow_counts_daily_without_listing_names() {
    let workflow = census_workflow();
    let on = &workflow["on"];
    assert!(
        on["schedule"]
            .as_array()
            .is_some_and(|times| times.iter().any(|time| time["cron"] == "17 6 * * *")),
        "no cron `17 6 * * *`: {on}"
    );
    assert!(
        on.as_object()
            .is_some_and(|on| on.contains_key("workflow_dispatch")),
        "no workflow_dispatch: {on}"
    );
    assert_eq!(setting(&workflow, "permissions")["contents"], "write");

    let concurrency = setting(&workflow, "concurrency");
    assert!(
        concurrency["group"]
            .as_str()
            .is_some_and(|group| !group.is_empty()),
        "no concurrency group: {concurrency}"
    );
    let cancel = &concurrency["cancel-in-progress"];
    assert!(cancel.is_null() || cancel == "false", "{concurrency}");

    // `count.sh` gets no argument, so no `--list`, and a secret in each of its two variables.
    let calls = run_workflow(&workflow, "0");
    assert_eq!(calls.len(), 2, "{calls:?}");
    assert_eq!(
        calls[0],
        "count args=[] GH_TOKEN=value-of-CENSUS_TOKEN CENSUS_OWN_OWNERS=value-of-CENSUS_OWN_OWNERS"
    );
    assert_eq!(calls[1], "publish 3 2 1");
}

#[test]
fn dist_023_a_failed_count_is_not_published() {
    let calls = run_workflow(&census_workflow(), "1");
    assert_eq!(calls.len(), 1, "{calls:?}");
    assert!(calls[0].starts_with("count "), "{calls:?}");
}
