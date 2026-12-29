## Why

The edit hook gates every source edit with the first open change by name, whichever branch it is
on. When another open change is on the default branch, two things go wrong. While `HEAD` is still
the merge-base, a branch with its own change and a recorded red run is refused, because the hook
asks for the other change's test. Once the branch has commits, it edits source with no red run at
all: the other change's scenarios are already on the merge-base, so none of them needs one, and
nothing is printed.

`sj next`, the session-start line and the git pre-commit hook pick the same way.

## What Changes

- An open change belongs to the branch when a file in its folder differs from the merge-base with
  the default branch, committed or not. The hooks, `sj next` and the session-start line take such
  a change first.
- When several belong to it, an edit goes to one whose `Files:` lines match the edited file.
- **BREAKING** A source edit is allowed with a `no active task` warning, not judged by another
  change, when the branch's changes have no open task, or when none belongs to the branch and it
  has commits of its own. The git hook prints that warning only in advisory mode, as it does others.
- When none belongs to the branch and it has no commits of its own (such as `main` itself), and
  without git, the first open change by name still gates, as before.
- With two or more open changes, a refusal for a missing red run ends `, for change <name>`.

## Capabilities

### Modified Capabilities

- `adapters`: which change the edit hooks judge an edit by, and the text of the refusal.
- `loop`: which change `sj next` and session-start show when none is named.

## Impact

`crates/sj-core/src/agent_loop/next.rs` (the pick), `crates/sj-core/src/hook.rs`,
`crates/sj-core/src/git.rs`,
`crates/sj-cli/src/main.rs` (`sj next --help`, the git hook), `README.md`, `site/` and
`CHANGELOG.md`. A source edit in a project with an
open change now runs a few git commands to find the branch's change.
