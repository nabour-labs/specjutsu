## Context

`sj doctor` already prints one line per installed adapter (ADAPT-020), and `sj init --remove-agents <list>` already removes adapters cleanly. `sj-finish` says to remove `../<repo>-<change>` after the PR merges, but agent tools such as Claude Code make their own worktrees under `.claude/worktrees/`, and the archive step after merge is often run in yet another one. specjutsu's own file walks skip hidden folders, so `sj` never reads those copies; plain `grep -r` does.

## Goals / Non-Goals

Goals: tell the user how to remove an adapter where they already look, and tell the agent to clean up every worktree it used.

Non-Goals:
- Guessing whether an agent is in use and warning about its adapter. Antigravity can run without `.agents/rules`, so the warning could be wrong.
- Removing worktrees or adapters automatically.
- Changing auto-detection.

## Decisions

- **One `hint` line after the agent lines, not a line per adapter.** The command is the same for every adapter. Rejected: `claude: hook (remove: sj init --remove-agents claude)` on every line, which doubles the output for a rarely needed command.
- **`hint` is not a problem.** Exit code and `doctor: ok` are unchanged. Rejected: a warning, which suggests something is wrong.
- **The cleanup goes in `sj-finish`'s "a branch per change" section**, where removal is already described, so the agent reads it beside the removal command. Rejected: a separate reference file for one paragraph.

## Risks / Trade-offs

- The skill can only ask; an agent that ignores it still leaves worktrees. → The user can run `git worktree list` themselves; the README says so.
