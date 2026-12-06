## ADDED Requirements

### Requirement: sj-finish removes every worktree the change used
The installed `sj-finish` skill SHALL tell the agent, once the PR has merged, to remove every
git worktree and local branch it used for the change: the change's own, one it used only to
archive, and one an agent tool created, such as `.claude/worktrees/<name>`. It SHALL tell the
agent to check `git worktree list` afterwards, so no copy of the project is left to show up in
searches.

#### Scenario: SKILL-032 sj-finish says to remove agent-made and archive worktrees
- **WHEN** the installed `sj-finish/SKILL.md` is read
- **THEN** it says to remove the worktree and branch used to archive and one an agent tool created, names `.claude/worktrees/`, and names `git worktree list`
