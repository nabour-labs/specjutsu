## Why

A developer hands a large task to an agent and only sees the result when the agent stops, often an hour later. When the agent misread the goal, wandered into files the task never needed, or kept failing the same test, that hour is lost. The evidence that would have shown it early already exists on disk (the ledger, the task checkboxes and the work tree), but nothing puts it in front of the developer while the agent works, so they can't steer in time.

`sj watch` is a live terminal feed of that evidence. It prints one line per test result, finished task and edited file. It warns when an edit falls outside the files the current task group says it needs, and when a scenario stays red run after run. It reads files only, so it works with every agent, hooks or not.

## What Changes

- New command `sj watch [<change>] [--interval <seconds>]`: polls the ledger, `tasks.md` and `git status` and prints one timestamped line per new test result, checked task and edited file.
- Out-of-scope warning: a task group in `tasks.md` may carry a `Files:` line of globs; an edited file outside the current group's globs, the change's own folder and the files of the task's linked tests prints a `⚠ out of scope` line.
- Stuck warning: a scenario whose last 5 recorded runs failed prints `⚠ stuck` once. `[watch] stuck_after` in `specjutsu.toml` changes the count.
- `sj next` prints the current group's `Files:` line, so the agent sees its scope too.
- `sj spec validate` reports a `Files:` line with no globs or outside a task group.
- The sj-propose skill tells the agent to write a `Files:` line under each task group.

## Capabilities

### New Capabilities

### Modified Capabilities

- `loop`: `sj watch`; `sj next` shows the group's `Files:` line.
- `authoring`: `sj spec validate` checks `Files:` lines.
- `config`: `[watch] stuck_after`.
- `skills`: sj-propose names the `Files:` line.

## Impact

- `crates/sj-core/src/agent_loop/` gains a `watch` module (polling state and line formatting); `next.rs` prints the `Files:` line.
- `crates/sj-core/src/authoring/validate.rs` and the tasks parser learn the `Files:` line.
- `crates/sj-core/src/config.rs` gains the `[watch]` table.
- `crates/sj-cli/src/main.rs` gains the `watch` subcommand.
- `skills/sj-propose/SKILL.md` and the `tasks.md` template mention `Files:`.
- Docs: README, `site/manual.html`, CHANGELOG.
- Dependencies: glob matching uses `globset` and timestamps use `chrono`, both already in `sj-core`. sj-cli gains `libc` (unix) and `windows-sys` (Windows) as direct dependencies for the Ctrl-C handler; both were already in Cargo.lock.
