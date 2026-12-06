## Context

`ids::prefix_for` returns the `[ids.prefixes]` entry or the folder-derived prefix. `plan_for`, `check_prefixes_free`, `check_prefix_free` and `sj spec infer` all call it. `ids::prefix_table` (behind `sj ids prefixes`) already resolves a capability's prefix in three steps: configured, then the most used prefix among the capability's existing IDs (alphabetical on a tie, archive included, via `prefix_use`), then a suggestion. `sj spec new` only prints `next <PREFIX>-<N>` per prefix in use, so it never names a capability's prefix; it matches because it reads the IDs that exist.

## Goals / Non-Goals

**Goals:** new IDs in a capability that already has IDs continue its prefix; `sj ids`, `sj ids --write`, the collision checks and `sj spec infer` agree on that prefix.

**Non-Goals:** shortening long folder-derived prefixes in `sj ids` (that stays `sj ids prefixes --write`); changing `sj spec new` output; rewriting existing IDs.

## Decisions

- **One resolver, used everywhere.** Add `ids::effective_prefixes(spec_root, configured)`: the configured map plus, for each unmapped capability with IDs, its most used prefix (the same counting `prefix_table` uses). `plan_for`, the collision checks and `infer` resolve prefixes through it, falling back to the folder name. Rejected: patching only `plan_for`, which would let the collision check and `infer` disagree with the plan.
- **Mixed prefixes: most used wins, alphabetical on a tie.** Same rule as `sj ids prefixes` step 2, so the two commands never disagree. Rejected: keeping the folder-derived prefix when prefixes are mixed (still splits the sequence and disagrees with `sj ids prefixes`), and refusing with exit 2 (blocks a working capability over history that cannot be rewritten, e.g. archived IDs).
- **Archive counts.** `prefix_use` reads archived changes, so a capability whose live scenarios were all removed still continues its old prefix, as IDS-006 already does for numbers.

## Risks / Trade-offs

- [A project relied on folder-derived prefixes for capabilities whose existing IDs differ] -> Their new IDs change prefix. That split was the bug; `[ids.prefixes]` still overrides.
- [A reused prefix collides with another folder's derived one] -> Same exit 2 as today, naming both (IDS-026).
- [A capability's IDs mostly use a prefix `[ids.prefixes]` maps to another capability, e.g. after scenarios moved] -> It now exits 2 with a collision instead of quietly taking its folder-derived prefix; the message says to map one.
- ["Most used" counts every occurrence, so delta copies and archived changes weigh in] -> Same counting `sj ids prefixes` uses, so the two never disagree.
