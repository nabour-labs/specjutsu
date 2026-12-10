## Why

The `claude` pre-edit hook prints a `Decision::Warn` as plain stdout with exit 0. Claude Code's
hooks reference says Claude never sees stderr from a hook that exits 0, and plain stdout on a
PreToolUse hook is not documented as reaching the model. So the `advisory`-mode warning and the
no-active-task warning (ADAPT-052) are probably invisible to the agent. The original complaint was
that source edits with no red run gave no visible warning.

The documented way to put text in front of the model on an allowed PreToolUse call is JSON on
stdout: `{"hookSpecificOutput": {"hookEventName": "PreToolUse", "additionalContext": "<text>"}}`,
capped at 10,000 characters.

**Depends on** nabour-labs/specjutsu#115 (open change `hook-warn-no-active-task`, ADAPT-052). This
branch is cut from that PR's branch and must merge after it.

## What Changes

- The `claude` pre-edit hook emits the `additionalContext` JSON for every warning (advisory mode
  and no active task), exit 0, warning text unchanged.
- Block decisions (exit 2, reason on stderr) and the Allow-with-no-warning case are unchanged.
- Other adapters are out of scope here (see design.md); a verification task records what is known.

## Capabilities

- Modified: `adapters` (ADDED requirement only; the existing pre-edit requirement is untouched
  because `hook-warn-no-active-task` already modifies it).

## Impact

- `crates/sj-cli/src/main.rs` (`claude` / `pre-edit` arm), `crates/sj-core/src/hook.rs` if a JSON
  helper lives there, `crates/sj-cli/tests/hook_cmd.rs`.
- `site/manual.html` (`sj hook claude pre-edit` row), `CHANGELOG.md`.
- No new dependency (serde_json is already used).
