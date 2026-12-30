## Context

`sj` has no command that shows a result on a project with no specs. The loop was run by hand on
2026-12-29 to check that a demo can use the real commands end to end:

- A Node project with a `junit` suite
  (`command = "node --test --test-reporter=junit --test-reporter-destination=report.xml"`,
  `report = "report.xml"`), on Node v22.21.1, macOS arm64, `sj 0.10.0 (c54f540)`.
- `sj spec check`, `sj status`, a red `sj test` (0.3 s), a green `sj test`, `sj task done`,
  `sj verify`, `sj spec archive` and `sj gate --base <first commit>` gave
  `gate: pass — 2 scenarios proven (2 red:assert)` (1.8 s).
- With that commit as the base, a commit that deleted one test gave `gate: fail — 1 problem` and
  `fail    removed-test test/auth.test.js › AUTH-001 rejects an expired token`.
- `sj gate` fails a finished change that isn't archived, so the demo archives before the gate.
- A fresh crate's first `cargo test` took 0.8 s and left a 1.5 MB `target/`.

## Goals / Non-Goals

**Goals:**

- One command, no setup, a visible result in a few seconds.
- Every `sj` line the user sees is printed by the real command, not by the demo.
- Show the refusal as well as the pass: that is what the gate is for.

**Non-Goals:**

- No `--json`. The demo is for a person reading a terminal.
- No agent, adapter or hook is installed in the project. `sj-onboard` stays the walkthrough inside
  a user's own project.
- The README's recorded terminal image is not regenerated from `sj demo` in this change.
- No pytest, vitest or Jest project. Two runners cover the machines the demo needs to reach.

## Decisions

1. **A real runner, not a built-in one.** The project's tests run with cargo or Node.
   Rejected: a hidden `sj` subcommand that acts as the test runner, so the demo needs nothing but
   `sj`. The tests would then be ones `sj` grades itself, which is the thing the product says not
   to trust. Rejected: printing a recorded session; it proves nothing on the user's machine.
2. **cargo first, then Node 22 or later.** cargo is `sj`'s native runner and prints the shortest
   failures. Node is on most machines that run coding agents, needs no install step for its
   built-in runner, and writes JUnit XML. Node 22 is the version the sample was taken on; older
   versions were not checked, so they are refused. Rejected: Node first, because its failure text
   is longer (see Risks).
3. **Checks come first, in a fixed order.** `--dir` is checked first (absent or empty), then git
   (`git --version` runs), then the runner: cargo counts when `cargo --version` runs, Node when
   `node --version` prints major version 22 or more. All three are looked up with
   `sj_core::doctor::on_path`, which honours `PATHEXT`, and the path it returns is the one
   started: on Windows a plain `Command::new("node")` finds `node.exe` but not a `node.cmd`
   shim. `crates/sj-core/src/run/suite.rs` does the same for suite commands. The first failure
   ends the command with exit code 2 before any file is written.
4. **Each step starts the running binary again** (`std::env::current_exe()`), with the project as
   its working folder, and the demo prints what the step printed. Rejected: calling the commands'
   functions in the same process. Several of them end the process themselves, and a second code
   path could drift from what the real command prints.
5. **The demo checks each step's exit code and its result line**, such as
   `test: fail — 2 failed, 0 passed`. An exit code alone can't tell a failing test from a build
   that never ran. On a mismatch it stops, names the step and the line it expected, prints the
   project's path and exits 1.
6. **The project is left in place.** By default it is a new `sj-demo-<random>` folder under
   `std::env::temp_dir()`; `--dir` names another, which must be absent or empty. The `project `
   line prints an absolute path that is not canonicalized, so it has no `\\?\` prefix on
   Windows and keeps `/var` as it is on macOS. Rejected:
   deleting it at the end. The folder is the result the user can open, and deleting needs its own
   handling on Windows, where a file another process holds open can't be removed (P2).
7. **The steps.** The demo writes the project, with the function under test present but not
   implemented, and commits it on `main`. The stub has to be on `main`: when only the branch adds
   it, the base doesn't build the tests and the gate prints `2 red:compile`, not `2 red:assert`
   (the plan review ran both). On a branch `add-token-check` it adds only the change (proposal,
   delta spec with `AUTH-001` and `AUTH-002`, one task) and the two tests. Then:
   `sj spec approve`, `sj status`, `sj test` (red), write the code, `sj test` (green),
   `sj task done`, `sj verify`, `sj spec archive`, commit, `sj gate --base main` (pass). It then
   moves `main` to that commit, as a merge would, deletes the `AUTH-001` test on a branch
   `speed-up`, commits, and runs `sj gate --base main` (fail). File and git steps print as lines
   starting `# `.
8. **Every child process gets the demo's git settings through its environment**, the `sj` steps
   as well as the demo's own git commands: `GIT_CONFIG_COUNT` with `GIT_CONFIG_KEY_n` and
   `GIT_CONFIG_VALUE_n` for a fixed `user.name` and `user.email`, `commit.gpgsign=false` and a
   `core.hooksPath` that holds no hooks. Rejected: `-c` on the demo's own git commands only.
   `sj gate` runs its own `git worktree add`, and the plan review saw a global `post-checkout`
   hook run there. Nothing is written to the user's git config.
9. **Every child process has the git variables that name a repository removed**: the ones
   `PLACE_VARS` and `OBJECT_VARS` list in `crates/sj-core/src/git.rs` (`GIT_DIR`,
   `GIT_WORK_TREE`, `GIT_INDEX_FILE` and the rest). Those lists are private today; task 1.1
   makes them public in `sj-core` so the demo reads one list, not a copy. Inside a git hook, or under a tool that sets
   them, the demo's `git init` and commits would otherwise act on the user's own repository.
10. **The cargo project's `Cargo.toml` has an empty `[workspace]` table.** Without it,
   `--dir try-sj` inside a Rust workspace stops with ``current package believes it's in a
   workspace when it's not`` (the plan review reproduced it).
11. **New capability `demo`, prefix `DEMO`.** Rejected: adding the scenarios to `loop`, whose
   purpose is answering the agent's questions inside a project.

## Risks / Trade-offs

- **Node's failure text is long.** A thrown error prints several lines of Node's own detail under
  each `fail` line. With `Error.stackTraceLimit = 0` at the top of the test file it is one line
  per test (checked on v22.21.1). The cargo project needs no such line.
- **Tests must not need Node.** The Node scenarios (DEMO-014 to DEMO-017) run with a fake `node`
  on the `PATH` that prints a version and writes a report. Its red and green reports are copies
  of real Node 22 reports, saved under `crates/sj-cli/tests/fixtures/demo/`, so the tests read
  what the real runner writes. The fake is a shell script on Unix and a `node.cmd` on Windows, so
  these scenarios run on all three systems; the existing `fake_bin` helpers are Unix-only. It
  picks the red or the green report by whether `src/auth.js` still holds the stub, so the gate's
  run on the base is red.
- **Tests control the environment (P10).** Each test sets `PATH` and `GIT_CONFIG_GLOBAL`, points
  the temporary folder (`TMPDIR`, `TMP`, `TEMP`) at its own folder, and clears `CARGO`,
  `GITHUB_ACTIONS` and `CI`. `cargo test` sets `CARGO`, and `sj`'s cargo runner reads it, so a
  test that removes cargo from the `PATH` must clear it too.
- **Test time.** A full cargo run takes about 6 s (the plan review timed it). Scenarios DEMO-001
  to DEMO-004 and DEMO-006 can assert on one shared run.
- **Task 1.1 is large.** Writing to the temporary folder, the git settings and the git check all
  sit on the path the first passing run needs, so their scenarios would be green before a later
  task started. They are in task 1.1 so each has a red run.
- **Old git.** `GIT_CONFIG_COUNT` needs git 2.31 (March 2021) or later. An older git ignores
  it, so a user with no git identity gets a failed commit, and the demo stops there with its
  `demo: failed` line.
- **The folder stays.** A cargo project leaves about 1.5 MB in the temporary folder. The last
  lines say where it is.
- **"Every command takes `--json`"** is in `README.md` and `site/index.html`. It is already
  untrue for `sj init`, `sj doctor`, `sj watch` and `sj completions`, so this change neither fixes
  nor worsens it.
- **`sj-onboard` uses `DEMO-001` as its toy ID** in a user's project. It reads `principles.md`
  first, and this repository's lists its prefixes, so the two don't meet here.
