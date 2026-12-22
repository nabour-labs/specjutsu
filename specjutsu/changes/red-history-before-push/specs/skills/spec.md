## ADDED Requirements

### Requirement: A feat commit names only scenarios with a red commit
The prompts, agent files and skills that have an agent commit `feat(<ID>): green` SHALL say to name only
IDs with an earlier `test(<ID>): red` commit, never a `[keep]` one, and to commit work on a `[keep]`
scenario alone as `refactor(<ID>): …`. The installed `sj-apply/SKILL.md` SHALL give the controller the
same limit, count a line about a task's commit against closing the task, and have it run `sj verify`
before a push. The installed `sj-finish/SKILL.md` SHALL run `sj verify` before it merges the default
branch and again right before the push, and say to reword a commit with a `no-red-commit` line first.

#### Scenario: SKILL-158 Whoever writes the code names only scenarios with a red commit
- **WHEN** the installed `sj-apply/implementer-prompt.md`, `sj-apply/single-prompt.md` and
  `sj-debug/SKILL.md`, and the agent files `sj-implement.md` and `sj-single.md`, are read
- **THEN** each says "Name only IDs with an earlier `test(<ID>): red` commit, never a `[keep]` one", and
  "commit work on a `[keep]` scenario alone as `refactor(<ID>): …`"

#### Scenario: SKILL-159 The controller knows the limit
- **WHEN** the installed `sj-apply/SKILL.md` is read
- **THEN** its step 3 says "`feat(<ID>): green`, naming only IDs with a red commit", and its step 6 says
  "no problem line for its scenarios or commits" and "Push only after `sj verify`"

#### Scenario: SKILL-160 sj-finish checks before the merge and before the push
- **WHEN** the installed `sj-finish/SKILL.md` is read
- **THEN** its step 1 says, before `git merge origin/<default>`, "Run `sj verify <change>` and reword a
  commit with a `no-red-commit` line now: after the push only rewriting history can", and its step 3 says
  "Right before the push, run `sj verify`"
