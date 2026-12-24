//! GATE-228, GATE-233, GATE-234 and GATE-238 (specjutsu/changes/shared-specs-read): `sj gate` reads
//! the base shared specs from the submodule commit that the merge base records.

use crate::approved::approve;
use crate::base_read_errors::{sj, text, tree_entry};
use crate::gate_id_clash::failures;
use crate::shared_support::{config, mount, move_pin, publish, AUTH_SPEC};
use crate::support::Repo;

const SPEC: &str = "specjutsu/specs/auth/spec.md";
const LISTS_AUTH: &str = "path = \"contract\"\ncapabilities = [\"auth\"]\n";

/// Code that already does what `AUTH-001` says.
const ACCEPTS: &str = "pub fn accepts(expired: bool) -> bool { !expired }\n";

/// The repo's test of the shared `AUTH-001`.
const AUTH_TEST: &str = "// spec: AUTH-001\n#[test]\nfn auth_001_expired_is_refused() {\n    \
                         assert!(!demo::accepts(true));\n}\n";

/// A repo whose `main` owns `auth` from the submodule `contract` and tests `AUTH-001`, with `lib`
/// as its code. Returns it with the spec repository.
fn sharing_auth(lib: &str) -> (Repo, Repo) {
    let repo = Repo::with_lib(lib);
    let specs = mount(&repo, "contract", &[(SPEC, AUTH_SPEC)]);
    repo.write("specjutsu.toml", &config(LISTS_AUTH));
    repo.write("tests/auth.rs", AUTH_TEST);
    repo.commit("main: share auth and test it");
    (repo, specs)
}

/// The JSON report of `sj gate --base main`, which exited with `code`.
fn gate_report(repo: &Repo, code: i32) -> serde_json::Value {
    let out = sj(repo, &["gate", "--json"]);
    let all = text(&out);
    assert_eq!(out.status.code(), Some(code), "{all}");
    serde_json::from_slice(&out.stdout).unwrap_or_else(|e| panic!("{e}: {all}"))
}

/// Each proven scenario of `report` with its evidence.
fn proven(report: &serde_json::Value) -> Vec<(&str, &str)> {
    report["proven"]
        .as_array()
        .unwrap_or_else(|| panic!("no proven array: {report}"))
        .iter()
        .map(|p| (p["id"].as_str().unwrap(), p["red"].as_str().unwrap()))
        .collect()
}

#[test]
fn gate_228_existing_shared_scenarios_are_not_new() {
    let (repo, _specs) = sharing_auth(&format!(
        "{ACCEPTS}pub fn add(a: i32, b: i32) -> i32 {{ a - b }}\n"
    ));
    repo.branch("feature");
    repo.add_change("math", &[("MATH-001", "Add")]);
    repo.write(
        "src/lib.rs",
        &format!("{ACCEPTS}pub fn add(a: i32, b: i32) -> i32 {{ a + b }}\n"),
    );
    repo.write(
        "tests/add.rs",
        "#[test]\nfn math_001_adds() { assert_eq!(demo::add(2, 2), 4); }\n",
    );
    approve(repo.path(), "math");
    repo.commit("feat(MATH-001): green");

    let report = gate_report(&repo, 0);
    assert_eq!(failures(&report), Vec::<String>::new(), "{report}");
    assert_eq!(proven(&report), [("MATH-001", "red:assert")], "{report}");
}

#[test]
fn gate_233_adopting_shared_specs_needs_no_red_run() {
    // The project declares no package `sources`, so every file the built-in rule doesn't set
    // aside is source.
    let adopted = config(LISTS_AUTH).replace("sources = [\"src/**\"]\n", "");
    assert!(!adopted.contains("sources"), "{adopted}");
    let (before, _) = adopted.split_once("\n[shared]\n").unwrap();

    let repo = Repo::with_lib(ACCEPTS);
    repo.write("specjutsu.toml", before);
    repo.commit("main: the project, without shared specs");
    repo.branch("feature");
    let _specs = mount(&repo, "contract", &[(SPEC, AUTH_SPEC)]);
    repo.write("specjutsu.toml", &adopted);
    repo.write("tests/auth.rs", AUTH_TEST);
    repo.commit("chore: adopt the shared specs");
    assert!(repo.path().join(".gitmodules").is_file());

    let report = gate_report(&repo, 0);
    assert_eq!(failures(&report), Vec::<String>::new(), "{report}");
    assert_eq!(proven(&report), [("AUTH-001", "green:linked")], "{report}");
}

#[test]
fn gate_234_a_missing_base_commit_is_an_environment_error() {
    let (repo, specs) = sharing_auth(ACCEPTS);
    // `main` records a commit of the spec repository that the submodule never fetched. A plain
    // `git commit`: `add -A` would put the checked-out commit back.
    let missing = publish(&specs, &[("notes.md", "Notes.\n")]);
    repo.git(&[
        "update-index",
        "--cacheinfo",
        &format!("160000,{missing},contract"),
    ]);
    repo.git(&["commit", "-q", "-m", "main: move the pin"]);
    assert!(tree_entry(&repo, "main", "contract").starts_with(&format!("160000 commit {missing}")));
    repo.branch("feature");
    repo.commit("chore: the pin the submodule has");
    assert!(!tree_entry(&repo, "HEAD", "contract").contains(&missing));

    let out = sj(&repo, &["gate"]);
    let all = text(&out);
    assert_eq!(out.status.code(), Some(2), "{all}");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains(&missing[..7]), "{all}");
    assert!(stderr.contains("git -C contract fetch"), "{all}");
    assert!(
        !String::from_utf8_lossy(&out.stdout)
            .lines()
            .any(|l| l.starts_with("gate:")),
        "{all}"
    );
}

#[test]
fn gate_238_renaming_the_shared_folder_hides_nothing() {
    let (repo, specs) = sharing_auth(ACCEPTS);
    repo.branch("feature");
    repo.git(&["mv", "contract", "spec-contract"]);
    repo.write(
        "specjutsu.toml",
        &config("path = \"spec-contract\"\ncapabilities = [\"auth\"]\n"),
    );
    let reworded = AUTH_SPEC.replace("it is refused", "it is refused with 401");
    assert_ne!(reworded, AUTH_SPEC);
    move_pin(&repo, "spec-contract", &specs, &[(SPEC, &reworded)]);
    repo.commit("chore: move the shared folder and its pin");

    let report = gate_report(&repo, 1);
    assert_eq!(
        failures(&report),
        ["green-on-base AUTH-001 auth_001_expired_is_refused"],
        "{report}"
    );
}
