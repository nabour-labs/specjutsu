//! Fixtures for specjutsu/changes/shared-specs-read: a project that mounts a spec repository as a
//! real git submodule, the way `[shared]` expects it.

use std::process::Output;

use assert_cmd::Command;

use crate::support::Repo;

/// A main spec under `specs/auth/` with `AUTH-001`.
pub(crate) const AUTH_SPEC: &str =
    "## Requirements\n\n### Requirement: Auth\nThe system SHALL authenticate.\n\n\
     #### Scenario: AUTH-001 Expired\n- **WHEN** a token has expired\n- **THEN** it is refused\n";

/// A `specjutsu.toml` with the project's own specs in `openspec/`, one cargo package and `shared`
/// as its `[shared]` table.
pub(crate) fn config(shared: &str) -> String {
    format!(
        "schema = 1\nspec_root = \"openspec\"\n\n[[package]]\npath = \".\"\n\
         sources = [\"src/**\"]\n\n[[package.suite]]\nrunner = \"cargo\"\n\
         tests = [\"tests/**/*.rs\"]\n\n[shared]\n{shared}"
    )
}

/// Commits `files` in a new spec repository and adds it to `project` as a git submodule at `path`,
/// staged and left for the caller to commit. Returns the spec repository, which the submodule has
/// as its `origin`, so a test can commit to it and move the pin.
pub(crate) fn mount(project: &Repo, path: &str, files: &[(&str, &str)]) -> Repo {
    let specs = Repo {
        dir: tempfile::tempdir().unwrap(),
    };
    specs.git(&["init", "-q", "-b", "main"]);
    for (rel, content) in files {
        specs.write(rel, content);
    }
    specs.commit("specs");
    let url = specs.path().to_str().unwrap();
    project.git(&[
        "-c",
        "protocol.file.allow=always",
        "submodule",
        "add",
        "-q",
        url,
        path,
    ]);
    specs
}

/// Commits `files` in the spec repository and returns the commit's id. The project's submodule
/// doesn't have it until it is fetched.
pub(crate) fn publish(specs: &Repo, files: &[(&str, &str)]) -> String {
    for (rel, content) in files {
        specs.write(rel, content);
    }
    specs.commit("specs: next");
    specs.git(&["rev-parse", "HEAD"]).trim().to_string()
}

/// Publishes `files` in the spec repository and checks the commit out in the submodule at `path`,
/// left for the caller to commit as the new pin.
pub(crate) fn move_pin(project: &Repo, path: &str, specs: &Repo, files: &[(&str, &str)]) {
    let id = publish(specs, files);
    project.git(&["-C", path, "fetch", "-q", "origin"]);
    project.git(&["-C", path, "checkout", "-q", &id]);
}

/// `sj trace` on `project`.
pub(crate) fn trace(project: &Repo) -> Output {
    Command::cargo_bin("sj")
        .unwrap()
        .args(["trace", "--root"])
        .arg(project.path())
        .output()
        .unwrap()
}
