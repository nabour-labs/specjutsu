## Why

A user's dev wiring all landed as `(no-scenario: …)` tasks: which source the dev server reads, how dev login works. One of those changes, `dev-prefer-export`, has no scenarios, and that is where their confusion keeps coming back. The tasks looked like wiring, but each held a decision that nothing pinned down.

Nothing asks for a scenario there today. `sj spec validate` accepts any reason, the gate's unspecified-change rule looks at the change as a whole, so one scenario or one exemption covers every file in it, and the skills never say when a task may go without a scenario.

## What Changes

- `sj-propose` says when a task may not be `(no-scenario: …)`: when it makes a decision, such as which source wins, a default or fallback order, or a branch on an environment variable or flag. Such a task gets one light scenario.
- `sj-clarify` reads each `(no-scenario: …)` task for a hidden decision and turns each one into a scenario.
- `sj-apply` always sends a `(no-scenario: …)` task that edits source files to a fresh reviewer, who reports any decision it makes.

No command, flag or output changes.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `skills`: when a task may go without a scenario, and who checks it.

## Impact

`sj-propose`, `sj-clarify`, `sj-apply` and its task reviewer prompt, in the embedded assets, `skills/` and the installed copies. README and CHANGELOG. Projects get the new text with `sj update`.
