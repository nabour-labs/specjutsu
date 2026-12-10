## MODIFIED Requirements

### Requirement: The pre-edit hook enforces red before implementation
`sj hook claude pre-edit` SHALL read the Claude Code hook JSON from stdin and decide on the target file. Test files, files under the spec root, and non-source files SHALL always be allowed. For an implementation file, in `guided` and `strict` modes, it SHALL block (exit 2, reason on stderr) unless the active task has no scenarios or each of its scenarios has a `failed` or `build-failed` ledger record. In `advisory` mode it SHALL allow and print the same reason as a warning. When there is no active task at all, it SHALL allow an implementation file in every mode and print a warning that no active task gates the edit and that `sj next` shows the task. Any internal error SHALL allow the edit and print a warning, never block.

#### Scenario: ADAPT-006 [keep] Editing source before a red test is blocked
- **WHEN** mode is `guided`, the active task names AUTH-005, the ledger has no red record for AUTH-005, and the agent edits `apps/api/src/auth.ts`
- **THEN** the hook exits 2 with `write a failing test for AUTH-005 first (sj test AUTH-005)`

#### Scenario: ADAPT-007 [keep] Writing the test is always allowed
- **WHEN** the same agent edits `apps/api/src/auth.test.ts`
- **THEN** the hook exits 0

#### Scenario: ADAPT-008 [keep] After a red run, source edits are allowed
- **WHEN** `sj test AUTH-005` recorded a `failed` result, and the agent then edits `apps/api/src/auth.ts`
- **THEN** the hook exits 0

#### Scenario: ADAPT-009 [keep] A hook failure never blocks work
- **WHEN** the ledger file is unreadable
- **THEN** the hook exits 0 and prints a warning naming the problem

#### Scenario: ADAPT-052 Editing source with no active task warns
- **WHEN** mode is `guided`, no change has an open task, and the agent edits `apps/api/src/auth.ts`
- **THEN** the hook exits 0 and prints a warning that contains `no active task` and `sj next`

#### Scenario: ADAPT-053 [keep] Test and spec files do not warn without a task
- **WHEN** mode is `guided`, no change has an open task, and the agent edits `apps/api/src/auth.test.ts` and then a file under the spec root
- **THEN** the hook exits 0 for both and prints no warning
