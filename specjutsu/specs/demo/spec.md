# demo Specification

## Purpose
Show the whole loop on a real project with one command and no setup, so a new user sees a proven change pass the gate, and a deleted test refused, before installing anything in their own project.

## Requirements

### Requirement: One command shows the loop
`sj demo` SHALL write a project with one change, `add-token-check`, of two scenarios, `AUTH-001`
and `AUTH-002`, run the loop's commands on it with the running binary, and print each command on a
line starting `$ sj `, followed by that command's own output. It SHALL exit 0 when every command
printed the result the demo expects, and otherwise stop at that command and exit 1.

#### Scenario: DEMO-001 A proven change passes the gate
- **WHEN** `sj demo --runner cargo` runs where `git` and `cargo` are on the `PATH`
- **THEN** stdout holds these lines in this order: `test: fail — 2 failed, 0 passed`, `test: pass — 2 passed`, `verify: ok` and `gate: pass — 2 scenarios proven (2 red:assert)`, and the exit code is 0

#### Scenario: DEMO-002 Each command is printed before its output
- **WHEN** `sj demo --runner cargo` runs
- **THEN** the stdout lines that start with `$ sj ` start, in order, with `$ sj spec approve add-token-check`, `$ sj status`, `$ sj test`, `$ sj test`, `$ sj task done add-token-check 1.1`, `$ sj verify`, `$ sj spec archive add-token-check`, `$ sj gate --base main` and `$ sj gate --base main`
- **AND** the line `test: fail — 2 failed, 0 passed` comes after the first `$ sj test` line and before the second

#### Scenario: DEMO-003 The gate refuses a deleted test
- **WHEN** `sj demo --runner cargo` runs
- **THEN** after the second `$ sj gate --base main` line, stdout holds `gate: fail — 1 problem` and a line that starts with `fail    removed-test` and names the test `auth_001_rejects_expired_token`
- **AND** the exit code is 0, because the demo expects that refusal

#### Scenario: DEMO-004 It ends with the result, the project and a next step
- **WHEN** `sj demo --runner cargo` runs
- **THEN** the last three lines of stdout are a line starting `demo: ok`, a line starting `project ` followed by the project folder's path, and a line starting `hint    ` that names `sj init --agents`

#### Scenario: DEMO-005 A step with another result stops the demo
- **WHEN** `sj demo --runner cargo` runs and the project's first `sj test` can't build the tests, so it doesn't print `test: fail — 2 failed, 0 passed`
- **THEN** stdout holds that command's output, then a line starting ``demo: failed at `sj test` `` that quotes the expected line, then the `project ` line
- **AND** no `$ sj ` line follows the failed command, and the exit code is 1

### Requirement: The project is left for the user
`sj demo` SHALL write the project into a new folder whose name starts with `sj-demo-` under the
system's temporary folder, or into the folder `--dir` names, and SHALL leave it there. It SHALL
write nothing into the current folder. The `project ` line SHALL print the folder's absolute
path. `--dir` SHALL accept a folder that is absent or empty, and SHALL refuse, with exit code 2
and before anything is written, a folder that holds anything and a path that is a file.

#### Scenario: DEMO-006 The project is left in the temporary folder
- **WHEN** `sj demo --runner cargo` runs without `--dir`
- **THEN** the folder on the `project ` line exists, its name starts with `sj-demo-`, and its parent is the system's temporary folder once links in both paths are resolved
- **AND** it holds `specjutsu.toml` and a `specjutsu/specs/auth/spec.md` that names `AUTH-001` and `AUTH-002`

#### Scenario: DEMO-007 The current folder is untouched
- **WHEN** `sj demo --runner cargo` runs without `--dir` in a folder that holds one file, `notes.txt`
- **THEN** the exit code is 0, the folder on the `project ` line is not inside the current folder, and the current folder still holds only `notes.txt`, with the same bytes

#### Scenario: DEMO-008 --dir chooses the folder, also inside a cargo workspace
- **WHEN** `sj demo --runner cargo --dir try-sj` runs in a folder whose `Cargo.toml` is `[workspace]` with `members = []`, and `try-sj` does not exist
- **THEN** `try-sj/specjutsu.toml` exists, the `project ` line is an absolute path whose last part is `try-sj`, stdout holds `gate: pass — 2 scenarios proven (2 red:assert)`, and the exit code is 0

#### Scenario: DEMO-009 --dir accepts an empty folder
- **WHEN** `sj demo --runner cargo --dir try-sj` runs and `try-sj` is an empty folder
- **THEN** `try-sj/specjutsu.toml` exists and the exit code is 0

#### Scenario: DEMO-010 A folder that holds files is refused
- **WHEN** `sj demo --runner cargo --dir try-sj` runs where `git` and `cargo` are on the `PATH` and `try-sj` holds one file, `keep.txt`
- **THEN** the exit code is 2, stderr says `sj: demo: try-sj is not empty`, stdout has no `$ sj ` line, and `try-sj` still holds only `keep.txt`

#### Scenario: DEMO-011 A file is refused
- **WHEN** `sj demo --runner cargo --dir try-sj` runs where `git` and `cargo` are on the `PATH` and `try-sj` is a file
- **THEN** the exit code is 2, stderr says `sj: demo: try-sj is not a folder`, and `try-sj` has the same bytes

### Requirement: The demo uses a real test runner
The project's tests SHALL run with cargo or with Node's built-in test runner. `--runner cargo` and
`--runner node` pick one. Without `--runner`, `sj demo` SHALL use cargo when `cargo` is on the
`PATH`, and otherwise Node when `node --version` prints version 22 or later. When `git`, or the
runner it needs, is missing, it SHALL exit 2 before it writes anything.

#### Scenario: DEMO-012 cargo is used when both are installed
- **WHEN** `sj demo` runs without `--runner` where `git`, `cargo` and Node 22 are on the `PATH`
- **THEN** the project holds `Cargo.toml` and no `package.json`, and the exit code is 0

#### Scenario: DEMO-013 git is missing
- **WHEN** `sj demo --runner cargo` runs where `cargo` is on the `PATH` and `git` is not
- **THEN** the exit code is 2, stderr says `sj: demo needs git on the PATH`, and no `sj-demo-` folder is added to the temporary folder

#### Scenario: DEMO-014 Node is used when cargo is missing
- **WHEN** `sj demo` runs without `--runner` where Node 22 and `git` are on the `PATH` and `cargo` is not
- **THEN** the project holds `package.json` and no `Cargo.toml`, stdout holds `gate: pass — 2 scenarios proven (2 red:assert)`, and the exit code is 0

#### Scenario: DEMO-015 --runner node wins over an installed cargo
- **WHEN** `sj demo --runner node` runs where `git`, `cargo` and Node 22 are on the `PATH`
- **THEN** the project holds `package.json` and no `Cargo.toml`, and the exit code is 0

#### Scenario: DEMO-016 No usable runner
- **WHEN** `sj demo` runs without `--runner` where `git` is on the `PATH`, `cargo` is not, and `node --version` prints `v20.11.0`
- **THEN** the exit code is 2, stderr says `sj: demo needs cargo, or Node 22 or later, on the PATH`, and no `sj-demo-` folder is added to the temporary folder

#### Scenario: DEMO-017 The named runner is missing
- **WHEN** `sj demo --runner node` runs where `git` and `cargo` are on the `PATH` and `node --version` prints `v20.11.0`
- **THEN** the exit code is 2 and stderr says `sj: demo: --runner node needs Node 22 or later on the PATH`

### Requirement: The user's git settings and repository are left alone
Every git command the demo causes, its own and those the `sj` steps run, SHALL NOT need the
user's git identity, SHALL NOT sign or run the user's hooks, and SHALL act only on the demo's
project.

#### Scenario: DEMO-018 Signing and hooks in the global git config
- **WHEN** `sj demo --runner cargo` runs with a global git config that has no `user.name` or `user.email`, sets `commit.gpgsign` to `true`, and sets `core.hooksPath` to a folder whose `pre-commit` hook exits 1 and whose `post-checkout` hook writes a marker file
- **THEN** stdout holds `gate: pass — 2 scenarios proven (2 red:assert)`, the exit code is 0, and the marker file does not exist

#### Scenario: DEMO-019 Git variables that point at another repository
- **WHEN** `sj demo --runner cargo` runs with `GIT_DIR`, `GIT_WORK_TREE` and `GIT_INDEX_FILE` set to another repository that has one commit on `main`
- **THEN** the exit code is 0, and that repository still has the same single commit, the same branches and the same index file bytes
