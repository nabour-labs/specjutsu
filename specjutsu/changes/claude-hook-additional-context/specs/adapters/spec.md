## ADDED Requirements

### Requirement: The claude pre-edit hook reports warnings to the model
When `sj hook claude pre-edit` allows an edit with one or more warnings (advisory mode, or no active
task), it SHALL print on stdout one JSON object of the form
`{"hookSpecificOutput":{"hookEventName":"PreToolUse","additionalContext":"<text>"}}` and exit 0,
where `<text>` holds every warning, one per line, each prefixed `specjutsu: `. It SHALL omit
`permissionDecision`, and SHALL truncate `<text>` to at most 10,000 characters. It SHALL print no
plain-text warning on stdout. Block decisions (exit 2, reason on stderr) and edits with no warning
SHALL be unchanged: a block prints no JSON, and a clean allow prints nothing.

#### Scenario: ADAPT-054 An advisory warning reaches the model as additionalContext
- **WHEN** mode is `advisory`, the active task names AUTH-005 with no red run, and the agent edits `apps/api/src/auth.ts`
- **THEN** the hook exits 0 and stdout is one JSON object whose `hookSpecificOutput.hookEventName` is `PreToolUse` and whose `additionalContext` is `specjutsu: write a failing test for AUTH-005 first (sj test AUTH-005)`, with no `permissionDecision` key

#### Scenario: ADAPT-055 The no-active-task warning reaches the model as additionalContext
- **WHEN** mode is `guided`, no change has an open task, and the agent edits `apps/api/src/auth.ts`
- **THEN** the hook exits 0 and stdout is a JSON object whose `hookSpecificOutput.additionalContext` contains `no active task` and `sj next`

#### Scenario: ADAPT-056 [keep] A block and a clean allow print no additionalContext
- **WHEN** the hook blocks an edit in `guided` mode, and separately allows a test-file edit with no warning
- **THEN** the block exits 2 with the reason on stderr and nothing on stdout, and the clean allow exits 0 with empty stdout

#### Scenario: ADAPT-057 The context is capped at 10,000 characters
- **FOR ALL** warning lists of any length
- **WHEN** the hook renders them as `additionalContext`
- **THEN** the string is at most 10,000 characters and stdout is still valid JSON
