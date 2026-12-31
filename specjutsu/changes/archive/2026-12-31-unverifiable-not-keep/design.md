## Context

`evaluate` in `crates/sj-core/src/gate.rs` lets an accepted `Red::Unverifiable` leave the
scenario passing, then sets `green:keep` from the keep marker alone, and `green:linked` from any
other test that passed on base.

## Goals / Non-Goals

**Goals:** report no proof that didn't happen.

**Non-Goals:** changing pass or fail, `sj verify`, the ledger, or what counts as unverifiable.

## Decisions

- Such a scenario is left out of `proven`, with row evidence `unverifiable`. Rejected: a new
  `Red` kind in `proven`, which would count an unrun test as a proof.
- The pass line appends `; N unverifiable` after the brackets, and with nothing proven reads
  `gate: pass — no scenario proven; N unverifiable`. Rejected: leaving it, so the headline would say
  `no changed scenarios to prove` about a changed scenario.

## Risks / Trade-offs

- [A script matches the old pass line] -> only passes with an accepted unverifiable scenario read
  differently; they still start with `gate: pass`.
