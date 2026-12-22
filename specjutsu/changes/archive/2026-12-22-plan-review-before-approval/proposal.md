## Why

The plan review, where a fresh `sj-review` reads the proposal, scenarios, design and tasks, runs in
`sj-apply`. By then `sj-propose` and `sj-clarify` have already asked the user to approve the
scenarios. A gap it finds in a scenario changes the approved text, so the user has to approve
again. That happened on `gate-batch-reads` and `subagents-wait-on-notices`. On
`adopt-doctor-hints` the review ran first: it found 3 blocking gaps, they were fixed, and the user
was asked once.

## What Changes

- `sj-clarify` gets a plan review step between confirming the answers and asking for approval. It
  settles the findings, then records the review as the commit `spec(<change>): plan reviewed`.
- `sj-propose` runs that step before it asks for approval.
- `sj-apply` looks for the record before task 1. It repeats the review only when there is no record,
  or the plan changed since.
- `Size: small` and `Kind: bug` changes still skip approval, and still get the plan review, now
  before `sj-apply`.
- A batch's feature session runs the plan review before its one approval question, and before it
  sends `clarified`. A fix does the same without the approval.
- `sj-review`'s plan mode and the `sj-review` agent's description name the new callers.

`[review] plan = false` still turns the plan review off everywhere.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `skills`: the plan review's place, record and fallbacks.
- `adapters`: the `sj-review` agent's description.

## Impact

`skills/sj-clarify`, `skills/sj-propose`, `skills/sj-apply`, `skills/sj-review`,
`skills/sj-orchestrate/feature-brief.md` and their copies under `crates/sj-adapters/assets/skills/`,
`.claude/skills/` and `.agents/skills/`; `crates/sj-adapters/src/claude.rs` and
`.claude/agents/sj-review.md`; tests in `crates/sj-adapters/tests/skills.rs` and
`crates/sj-cli/tests/it/stage_models.rs`; `README.md`, `site/` and `CHANGELOG.md`. No command,
flag or setting changes.
