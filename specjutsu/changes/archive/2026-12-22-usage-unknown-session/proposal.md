## Why

`sj usage --session <id>` for a session that has no transcript prints `no usage recorded for the
selected work` and exits 0; with `--json` it prints zero totals and exits 0. `sj-orchestrate` reads
each feature's tokens that way for its `token_budget` (`skills/sj-orchestrate/usage.md`), so a
session id it can't find looks like a feature that used 0 tokens, and the budget check passes
without a word.

**Root cause:** `usage_cmd` in `crates/sj-cli/src/main.rs` checks only the change name against the
transcripts. The `--session` ids go straight to `usage::select`, which filters calls, so a session
that doesn't exist and a session with no matching call both end as an empty list. `Loaded` doesn't
keep which sessions the source read either, so nothing after it could tell them apart.

**Why the tests missed it:** LOOP-166 selects only sessions that exist, LOOP-164 covers an unknown
change and LOOP-169 an empty branch. No scenario passes an unknown `--session`.

Kind: bug

Size: small

## Current Behaviour

- `sj usage --session ghost` prints `no usage recorded for the selected work` on stdout and exits 0.
- `sj usage --session ghost --json` prints a report with zero totals and exits 0.
- `sj usage --session s1 --session ghost` reports `s1` and says nothing about `ghost`.

## Expected Behaviour

- Each of them prints `error   no Claude Code session ghost in this repository's transcripts; check
  --session` on stderr, prints nothing on stdout and exits 1. So does an unknown `--session` next to
  a `--branch` that matches.

## Unchanged Behaviour

- A session with a transcript is known even when `--since` leaves none of its calls, or when it has
  no calls yet: `no usage recorded for the selected work`, exit 0 (LOOP-232).
- LOOP-164, LOOP-166, LOOP-168 and LOOP-169.

## Impact

`crates/sj-core/src/usage/`, `crates/sj-cli/src/main.rs`, tests in
`crates/sj-cli/tests/it/usage_cmd.rs`, `README.md`, `site/manual.html` and `CHANGELOG.md`.
`skills/sj-orchestrate/usage.md` already says what to do when `sj usage` fails, so it stays as it is.
