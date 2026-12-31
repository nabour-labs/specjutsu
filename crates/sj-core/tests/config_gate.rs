//! CONF scenarios from specjutsu/changes/report-unarchived-change and
//! specjutsu/changes/adoption-fixes: the `[gate]` table.

use sj_core::config::{self, Config, Unarchived, Uncovered};

fn load_text(text: &str) -> anyhow::Result<Config> {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join(config::FILE), text).unwrap();
    config::load(dir.path())
}

/// Loads a config whose `[gate]` table holds `line`.
fn load_gate(line: &str) -> anyhow::Result<Config> {
    load_text(&format!("schema = 1\n\n[gate]\n{line}\n"))
}

// spec: CONF-090
#[test]
fn conf_090_the_unarchived_setting_is_read_and_defaults_to_fail() {
    let warn = load_gate("unarchived = \"warn\"").unwrap();
    assert_eq!(warn.gate_unarchived, Unarchived::Warn);

    let fail = load_gate("unarchived = \"fail\"").unwrap();
    assert_eq!(fail.gate_unarchived, Unarchived::Fail);

    let empty = load_text("schema = 1\n\n[gate]\n").unwrap();
    assert_eq!(empty.gate_unarchived, Unarchived::Fail);

    let absent = load_text("schema = 1\n").unwrap();
    assert_eq!(absent.gate_unarchived, Unarchived::Fail);
}

// spec: CONF-091
#[test]
fn conf_091_a_bad_gate_value_or_key_is_refused() {
    for line in ["unarchived = \"off\"", "unarchived = false"] {
        let err = match load_gate(line) {
            Ok(_) => panic!("`{line}` loaded without an error"),
            Err(e) => format!("{e:#}"),
        };
        assert!(
            err.contains("gate.unarchived must be \"fail\" or \"warn\""),
            "the error for `{line}` is not the expected one: {err}"
        );
    }

    let err = match load_gate("archive = \"warn\"") {
        Ok(_) => panic!("`archive = \"warn\"` loaded without an error"),
        Err(e) => format!("{e:#}"),
    };
    assert!(
        err.contains("gate.archive"),
        "the error for `archive = \"warn\"` does not name gate.archive: {err}"
    );
}

// spec: CONF-115
#[test]
fn conf_115_the_uncovered_setting_is_read_and_defaults_to_fail() {
    let warn = load_gate("uncovered = \"warn\"").unwrap();
    assert_eq!(warn.gate_uncovered, Uncovered::Warn);

    let fail = load_gate("uncovered = \"fail\"").unwrap();
    assert_eq!(fail.gate_uncovered, Uncovered::Fail);

    let unarchived_only = load_gate("unarchived = \"warn\"").unwrap();
    assert_eq!(unarchived_only.gate_uncovered, Uncovered::Fail);
    assert_eq!(unarchived_only.gate_unarchived, Unarchived::Warn);

    let absent = load_text("schema = 1\n").unwrap();
    assert_eq!(absent.gate_uncovered, Uncovered::Fail);
}

// spec: CONF-116
#[test]
fn conf_116_a_bad_uncovered_value_is_refused() {
    for line in ["uncovered = \"off\"", "uncovered = true"] {
        let err = match load_gate(line) {
            Ok(_) => panic!("`{line}` loaded without an error"),
            Err(e) => format!("{e:#}"),
        };
        assert!(
            err.contains("gate.uncovered must be \"fail\" or \"warn\""),
            "the error for `{line}` is not the expected one: {err}"
        );
    }
}
