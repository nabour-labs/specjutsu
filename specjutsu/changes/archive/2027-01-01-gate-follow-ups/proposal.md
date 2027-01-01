## Why

PR 338 made a ticked task or an archive take on a scenario that was already on the base branch.
It left three gaps, each named in its design and pull request:

- Two open changes on the base branch can hold the same scenario with no ID. When one branch gives
  both their IDs and archives only one change, the gate fails the other change's scenario as
  `untested` too, though nobody claimed that work.
- `sj verify` reads only open changes. Once a branch archives a change, verify prints `verify: ok`
  for a scenario the gate then fails as `untested` or `green-on-base`, so the local check and CI
  disagree at the last step before the push.
- The gate's `green-on-base` failure has no `fix:` line. Since PR 338 an adopter whose behaviour
  already exists meets this failure more often, and the answer (`[keep]`) is only in the docs.

## What Changes

- When a branch archives a change, `sj gate`, `sj verify` and `sj drift` take on a scenario the change held
  without an ID only under an ID that `specs/` has at head. Another open change's scenario with
  the same name and steps, whose ID is only in that change's folder, is no longer taken on with
  it. What a ticked task takes on doesn't change.
- **BREAKING** `sj verify` also checks the scenarios of each change the branch archived, when the
  gate classifies them as added or modified. It reports `untested`, a failing test and `unproven`
  for them as it does for an open change, so a branch that printed `verify: ok` after an archive
  can now print a problem. Other scenarios of an archived change are still not checked.
- `sj verify <change>` accepts the name of a change the branch archived. It printed
  `no open change` and exited 2 before, and its `--help` text says so. A name that is neither
  open nor archived by the branch still does.
- `sj gate` prints a `fix:` line under each `green-on-base` failure. The `info` line for an
  untouched test of a modified scenario gets none. The pull request comment
  (`sj gate --format markdown`) shows the same sentence as the hint of a `green-on-base` row,
  in place of `the test passes without your change; make it assert the new behaviour`.
- README and manual no longer say that `sj verify` reads only open changes.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `gate`: two new requirements, on what an archive takes on by text and on the `green-on-base`
  fix line.
- `loop`: a new requirement, `sj verify` checks the changes the branch archived.
- `ci`: the requirement "The gate renders a PR comment" (CI-002's hint).

## Impact

- `crates/sj-core/src/gate/waiting.rs` and `prepare` in `crates/sj-core/src/gate.rs`.
- `crates/sj-core/src/agent_loop/verify.rs`, which gains the archived changes' scenarios.
- A branch that archived a change with an unproven scenario now fails `sj verify` as well as the
  gate.
