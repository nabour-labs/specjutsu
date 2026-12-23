//! SPEC-118, SPEC-119 and IDS-063 (specjutsu/changes/scan-tests-not-utf-8): the commands that edit
//! a test file read one that isn't UTF-8, and write its own bytes back.

use std::fs;
use std::process::Output;

use assert_cmd::Command;

use crate::gate_id_clash::{forked, math_spec, on_main, MAIN_SPEC};
use crate::scan_not_utf_8::Denied;

const CARGO_SUITE: &str = "schema = 1\n\n[[package]]\npath = \".\"\nsources = [\"src/**\"]\n\n\
    [[package.suite]]\nrunner = \"cargo\"\ntests = [\"tests/**/*.rs\"]\n";

/// An untraced test under a comment with the byte E9.
const LATIN_1_ADDS: &[u8] = b"// caf\xe9\n#[test]\nfn adds_an_item() {}\n";

/// A comment with a U+FFFD in valid UTF-8, then the bytes FC and E8, which aren't UTF-8.
const MIXED_COMMENT: &[u8] = b"// \xef\xbf\xbd\xfc\xe8\n";

/// A project with a Cargo suite and `files` in it.
fn project(files: &[(&str, &[u8])]) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("specjutsu.toml"), CARGO_SUITE).unwrap();
    for (rel, content) in files {
        let path = dir.path().join(rel);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
    }
    dir
}

/// `sj spec infer tests --capability cart <extra> --root <dir>`.
fn infer(mut command: Command, dir: &tempfile::TempDir, extra: &[&str]) -> Output {
    command
        .args(["spec", "infer", "tests", "--capability", "cart"])
        .args(extra)
        .arg("--root")
        .arg(dir.path())
        .output()
        .unwrap()
}

#[test]
fn spec_118_a_test_file_that_isnt_utf_8_gains_a_spec_comment_and_nothing_else() {
    let before = [LATIN_1_ADDS, MIXED_COMMENT].concat();
    let dir = project(&[("tests/cart.rs", before.as_slice())]);
    let file = dir.path().join("tests/cart.rs");
    let drafts_cart_001 = |out: &Output| {
        assert_eq!(out.status.code(), Some(0), "{out:?}");
        assert!(
            String::from_utf8_lossy(&out.stdout)
                .lines()
                .any(|l| l.starts_with("CART-001 ")),
            "{out:?}"
        );
    };

    let dry = infer(Command::cargo_bin("sj").unwrap(), &dir, &[]);

    drafts_cart_001(&dry);
    assert_eq!(fs::read(&file).unwrap(), before);

    let written = infer(Command::cargo_bin("sj").unwrap(), &dir, &["--write"]);

    drafts_cart_001(&written);
    let expected = [
        b"// caf\xe9\n// spec: CART-001\n#[test]\nfn adds_an_item() {}\n".as_slice(),
        MIXED_COMMENT,
    ]
    .concat();
    assert_eq!(fs::read(&file).unwrap(), expected);
}

#[test]
fn spec_119_a_failed_write_restores_a_file_that_isnt_utf_8() {
    let dir = project(&[
        ("tests/a.rs", LATIN_1_ADDS),
        ("tests/b.rs", b"#[test]\nfn removes_an_item() {}\n"),
    ]);
    let denied = Denied::write(&dir.path().join("tests/b.rs"));

    let out = infer(denied.sj(), &dir, &["--write"]);

    assert_eq!(out.status.code(), Some(2), "{out:?}");
    let stderr = String::from_utf8_lossy(&out.stderr).replace('\\', "/");
    assert!(
        stderr.contains("cannot write") && stderr.contains("tests/b.rs"),
        "{out:?}"
    );
    assert_eq!(
        fs::read(dir.path().join("tests/a.rs")).unwrap(),
        LATIN_1_ADDS
    );
}

#[test]
fn ids_063_a_test_in_a_file_that_isnt_utf_8_follows_its_new_id() {
    // The IDS-029 setup.
    let repo = forked();
    on_main(&repo, |r| {
        r.write(
            MAIN_SPEC,
            &math_spec(&[("MATH-001", "Adds"), ("MATH-002", "Subtracts")]),
        )
    });
    repo.add_change("mult", &[("MATH-002", "Multiplies")]);
    let file = repo.path().join("tests/mult.rs");
    let content = |test: &str| {
        [
            b"// caf\xe9\n#[test]\nfn ".as_slice(),
            test.as_bytes(),
            b"() {}\n// Not MATH-002's sum.\n",
            MIXED_COMMENT,
        ]
        .concat()
    };
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(&file, content("math_002_multiplies")).unwrap();
    repo.commit("spec: propose mult");

    let out = Command::cargo_bin("sj")
        .unwrap()
        .args(["ids", "rebase", "--base", "main", "--root"])
        .arg(repo.path())
        .output()
        .unwrap();

    assert_eq!(out.status.code(), Some(0), "{out:?}");
    let stdout = String::from_utf8_lossy(&out.stdout);
    let under: Vec<&str> = stdout
        .lines()
        .skip_while(|l| *l != "renumbered MATH-002 to MATH-003 (Multiplies)")
        .skip(1)
        .take_while(|l| l.starts_with("  "))
        .collect();
    assert!(under.contains(&"  tests/mult.rs"), "{stdout}");
    assert_eq!(fs::read(&file).unwrap(), content("math_003_multiplies"));
    assert!(
        !stdout
            .lines()
            .any(|l| l.contains("still names") && l.contains("tests/mult.rs")),
        "{stdout}"
    );
}
