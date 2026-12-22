## Why

`sj gate --since <commit>` fails with `no red commit <ID>` when a `feat(<IDs>): …` subject names a
scenario that no earlier `test(<ID>): red` commit names. The usual case is a `[keep]` scenario
named beside a changed one. This repository's CI runs that check on its whole history. Once such a
commit is pushed, only rewriting history fixes it: PR 244 needed a force-push.

Nothing warns before the push. `sj verify` prints `verify: ok`, `sj gate --base` passes, and the
opt-in commit-msg hook accepts a `feat` commit for a `[keep]` scenario on purpose (ADAPT-096),
because it asks for a red *run*, not a red *commit*.

## What Changes

- `sj verify` reports each unpushed `feat(<IDs>)` commit that names an ID with no earlier red
  commit, as `no-red-commit <IDs> (<commit> <subject>)` with a fix line. It is a problem in `guided`
  and `strict` mode and a warning in `advisory`.
- Commits on the base branch or on any remote branch are never reported, so nothing already pushed
  starts to fail.
- On a shallow clone, where the red commit may be out of reach, it prints a note instead.
- The implementer and single prompts, their agent files, `sj-apply` and `sj-debug` say to name only
  IDs with a red commit in a `feat` subject, and what to write for a `[keep]` scenario instead.
  `sj-apply` and `sj-finish` run `sj verify` before each push.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `loop`: `sj verify` checks unpushed commits for a red commit.
- `skills`: what a `feat` subject may name.

## Impact

`crates/sj-core/src/agent_loop/verify.rs`, the history reading in `crates/sj-core/src/gate.rs`, and
the output of `sj verify` in `crates/sj-cli/src/main.rs`; `skills/sj-apply/`, `skills/sj-finish/`,
`skills/sj-debug/`, the
agent files `sj-implement.md` and `sj-single.md`, and their copies; README, manual and changelog.

A project that never runs `sj gate --since` gets the check too. Its fix is to reword a commit that
nobody else has yet.
