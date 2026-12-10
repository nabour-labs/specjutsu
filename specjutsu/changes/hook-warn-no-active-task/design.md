## Context

`hook.rs` returns `Decision::Allow` as soon as it finds no active task, so the check never reaches the red-run rule. That is right for a project that is not mid-change, but it is invisible.

## Goals / Non-Goals

**Goals:** an agent editing source with nothing gating it sees that on the first edit.

**Non-Goals:** blocking when there is no task. Plenty of edits (docs, config, chores) legitimately have none, and a block would make `sj` get in the way of any change that has not been scaffolded.

## Decisions

- Warn, never block, in every mode. Rejected: blocking in `strict` mode, which would force a change for every source edit and is a separate policy decision.
- Reuse `Decision::Warn`, so each adapter's existing warning path applies.

## Risks / Trade-offs

- A warning only helps if the agent sees it. Task 1.3 checked Claude Code's hooks reference (https://code.claude.com/docs/en/hooks): "Claude never sees stderr from a hook that exits 0", and plain stdout on PreToolUse is not documented as reaching the model. The documented way to reach the model on an allowed call is JSON `hookSpecificOutput` with `hookEventName: "PreToolUse"` and `additionalContext`. The `claude` arm in `main.rs` prints `Decision::Warn` as plain stdout, so this warning, like the existing advisory-mode warning, is likely not seen by the model. This change does not alter that output format; emitting `additionalContext` for the `claude` arm is left as a follow-up. The other adapters (codex, copilot, cursor, gemini, antigravity, windsurf, kiro, generic) print to stderr on exit 0 and were not checked against their hosts' docs.
- Noise for people who edit source with no change on purpose. The warning is one line.
