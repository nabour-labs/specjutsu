//! LOOP-060 (specjutsu/changes/reworded-scenario-proof): `sj verify` and `sj task done` accept
//! the red-on-base proof `sj gate --base` records.

#[path = "../../sj-core/tests/support/mod.rs"]
mod support;

use assert_cmd::Command;
use predicates::prelude::*;
use support::Repo;

const TASKS: &str = "- [ ] 1.1 Reject expired tokens (AUTH-006)\n";

fn sj(repo: &Repo, args: &[&str]) -> Command {
    let mut c = Command::cargo_bin("sj").unwrap();
    c.args(args).arg("--root").arg(repo.path());
    c
}

#[test]
fn loop_060_scenario_added_after_its_code_passes_verify_once_the_gate_proved_it() {
    // `main`: strict mode, the ledger ignored as `sj init` writes it, and the old `refresh`.
    let repo = Repo::with_lib("pub fn refresh(ttl: i32) -> bool { let _ = ttl; true }\n");
    repo.write(".gitignore", "target/\nCargo.lock\n.specjutsu/ledger/\n");
    repo.write(
        "specjutsu.toml",
        "schema = 1\nmode = \"strict\"\n\n[[package]]\npath = \".\"\nsources = [\"src/**\"]\n\n\
         [[package.suite]]\nrunner = \"cargo\"\ntests = [\"tests/**/*.rs\"]\n",
    );
    repo.commit("chore: strict mode");

    // The branch commits code and a passing test for AUTH-006, with no red run recorded.
    repo.branch("feature");
    repo.add_change("auth", &[("AUTH-006", "Rejects expired tokens")]);
    repo.write("openspec/changes/auth/tasks.md", TASKS);
    repo.write(
        "src/lib.rs",
        "pub fn refresh(ttl: i32) -> bool { ttl > 0 }\n",
    );
    repo.write(
        "tests/auth.rs",
        "#[test]\nfn auth_006_rejects_expired() {\n    assert!(!demo::refresh(0));\n}\n",
    );
    repo.commit("feat(AUTH-006): reject expired tokens");

    sj(&repo, &["gate", "--base", "main"])
        .assert()
        .success()
        .stdout(predicate::str::starts_with(
            "gate: pass — 1 scenario proven (1 red:assert)\n",
        ));

    sj(&repo, &["verify"])
        .assert()
        .success()
        .stdout("verify: ok\n");
    sj(&repo, &["task", "done", "auth", "1.1"])
        .assert()
        .success()
        .stdout(predicate::str::contains("task: done 1.1"));
    assert_eq!(
        std::fs::read_to_string(repo.path().join("openspec/changes/auth/tasks.md")).unwrap(),
        "- [x] 1.1 Reject expired tokens (AUTH-006)\n"
    );
}
