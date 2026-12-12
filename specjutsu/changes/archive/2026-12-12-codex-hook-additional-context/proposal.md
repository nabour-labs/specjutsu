## Why

`sj hook codex pre-edit` prints a `Decision::Warn` on stderr and exits 0, in `patch_pre_edit`
(`crates/sj-cli/src/main.rs`). Codex's hooks documentation says that on an allowed `PreToolUse`
call plain stdout is ignored, stderr is documented only with exit 2 (the block reason), and the
documented way to add model-visible context without blocking is
`{"hookSpecificOutput":{"hookEventName":"PreToolUse","additionalContext":"<text>"}}` on stdout.
So the advisory-mode warning and the no-active-task warning (ADAPT-052) are probably invisible to
the model on Codex, the same gap `claude-hook-additional-context` (PR #116) closed for Claude Code.
Docs were read through page summaries and not checked against a live Codex session.

## What Changes

- `sj hook codex pre-edit` prints one `additionalContext` JSON object on stdout for the warnings of
  every allowed file in the patch, exit 0, each reason naming its file. Reuses `hook::warn_output`,
  so the 10,000-character cap of ADAPT-057 applies.
- A patch with any blocked file still prints only the deny JSON; its warnings are dropped.
- Copilot shares `patch_pre_edit` and keeps warnings on stderr: its host docs show no
  `additionalContext` for `preToolUse`. The other adapters are unchanged.

## Capabilities

- Modified: `adapters` (ADDED requirement only; "Codex and Cursor get a pre-edit hook" is not edited).

## Impact

- `crates/sj-cli/src/main.rs` (`patch_pre_edit` and its codex/copilot callers),
  `crates/sj-cli/tests/hook_cmd.rs` or a codex hook test file.
- `site/manual.html` (Codex row), `CHANGELOG.md`.
