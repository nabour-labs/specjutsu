## Why

A user ran the specjutsu action on their repository and the gate failed with nothing in the
Actions log but `exit code 1`. The reason (`unspecified change: …`) was only in the PR
comment and the job summary. Once they found it, nothing said how to fix it: they had to
read the README to learn about the `Specjutsu-Exempt: <kind> — <reason>` trailer, and never
found the list of valid kinds.

## What Changes

- `unspecified change: <files>` gets a fix hint: add or change a scenario, or exempt the
  change with `Specjutsu-Exempt: <kind> — <why>` (or `Exempt:` in proposal.md), with the
  valid kinds. The failure line itself is unchanged; the hint is printed under it by
  `sj gate`, `sj verify` and the markdown comment.
- `unknown exemption \`<kind>\`` names the valid kinds.
- `sj gate --help` lists the exemption kinds and the two ways to declare one.
- The markdown comment's "Other problems" section shows each problem's fix hint.
- New `--annotations <file>` on `sj gate` and `sj audit`: writes one GitHub `::error::`
  workflow command per failure, with its fix hint.
- The action prints the result and those `::error::` lines to the step log, so the log
  names the cause.

## Capabilities

### New Capabilities

### Modified Capabilities

- gate: fix hint for unspecified changes, kinds in the unknown-exemption reason, kinds in help.
- ci: annotations file, fix hints in "Other problems", the action's step log.
- loop: `sj verify` prints the fix under `unspecified change`.

## Impact

`crates/sj-core/src/gate.rs`, `crates/sj-core/src/ci.rs`, `crates/sj-core/src/agent_loop/verify.rs`,
`crates/sj-cli/src/main.rs`, `scripts/action/comment.sh`, README, docs and site pages on the
gate, the action and exemptions. No breaking change: failure lines keep their text except
`unknown exemption`, which gains a suffix.
