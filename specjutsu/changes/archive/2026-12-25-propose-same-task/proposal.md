## Why

`sj-propose` asks for tasks small enough for one red–green cycle, but not which scenarios belong
together. In `public-repo-census`, task 1.1 built a script's success path, and its `set -e` already
gave the failure behaviour of DIST-015, which belonged to task 1.2. DIST-015's test passed before
any new code, so it had no red run: the test-writer stopped with `NEEDS_CONTEXT`, and the task
review requested changes until `sj gate` proved the scenario against the base (#263).

Size: small

## What Changes

- `sj-propose`'s `tasks.md` rules say to keep a success case and the failure case the same code
  path handles in one task, so both can go red together.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `skills`: `sj-propose` says how to group a success case with its failure case.

## Impact

`skills/sj-propose/SKILL.md`, its copies (`crates/sj-adapters/assets/`, `.claude/skills/`,
`.agents/skills/`), one test in `crates/sj-adapters/tests/skills.rs` and `CHANGELOG.md`.
