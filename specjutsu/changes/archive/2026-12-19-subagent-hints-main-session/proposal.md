## Why

The generated Claude Code subagents have a `tools:` line with no `Agent` tool (ADAPT-107..109),
so work running inside `sj-review` or `sj-finish` cannot start another subagent. Yet the
`sj-review` skill tells the reader to delegate a large diff to subagents, and the `sj-finish`
skill tells it to hand mechanical CI fixes to the `sj-finish` subagent. Inside those
subagents the hints point at a tool that isn't there.

Size: small

## What Changes

- `sj-review/SKILL.md`: the "Delegate" hint applies only when the skill runs in the main
  session; inside the `sj-review` subagent, read the diff yourself.
- `sj-finish/SKILL.md`: handing mechanical fixes to the `sj-finish` subagent applies only in
  the main session; inside the `sj-finish` subagent, make them yourself.

## Capabilities

### New Capabilities

### Modified Capabilities

- `skills`: a new requirement that subagent hints apply only in the main session.

## Impact

- `crates/sj-adapters/assets/skills/sj-review/SKILL.md`, `sj-finish/SKILL.md` and the repo's
  regenerated copies.
- `crates/sj-adapters/tests/skills.rs`: the test for SKILL-067.
