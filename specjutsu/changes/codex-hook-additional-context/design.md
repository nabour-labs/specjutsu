## Context

`patch_pre_edit` in `crates/sj-cli/src/main.rs` prints each `Decision::Warn` reason to stderr as
`specjutsu: <path>: <reason>` and exits 0. It serves `codex` and `copilot`. Codex's hooks reference
(https://learn.chatgpt.com/docs/hooks, redirected from developers.openai.com/codex/hooks) says, for
`PreToolUse`: plain stdout on exit 0 is ignored; stderr is the reason channel for exit 2 only; and
`hookSpecificOutput.additionalContext` adds context without blocking. Default cap is about 2,500
tokens per hook message (`additionalContextLimit` raises it); oversized output is saved to a file
and the model sees a head-and-tail preview.

Task 1.1 re-read the whole page (2026-12-11). Its PreToolUse example is exactly
`{"hookSpecificOutput":{"hookEventName":"PreToolUse","additionalContext":"..."}}`, the same shape as
Claude's, and the deny form matches ADAPT-021. The page doesn't say whether `hookEventName` is
required (we send it, as its examples do) or that stdout must be JSON on exit 0. No live Codex
session was run.

## Goals / Non-Goals

**Goals:** every warned path of a Codex patch reaches the model, with the deny path unchanged.

**Non-Goals:** `copilot` (shares `patch_pre_edit`; its docs don't document an allowed-call channel,
so it keeps stderr), Cursor, Gemini, Antigravity, Windsurf and Kiro (see the table in
`claude-hook-additional-context/design.md`).

## Decisions

- **Reuse `hook::warn_output`.** Same shape and 10,000-character cap as Claude. The Codex default is
  about 2,500 tokens, roughly 10,000 characters of English, so the cap is near the host's; past it
  Codex spills to a file, which is acceptable. Rejected: a Codex-specific smaller cap, since
  warnings are a line or two today.
- **`patch_pre_edit` takes a flag for how warnings render** (additionalContext for codex, stderr for
  copilot). Rejected: switching copilot too, undocumented.
- **A deny wins.** If any path blocks, print only the deny and drop warnings, as the deny reason
  already names the path. Rejected: both, since one stdout object holds one decision.
- **Omit `permissionDecision`.** As in Claude: omitted means allow and add context.
- **ADDED requirement, not MODIFIED**, to avoid editing the ADAPT-016/021 requirement.

## Existing tests affected

Tests asserting Codex warnings on stderr (ADAPT-018's stderr check is for unparsable input and stays)
need rereading in `hook_cmd.rs`; any that assert a path-warning on stderr move to stdout JSON.

## Risks / Trade-offs

- Docs-only evidence, partly from a summary; if the field name is wrong Codex ignores it and the
  warning is silent as before. Mitigation: the shape was checked against the page's own example (task 1.1).
- Hooks must be trusted via `/hooks` in Codex before they run; unrelated to this change.
- `systemMessage` is user-facing and not documented to reach the model; not used.
