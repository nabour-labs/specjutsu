## Context

`check.rs` builds `uncovered` as the added and modified scenario IDs that no task names. Delta parsing already knows which scenarios carry `[keep]` (`spec::keep_ids`, used by the pre-edit hook).

## Goals / Non-Goals

**Goals:** a copied-but-unchanged scenario costs the author nothing beyond the `[keep]` marker.

**Non-Goals:** changing how `[keep]` is proven (tests must still pass on base and head), or requiring tasks to omit kept IDs.

## Decisions

- Filter `[keep]` IDs out of `uncovered` in `check`, so `verify` inherits it. Rejected: filtering only in `verify`, which would leave `sj spec check` and `sj verify` disagreeing.
- Leave the untested rule alone, so a `[keep]` scenario with no test still fails. Rejected: dropping it too, which would let a kept scenario go unproven.

## Risks / Trade-offs

- An author could mark a scenario `[keep]` to dodge a task. The gate fails a `[keep]` scenario that is red on base (`keep-red-on-base`), so the marker cannot hide new behaviour.
