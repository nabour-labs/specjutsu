## Why

Red-first is enforced locally by each agent's pre-edit hook (`sj hook <agent> pre-edit`,
`sj hook check-edit`). Those hooks load only when the agent session starts inside the
repository. A user started a session in another folder: the hook never fired once, nothing said
so, and a whole feature was written with no test-first check. The CI gate still catches a test
that passes on base (GATE-007), but by then the order of work is lost and the agent was never
steered.

Nothing records that a hook ran, so `sj` cannot tell a silent hook from a clean one. The agent
still runs `sj status`, `sj next` and `sj verify` whatever folder it started in, so those
commands can say so.

## What Changes

- Every pre-edit decision on a source file (all agents' hooks and `sj hook check-edit`) appends
  the file's path to a trace in the git directory of the work tree that holds it:
  `<git-dir>/specjutsu/edits`. Writing the trace never changes the decision or blocks.
- `sj verify` prints a `notice` line for each source file changed since the merge-base that the
  trace does not hold, or one line saying the edit hook has never run in this work tree. Notices
  are not problems: `verify: ok` and the exit code are unchanged.
- `sj status` and `sj next` print one `notice:` line with the count and up to three paths.
- No notice when no agent with a pre-edit hook is installed (`sj doctor` shows no `: hook` line).

## Capabilities

### Modified Capabilities

- `adapters`: ADDED requirement, the pre-edit decision records what it judged.
- `loop`: ADDED requirement, verify, status and next report source edits the hook never saw.

## Impact

- `crates/sj-core/src/hook.rs` (`decide` writes the trace; the trace reader and notice, using
  `sj_adapters::enforcement::levels` to tell whether a hook is installed).
- `crates/sj-core/src/git.rs` (a root-relative changed-file list for the notice),
  `crates/sj-core/src/agent_loop/verify.rs`, `crates/sj-cli/src/main.rs` (status, next and verify
  output).
- Docs in `site/manual.html`, `CHANGELOG.md`.
- A follow-up change, `git-pre-commit-hook`, adds an opt-in git pre-commit as an enforcing
  backstop.
