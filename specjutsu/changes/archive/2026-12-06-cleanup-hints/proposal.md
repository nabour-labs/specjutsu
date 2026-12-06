## Why

A user's feedback named two leftovers. A Claude Code worktree under `.claude/worktrees/`, on an `archive-*` branch, stayed after its change was archived, and showed up in greps as a second copy of the project. And `.agents/hooks.json` held an Antigravity hook in a project that doesn't use Antigravity. specjutsu didn't make the worktree, and `sj init --remove-agents antigravity` already removes the hook, but nothing tells the agent or the user how to clean either up: `sj-finish` names only `../<repo>-<change>`, and `sj doctor` lists the installed adapters without saying how to remove one.

## What Changes

- `sj doctor` prints `hint    remove an adapter with sj init --remove-agents <agent>` after its agent lines, when at least one adapter is installed.
- `sj-finish` tells the agent, once the PR has merged, to remove every worktree and local branch it used for the change, including one an agent tool created (such as `.claude/worktrees/<name>`) and one used only to archive, and to check `git worktree list`.
- README and manual say how to remove an adapter.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `adapters`: `sj doctor` says how to remove an adapter.
- `skills`: `sj-finish` cleans up every worktree the change used.

## Impact

`sj-cli` doctor output, the `sj-finish` skill and its copies, README, manual and CHANGELOG. No config or format change.
