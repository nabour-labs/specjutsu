## Context

`patch_pre_edit` serves `codex` and `copilot`: per file it calls `hook::decide`, prints a Warn on
stderr, collects Blocks, and prints `deny(...)` if any. Codex's docs (read 2026-12-10 through page
summaries, confidence high) say stdout is ignored on allowed `PreToolUse` unless it is the
`hookSpecificOutput.additionalContext` JSON; stderr counts only with exit 2; the context is capped
at about 2,500 tokens by default. `claude-hook-additional-context` (PR #116) added
`hook::warn_output`, which builds that JSON and caps it at 10,000 characters.

## Goals / Non-Goals

**Goals:**
- Warnings from `sj hook codex pre-edit` reach the model, naming the file each is about.

**Non-Goals:**
- Cursor, Gemini, Antigravity, Copilot, Windsurf and Kiro: their docs show no allow-path channel
  on pre-tool hooks (Windsurf, Kiro unverified); each would be its own change after a live test.
- Changing what warns or when; changing deny output.
- Verifying against a live Codex session (not done; see Risks).

## Decisions

- **Reuse `hook::warn_output`.** Rejected: a Codex-specific renderer (duplicates the cap, ADAPT-057).
- **Prefix each reason with `<path>: `** (as the existing stderr form does), because one patch can
  touch several files. Rejected: bare reasons, which lose which file warned.
- **No stderr copy**, same as claude: stderr on exit 0 is undocumented as reaching the model.
- **Block wins:** a deny object and an `additionalContext` object are different JSON documents;
  Codex reads one. Rejected: printing both.
- **Parameterise `patch_pre_edit` with an optional warn renderer** (`Some(warn_output)` for codex,
  `None` for copilot, which keeps stderr). Rejected: forking the function.
- **ADDED requirement, not MODIFIED** "Codex and Cursor get a pre-edit hook", to avoid editing a
  requirement other changes may touch; it says how warnings are rendered, the old one says what is decided.

## Existing tests affected

`ADAPT-021` and `ADAPT-018` tests (deny, unreadable input) are unaffected. Check `hook_cmd.rs` and
the adapter tests for any codex test asserting a warning on stderr; none was seen, and any found is
updated to the stdout JSON.

## Risks / Trade-offs

- Docs-only evidence, from summaries; a live Codex check would settle it.
- Codex caps context near 2,500 tokens; 10,000 characters is about that, so very long warnings may
  still be cut by the host. Warnings are short today.
- A host version ignoring `additionalContext` degrades to today's silent behaviour.
