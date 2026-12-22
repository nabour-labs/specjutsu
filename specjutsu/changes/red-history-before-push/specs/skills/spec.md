## ADDED Requirements

### Requirement: A feat commit names only scenarios with a red commit
The prompts and agent files that tell a subagent to commit `feat(<ID>): green` SHALL say to name only
IDs with an earlier `test(<ID>): red` commit, never a `[keep]` one, and to commit work on a `[keep]`
scenario alone as `refactor(<ID>): …`. The installed `sj-apply/SKILL.md` SHALL give the controller the
same limit, and the installed `sj-finish/SKILL.md` SHALL say to fix a `no-red-commit` line of
`sj verify` before the push.

#### Scenario: SKILL-158 The implementing subagents name only scenarios with a red commit
- **WHEN** the installed `sj-apply/implementer-prompt.md` and `single-prompt.md`, and the agent files
  `sj-implement.md` and `sj-single.md`, are read
- **THEN** each says, beside `feat(<ID>): green`, "Name only IDs with an earlier `test(<ID>): red`
  commit, never a `[keep]` one", and "commit work on a `[keep]` scenario alone as `refactor(<ID>): …`"

#### Scenario: SKILL-159 The controller knows the limit
- **WHEN** the `### 3. Code: `sj-implement`` section of the installed `sj-apply/SKILL.md` is read
- **THEN** it says "`feat(<ID>): green`, naming only IDs with a red commit"

#### Scenario: SKILL-160 sj-finish fixes the commit before the push
- **WHEN** the `## 1. Verify` section of the installed `sj-finish/SKILL.md` is read
- **THEN** it says "Fix a `no-red-commit` line before the push: afterwards only rewriting history can"
