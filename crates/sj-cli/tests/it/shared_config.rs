//! CONF-101, CONF-102 and CONF-104 (specjutsu/changes/shared-specs-read): the `[shared]` table and
//! its errors.

use std::process::Output;

use crate::base_read_errors::text;
use crate::shared_support::{config, mount, trace, AUTH_SPEC};
use crate::support::Repo;

const SHARED_AUTH: (&str, &str) = ("specjutsu/specs/auth/spec.md", AUTH_SPEC);

/// Exit 2, with every one of `needles` on stderr.
fn assert_refused(out: &Output, needles: &[&str]) {
    let all = text(out);
    assert_eq!(out.status.code(), Some(2), "{all}");
    let stderr = String::from_utf8_lossy(&out.stderr);
    for needle in needles {
        assert!(stderr.contains(needle), "no `{needle}` on stderr:\n{all}");
    }
}

#[test]
fn conf_101_a_shared_table_without_a_key_is_refused() {
    let repo = Repo::with_lib("");
    mount(&repo, "contract", &[SHARED_AUTH]);

    repo.write("specjutsu.toml", &config("path = \"contract\"\n"));
    repo.commit("main: a shared table without capabilities");
    assert_refused(&trace(&repo), &["`capabilities`"]);

    repo.write("specjutsu.toml", &config("capabilities = [\"auth\"]\n"));
    repo.commit("main: a shared table without a path");
    assert_refused(&trace(&repo), &["`path`"]);
}

#[test]
fn conf_102_a_capability_the_shared_specs_lack_is_refused() {
    let repo = Repo::with_lib("");
    mount(&repo, "contract", &[SHARED_AUTH]);
    repo.write(
        "specjutsu.toml",
        &config("path = \"contract\"\ncapabilities = [\"atuh\"]\n"),
    );
    repo.commit("main: a misspelled capability");

    assert_refused(&trace(&repo), &["atuh", "contract"]);

    // The capability the shared specs do have is no error.
    repo.write(
        "specjutsu.toml",
        &config("path = \"contract\"\ncapabilities = [\"auth\"]\n"),
    );
    let out = trace(&repo);
    assert_ne!(out.status.code(), Some(2), "{}", text(&out));
}

#[test]
fn conf_104_a_plain_folder_is_not_a_shared_submodule() {
    let repo = Repo::with_lib("");
    repo.write("contract/specjutsu/specs/auth/spec.md", AUTH_SPEC);
    repo.write(
        "specjutsu.toml",
        &config("path = \"contract\"\ncapabilities = [\"auth\"]\n"),
    );
    repo.commit("main: contract is a committed folder");

    assert_refused(&trace(&repo), &["contract", "is not a git submodule"]);
}
