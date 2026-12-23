//! DIST-010..019 and DIST-024 from specjutsu/changes/public-repo-census: `scripts/census/count.sh`
//! counts the public repositories that use specjutsu and refuses a doubtful count, run against
//! the stub `gh` in `tests/fixtures/census/bin`. The scripts are shell and run on Linux and macOS only.
//! `/bin/bash` is bash 3.2 on macOS, the oldest they must run on.

#![cfg(unix)]

use serde_json::{json, Value};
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
    let out = github.count(&[], &[OURS]);
    assert_prints(&out, &["total=150 own=1 external=149"]);
}

#[test]
fn dist_024_a_private_repository_is_neither_counted_nor_named() {
    let mut github = GitHub::new();
    github.public("nabour-labs/specjutsu", "specjutsu.toml", CONFIG);
    github.public("acme/web", "specjutsu.toml", CONFIG);
    github.private("acme/secret", "specjutsu.toml", CONFIG);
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
