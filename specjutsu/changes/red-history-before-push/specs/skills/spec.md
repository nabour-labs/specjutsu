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
- **THEN** its step 1 says, before `git merge origin/<default>`, "Run `sj verify` and reword a
  commit with a `no-red-commit` line now: after the push only rewriting history can", and its step 3 says
  "Right before the push, run `sj verify`"

## MODIFIED Requirements

### Requirement: sj-finish renumbers clashing IDs before it merges the default branch
The installed `sj-finish` skill SHALL tell the agent, before `sj verify <change>`, to fetch,
run `sj ids rebase --base origin/<default>`, commit what it renumbered, and merge
`origin/<default>` into the branch, in that order. It SHALL say to archive only after
that merge. The `sj-finish` subagent's instructions SHALL tell it to run the same rebase when CI
or `sj verify` reports `id-taken` or `duplicate-id`.

#### Scenario: SKILL-092 [keep] sj-finish runs sj ids rebase before merging the default branch
- **WHEN** the installed `sj-finish/SKILL.md` is read
- **THEN** before `sj verify <change>` it says to fetch, run
  `sj ids rebase --base origin/<default>`, commit the renumber and merge `origin/<default>`, in that order

#### Scenario: SKILL-090 sj-finish archives after the branch is up to date
- **WHEN** the installed `sj-finish/SKILL.md` is read
- **THEN** its archive step comes after the merge of `origin/<default>` and says so

#### Scenario: SKILL-091 The sj-finish subagent renumbers on an ID clash
- **WHEN** the `sj-finish` subagent's body in `.claude/agents/sj-finish.md` is read
- **THEN** it says to run `sj ids rebase --base origin/<default>` when CI or `sj verify`
  reports `id-taken` or `duplicate-id`
