## ADDED Requirements

### Requirement: The codex pre-edit hook reports warnings to the model
When `sj hook codex pre-edit` allows a patch and one or more of its paths warn (advisory mode, or no
active task), it SHALL print on stdout one JSON object of the form
`{"hookSpecificOutput":{"hookEventName":"PreToolUse","additionalContext":"<text>"}}` and exit 0,
where `<text>` holds every warning, one per line, each as `specjutsu: <path>: <reason>`. It SHALL
omit `permissionDecision`, and SHALL truncate `<text>` to at most 10,000 characters. It SHALL print
no warning on stderr. A patch with a blocked path SHALL print only the deny of ADAPT-021, with no
`additionalContext`; a patch with no warning prints nothing.

#### Scenario: ADAPT-058 A warned patch reaches the model as additionalContext
- **WHEN** mode is `guided`, no change has an open task, and Codex's `PreToolUse` input has `tool_name` `apply_patch` and a `tool_input.command` patch with `*** Update File: apps/api/src/auth.ts`
- **THEN** the hook exits 0 and stdout is one JSON object whose `hookSpecificOutput.hookEventName` is `PreToolUse` and whose `additionalContext` contains `specjutsu: apps/api/src/auth.ts:`, `no active task` and `sj next`, with no `permissionDecision` key and nothing on stderr

#### Scenario: ADAPT-059 Several warned paths share one object
- **WHEN** the same state, and the patch has `*** Update File: apps/api/src/auth.ts` and `*** Add File: apps/api/src/token.ts`
- **THEN** stdout is one JSON object whose `additionalContext` has two lines, one naming each path

#### Scenario: ADAPT-060 [keep] A deny or a clean allow prints no additionalContext
- **WHEN** mode is `guided`, the active task names AUTH-005 with no red record, and one patch edits `apps/api/src/auth.ts` while another only adds `apps/api/src/auth.test.ts`
- **THEN** the first prints a `permissionDecision` `deny` and no `additionalContext`, and the second prints nothing, both exiting 0
