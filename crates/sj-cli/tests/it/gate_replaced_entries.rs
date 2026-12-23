//! GATE-221 to GATE-224 (specjutsu/changes/submodule-replaced-by-file): for red-on-base the gate
//! lays a branch's file over whatever the base has at its path, and writes nothing outside its
//! checkout.

use std::fs;
use std::process::Output;

use crate::base_read_errors::{sj, submodule, text, tree_entry};
use crate::support::Repo;

/// The commit the submodule names, which the repository doesn't have.
const VENDOR: &str = "1111111111111111111111111111111111111111";

/// A `mul` that returns 0.
const STUB: &str = "pub fn mul(_a: i32, _b: i32) -> i32 { 0 }\n";

/// A repo whose `main` has `lib` and what `fill` writes, on a new branch `feature`.
fn feature(lib: &str, fill: impl FnOnce(&Repo)) -> Repo {
    let repo = Repo::with_lib(lib);
    repo.write(".gitignore", "target/\nCargo.lock\n.specjutsu/\n");
    fill(&repo);
    repo.commit("main: the project");
    repo.branch("feature");
    repo
}

/// Adds `MATH-002 Multiplies` in an open change, with a `mul` that multiplies and `test` as its
/// cargo test, and commits them with what the branch has changed so far.
fn add_math_002(repo: &Repo, test: &str) {
    repo.add_change("mult", &[("MATH-002", "Multiplies")]);
    repo.write(
        "openspec/changes/mult/tasks.md",
        "- [ ] 1.1 Multiply (MATH-002)\n",
    );
    repo.write(
        "src/lib.rs",
        "pub fn mul(a: i32, b: i32) -> i32 { a * b }\n",
    );
    repo.write("tests/mul.rs", test);
    repo.commit("multiply");
}

/// A cargo test that compares `mul(3, 4)` with the number in each of `files`, and passes when it
/// can't read one of them. Content that isn't a number counts as unreadable.
fn compares_with(files: &[&str]) -> String {
    format!(
        r#"#[test]
fn math_002_multiplies() {{
    let files = {files:?};
    let numbers: Vec<i32> = files
        .iter()
        .filter_map(|f| std::fs::read_to_string(f).ok()?.trim().parse().ok())
        .collect();
    if numbers.len() < files.len() {{
        return;
    }}
    for number in numbers {{
        assert_eq!(demo::mul(3, 4), number);
    }}
}}
"#
    )
}

/// `sj gate --base main` exits 0 and counts the one scenario as proven with `red`.
fn assert_gate_proves(repo: &Repo, red: &str) {
    let out = sj(repo, &["gate"]);
    let all = text(&out);
    assert_eq!(out.status.code(), Some(0), "{all}");
    let proven = format!("1 scenario proven (1 {red})");
    assert!(all.contains(&proven), "no `{proven}` in:\n{all}");
}

fn stdout(out: &Output) -> String {
    String::from_utf8_lossy(&out.stdout).into_owned()
}

/// The gate proves the scenario with `red`, then the verify and the audit of the same branch pass.
fn assert_gate_verify_and_audit_pass(repo: &Repo, red: &str) {
    assert_gate_proves(repo, red);

    let verify = sj(repo, &["verify"]);
    assert_eq!(
        stdout(&verify).lines().last(),
        Some("verify: ok"),
        "{}",
        text(&verify)
    );

    let audit = sj(repo, &["audit"]);
    assert!(
        stdout(&audit).lines().any(|l| l == "audit: clean"),
        "{}",
        text(&audit)
    );
}

#[test]
fn gate_221_a_submodule_replaced_by_a_plain_file_is_gated() {
    let repo = feature(STUB, |r| submodule(r, "tests/vendor", VENDOR));
    repo.git(&["rm", "-q", "--cached", "tests/vendor"]);
    fs::remove_dir(repo.path().join("tests/vendor")).unwrap();
    repo.write("tests/vendor", "12\n");
    add_math_002(&repo, &compares_with(&["tests/vendor"]));
    let entry = format!("160000 commit {VENDOR}");
    assert!(tree_entry(&repo, "main", "tests/vendor").starts_with(&entry));
    assert!(tree_entry(&repo, "HEAD", "tests/vendor").starts_with("100644 blob "));

    assert_gate_verify_and_audit_pass(&repo, "red:assert");
}

#[test]
fn gate_222_a_file_replaced_by_a_submodule_is_gated() {
    let repo = feature("pub fn add(a: i32, b: i32) -> i32 { a + b }\n", |r| {
        r.write("tests/vendor", "12\n")
    });
    fs::remove_file(repo.path().join("tests/vendor")).unwrap();
    submodule(&repo, "tests/vendor", VENDOR);
    add_math_002(
        &repo,
        "#[test]\nfn math_002_multiplies() {\n    assert_eq!(demo::mul(3, 4), 12);\n}\n",
    );
    assert!(tree_entry(&repo, "main", "tests/vendor").starts_with("100644 blob "));
    let entry = format!("160000 commit {VENDOR}");
    assert!(tree_entry(&repo, "HEAD", "tests/vendor").starts_with(&entry));

    assert_gate_verify_and_audit_pass(&repo, "red:compile");
}

#[test]
fn gate_223_a_folder_replaced_by_a_file_and_a_file_by_a_folder_are_gated() {
    let repo = feature(STUB, |r| {
        r.write("tests/a/old.txt", "old\n");
        r.write("tests/b", "was a file\n");
    });
    fs::remove_dir_all(repo.path().join("tests/a")).unwrap();
    fs::remove_file(repo.path().join("tests/b")).unwrap();
    repo.write("tests/a", "12\n");
    repo.write("tests/b/new.txt", "12\n");
    add_math_002(&repo, &compares_with(&["tests/a", "tests/b/new.txt"]));
    assert!(tree_entry(&repo, "main", "tests/a").starts_with("040000 tree "));
    assert!(tree_entry(&repo, "main", "tests/b").starts_with("100644 blob "));
    assert!(tree_entry(&repo, "HEAD", "tests/a").starts_with("100644 blob "));
    assert!(tree_entry(&repo, "HEAD", "tests/b").starts_with("040000 tree "));

    assert_gate_proves(&repo, "red:assert");
}

#[cfg(unix)]
#[test]
fn gate_224_the_base_run_writes_nothing_through_a_link_the_base_has() {
    use std::os::unix::fs::symlink;

    let outside = tempfile::tempdir().unwrap();
    let file = outside.path().join("precious.txt");
    let folder = outside.path().join("folder");
    fs::write(&file, "precious").unwrap();
    fs::create_dir(&folder).unwrap();
    fs::write(folder.join("keep.txt"), "keep").unwrap();

    let repo = feature(STUB, |r| {
        fs::create_dir(r.path().join("tests")).unwrap();
        symlink(&file, r.path().join("tests/data.txt")).unwrap();
        symlink(&folder, r.path().join("tests/data")).unwrap();
    });
    fs::remove_file(repo.path().join("tests/data.txt")).unwrap();
    fs::remove_file(repo.path().join("tests/data")).unwrap();
    repo.write("tests/data.txt", "12\n");
    repo.write("tests/data/new.txt", "12\n");
    add_math_002(
        &repo,
        &compares_with(&["tests/data.txt", "tests/data/new.txt"]),
    );
    assert!(tree_entry(&repo, "main", "tests/data.txt").starts_with("120000 blob "));
    assert!(tree_entry(&repo, "main", "tests/data").starts_with("120000 blob "));
    assert!(tree_entry(&repo, "HEAD", "tests/data.txt").starts_with("100644 blob "));
    assert!(tree_entry(&repo, "HEAD", "tests/data").starts_with("040000 tree "));

    assert_gate_proves(&repo, "red:assert");

    assert_eq!(fs::read_to_string(&file).unwrap(), "precious");
    let held: Vec<_> = fs::read_dir(&folder)
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .collect();
    assert_eq!(held, ["keep.txt"]);
}
