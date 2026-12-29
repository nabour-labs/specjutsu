//! `sj ids reserve` (specjutsu/changes/ids-reserve): numbers held for a change in the main
//! worktree's self-ignoring `.specjutsu/ids.json`.

use std::path::{Path, PathBuf};
use std::process::Command as Std;

use assert_cmd::Command;

/// A spec whose scenarios use AUTH-001..AUTH-004.
const AUTH_SPEC: &str =
    "## Requirements\n\n### Requirement: Login\nThe system SHALL log users in.\n\n\
#### Scenario: AUTH-001 One\n- **WHEN** one\n- **THEN** one holds\n\n\
#### Scenario: AUTH-002 Two\n- **WHEN** two\n- **THEN** two holds\n\n\
#### Scenario: AUTH-003 Three\n- **WHEN** three\n- **THEN** three holds\n\n\
#### Scenario: AUTH-004 Four\n- **WHEN** four\n- **THEN** four holds\n";

fn put(root: &Path, rel: &str, content: &str) {
    let p = root.join(rel);
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, content).unwrap();
}

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Std::new("git")
        .args([
            "-c",
            "user.name=fixture",
            "-c",
            "user.email=fixture@example.com",
        ])
        .args(["-c", "commit.gpgsign=false", "-c", "core.autocrlf=false"])
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}

/// `<tmp>/app`: a git repository on `main` whose committed specs hold AUTH-001..AUTH-004,
/// with no `.specjutsu/` folder and nothing that ignores it.
fn repo(tmp: &Path) -> PathBuf {
    let main = tmp.join("app");
    std::fs::create_dir_all(&main).unwrap();
    git(&main, &["init", "-q", "-b", "main"]);
    put(&main, "specjutsu.toml", "schema = 1\nmode = \"guided\"\n");
    put(&main, "openspec/specs/auth/spec.md", AUTH_SPEC);
    git(&main, &["add", "-A"]);
    git(&main, &["commit", "-q", "-m", "base"]);
    main
}

fn reserve(dir: &Path, change: &str, prefix: &str, n: &str) -> std::process::Output {
    Command::cargo_bin("sj")
        .unwrap()
        .args(["ids", "reserve", change, prefix, n])
        .current_dir(dir)
        .output()
        .unwrap()
}

fn stdout(out: &std::process::Output) -> String {
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn ids_json(dir: &Path) -> serde_json::Value {
    let text = std::fs::read_to_string(dir.join(".specjutsu/ids.json"))
        .expect(".specjutsu/ids.json exists");
    serde_json::from_str(&text).unwrap()
}

/// The (from, to) ranges `.specjutsu/ids.json` in `dir` holds for `change` and `prefix`.
fn held(dir: &Path, change: &str, prefix: &str) -> Vec<(u64, u64)> {
    let v = ids_json(dir);
    assert_eq!(v["v"], 1, "ids.json version: {v}");
    v["reservations"]
        .as_array()
        .expect("reservations is an array")
        .iter()
        .filter(|r| r["change"] == change && r["prefix"] == prefix)
        .map(|r| (r["from"].as_u64().unwrap(), r["to"].as_u64().unwrap()))
        .collect()
}

// spec: IDS-049
#[test]
fn ids_049_reserve_the_next_numbers() {
    let tmp = tempfile::tempdir().unwrap();
    let tmp = tmp.path().canonicalize().unwrap();
    let main = repo(&tmp);

    let out = reserve(&main, "add-login", "AUTH", "3");
    assert_eq!(
        out.status.code(),
        Some(0),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(stdout(&out), "reserved AUTH-005..007 for add-login\n");
    assert_eq!(held(&main, "add-login", "AUTH"), vec![(5, 7)]);
}

// spec: IDS-050
#[test]
fn ids_050_a_second_reservation_continues_after_the_first() {
    let tmp = tempfile::tempdir().unwrap();
    let tmp = tmp.path().canonicalize().unwrap();
    let main = repo(&tmp);

    let first = reserve(&main, "add-login", "AUTH", "3");
    assert_eq!(stdout(&first), "reserved AUTH-005..007 for add-login\n");

    let out = reserve(&main, "add-logout", "AUTH", "2");
    assert_eq!(
        out.status.code(),
        Some(0),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(stdout(&out), "reserved AUTH-008..009 for add-logout\n");
}

// spec: IDS-051
#[test]
fn ids_051_reservations_are_shared_by_every_worktree() {
    let tmp = tempfile::tempdir().unwrap();
    let tmp = tmp.path().canonicalize().unwrap();
    let main = repo(&tmp);

    let first = reserve(&main, "add-login", "AUTH", "3");
    assert_eq!(stdout(&first), "reserved AUTH-005..007 for add-login\n");

    git(
        &main,
        &[
            "worktree",
            "add",
            "-q",
            "../app-logout",
            "-b",
            "spec/add-logout",
        ],
    );
    let linked = tmp.join("app-logout");

    let out = reserve(&linked, "add-logout", "AUTH", "1");
    assert_eq!(
        out.status.code(),
        Some(0),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(stdout(&out), "reserved AUTH-008..008 for add-logout\n");
    assert_eq!(held(&main, "add-logout", "AUTH"), vec![(8, 8)]);
    let linked_json = linked.join(".specjutsu/ids.json");
    assert!(
        !linked_json.exists() || held(&linked, "add-logout", "AUTH").is_empty(),
        "the reservation went to the linked worktree's {}",
        linked_json.display()
    );
}

// spec: IDS-057
#[test]
fn ids_057_the_local_folder_ignores_itself() {
    let tmp = tempfile::tempdir().unwrap();
    let tmp = tmp.path().canonicalize().unwrap();
    let main = repo(&tmp);
    assert!(!main.join(".specjutsu").exists());

    let out = reserve(&main, "add-login", "AUTH", "1");
    assert_eq!(
        out.status.code(),
        Some(0),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );

    let ignore = std::fs::read_to_string(main.join(".specjutsu/.gitignore"))
        .expect(".specjutsu/.gitignore exists");
    assert_eq!(ignore.trim_end(), "*");
    let status = git(&main, &["status", "--porcelain"]);
    let local: Vec<&str> = status
        .lines()
        .filter(|l| l.contains(".specjutsu"))
        .collect();
    assert!(local.is_empty(), "git status shows .specjutsu/: {local:?}");
}

/// `reserved AUTH-<from>..<to> for <change>` as (from, to), or `None` for any other line.
fn printed_range(line: &str, change: &str) -> Option<(u64, u64)> {
    let rest = line.strip_prefix("reserved AUTH-")?;
    let (range, who) = rest.split_once(" for ")?;
    if who != change {
        return None;
    }
    let (from, to) = range.split_once("..")?;
    Some((from.parse().ok()?, to.parse().ok()?))
}

proptest::proptest! {
    #![proptest_config(proptest::prelude::ProptestConfig { cases: 12, ..Default::default() })]

    // spec: IDS-052
    #[test]
    fn ids_052_parallel_reservations_never_share_a_number(
        sizes in proptest::collection::vec(1u64..=5, 2..=8),
        stale_lock in proptest::bool::ANY,
    ) {
        let tmp = tempfile::tempdir().unwrap();
        let tmp = tmp.path().canonicalize().unwrap();
        let main = repo(&tmp);
        if stale_lock {
            // A lock left by a crashed run, older than the 60 s after which it is stale.
            put(&main, ".specjutsu/.gitignore", "*\n");
            put(&main, ".specjutsu/ids.lock", "");
            let lock = std::fs::File::options()
                .write(true)
                .open(main.join(".specjutsu/ids.lock"))
                .unwrap();
            lock.set_modified(std::time::SystemTime::now() - std::time::Duration::from_secs(600))
                .unwrap();
        }
        let bin = assert_cmd::cargo::cargo_bin("sj");

        // Start every run before waiting on any of them.
        let runs: Vec<(String, std::process::Child)> = sizes
            .iter()
            .enumerate()
            .map(|(i, n)| {
                let change = format!("change-{i}");
                let child = Std::new(&bin)
                    .args(["ids", "reserve", &change, "AUTH", &n.to_string()])
                    .current_dir(&main)
                    .stdout(std::process::Stdio::piped())
                    .stderr(std::process::Stdio::piped())
                    .spawn()
                    .unwrap();
                (change, child)
            })
            .collect();
        let outs: Vec<(String, u64, std::process::Output)> = runs
            .into_iter()
            .zip(&sizes)
            .map(|((change, child), n)| (change, *n, child.wait_with_output().unwrap()))
            .collect();

        let failed: Vec<(&String, String)> = outs
            .iter()
            .filter(|(_, _, out)| out.status.code() != Some(0))
            .map(|(change, _, out)| (change, String::from_utf8_lossy(&out.stderr).into_owned()))
            .collect();
        proptest::prop_assert!(
            failed.len() < outs.len(),
            "no run exited 0 (stale lock: {stale_lock}): {failed:?}"
        );
        if !stale_lock {
            // At most 8 short runs, with no stale lock: each gets the lock well within the
            // 5 s a run waits for it.
            proptest::prop_assert!(failed.is_empty(), "runs failed: {failed:?}");
        }

        let mut numbers: Vec<(u64, String)> = Vec::new();
        for (change, n, out) in &outs {
            if out.status.code() != Some(0) {
                continue;
            }
            let text = stdout(out);
            let range = printed_range(text.trim_end(), change);
            proptest::prop_assert!(
                range.is_some(),
                "{change} exited 0 but printed {text:?}, stderr {:?}",
                String::from_utf8_lossy(&out.stderr)
            );
            let (from, to) = range.unwrap();
            proptest::prop_assert_eq!(to + 1 - from, *n, "{} printed {:?}", change, text);
            proptest::prop_assert_eq!(
                held(&main, change, "AUTH"),
                vec![(from, to)],
                "{} printed {:?} but ids.json holds otherwise", change, text
            );
            numbers.extend((from..=to).map(|k| (k, change.clone())));
        }
        numbers.sort();
        for pair in numbers.windows(2) {
            proptest::prop_assert!(
                pair[0].0 != pair[1].0,
                "AUTH-{:03} reserved for both {} and {} (stale lock: {stale_lock})",
                pair[0].0, pair[0].1, pair[1].1
            );
        }
    }
}

fn sj_run(dir: &Path, args: &[&str]) -> std::process::Output {
    Command::cargo_bin("sj")
        .unwrap()
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap()
}

fn assert_ok(out: &std::process::Output, what: &str) {
    assert_eq!(
        out.status.code(),
        Some(0),
        "{what}: stdout {:?}, stderr {:?}",
        stdout(out),
        String::from_utf8_lossy(&out.stderr)
    );
}

// spec: IDS-055
#[test]
fn ids_055_release_drops_a_changes_reservations() {
    let tmp = tempfile::tempdir().unwrap();
    let tmp = tmp.path().canonicalize().unwrap();
    let main = repo(&tmp);

    let first = reserve(&main, "add-login", "AUTH", "3");
    assert_eq!(stdout(&first), "reserved AUTH-005..007 for add-login\n");

    let out = sj_run(&main, &["ids", "release", "add-login"]);
    assert_ok(&out, "sj ids release add-login");
    assert_eq!(stdout(&out), "released 3 reserved IDs for add-login\n");

    // No spec uses AUTH-005..007, so the next free AUTH number is 5 again.
    let next = reserve(&main, "add-logout", "AUTH", "1");
    assert_ok(&next, "sj ids reserve add-logout AUTH 1");
    assert_eq!(stdout(&next), "reserved AUTH-005..005 for add-logout\n");
}

// spec: IDS-056
#[test]
fn ids_056_archiving_releases_the_unused_reservations() {
    let tmp = tempfile::tempdir().unwrap();
    let tmp = tmp.path().canonicalize().unwrap();
    let main = repo(&tmp);

    let first = reserve(&main, "add-login", "AUTH", "3");
    assert_eq!(stdout(&first), "reserved AUTH-005..007 for add-login\n");

    // An open, finished change whose delta spec uses AUTH-005 and AUTH-006.
    put(
        &main,
        "openspec/changes/add-login/specs/auth/spec.md",
        "## ADDED Requirements\n\n### Requirement: Remember\nThe system SHALL remember users.\n\n\
#### Scenario: AUTH-005 Five\n- **WHEN** five\n- **THEN** five holds\n\n\
#### Scenario: AUTH-006 Six\n- **WHEN** six\n- **THEN** six holds\n",
    );
    put(
        &main,
        "openspec/changes/add-login/tasks.md",
        "# Tasks\n\n- [x] 1.1 Remember (AUTH-005, AUTH-006)\n",
    );
    git(&main, &["add", "-A"]);
    git(&main, &["commit", "-q", "-m", "add-login"]);

    let out = sj_run(&main, &["spec", "archive", "add-login"]);
    assert_ok(&out, "sj spec archive add-login");

    let v = ids_json(&main);
    let left: Vec<&serde_json::Value> = v["reservations"]
        .as_array()
        .expect("reservations is an array")
        .iter()
        .filter(|r| r["change"] == "add-login")
        .collect();
    assert!(
        left.is_empty(),
        "ids.json still holds for add-login: {left:?}"
    );

    // The archived specs use AUTH-005..006 and AUTH-007 was released: 7 is next.
    let next = reserve(&main, "add-logout", "AUTH", "1");
    assert_ok(&next, "sj ids reserve add-logout AUTH 1");
    assert_eq!(stdout(&next), "reserved AUTH-007..007 for add-logout\n");
}

// spec: IDS-053
#[test]
fn ids_053_another_worktrees_open_change_moves_the_next_id() {
    let tmp = tempfile::tempdir().unwrap();
    let tmp = tmp.path().canonicalize().unwrap();
    let main = repo(&tmp);

    git(
        &main,
        &[
            "worktree",
            "add",
            "-q",
            "../app-login",
            "-b",
            "spec/add-login",
        ],
    );
    let linked = tmp.join("app-login");
    // The linked worktree's open change `add-login` uses AUTH-005 and AUTH-006, committed
    // on its own branch only: the main worktree's files never see it.
    put(
        &linked,
        "openspec/changes/add-login/specs/auth/spec.md",
        "## ADDED Requirements\n\n### Requirement: Remember\nThe system SHALL remember users.\n\n\
#### Scenario: AUTH-005 Five\n- **WHEN** five\n- **THEN** five holds\n\n\
#### Scenario: AUTH-006 Six\n- **WHEN** six\n- **THEN** six holds\n",
    );
    put(
        &linked,
        "openspec/changes/add-login/tasks.md",
        "# Tasks\n\n- [ ] 1.1 Remember (AUTH-005, AUTH-006)\n",
    );
    git(&linked, &["add", "-A"]);
    git(&linked, &["commit", "-q", "-m", "add-login"]);
    assert!(!main.join("openspec/changes/add-login").exists());

    let out = sj_run(&main, &["spec", "new", "add-logout"]);
    assert_ok(&out, "sj spec new add-logout");
    let text = stdout(&out);
    assert!(
        text.lines().any(|l| l == "next AUTH-007"),
        "expected `next AUTH-007`: {text:?}"
    );
}

/// The `next ...` lines `sj instructions <change> specs` prints in `dir`.
fn next_lines(dir: &Path, change: &str) -> Vec<String> {
    let out = sj_run(dir, &["instructions", change, "specs"]);
    assert_ok(&out, &format!("sj instructions {change} specs"));
    stdout(&out)
        .lines()
        .filter(|l| l.starts_with("next "))
        .map(str::to_string)
        .collect()
}

// spec: IDS-054
#[test]
fn ids_054_a_changes_own_reservation_is_offered_first() {
    let tmp = tempfile::tempdir().unwrap();
    let tmp = tmp.path().canonicalize().unwrap();
    let main = repo(&tmp);

    for change in ["add-login", "add-other"] {
        let out = sj_run(&main, &["spec", "new", change]);
        assert_ok(&out, &format!("sj spec new {change}"));
    }

    let login = reserve(&main, "add-login", "AUTH", "3");
    assert_eq!(stdout(&login), "reserved AUTH-005..007 for add-login\n");
    let logout = reserve(&main, "add-logout", "AUTH", "2");
    assert_eq!(stdout(&logout), "reserved AUTH-008..009 for add-logout\n");

    // add-login's delta spec already uses AUTH-005, the first of its reserved numbers.
    put(
        &main,
        "openspec/changes/add-login/specs/auth/spec.md",
        "## ADDED Requirements\n\n### Requirement: Remember\nThe system SHALL remember users.\n\n\
#### Scenario: AUTH-005 Five\n- **WHEN** five\n- **THEN** five holds\n",
    );

    assert_eq!(
        next_lines(&main, "add-login"),
        vec!["next AUTH-006 (reserved)".to_string()]
    );
    assert_eq!(
        next_lines(&main, "add-other"),
        vec!["next AUTH-010".to_string()]
    );
}

// spec: SPEC-105
#[test]
fn spec_105_a_name_open_in_another_worktree_is_refused() {
    let tmp = tempfile::tempdir().unwrap();
    let tmp = tmp.path().canonicalize().unwrap();
    let main = repo(&tmp);

    git(
        &main,
        &[
            "worktree",
            "add",
            "-q",
            "../app-login",
            "-b",
            "spec/add-login",
        ],
    );
    let linked = tmp.join("app-login");
    // The linked worktree's open change `add-login`, committed on its own branch only.
    put(
        &linked,
        "openspec/changes/add-login/specs/auth/spec.md",
        "## ADDED Requirements\n\n### Requirement: Remember\nThe system SHALL remember users.\n\n\
#### Scenario: AUTH-005 Five\n- **WHEN** five\n- **THEN** five holds\n",
    );
    put(
        &linked,
        "openspec/changes/add-login/tasks.md",
        "# Tasks\n\n- [ ] 1.1 Remember (AUTH-005)\n",
    );
    git(&linked, &["add", "-A"]);
    git(&linked, &["commit", "-q", "-m", "add-login"]);
    assert!(!main.join("openspec/changes/add-login").exists());

    let out = sj_run(&main, &["spec", "new", "add-login"]);
    let printed = format!("{}{}", stdout(&out), String::from_utf8_lossy(&out.stderr));
    assert!(
        printed.contains("change add-login is already open in ../app-login"),
        "expected `change add-login is already open in ../app-login`: {printed:?}"
    );
    assert_eq!(out.status.code(), Some(1), "printed: {printed:?}");
    assert!(
        !main.join("openspec/changes/add-login").exists(),
        "sj spec new created openspec/changes/add-login"
    );
}

// spec: IDS-047
#[test]
fn ids_047_a_change_reserved_before_it_exists_is_offered_its_own_ids() {
    let tmp = tempfile::tempdir().unwrap();
    let tmp = tmp.path().canonicalize().unwrap();
    let main = repo(&tmp);

    assert!(!main.join("openspec/changes/add-login").exists());
    let login = reserve(&main, "add-login", "AUTH", "3");
    assert_ok(&login, "sj ids reserve add-login AUTH 3");
    assert_eq!(stdout(&login), "reserved AUTH-005..007 for add-login\n");
    assert!(!main.join("openspec/changes/add-login").exists());

    let out = sj_run(&main, &["spec", "new", "add-login"]);
    assert_ok(&out, "sj spec new add-login");
    let text = stdout(&out);
    assert!(
        text.lines().any(|l| l == "next AUTH-005 (reserved)"),
        "expected `next AUTH-005 (reserved)`: {text:?}"
    );
}

// spec: IDS-048
#[test]
fn ids_048_a_failed_release_doesnt_fail_the_archive() {
    let tmp = tempfile::tempdir().unwrap();
    let tmp = tmp.path().canonicalize().unwrap();
    let main = repo(&tmp);

    // A first reservation creates `.specjutsu/` with its self-ignoring `.gitignore`.
    let first = reserve(&main, "add-login", "AUTH", "3");
    assert_ok(&first, "sj ids reserve add-login AUTH 3");

    // An open change whose tasks are all done.
    put(
        &main,
        "openspec/changes/add-login/specs/auth/spec.md",
        "## ADDED Requirements\n\n### Requirement: Remember\nThe system SHALL remember users.\n\n\
#### Scenario: AUTH-005 Five\n- **WHEN** five\n- **THEN** five holds\n",
    );
    put(
        &main,
        "openspec/changes/add-login/tasks.md",
        "# Tasks\n\n- [x] 1.1 Remember (AUTH-005)\n",
    );
    git(&main, &["add", "-A"]);
    git(&main, &["commit", "-q", "-m", "add-login"]);

    // The reservations file is no longer valid JSON.
    std::fs::write(main.join(".specjutsu/ids.json"), "not json").unwrap();

    let out = sj_run(&main, &["spec", "archive", "add-login"]);
    assert_ok(&out, "sj spec archive add-login");

    assert!(
        !main.join("openspec/changes/add-login").exists(),
        "openspec/changes/add-login is still there"
    );
    let archived: Vec<String> = std::fs::read_dir(main.join("openspec/changes/archive"))
        .expect("openspec/changes/archive exists")
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|n| n.ends_with("-add-login"))
        .collect();
    assert_eq!(
        archived.len(),
        1,
        "expected one dated `*-add-login` folder in changes/archive: {archived:?}"
    );

    let err = String::from_utf8_lossy(&out.stderr);
    assert!(
        err.contains("could not release reserved IDs for add-login"),
        "stderr lacks `could not release reserved IDs for add-login`: {err:?}"
    );
    assert!(
        err.contains("sj ids release add-login"),
        "stderr lacks `sj ids release add-login`: {err:?}"
    );
}

/// The lines `sj spec new <args>` prints in `dir`.
fn spec_new_lines(dir: &Path, args: &[&str]) -> Vec<String> {
    let args: Vec<&str> = ["spec", "new"].iter().chain(args).copied().collect();
    let out = sj_run(dir, &args);
    assert_ok(&out, &format!("sj {}", args.join(" ")));
    stdout(&out).lines().map(str::to_string).collect()
}

// spec: IDS-071
#[test]
fn ids_071_reserve_skips_numbers_that_only_a_task_line_names() {
    let tmp = tempfile::tempdir().unwrap();
    let tmp = tmp.path().canonicalize().unwrap();
    let main = repo(&tmp);

    // Specs hold UI-001..UI-004.
    put(
        &main,
        "openspec/specs/ui/spec.md",
        &AUTH_SPEC.replace("AUTH-", "UI-"),
    );
    // The open change `redesign` plans UI-238..246; no scenario uses them.
    put(
        &main,
        "openspec/changes/redesign/tasks.md",
        "# Tasks\n\n- [ ] 1.1 Header (UI-238..246)\n",
    );

    let out = reserve(&main, "add-menu", "UI", "5");
    assert_ok(&out, "sj ids reserve add-menu UI 5");
    assert_eq!(stdout(&out), "reserved UI-247..251 for add-menu\n");
}

// spec: IDS-072
#[test]
fn ids_072_another_worktrees_task_line_moves_the_next_id() {
    let tmp = tempfile::tempdir().unwrap();
    let tmp = tmp.path().canonicalize().unwrap();
    let main = repo(&tmp);

    // An archived change's task line names AUTH-020, committed before the worktree is added,
    // so both worktrees hold it.
    put(
        &main,
        "openspec/changes/archive/2026-01-01-old-login/tasks.md",
        "# Tasks\n\n- [x] 1.1 Old login (AUTH-020)\n",
    );
    git(&main, &["add", "-A"]);
    git(&main, &["commit", "-q", "-m", "archive old-login"]);
    git(
        &main,
        &[
            "worktree",
            "add",
            "-q",
            "../app-login",
            "-b",
            "spec/add-login",
        ],
    );
    let linked = tmp.join("app-login");
    // The linked worktree's open change `add-login` names AUTH-009 in a task line only.
    put(
        &linked,
        "openspec/changes/add-login/tasks.md",
        "# Tasks\n\n- [ ] 1.1 Remember (AUTH-009)\n",
    );
    git(&linked, &["add", "-A"]);
    git(&linked, &["commit", "-q", "-m", "add-login"]);
    assert!(!main.join("openspec/changes/add-login").exists());

    let lines = spec_new_lines(&main, &["add-logout"]);
    assert!(
        lines.iter().any(|l| l == "next AUTH-010"),
        "expected `next AUTH-010`: {lines:?}"
    );
}

// spec: IDS-073
#[test]
fn ids_073_a_task_line_adds_no_prefix_to_the_list() {
    let tmp = tempfile::tempdir().unwrap();
    let tmp = tmp.path().canonicalize().unwrap();
    let main = repo(&tmp);

    // Specs hold only AUTH-001.
    put(
        &main,
        "openspec/specs/auth/spec.md",
        "## Requirements\n\n### Requirement: Login\nThe system SHALL log users in.\n\n\
#### Scenario: AUTH-001 One\n- **WHEN** one\n- **THEN** one holds\n",
    );
    put(
        &main,
        "openspec/changes/read-names/tasks.md",
        "# Tasks\n\n- [ ] 1.1 Read UTF-8 names (AUTH-009)\n",
    );

    let lines = spec_new_lines(&main, &["add-logout"]);
    assert!(
        lines.iter().any(|l| l == "next AUTH-010"),
        "expected `next AUTH-010`: {lines:?}"
    );
    assert!(
        !lines.iter().any(|l| l.starts_with("next UTF-")),
        "expected no `next UTF-` line: {lines:?}"
    );
}

// spec: IDS-074
#[test]
fn ids_074_a_new_capabilitys_prefix_is_numbered_after_task_lines() {
    let tmp = tempfile::tempdir().unwrap();
    let tmp = tmp.path().canonicalize().unwrap();
    let main = repo(&tmp);

    // No scenario has a UI ID; an open change's task line names UI-246.
    put(
        &main,
        "openspec/changes/redesign/tasks.md",
        "# Tasks\n\n- [ ] 1.1 Header (UI-246)\n",
    );

    let lines = spec_new_lines(&main, &["add-menu", "--capability", "ui"]);
    let ui: Vec<&String> = lines.iter().filter(|l| l.starts_with("next UI-")).collect();
    assert_eq!(ui, ["next UI-247"], "printed: {lines:?}");
}

/// Every number `.specjutsu/ids.json` in `dir` holds for `change` and `prefix`, however its
/// reservations split them, in order and with repeats kept.
fn held_numbers(dir: &Path, change: &str, prefix: &str) -> Vec<u64> {
    let mut numbers: Vec<u64> = held(dir, change, prefix)
        .into_iter()
        .flat_map(|(from, to)| from..=to)
        .collect();
    numbers.sort_unstable();
    numbers
}

// spec: IDS-075
#[test]
fn ids_075_a_repeated_reserve_prints_the_numbers_already_held() {
    let tmp = tempfile::tempdir().unwrap();
    let tmp = tmp.path().canonicalize().unwrap();
    let main = repo(&tmp);

    let first = reserve(&main, "add-login", "AUTH", "3");
    assert_eq!(stdout(&first), "reserved AUTH-005..007 for add-login\n");
    // add-login's task line names its reserved numbers; no scenario uses them.
    put(
        &main,
        "openspec/changes/add-login/tasks.md",
        "# Tasks\n\n- [ ] 1.1 Remember (AUTH-005..007)\n",
    );

    let again = reserve(&main, "add-login", "AUTH", "3");
    assert_ok(&again, "sj ids reserve add-login AUTH 3");
    assert_eq!(stdout(&again), "reserved AUTH-005..007 for add-login\n");
    assert_eq!(held(&main, "add-login", "AUTH"), vec![(5, 7)]);

    let fewer = reserve(&main, "add-login", "AUTH", "2");
    assert_ok(&fewer, "sj ids reserve add-login AUTH 2");
    assert_eq!(stdout(&fewer), "reserved AUTH-005..006 for add-login\n");
    assert_eq!(held(&main, "add-login", "AUTH"), vec![(5, 7)]);
}

// spec: IDS-076
#[test]
fn ids_076_only_the_shortfall_is_newly_reserved() {
    let tmp = tempfile::tempdir().unwrap();
    let tmp = tmp.path().canonicalize().unwrap();
    let main = repo(&tmp);

    let login = reserve(&main, "add-login", "AUTH", "3");
    assert_eq!(stdout(&login), "reserved AUTH-005..007 for add-login\n");
    let logout = reserve(&main, "add-logout", "AUTH", "2");
    assert_eq!(stdout(&logout), "reserved AUTH-008..009 for add-logout\n");

    git(
        &main,
        &[
            "worktree",
            "add",
            "-q",
            "../app-login",
            "-b",
            "spec/add-login",
        ],
    );
    let linked = tmp.join("app-login");
    // add-login's delta spec, in the linked worktree only, uses AUTH-005 and AUTH-006.
    put(
        &linked,
        "openspec/changes/add-login/specs/auth/spec.md",
        "## ADDED Requirements\n\n### Requirement: Remember\nThe system SHALL remember users.\n\n\
#### Scenario: AUTH-005 Five\n- **WHEN** five\n- **THEN** five holds\n\n\
#### Scenario: AUTH-006 Six\n- **WHEN** six\n- **THEN** six holds\n",
    );
    git(&linked, &["add", "-A"]);
    git(&linked, &["commit", "-q", "-m", "add-login"]);
    assert!(!main.join("openspec/changes/add-login").exists());

    let out = reserve(&main, "add-login", "AUTH", "3");
    assert_ok(&out, "sj ids reserve add-login AUTH 3");
    assert_eq!(
        stdout(&out),
        "reserved AUTH-007..007 for add-login\nreserved AUTH-010..011 for add-login\n"
    );
    assert_eq!(
        held_numbers(&main, "add-login", "AUTH"),
        vec![5, 6, 7, 10, 11]
    );
}

// spec: IDS-078
#[test]
fn ids_078_numbers_from_two_reservations_print_as_one_range() {
    let tmp = tempfile::tempdir().unwrap();
    let tmp = tmp.path().canonicalize().unwrap();
    let main = repo(&tmp);

    let first = reserve(&main, "add-login", "AUTH", "3");
    assert_eq!(stdout(&first), "reserved AUTH-005..007 for add-login\n");

    let out = reserve(&main, "add-login", "AUTH", "5");
    assert_ok(&out, "sj ids reserve add-login AUTH 5");
    assert_eq!(stdout(&out), "reserved AUTH-005..009 for add-login\n");
    assert_eq!(
        held_numbers(&main, "add-login", "AUTH"),
        vec![5, 6, 7, 8, 9]
    );
}

proptest::proptest! {
    #![proptest_config(proptest::prelude::ProptestConfig { cases: 12, ..Default::default() })]

    // spec: IDS-077
    #[test]
    fn ids_077_parallel_reservations_for_one_change_share_its_numbers(
        count in 2usize..=8,
        stale_lock in proptest::bool::ANY,
    ) {
        let tmp = tempfile::tempdir().unwrap();
        let tmp = tmp.path().canonicalize().unwrap();
        let main = repo(&tmp);
        if stale_lock {
            // A lock left by a crashed run, older than the 60 s after which it is stale.
            put(&main, ".specjutsu/.gitignore", "*\n");
            put(&main, ".specjutsu/ids.lock", "");
            let lock = std::fs::File::options()
                .write(true)
                .open(main.join(".specjutsu/ids.lock"))
                .unwrap();
            lock.set_modified(std::time::SystemTime::now() - std::time::Duration::from_secs(600))
                .unwrap();
        }
        let bin = assert_cmd::cargo::cargo_bin("sj");

        // Start every run before waiting on any of them.
        let runs: Vec<std::process::Child> = (0..count)
            .map(|_| {
                Std::new(&bin)
                    .args(["ids", "reserve", "add-login", "AUTH", "3"])
                    .current_dir(&main)
                    .stdout(std::process::Stdio::piped())
                    .stderr(std::process::Stdio::piped())
                    .spawn()
                    .unwrap()
            })
            .collect();
        let outs: Vec<std::process::Output> = runs
            .into_iter()
            .map(|child| child.wait_with_output().unwrap())
            .collect();

        let failed: Vec<String> = outs
            .iter()
            .filter(|out| out.status.code() != Some(0))
            .map(|out| String::from_utf8_lossy(&out.stderr).into_owned())
            .collect();
        proptest::prop_assert!(
            failed.len() < outs.len(),
            "no run exited 0 (stale lock: {stale_lock}): {failed:?}"
        );
        if !stale_lock {
            proptest::prop_assert!(failed.is_empty(), "runs failed: {failed:?}");
        }

        let printed: Vec<String> = outs
            .iter()
            .filter(|out| out.status.code() == Some(0))
            .map(stdout)
            .collect();
        proptest::prop_assert!(
            printed.iter().all(|text| text == &printed[0]),
            "{count} runs printed different ranges (stale lock: {stale_lock}): {printed:?}"
        );
        let range = printed_range(printed[0].trim_end(), "add-login");
        proptest::prop_assert!(range.is_some(), "printed {:?}", printed[0]);
        let (from, to) = range.unwrap();
        let numbers = held_numbers(&main, "add-login", "AUTH");
        proptest::prop_assert_eq!(numbers.len(), 3, "ids.json holds {:?} for add-login", &numbers);
        proptest::prop_assert_eq!(
            numbers,
            (from..=to).collect::<Vec<u64>>(),
            "the runs printed {:?} but ids.json holds otherwise", &printed[0]
        );
    }
}
