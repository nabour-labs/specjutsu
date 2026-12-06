## Why

`sj ids --write` builds a capability's prefix from its folder name unless `[ids.prefixes]` maps it. In this repo the `skills` capability has no mapping, but every one of its scenarios is `SKILL-0NN`. A new scenario in an open change's `specs/skills/spec.md` got `SKILLS-001`, while `sj spec new` had printed `next SKILL-032`. Any project whose folder names differ from the prefix its IDs already use hits the same split: two prefixes in one capability and a number sequence that restarts at 001.

`sj ids prefixes` already keeps the prefix a capability's existing IDs use. `sj ids` and `sj spec infer` should pick the same one.

## What Changes

- `sj ids` and `sj ids --write`: a capability with no `[ids.prefixes]` entry whose scenarios already carry IDs gets new IDs with the prefix those IDs use, numbered after the highest one, instead of a prefix built from the folder name.
- When a capability's IDs use more than one prefix, the most used one wins, the alphabetically first on a tie: the rule `sj ids prefixes` already follows.
- The prefix collision check uses the same prefix, so a capability reusing `SKILL` and a folder `skill` without IDs still stop the write naming both.
- `sj spec infer` follows the same order for its drafts.

## Capabilities

### New Capabilities

### Modified Capabilities

- `ids`: prefix choice for capabilities that already carry IDs.
- `authoring`: `sj spec infer` drafts use the same prefix.

## Impact

`crates/sj-core/src/ids.rs` (prefix resolution, `plan_for`, collision checks), `crates/sj-core/src/authoring/infer.rs`, `crates/sj-cli/src/main.rs` (`sj ids`). README and `site/manual.html` sections on ID prefixes. No new dependencies. Projects whose capabilities already use one prefix per folder name see no change.
