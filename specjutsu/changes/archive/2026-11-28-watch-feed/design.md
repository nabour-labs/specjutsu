## Context

`sj status`, `sj view` and `sj ledger` already answer "where does the change stand", but only when someone runs them. A developer steering an agent wants to glance at a terminal and see the work move: tests going red and green, tasks closing, files being edited, and early signs that the agent has left the task or is stuck. Everything needed is on disk: `.specjutsu/ledger/runs.jsonl` (one JSON record per test result, with `ts`, `ids` and `result`), the change's `tasks.md`, and the git work tree.

## Goals / Non-Goals

**Goals:**

- A live feed that works with every agent, with or without hooks.
- Early warnings for the two failure modes the evidence shows: edits outside the task's files, and a scenario that keeps failing.
- Scope declared at plan time, where a reviewer can check it.

**Non-Goals:**

- Stopping or steering the agent. Watch only informs the human; checkpoint tasks and agent-side scope warnings are later changes.
- Telling agent edits from human edits.
- A TUI, web page or desktop notifications.
- Watching more than one change at a time.

## Decisions

- **Poll files instead of tailing a hook event log.** Each poll reads ledger lines past the last byte offset, re-parses `tasks.md`, and runs `git --no-optional-locks status --porcelain -z` and hashes the content of each listed path. Rejected: having hooks and commands append to an event log. That gives exact attribution, but only for agents with hooks, and it touches all nine adapters. Polling every 2s is cheap: the ledger read is incremental, and only dirty files are hashed.
- **Edits are content changes between polls.** A path is reported when its content hash differs from the previous poll, including when it newly appears in `git status`. A path that leaves `git status` (committed, reverted or deleted) is reported only when its content on disk differs from the last fingerprint, so a commit doesn't replay its files. The first poll records a baseline and prints nothing, so a tree that was already dirty doesn't flood the feed. Rejected: mtime comparison, which misses an edit that restores the same mtime and is unreliable on some Windows file systems.
- **`Files:` lives in tasks.md, directly under the group heading.** It sits next to the tasks it scopes, and the tasks parser already reads groups. Rejected: a `## Files` section in design.md, which would have to be matched to groups by number and drifts from tasks.md when groups are renumbered.
- **Implicit scope: the change's own folder and the linked tests' files.** Writing specs and the task's own tests is part of every task; listing them in every group would be noise. Linked test files come from the same trace used by `sj test <ID>`.
- **The current group is the group of the first unchecked task**, the same task `sj next` picks.
- **Stuck = the last `stuck_after` records for an ID are all not `passed`** (`failed`, `build-failed` or `ignored`). It is reported once per streak, so a long red phase gives one warning, not one per run.
- **A testable core.** `agent_loop::watch` exposes `WatchState::poll(&mut self) -> Result<Vec<Line>>`, which reads the ledger, tasks.md and work tree itself but never sleeps or prints; the CLI loop sleeps, prints and handles Ctrl-C. Scenarios are tested on the core by writing successive ledger, tasks and tree states into a temporary project between polls, plus CLI tests for the exit-2 cases.
- **A hidden `sj watch --polls <N>` flag bounds the loop for one end-to-end test.** LOOP-048 is about what the command as a whole does (it starts no test command and writes no ledger or gain record), so it runs the real binary for 3 polls. The flag is hidden from help and is not a user feature. Rejected: testing it only on the core, which can't show that the CLI loop itself starts nothing.
- **Several open changes are an error, not a merged feed.** Each change normally lives in its own worktree; merging feeds would make the scope check ambiguous.
- **`git status` takes no index lock.** Watch runs `git --no-optional-locks status`, so polling next to an agent never makes the agent's `git add` or `git commit` fail on `.git/index.lock`. Rejected: plain `git status`, which refreshes the index and takes the lock every poll.
- **Ctrl-C exits 0 through a small platform handler.** On unix, sj-cli registers a SIGINT handler with `libc` that calls `_exit(0)`; on Windows, `SetConsoleCtrlHandler` from `windows-sys` exits 0 on Ctrl-C and Ctrl-Break. Both crates were already in Cargo.lock as transitive dependencies, so they add direct dependencies but no new packages. Each handler is one `unsafe` call, kept in `main.rs`. Rejected: the `ctrlc` crate, which would add a package for the same two calls.

## Principles

- **Commit the failing test first:** commit `9800507` (`fix(LOOP-045): edit paths are relative to the project root`) added the subfolder-root test and its fix in one commit, without a red commit first. The fix was found in review after LOOP-045 was already green, and the test was checked to fail without the fix before committing; the scenario's own red-before-green is in the ledger.
- **Must work on Windows, macOS and Linux:** the Windows Ctrl-C handler could not be compiled or run on the development machine (a C dependency needs a cross toolchain); the handler alone was checked against the `x86_64-pc-windows-gnu` target in a scratch crate. CI on Windows is the real check.

## Risks / Trade-offs

- [Large dirty trees make each poll hash many files] → Only paths in `git status` are hashed, and files over 4 MiB are compared by size and mtime. `--interval` lets big repos poll less often.
- [Files changed between a change's creation and the first poll that finds it are taken as the baseline and not reported] → Accepted: those are mostly the change's own proposal files, which are always in scope; everything edited after that poll is reported.
- [An edit made and undone within one interval is missed] → Accepted: the feed is for direction, not an audit. `sj audit` and the gate stay the record.
- [Globs written badly at plan time flag good edits] → The warning names the group and its globs, so the fix is obvious, and `sj spec validate` catches empty or misplaced lines.
- [Unicode ⚠ in terminals without UTF-8] → Same approach as other `sj` output; Rust writes UTF-16 to a Windows console, so no fallback is needed.
- [Watch starts while a scenario is already stuck] → The streak was complete at baseline, so it is not reported; the next `passed` record starts a new streak. Documented in the manual.
