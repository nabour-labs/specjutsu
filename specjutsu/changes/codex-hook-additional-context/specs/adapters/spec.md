## ADDED Requirements

### Requirement: The codex pre-edit hook reports warnings to the model
When `sj hook codex pre-edit` allows a patch and at least one file in it has a warning (advisory
mode, or no active task), it SHALL print on stdout one JSON object
`{"hookSpecificOutput":{"hookEventName":"PreToolUse","additionalContext":"<text>"}}` and exit 0,
where `<text>` is built as for the claude hook (one `specjutsu: ` line per reason, at most 10,000
characters) and each reason is prefixed with the file it is about, `<path>: `. It SHALL omit
`permissionDecision` and SHALL print no warning on stderr. When any file in the patch is blocked
it SHALL print only the deny object, as before. A patch with no warnings prints nothing. The
`copilot` hook SHALL keep printing its warnings on stderr and nothing on stdout.

#### Scenario: ADAPT-058 An advisory warning reaches Codex as additionalContext
- **WHEN** mode is `advisory`, the active task names AUTH-005 with no red run, and Codex's `PreToolUse` input is an `apply_patch` with `*** Update File: apps/api/src/auth.ts`
- **THEN** `sj hook codex pre-edit` exits 0 and stdout is one JSON object whose `hookSpecificOutput.additionalContext` is `specjutsu: apps/api/src/auth.ts: write a failing test for AUTH-005 first (sj test AUTH-005)`, with no `permissionDecision` key, and stderr has no warning

#### Scenario: ADAPT-059 The no-active-task warning reaches Codex as additionalContext
- **WHEN** mode is `guided`, no change has an open task, and the patch updates `apps/api/src/auth.ts`
- **THEN** stdout is a JSON object whose `hookSpecificOutput.additionalContext` contains `apps/api/src/auth.ts`, `no active task` and `sj next`, and the exit code is 0

#### Scenario: ADAPT-060 [keep] A blocked file wins over warnings
- **WHEN** a patch updates one file that is blocked (`apps/api/src/auth.ts`, AUTH-005 with no red run, in a `guided` project) and, by absolute path, one in a second work tree whose mode is `advisory` and which only warns
- **THEN** stdout is only the `permissionDecision` `deny` object naming `apps/api/src/auth.ts`, with no `additionalContext`

#### Scenario: ADAPT-061 [keep] Copilot and clean allows are unchanged
- **WHEN** `sj hook codex pre-edit` allows a patch with only `*** Add File: apps/api/src/auth.test.ts`, and `sj hook copilot pre-edit` allows a source edit with a warning
- **THEN** Codex prints nothing on stdout, and Copilot prints nothing on stdout and the warning on stderr
