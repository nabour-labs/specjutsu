//! DIST-010..013 and DIST-024 from specjutsu/changes/public-repo-census: `scripts/census/count.sh`
//! counts the public repositories that use specjutsu, run against the stub `gh` in
//! `tests/fixtures/census/bin`. The scripts are shell and run on Linux and macOS only.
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

    /// Run `count.sh` with the stub `gh` first on PATH. Of the variables that name our own
    /// owners, only those in `env` are set.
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
            .envs(env.iter().copied())
            .stdin(Stdio::null())
            .output()
            .unwrap()
    }
}

fn stdout(out: &Output) -> String {
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn both(out: &Output) -> String {
    format!("{}{}", stdout(out), String::from_utf8_lossy(&out.stderr))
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
