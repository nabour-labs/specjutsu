## Why

The pre-edit hook blocks source edits until the active task's scenarios have a red run. When there is no active task, because no change or no task exists yet, it allows the edit silently. An agent that edits source before creating the change gets no signal at all, and finds out only later that the test-first rule was never applied. A user hit this: two source edits went through and had to be stashed and reverted.

## What Changes

- In every mode, an edit to an implementation file with no active task is still allowed, and the hook now prints a one-line warning saying nothing gates the edit and naming `sj next`.
- Test files, spec-root files and non-source files stay silent. A task that names no scenarios stays silent, since that is a deliberate `(no-scenario: …)` decision.

## Capabilities

### New Capabilities

### Modified Capabilities

- `adapters`: `The pre-edit hook enforces red before implementation`

## Impact

- `crates/sj-core/src/hook.rs` (the no-task early return) and how each adapter surfaces `Decision::Warn`.
- Docs for the hook and the test-first loop.
