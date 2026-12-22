## Why

`sj usage --session <id>` now fails when the id matches no session. The orchestrator's
`usage.md` ("Without usage") treats every failure of `sj usage` alike: it holds no feature for the
token budget and tells the user it can't be checked, for the whole batch. So one feature whose
session id isn't in the transcripts turns the budget off for all the others.

**Root cause:** the section was written when an unknown id printed zero totals and exited 0, so "fails"
could only mean that the command itself doesn't work. The new error means one id is unknown.

Kind: bug

Size: small

## Current Behaviour

With `usage = true` and a `token_budget`, `sj usage --json --session <id>` prints `error   no Claude
Code session <id> in this repository's transcripts; check --session` for one of three features. The
orchestrator says the budget can't be checked and holds none of the three.

## Expected Behaviour

It names that feature to the user once, doesn't hold it, keeps checking the other two, and tries it
again on the next wake, because a session that has just started may have no transcript yet. It writes
`no usage` only if the id is still unknown when the usage is recorded (SKILL-166).

## Unchanged Behaviour

A missing `sj usage` command, or one that fails in any other way, still turns usage off for the whole
batch (SKILL-143), and a feature over the budget is still held (SKILL-144). Neither scenario changes.

## Impact

`skills/sj-orchestrate/usage.md` and its generated copies, `crates/sj-adapters/tests/orchestrate.rs`,
`README.md` and `CHANGELOG.md`.
