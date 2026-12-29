## Why

`sj ids reserve`, and the next free ID that `sj spec new` and `sj instructions` print, read scenario
numbers only from `spec.md` files and reservations. A change whose `tasks.md` names IDs before its
scenarios reach this checkout (they are on another branch) gets those numbers handed to another
change, and `sj spec check` accepts the result.

A second `sj ids reserve <change> <PREFIX> <n>` for the same change, for example from another
session, holds `n` more numbers instead of using the ones the change already has.

## What Changes

- The numbers that open changes' task lines name, in every worktree, raise a prefix's highest
  number. A task line alone doesn't add a prefix to the printed list.
- **BREAKING** `sj ids reserve <change> <PREFIX> <n>` gives the change `n` numbers that no scenario
  uses yet: it prints the unused ones the change already holds and reserves only the shortfall.

## Capabilities

### Modified Capabilities

- `ids`

## Impact

`crates/sj-core/src/ids.rs`, `crates/sj-core/src/ids/reserve.rs`, the `sj ids reserve` help text,
`README.md`, `site/manual.html` and `CHANGELOG.md`. The `ids.json` format is unchanged.
