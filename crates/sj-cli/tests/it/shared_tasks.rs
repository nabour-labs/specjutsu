//! LOOP-238 to LOOP-245 (specjutsu/changes/shared-specs-read): a task of a local change can name
//! an owned shared scenario, and the commands that work on tasks treat it as a local one.

use std::process::Output;

use assert_cmd::Command;

use crate::base_read_errors::text;
use crate::shared_support::{config, mount, move_pin, AUTH_SPEC};
use crate::support::Repo;

const LISTS_AUTH: &str = "path = \"contract\"\ncapabilities = [\"auth\"]\n";

/// The shared `auth`, which the repo owns, in the spec repository.
const SHARED_AUTH: &str = "specjutsu/specs/auth/spec.md";

/// A test of `AUTH-001` that passes.
const EXPIRED_TEST: &str = "#[test]\nfn auth_001_expired() {}\n";

/// A scenario block of `id` that says `when` leads to `then`.
fn scenario(id: &str, name: &str, when: &str, then: &str) -> String {
    format!("\n#### Scenario: {id} {name}\n- **WHEN** {when}\n- **THEN** {then}\n")
}

/// [`AUTH_SPEC`] with `AUTH-002` and `AUTH-004` as far as `ids` names them.
fn auth_spec_with(ids: &[&str]) -> String {
    let mut out = AUTH_SPEC.to_string();
    for id in ids {
        out.push_str(&scenario(id, "Lock", "a password is wrong", "it locks"));
    }
    out
}

/// A repo whose `main` owns `auth` from the submodule `contract`, which holds `shared`, with
/// `files` of its own and a specjutsu.toml in `mode`. Returns it on the branch `feature`, with
/// the spec repository.
fn sharing(mode: &str, shared: &[(&str, &str)], files: &[(&str, &str)]) -> (Repo, Repo) {
    let repo = Repo::with_lib("");
    let specs = mount(&repo, "contract", shared);
    repo.write(
        "specjutsu.toml",
        &config(LISTS_AUTH).replacen(
            "schema = 1\n",
            &format!("schema = 1\nmode = \"{mode}\"\n"),
            1,
        ),
    );
    repo.write(".gitignore", "target/\nCargo.lock\n.specjutsu/ledger/\n");
    for (rel, content) in files {
        repo.write(rel, content);
    }
    repo.commit("main: share auth");
    repo.branch("feature");
    (repo, specs)
}

/// The local change `lockout` with these `tasks`.
fn change(repo: &Repo, tasks: &str) {
    repo.write(
        "openspec/changes/lockout/proposal.md",
        "## Why\n\nImplement the contract.\n",
    );
    repo.write("openspec/changes/lockout/tasks.md", tasks);
}

/// `sj <args>` on `repo`, building in the fixture's own `target/`.
fn sj(repo: &Repo, args: &[&str]) -> Output {
    Command::cargo_bin("sj")
        .unwrap()
        .args(args)
        .arg("--root")
        .arg(repo.path())
        .env_remove("CARGO_TARGET_DIR")
        .output()
        .unwrap()
}

fn stdout(out: &Output) -> String {
    String::from_utf8_lossy(&out.stdout).into_owned()
}

/// The ledger's records.
fn records(repo: &Repo) -> Vec<serde_json::Value> {
    std::fs::read_to_string(repo.path().join(".specjutsu/ledger/runs.jsonl"))
        .unwrap_or_default()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}

/// Appends a run of `id`'s test with `result` on the work tree as it is now.
fn record(repo: &Repo, id: &str, result: &str) {
    repo.git(&["add", "-A"]);
    let tree = repo.git(&["write-tree"]).trim().to_string();
    let mut ledger = records(repo);
    let n = ledger.len();
    ledger.push(serde_json::json!({
        "v": 1, "run": format!("r{n}"), "ts": n, "tree": tree, "test": "t",
        "ids": [id], "result": result,
    }));
    let lines: String = ledger.iter().map(|r| format!("{r}\n")).collect();
    repo.write(".specjutsu/ledger/runs.jsonl", &lines);
}

/// `sj hook claude pre-edit` for an edit of `src/lib.rs`.
fn pre_edit(repo: &Repo) -> Output {
    let path = repo.path().join("src/lib.rs");
    let payload = serde_json::json!({
        "session_id": "s",
        "hook_event_name": "PreToolUse",
        "tool_name": "Edit",
        "tool_input": {
            "file_path": path.to_string_lossy().replace('\\', "/"),
            "old_string": "a",
            "new_string": "b",
        },
    });
    Command::cargo_bin("sj")
        .unwrap()
        .args(["hook", "claude", "pre-edit", "--root"])
        .arg(repo.path())
        .env_remove("CLAUDE_PROJECT_DIR")
        .write_stdin(payload.to_string())
        .output()
        .unwrap()
}

/// Stages a change of `src/lib.rs` and runs `sj hook git commit-msg` on `message`, as git does.
fn commit_msg(repo: &Repo, message: &str) -> Output {
    repo.write("src/lib.rs", "pub fn lock() {}\n");
    repo.git(&["add", "src/lib.rs"]);
    repo.write(".git/COMMIT_EDITMSG", &format!("{message}\n"));
    Command::cargo_bin("sj")
        .unwrap()
        .args(["hook", "git", "commit-msg", ".git/COMMIT_EDITMSG"])
        .current_dir(repo.path())
        .env_remove("CLAUDE_PROJECT_DIR")
        .output()
        .unwrap()
}

/// A repo in `mode` whose moved pin brings the shared `AUTH-002` named `name`, with `steps` after
/// its WHEN and THEN, named by task 1.1 and tested by the example test `auth_002_lock`.
fn new_shared_lock(mode: &str, name: &str, steps: &str) -> Repo {
    let (repo, specs) = sharing(mode, &[(SHARED_AUTH, AUTH_SPEC)], &[]);
    let block = scenario("AUTH-002", name, "a password is wrong", "it locks");
    move_pin(
        &repo,
        "contract",
        &specs,
        &[(SHARED_AUTH, &format!("{AUTH_SPEC}{block}{steps}"))],
    );
    change(&repo, "- [ ] 1.1 Lock (AUTH-002)\n");
    repo.write("tests/lock.rs", "#[test]\nfn auth_002_lock() {}\n");
    repo.commit("test: lock");
    repo
}

/// The local change's tasks.md.
fn tasks_of(repo: &Repo) -> String {
    std::fs::read_to_string(repo.path().join("openspec/changes/lockout/tasks.md")).unwrap()
}

#[test]
fn loop_238_a_shared_scenarios_test_runs_by_id() {
    let (repo, _specs) = sharing(
        "guided",
        &[(SHARED_AUTH, AUTH_SPEC)],
        &[
            ("tests/auth.rs", EXPIRED_TEST),
            (
                "tests/other.rs",
                "#[test]\nfn another_test() { panic!(\"not asked for\"); }\n",
            ),
        ],
    );

    let out = sj(&repo, &["test", "AUTH-001"]);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out));
    assert_eq!(stdout(&out), "test: pass — 1 passed\n");

    let ledger = records(&repo);
    assert_eq!(ledger.len(), 1, "{ledger:?}");
    assert_eq!(ledger[0]["ids"], serde_json::json!(["AUTH-001"]));
    assert_eq!(ledger[0]["result"], "passed");
}

#[test]
fn loop_239_a_task_for_a_new_shared_scenario_needs_a_red_run() {
    let (repo, specs) = sharing(
        "strict",
        &[(SHARED_AUTH, AUTH_SPEC)],
        &[("tests/auth.rs", EXPIRED_TEST)],
    );
    move_pin(
        &repo,
        "contract",
        &specs,
        &[(SHARED_AUTH, &auth_spec_with(&["AUTH-002"]))],
    );
    let tasks = "- [ ] 1.1 Refuse expired tokens (AUTH-001)\n- [ ] 2.1 Lock (AUTH-002)\n";
    change(&repo, tasks);
    repo.write("tests/lock.rs", "#[test]\nfn auth_002_lock() {}\n");
    repo.commit("test: lock");
    record(&repo, "AUTH-001", "passed");
    let file = repo.path().join("openspec/changes/lockout/tasks.md");

    let first = sj(&repo, &["task", "done", "lockout", "1.1"]);
    let all = text(&first);
    assert_eq!(first.status.code(), Some(0), "{all}");
    assert!(all.contains("task: done 1.1 "), "{all}");
    assert!(!all.contains("unproven"), "{all}");
    let closed = tasks.replace("- [ ] 1.1", "- [x] 1.1");
    assert_eq!(std::fs::read_to_string(&file).unwrap(), closed);

    let second = sj(&repo, &["task", "done", "lockout", "2.1"]);
    let all = text(&second);
    assert_eq!(second.status.code(), Some(1), "{all}");
    assert!(all.contains("unproven AUTH-002 "), "{all}");
    assert_eq!(std::fs::read_to_string(&file).unwrap(), closed);
}

#[test]
fn loop_239_a_task_for_a_new_shared_keep_scenario_needs_no_red_run() {
    let repo = new_shared_lock("strict", "[keep] Lock", "");
    record(&repo, "AUTH-002", "passed");

    let out = sj(&repo, &["task", "done", "lockout", "1.1"]);

    let all = text(&out);
    assert_eq!(out.status.code(), Some(0), "{all}");
    assert!(all.contains("task: done 1.1 "), "{all}");
    assert!(!all.contains("unproven"), "{all}");
    assert_eq!(tasks_of(&repo), "- [x] 1.1 Lock (AUTH-002)\n");
}

#[test]
fn loop_239_a_task_for_a_new_shared_for_all_scenario_needs_a_property_test() {
    let repo = new_shared_lock("strict", "Lock", "- **FOR ALL** wrong passwords\n");
    // Red before the source changed and green after it, so only the test's kind is missing.
    record(&repo, "AUTH-002", "failed");
    repo.write("src/lib.rs", "pub fn lock() {}\n");
    record(&repo, "AUTH-002", "passed");
    repo.commit("feat: lock");

    let out = sj(&repo, &["task", "done", "lockout", "1.1"]);

    let all = text(&out);
    assert_eq!(out.status.code(), Some(1), "{all}");
    assert!(all.contains("not-property AUTH-002 auth_002_lock"), "{all}");
    assert!(!all.contains("unproven"), "{all}");
    assert_eq!(tasks_of(&repo), "- [ ] 1.1 Lock (AUTH-002)\n");
}

#[test]
fn loop_240_next_prints_a_shared_scenario() {
    let (repo, _specs) = sharing("guided", &[(SHARED_AUTH, AUTH_SPEC)], &[]);
    change(&repo, "- [ ] 1.1 Refuse expired tokens (AUTH-001)\n");

    let out = sj(&repo, &["next"]);
    let all = text(&out);
    assert_eq!(out.status.code(), Some(0), "{all}");
    assert!(
        stdout(&out).contains(
            "#### Scenario: AUTH-001 Expired\n- **WHEN** a token has expired\n\
             - **THEN** it is refused\n"
        ),
        "{all}"
    );
}

#[test]
fn loop_241_the_hook_holds_source_until_a_shared_scenario_is_red() {
    let (repo, specs) = sharing(
        "guided",
        &[(SHARED_AUTH, AUTH_SPEC)],
        &[("tests/auth.rs", EXPIRED_TEST)],
    );
    move_pin(
        &repo,
        "contract",
        &specs,
        &[(SHARED_AUTH, &auth_spec_with(&["AUTH-002"]))],
    );
    // The unchanged, tested `AUTH-001` beside it needs no red run, which only a hook that reads
    // the shared specs knows.
    change(&repo, "- [ ] 1.1 Lock (AUTH-001, AUTH-002)\n");
    repo.commit("spec: lock");

    let out = pre_edit(&repo);

    let all = text(&out);
    assert_eq!(out.status.code(), Some(2), "{all}");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("write a failing test for AUTH-002 first (sj test AUTH-002)"),
        "{all}"
    );
    assert!(!stderr.contains("AUTH-001"), "{all}");
}

#[test]
fn loop_241_the_hook_allows_source_for_a_new_shared_keep_scenario() {
    // The moved pin also brings `AUTH-004`, not `[keep]`, which no task names yet.
    let not_kept = scenario("AUTH-004", "Alarm", "a password is wrong", "it rings");
    let repo = new_shared_lock("guided", "[keep] Lock", &not_kept);

    let out = pre_edit(&repo);

    let all = text(&out);
    assert_eq!(out.status.code(), Some(0), "{all}");
    assert!(!all.contains("AUTH-002"), "{all}");

    // A hook that doesn't read the shared specs allows the edit above too. Naming `AUTH-004`
    // beside `AUTH-002` tells them apart: only the one that isn't `[keep]` needs a red run.
    change(&repo, "- [ ] 1.1 Lock (AUTH-002, AUTH-004)\n");
    repo.commit("spec: alarm");

    let out = pre_edit(&repo);

    let all = text(&out);
    assert_eq!(out.status.code(), Some(2), "{all}");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("write a failing test for AUTH-004 first (sj test AUTH-004)"),
        "{all}"
    );
    assert!(!stderr.contains("AUTH-002"), "{all}");
}

#[test]
fn loop_241_a_commit_naming_a_new_shared_scenario_with_no_red_run_is_refused() {
    let (repo, specs) = sharing(
        "guided",
        &[(SHARED_AUTH, AUTH_SPEC)],
        &[("tests/auth.rs", EXPIRED_TEST)],
    );
    move_pin(
        &repo,
        "contract",
        &specs,
        &[(SHARED_AUTH, &auth_spec_with(&["AUTH-002"]))],
    );
    // The active task's scenario is unchanged and needs no red run; the message's one does.
    change(&repo, "- [ ] 1.1 Refuse expired tokens (AUTH-001)\n");
    repo.commit("spec: lock");

    let out = commit_msg(&repo, "feat(AUTH-002): green");

    let all = text(&out);
    assert_eq!(out.status.code(), Some(1), "{all}");
    assert!(
        all.contains(
            "specjutsu: src/lib.rs: write a failing test for AUTH-002 first (sj test AUTH-002)"
        ),
        "{all}"
    );
}

#[test]
fn loop_241_a_commit_naming_a_red_shared_scenario_passes() {
    // A local `AUTH-003` puts the prefix `AUTH` in use, so the named ID is looked up.
    let login = format!(
        "## Requirements\n\n### Requirement: Login\nThe system SHALL log in.\n{}",
        scenario("AUTH-003", "Login", "a password is right", "it opens")
    );
    let (repo, specs) = sharing(
        "guided",
        &[(SHARED_AUTH, AUTH_SPEC)],
        &[("openspec/specs/login/spec.md", &login)],
    );
    move_pin(
        &repo,
        "contract",
        &specs,
        &[(SHARED_AUTH, &auth_spec_with(&["AUTH-002"]))],
    );
    change(&repo, "- [ ] 1.1 Lock (AUTH-002)\n");
    repo.commit("spec: lock");
    record(&repo, "AUTH-002", "failed");

    let out = commit_msg(&repo, "feat(AUTH-002): green");

    let all = text(&out);
    assert_eq!(out.status.code(), Some(0), "{all}");
    assert_eq!(all, "");
}

/// A way of leaving the shared specs unreadable, after its name for a failure message.
type Unreadable = (&'static str, fn(&Repo));

/// The submodule not initialised, as in a fresh clone or `git worktree`.
const NOT_CHECKED_OUT: Unreadable = ("`contract` isn't initialised", |repo| {
    repo.git(&["submodule", "deinit", "-q", "-f", "contract"]);
});

/// Both ways: [`NOT_CHECKED_OUT`], and a listed capability with no spec.
const UNREADABLE: [Unreadable; 2] = [
    NOT_CHECKED_OUT,
    ("`billing` has no spec", |repo| {
        let file = repo.path().join("specjutsu.toml");
        let listed = std::fs::read_to_string(file).unwrap();
        repo.write(
            "specjutsu.toml",
            &listed.replace("[\"auth\"]", "[\"auth\", \"billing\"]"),
        );
    }),
];

/// A repo whose active task names `id`, which has no red run, with the local `LOC-001` and
/// `LOC-002` and its shared specs then left as `unreadable` does.
fn task_beside_unreadable_shared_specs(id: &str, unreadable: fn(&Repo)) -> Repo {
    let local = format!(
        "## Requirements\n\n### Requirement: Count\nThe system SHALL count.\n{}{}",
        scenario("LOC-001", "Count", "an item is added", "the count is 1"),
        scenario("LOC-002", "Clear", "the list is cleared", "the count is 0"),
    );
    let (repo, _specs) = sharing(
        "guided",
        &[(SHARED_AUTH, AUTH_SPEC)],
        &[("openspec/specs/loc/spec.md", &local)],
    );
    change(&repo, &format!("- [ ] 1.1 Count ({id})\n"));
    repo.commit("spec: count");
    unreadable(&repo);
    repo
}

/// `None` when `out` exits with `code` and its stderr has `refusal`; else what it did in `state`.
fn not_refused(state: &str, out: &Output, code: i32, refusal: &str) -> Option<String> {
    let refused =
        out.status.code() == Some(code) && String::from_utf8_lossy(&out.stderr).contains(refusal);
    (!refused).then(|| format!("{state}: {:?} {}", out.status.code(), text(out)))
}

#[test]
fn loop_241_the_hook_still_blocks_when_the_shared_specs_cannot_be_read() {
    let allowed: Vec<String> = UNREADABLE
        .into_iter()
        .filter_map(|(state, unreadable)| {
            let repo = task_beside_unreadable_shared_specs("LOC-001", unreadable);
            not_refused(
                state,
                &pre_edit(&repo),
                2,
                "write a failing test for LOC-001 first (sj test LOC-001)",
            )
        })
        .collect();

    assert!(allowed.is_empty(), "{allowed:#?}");
}

#[test]
fn loop_241_the_hook_still_holds_a_shared_scenario_when_the_submodule_is_not_checked_out() {
    let (state, unreadable) = NOT_CHECKED_OUT;
    let repo = task_beside_unreadable_shared_specs("AUTH-002", unreadable);

    let allowed = not_refused(
        state,
        &pre_edit(&repo),
        2,
        "write a failing test for AUTH-002 first (sj test AUTH-002)",
    );

    assert_eq!(allowed, None);
}

#[test]
fn loop_241_a_commit_is_still_refused_when_the_shared_specs_cannot_be_read() {
    let allowed: Vec<String> = UNREADABLE
        .into_iter()
        .filter_map(|(state, unreadable)| {
            let repo = task_beside_unreadable_shared_specs("LOC-001", unreadable);
            // No scope, so the active task's scenarios are judged.
            not_refused(
                state,
                &commit_msg(&repo, "wip: count"),
                1,
                "specjutsu: src/lib.rs: write a failing test for LOC-001 first (sj test LOC-001)",
            )
        })
        .collect();

    assert!(allowed.is_empty(), "{allowed:#?}");
}

#[test]
fn loop_241_a_commit_naming_a_scenario_is_still_refused_when_the_shared_specs_cannot_be_read() {
    let allowed: Vec<String> = UNREADABLE
        .into_iter()
        .filter_map(|(state, unreadable)| {
            let repo = task_beside_unreadable_shared_specs("LOC-001", unreadable);
            // The active task's scenario is red; the one the message names isn't.
            record(&repo, "LOC-001", "failed");
            not_refused(
                state,
                &commit_msg(&repo, "feat(LOC-002): green"),
                1,
                "specjutsu: src/lib.rs: write a failing test for LOC-002 first (sj test LOC-002)",
            )
        })
        .collect();

    assert!(allowed.is_empty(), "{allowed:#?}");
}

/// Why the shared specs can't be read, as a refusal says it, in the order of [`UNREADABLE`].
const LOAD_ERRORS: [&str; 2] = [
    "`contract` isn't checked out; run `git submodule update --init contract`",
    "`billing` has no spec under `contract`",
];

/// The line that refuses a commit of `src/lib.rs` for `id`'s missing red run.
fn needs_red(id: &str) -> String {
    format!("specjutsu: src/lib.rs: write a failing test for {id} first (sj test {id})")
}

/// `None` when `out` passes with no output; else what it did in `state`.
fn not_passed(state: &str, out: &Output) -> Option<String> {
    let passed = out.status.code() == Some(0) && text(out).is_empty();
    (!passed).then(|| format!("{state}: {:?} {}", out.status.code(), text(out)))
}

#[test]
fn loop_241_a_commit_naming_a_shared_scenario_is_refused_when_the_shared_specs_cannot_be_read() {
    let mut wrong: Vec<String> = Vec::new();
    for ((state, unreadable), load_error) in UNREADABLE.into_iter().zip(LOAD_ERRORS) {
        let repo = task_beside_unreadable_shared_specs("LOC-001", unreadable);
        // The active task's scenario is red; `AUTH-002`, of a prefix no local scenario uses,
        // isn't.
        record(&repo, "LOC-001", "failed");

        let out = commit_msg(&repo, "feat(AUTH-002): green");
        wrong.extend(not_refused(state, &out, 1, &needs_red("AUTH-002")));
        wrong.extend(not_refused(state, &out, 1, load_error));

        // Not everything is refused: a red local ID passes, and so does the shared one once red.
        wrong.extend(not_passed(
            state,
            &commit_msg(&repo, "feat(LOC-001): green"),
        ));
        record(&repo, "AUTH-002", "failed");
        wrong.extend(not_passed(
            state,
            &commit_msg(&repo, "feat(AUTH-002): green"),
        ));
    }

    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn loop_241_every_id_beside_a_shared_one_needs_a_red_run_when_the_shared_specs_cannot_be_read() {
    let mut wrong: Vec<String> = Vec::new();
    for (state, unreadable) in UNREADABLE {
        let repo = task_beside_unreadable_shared_specs("LOC-001", unreadable);
        record(&repo, "LOC-001", "failed");

        let out = commit_msg(&repo, "feat(LOC-002, AUTH-002): green");

        for id in ["LOC-002", "AUTH-002"] {
            wrong.extend(not_refused(state, &out, 1, &needs_red(id)));
        }
    }

    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn loop_241_a_commit_naming_a_shared_scenario_is_judged_with_or_without_an_active_task() {
    let mut wrong: Vec<String> = Vec::new();
    for ((state, unreadable), load_error) in UNREADABLE.into_iter().zip(LOAD_ERRORS) {
        // The named ID is red; the active task's scenario, still judged beside it, isn't.
        let repo = task_beside_unreadable_shared_specs("LOC-001", unreadable);
        record(&repo, "AUTH-002", "failed");
        let out = commit_msg(&repo, "feat(AUTH-002): green");
        wrong.extend(not_refused(state, &out, 1, &needs_red("LOC-001")));

        // With every task closed, the named ID still needs its red run.
        let repo = task_beside_unreadable_shared_specs("LOC-001", unreadable);
        repo.write(
            "openspec/changes/lockout/tasks.md",
            "- [x] 1.1 Count (LOC-001)\n",
        );
        let out = commit_msg(&repo, "feat(AUTH-002): green");
        wrong.extend(not_refused(state, &out, 1, &needs_red("AUTH-002")));
        wrong.extend(not_refused(state, &out, 1, load_error));
    }

    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn loop_242_check_and_verify_accept_an_owned_shared_id() {
    // `AUTH-001` is in the shared `specs/`, `AUTH-002` only in a shared open change.
    let pending = format!(
        "## ADDED Requirements\n\n### Requirement: Lock\nThe system SHALL lock.\n{}",
        scenario("AUTH-002", "Lock", "a password is wrong", "it locks")
    );
    let (repo, _specs) = sharing(
        "guided",
        &[
            (SHARED_AUTH, AUTH_SPEC),
            ("specjutsu/changes/lock/specs/auth/spec.md", &pending),
        ],
        &[(
            "tests/auth.rs",
            "#[test]\nfn auth_001_expired() {}\n\n#[test]\nfn auth_002_lock() {}\n",
        )],
    );
    change(
        &repo,
        "- [ ] 1.1 Refuse expired tokens (AUTH-001)\n- [ ] 2.1 Lock (AUTH-002)\n",
    );
    repo.commit("spec: lock");

    let check = sj(&repo, &["spec", "check", "lockout"]);
    let verify = sj(&repo, &["verify"]);

    let checked = text(&check);
    assert_eq!(check.status.code(), Some(0), "{checked}");
    assert!(!checked.contains("unknown AUTH-"), "{checked}");
    let verified = text(&verify);
    assert!(stdout(&verify).contains("verify: "), "{verified}");
    assert!(!verified.contains("unknown AUTH-"), "{verified}");
}

#[test]
fn loop_242_verify_warns_about_an_assumed_shared_scenario() {
    let assumed = AUTH_SPEC.replace("AUTH-001 Expired", "AUTH-001 [assumed] Expired");
    let (repo, _specs) = sharing(
        "guided",
        &[(SHARED_AUTH, &assumed)],
        &[("tests/auth.rs", EXPIRED_TEST)],
    );
    change(&repo, "- [ ] 1.1 Refuse expired tokens (AUTH-001)\n");
    repo.commit("spec: implement expiry");

    let out = sj(&repo, &["verify"]);

    let all = text(&out);
    assert!(
        stdout(&out)
            .lines()
            .any(|l| l
                == "warn    assumed AUTH-001 (contract not confirmed against a real sample)"),
        "{all}"
    );
}

#[test]
fn loop_243_an_unowned_shared_id_is_unknown_to_a_task() {
    let billing = format!(
        "## Requirements\n\n### Requirement: Billing\nThe system SHALL charge.\n{}",
        scenario("BILL-001", "Charge", "an order is placed", "it is charged")
    );
    let (repo, _specs) = sharing(
        "guided",
        &[
            (SHARED_AUTH, AUTH_SPEC),
            ("specjutsu/specs/billing/spec.md", &billing),
        ],
        &[],
    );
    // The owned `AUTH-001` beside it shows that `BILL-001` is unknown because the repo doesn't
    // list `billing`, not because the shared specs weren't read.
    change(&repo, "- [ ] 1.1 Charge once (AUTH-001, BILL-001)\n");

    let out = sj(&repo, &["spec", "check", "lockout"]);
    let all = text(&out);
    assert_eq!(out.status.code(), Some(1), "{all}");
    let report = stdout(&out);
    let unknown: Vec<&str> = report
        .lines()
        .filter(|l| l.starts_with("unknown "))
        .collect();
    assert_eq!(unknown.len(), 1, "{all}");
    assert!(unknown[0].starts_with("unknown BILL-001 "), "{all}");
}

#[test]
fn loop_244_show_prints_a_shared_scenario() {
    let (repo, _specs) = sharing("guided", &[(SHARED_AUTH, AUTH_SPEC)], &[]);

    let out = sj(&repo, &["spec", "show", "AUTH-001"]);
    let all = text(&out);
    assert_eq!(out.status.code(), Some(0), "{all}");
    let shown = stdout(&out);
    for part in [
        "a token has expired",
        "it is refused",
        "contract/specjutsu/specs/auth/spec.md",
    ] {
        assert!(shown.contains(part), "no `{part}` in:\n{all}");
    }
}

#[test]
fn loop_245_a_finished_shared_scenario_waits_for_the_gate() {
    let locks = |n: u32| format!("pub fn locks_after() -> u32 {{ {n} }}\n");
    let waits = |n: u32| format!("pub fn wait_minutes() -> u32 {{ {n} }}\n");
    let (repo, specs) = sharing(
        "strict",
        &[(SHARED_AUTH, AUTH_SPEC)],
        &[
            ("src/lib.rs", "pub mod lock;\npub mod wait;\n"),
            ("src/lock.rs", &locks(0)),
            ("src/wait.rs", &waits(0)),
        ],
    );
    move_pin(
        &repo,
        "contract",
        &specs,
        &[(SHARED_AUTH, &auth_spec_with(&["AUTH-002", "AUTH-004"]))],
    );
    change(
        &repo,
        "- [x] 1.1 Lock (AUTH-002)\n- [ ] 2.1 Wait (AUTH-004)\n",
    );
    repo.write(
        "tests/lock.rs",
        "#[test]\nfn auth_002_lock() { assert_eq!(demo::lock::locks_after(), 5); }\n",
    );
    repo.write(
        "tests/wait.rs",
        "#[test]\nfn auth_004_wait() { assert_eq!(demo::wait::wait_minutes(), 15); }\n",
    );
    repo.commit("test(AUTH-002, AUTH-004): red");

    // `AUTH-002` goes red only after the second task's source has changed, then green.
    repo.write("src/wait.rs", &waits(10));
    record(&repo, "AUTH-002", "failed");
    repo.write("src/lock.rs", &locks(5));
    record(&repo, "AUTH-002", "passed");
    repo.commit("feat(AUTH-002): green");

    let out = sj(&repo, &["verify"]);
    let all = text(&out);
    let report = stdout(&out);
    assert!(
        report
            .lines()
            .any(|l| l.starts_with("awaiting-gate AUTH-002 ")),
        "{all}"
    );
    assert!(
        !report.lines().any(|l| l.starts_with("unproven AUTH-002 ")),
        "{all}"
    );
}
