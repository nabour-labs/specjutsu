//! LOOP-057 (specjutsu/changes/assumed-contracts): `sj status` counts assumed scenarios.

use std::path::Path;

use assert_cmd::Command;

fn sj(root: &Path, args: &[&str]) -> Command {
    let mut c = Command::cargo_bin("sj").unwrap();
    c.args(args).arg("--root").arg(root);
    c
}

fn stdout(c: &mut Command) -> String {
    let out = c.output().unwrap();
    assert!(out.status.success(), "{out:?}");
    String::from_utf8(out.stdout).unwrap()
}

/// No open changes; `specs/myos/spec.md` has MYOS-003 and MYOS-001 assumed (in that order)
/// and MYOS-002 confirmed.
fn project() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let spec = dir.path().join("openspec/specs/myos/spec.md");
    std::fs::create_dir_all(spec.parent().unwrap()).unwrap();
    let mut s = String::from(
        "# myos Specification\n\n## Purpose\nFeed.\n\n## Requirements\n\n\
         ### Requirement: Feed\nThe system SHALL list the feed.\n\n",
    );
    for heading in [
        "MYOS-003 [assumed] Feed lists items by SKU",
        "MYOS-002 Feed has a title",
        "MYOS-001 [assumed] Feed pages by cursor",
    ] {
        s.push_str(&format!(
            "#### Scenario: {heading}\n- **WHEN** the feed is read\n- **THEN** it holds\n\n"
        ));
    }
    std::fs::write(spec, s).unwrap();
    dir
}

#[test]
fn loop_057_status_counts_assumed_scenarios() {
    let dir = project();

    let text = stdout(&mut sj(dir.path(), &["status"]));
    assert!(
        text.lines().any(|l| l == "assumed: 2 (MYOS-001, MYOS-003)"),
        "{text}"
    );

    // `--json` keeps its shape: the array of open changes, here empty.
    let json: serde_json::Value =
        serde_json::from_str(&stdout(&mut sj(dir.path(), &["status", "--json"]))).unwrap();
    assert_eq!(json, serde_json::json!([]), "{json}");
}

/// Regression guard, no scenario: an unreadable spec file never makes `sj status` fail.
#[test]
fn status_survives_a_spec_that_is_not_utf8() {
    let dir = tempfile::tempdir().unwrap();
    let spec = dir.path().join("openspec/specs/x/spec.md");
    std::fs::create_dir_all(spec.parent().unwrap()).unwrap();
    std::fs::write(spec, [0xff, 0xfe, 0x00, 0x80]).unwrap();

    let json: serde_json::Value =
        serde_json::from_str(&stdout(&mut sj(dir.path(), &["status", "--json"]))).unwrap();
    assert_eq!(json, serde_json::json!([]), "{json}");

    let out = sj(dir.path(), &["status"]).output().unwrap();
    assert!(out.status.success(), "{out:?}");
    assert_eq!(String::from_utf8(out.stdout).unwrap(), "no open changes\n");
    let err = String::from_utf8(out.stderr).unwrap();
    assert!(
        err.contains("warn    could not read specs for assumed scenarios: "),
        "{err}"
    );
}
