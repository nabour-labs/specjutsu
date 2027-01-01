## Why

For a new scenario whose test is in a `red_on_base = "skip"` suite and has no red run,
`sj verify` says to run `sj gate --base <base>`. The gate never runs a skipped suite on base, and
records no proof for a scenario it fails as unverifiable, so following the hint goes in circles
(#322).

Size: small

## What Changes

- When the gate can't prove a scenario because of a skipped suite, the `fix:` line under
  `unproven` and `awaiting-gate` says to record red with `sj test <ID>` where the suite can run.
  That holds when every test of the scenario is in a skipped suite, or one is in a skipped suite
  without `allow_unverifiable = true`.
- Other scenarios keep the gate hint.
- Out of scope: the `fix:` line under `unspecified change` and the `awaiting-gate` label don't
  consider skipped suites either. Issue 322 is about the hint under an unproven scenario.

## Capabilities

### New Capabilities

### Modified Capabilities

- `loop`: the gate's proof satisfies `sj verify` and `sj task done`.

## Impact

`crates/sj-core/src/agent_loop/` (`fix_hint` and its callers), the README, the manual and the `sj-verify` skill.
