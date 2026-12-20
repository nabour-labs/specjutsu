//! CONF scenarios from specjutsu/changes/overlap-wider: the `[overlap]` table.

use sj_core::config::{self, Config};

fn load_text(text: &str) -> anyhow::Result<Config> {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join(config::FILE), text).unwrap();
    config::load(dir.path())
}

/// Loads a config whose `[overlap]` table holds `line`.
fn load_overlap(line: &str) -> anyhow::Result<Config> {
    load_text(&format!("schema = 1\n\n[overlap]\n{line}\n"))
}

// spec: CONF-087
#[test]
fn conf_087_the_shared_files_list_is_read_and_checked() {
    let listed = load_overlap("shared = [\"CHANGELOG.md\", \"docs/*.md\"]").unwrap();
    assert_eq!(listed.overlap.shared, ["CHANGELOG.md", "docs/*.md"]);

    let absent = load_text("schema = 1\n").unwrap();
    assert_eq!(absent.overlap.shared, Vec::<String>::new());

    for (line, named) in [
        (
            "shared = [\"docs/[x\"]",
            &["overlap.shared", "docs/[x"] as &[&str],
        ),
        ("shared = \"CHANGELOG.md\"", &["overlap.shared"]),
        ("append_only = []", &["overlap.append_only"]),
    ] {
        let err = match load_overlap(line) {
            Ok(_) => panic!("`{line}` loaded without an error"),
            Err(e) => format!("{e:#}"),
        };
        for name in named {
            assert!(
                err.contains(name),
                "the error for `{line}` does not name {name}: {err}"
            );
        }
    }
}
