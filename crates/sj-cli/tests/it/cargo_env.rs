//! CONF-110 (specjutsu/changes/cargo-suite-env): the `cargo` suites' `env`.

use crate::base_read_errors::text;
use crate::shared_support::trace;
use crate::support::Repo;

/// A `specjutsu.toml` with a package for each of `packages`, which has one `cargo` suite for each
/// of its values, setting `GREETING` to it.
fn config(packages: &[(&str, &[&str])]) -> String {
    let mut config = String::from("schema = 1\nspec_root = \"openspec\"\n");
    for (path, greetings) in packages {
        config.push_str(&format!(
            "\n[[package]]\npath = \"{path}\"\nsources = [\"src/**\"]\n"
        ));
        for greeting in *greetings {
            config.push_str(&format!(
                "\n[[package.suite]]\nrunner = \"cargo\"\ntests = [\"tests/**/*.rs\"]\n\
                 env = {{ GREETING = \"{greeting}\" }}\n"
            ));
        }
    }
    config
}

#[test]
fn conf_110_two_cargo_suites_that_disagree_are_refused() {
    let repo = Repo::with_lib("");

    // Both say `hi`: the file is accepted.
    repo.write(
        "specjutsu.toml",
        &config(&[("crates/x", &["hi"]), ("crates/y", &["hi"])]),
    );
    let out = trace(&repo);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out));

    // `hi` and `yo`, in two packages and then in one.
    let cases: [(&[(&str, &[&str])], &[&str]); 2] = [
        (
            &[("crates/x", &["hi"]), ("crates/y", &["yo"])],
            &["specjutsu.toml", "GREETING", "crates/x", "crates/y"],
        ),
        (
            &[("crates/x", &["hi", "yo"])],
            &["specjutsu.toml", "GREETING", "crates/x"],
        ),
    ];
    for (packages, named) in cases {
        repo.write("specjutsu.toml", &config(packages));
        let out = trace(&repo);
        let all = text(&out);
        assert_eq!(out.status.code(), Some(2), "{all}");
        let stderr = String::from_utf8_lossy(&out.stderr);
        for needle in named {
            assert!(stderr.contains(needle), "no `{needle}` on stderr:\n{all}");
        }
    }
}
