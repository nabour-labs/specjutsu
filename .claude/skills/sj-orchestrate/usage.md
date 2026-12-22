# Usage

The orchestrator follows this file only with `usage = true` in `[orchestrate]`. With `usage`
false or absent, it runs no `sj usage` and records no usage.

## Each feature

For each feature, after its retro and before archiving its session, record its usage:
`sj usage --json --session <feature session> --branch <b>`, with a `--branch` for each branch
the `DONE` message names. Their union covers helper branches. Put it in the batch record.

## The token budget

`token_budget` in `[orchestrate]` is the tokens one feature may use. It applies only with
`usage = true`. Each time you wake, read each running feature's tokens with
`sj usage --json --session <feature session>`. Hold a feature whose total passes
`token_budget` (tell its session to pause) and ask the user whether to let it go on. Send go
only on the user's answer.

## The orchestrator

At the end of the batch, record the orchestrator's own usage with `sj usage --session` and its
session id (from `get_session`). Show the totals and put them in the batch record.

## Without usage

When `sj usage` is missing (it was added in sj 0.8.0) or fails, carry on without usage:

- **Each feature:** write `no usage` in the batch record and archive the session as usual.
- **The token budget:** with a `token_budget`, tell the user once in the batch that it can't be
  checked, hold no feature for it, and go on.
- **The end of the batch:** show the totals you have, name what has no usage, and finish the
  batch.

The error `no Claude Code session <id>` is not such a failure: only that session is unknown,
perhaps because it has just started. On a budget check, name its feature to the user once in the
batch, don't hold it, keep checking the others, and try it again the next time you wake. Write
`no usage` for a session only if it is still unknown when you record its usage.
<!-- specjutsu:generated 0a9c20d27c6bb809 -->
