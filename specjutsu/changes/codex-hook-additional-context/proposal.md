## Why

`sj hook codex pre-edit` prints a `Decision::Warn` (advisory mode, or the no-active-task warning
of ADAPT-052) as a line on stderr and exits 0. Codex's hooks docs say plain stdout on a
`PreToolUse` hook is ignored and stderr counts only with exit 2, so the warning never reaches the
model. Claude got the fix in `claude-hook-additional-context` (ADAPT-054..057); Codex documents the
same channel, `hookSpecificOutput.additionalContext`, for a non-blocking message.

## What Changes

- `sj hook codex pre-edit` prints one `additionalContext` JSON object holding every warning, one
  line per warned path, instead of stderr lines. Exit 0, no `permissionDecision`.
- A deny, a clean allow and the unreadable-input path are unchanged.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `adapters`: one ADDED requirement. The Codex requirement ("Codex and Cursor get a pre-edit hook")
  is not edited; it says what is blocked, the new one says how a warning is rendered.

## Impact

- `crates/sj-cli/src/main.rs` (`patch_pre_edit`, shared with `copilot`), `crates/sj-core/src/hook.rs`
  (reuse `warn_output`), `crates/sj-cli/tests/hook_cmd.rs`.
- `site/manual.html` (Codex hook row), `CHANGELOG.md`.
