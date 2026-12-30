## Why

A change's specs can reach the default branch before its code. A branch that implements it has a
commit and, until its task is ticked, hasn't touched the change's folder, so no open change
"belongs" to it: the pre-edit hook only warns `no change of this branch has an open task` and
source edits pass with no red run. That is the normal `sj-apply` path, as the `test(<ID>): red`
commit comes before the first source edit.

## What Changes

- **BREAKING:** on a branch with commits and no spec work of its own (no folder under
  `<spec_root>/changes/` differs from the merge-base), an open change whose open task names a
  waiting scenario (GATE-246) now gates an edit to a file its group's `Files:` line matches.
- The refusal names that change and the way out for unrelated work: a change of its own.
- A change with no `Files:` line, and a file no such line matches, still get the warning.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `adapters`: which change the edit hooks judge an edit by.

## Impact

`crates/sj-core` (`hook.rs`, `agent_loop/next.rs`, `gate.rs`, `gate/waiting.rs`), the manual in `README.md`
and `site/manual.html`, and `CHANGELOG.md`. `sj next` and the session-start line don't change.
