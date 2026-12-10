## Context

`crates/sj-cli/src/main.rs` (`claude` arm, `pre-edit`) does `println!("specjutsu: {r}")` for each
`Decision::Warn` reason and exits 0. Per https://code.claude.com/docs/en/hooks, stderr of an
exit-0 hook is never shown to Claude, and plain stdout on PreToolUse is not documented as reaching
it. JSON `hookSpecificOutput.additionalContext` on an allowed call is. This was found by a docs
check, not by observing a live session; the first task should confirm it if a live check is cheap.

## Goals / Non-Goals

**Goals:**
- Every `Decision::Warn` from the claude pre-edit hook (advisory, ADAPT-052) reaches the model.
- Keep exit 0 and the warning text, so existing wording stays greppable.

**Non-Goals:**
- Block decisions (exit 2, stderr is documented to reach Claude).
- Changing what warns or when.
- Other adapters: codex, cursor, gemini, antigravity, copilot, windsurf, kiro, generic. Their host
  docs were not verified. Task 2.1 records, per adapter, whether warnings currently reach the model,
  and any adapter that needs a fix gets its own change.

## Decisions

- **JSON on stdout, one object, all reasons joined with newlines.** Rejected: one JSON object per
  reason (hosts parse a single object) and `systemMessage` (shown to the user, not the model).
- **Omit `permissionDecision`.** Omitted is the documented "allow, add context"; `"allow"` could
  bypass the user's own permission prompt on some versions. Rejected: explicit `"allow"`.
- **No stderr copy (recommended).** On exit 0 stderr is not shown to the model and only appears in
  verbose transcript mode, so a copy adds noise on every edit. Rejected: dual output. Open to
  reversal if the user wants a human-visible trace.
- **Truncate to 10,000 chars** on a character boundary, appending `…` inside the limit. Warnings are
  short today; the cap is a documented-limit guard (ADAPT-057).
- **ADDED requirement, not MODIFIED.** `hook-warn-no-active-task` already modifies "The pre-edit hook
  enforces red before implementation"; two open changes may not edit one requirement. The new
  requirement says how a warning is rendered for claude; the old one says when it is issued.

## Existing tests affected

- `adapt_008_advisory_mode_warns_and_allows` and `adapt_052_..._warns` in `hook_cmd.rs` assert
  `stdout contains` the warning text. The JSON string contains the same text unescaped (no quotes or
  backslashes in it), so they still pass, but they no longer prove the model sees it. ADAPT-054/055
  supersede them for that; keep the old tests (their scenarios are `[keep]`/unchanged), and add new
  tests that parse stdout as JSON. Reword ADAPT-052's test only if it breaks.
- ADAPT-006/007/009 are unaffected (block uses stderr; the error path stays on stderr, exit 0).

## Risks / Trade-offs

- Docs-only evidence: if Claude Code also surfaces plain stdout, this is harmless but redundant.
- Hook errors (ADAPT-009) still go to stderr and stay invisible to the model; out of scope.
- A host version that ignores `additionalContext` degrades to the current behaviour (silent).
