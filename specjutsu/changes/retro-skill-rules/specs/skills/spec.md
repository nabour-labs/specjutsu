## ADDED Requirements

### Requirement: The approved commit is the PR's head
When a final `sj-review` approved the change, the installed `sj-finish/SKILL.md` SHALL have a fresh
`sj-review` check what came after that approval: the archive and any merge before the push, and a CI fix
before the merge. The `sj-finish` subagent, which can't start a reviewer, SHALL be told in its brief
the approved commit, or that there was no final review, and SHALL report a commit without approval back.

#### Scenario: SKILL-161 What follows the approval is reviewed too
- **WHEN** the `## 3. Open the PR` section of the installed `sj-finish/SKILL.md` and the agent file
  `sj-finish.md` are read
- **THEN** after the item on `git fetch origin` and before the one that pushes the branch, the section
  says "When a final `sj-review` approved the change, the approved commit must be the PR's head: have a
  fresh `sj-review` check what came after the approval (archive, merge) before the push, and a CI fix before the merge"
- **AND** the section says the subagent's brief "names the approved commit, or says there was no final
  review", and the agent file says
  "Unless your brief names the last commit as approved or says there was no final review, stop before the
  first push and report it back" and "After a CI fix, report the new head as not yet approved"

### Requirement: A fix covers the finding's whole class
The installed `sj-apply` skill SHALL have a fix for a review finding cover every case of the finding's
class, not only the case it names: within the task, or within the change for a finding of the final
review. It SHALL have the re-review check the class. The installed `sj-review/SKILL.md` SHALL count the
other cases as part of the fix when a review is received.

#### Scenario: SKILL-162 The fix covers every case of the class
- **WHEN** the `### 5. The fix loop` section of the installed `sj-apply/SKILL.md`, the installed
  `implementer-prompt.md` and `test-writer-prompt.md`, the agent files `sj-implement.md` and
  `sj-tests.md`, and the `## Receiving a review` section of the installed `sj-review/SKILL.md` are read
- **THEN** the fix-loop section says "A fix covers every case of the finding's class, not only the one
  named"; both prompts and both agent files say "Fix every case of a finding's class in this task, or in
  the change for a final-review finding, not only the one named" and "name a case outside it in your
  report"; the implementer prompt's rule on files outside the task's scope says "except for other cases
  of a final-review finding's class"; and `sj-review` says "Other cases of the same mistake are part of the fix"

#### Scenario: SKILL-163 The re-review checks the class
- **WHEN** the installed `sj-apply/re-review-prompt.md` is read
- **THEN** it says "Look for other cases of the finding's class in the files of this task, or of the
  change for a final-review finding: one left makes it `not fixed`"; its rule on reading only the new commits says "except to look for other cases of a
  finding's class"; and its rule on not reopening accepted parts says "except for another case of an
  earlier finding's class"

### Requirement: sj-propose compares the requirements with the scenarios
The check step of the installed `sj-propose/SKILL.md` SHALL tell the agent to check each clause of a
SHALL sentence against a named scenario, and to read each `(no-scenario: …)` task against the
requirement it touches.

#### Scenario: SKILL-164 Each SHALL clause and no-scenario task is read against the specs
- **WHEN** the `## 6. Check it` section of the installed `sj-propose/SKILL.md` is read
- **THEN** it says "Check each clause of a SHALL sentence against a named scenario", "a clause with
  none gets a scenario or comes out", "Read each `(no-scenario: …)` task against the requirement it
  touches" and "if it builds part of one, name that part's scenario instead"

### Requirement: Text moved out of sj-propose and sj-finish keeps every rule
specjutsu SHALL ship `sj-propose/existing-tests.md` and `sj-finish/refused-cleanup.md` with the text
moved into them word for word, and each `SKILL.md` SHALL say when to read its file.

#### Scenario: SKILL-165 No rule is lost in the moves
- **WHEN** `sj init --agents claude,codex` runs and the installed skills are read
- **THEN** both `.claude/skills/` and `.agents/skills/` have `sj-propose/existing-tests.md`, holding
  word for word (line breaks aside) the list that the `## From existing tests` section had at commit
  2ab5bd67, from "Run without `--write` first." to "closes every task.", and
  `sj-finish/refused-cleanup.md`, holding the same way the text of `## 4. After the PR merges` at that
  commit from "If `remove` or `-d` refuses, check what is left" to "say so when you ask."
- **AND** the first section says "Read `existing-tests.md` before you run it", and the second says "If
  `remove` or `-d` refuses, read `refused-cleanup.md` before using `--force` or `-D`"

## MODIFIED Requirements

### Requirement: sj-propose covers specs drafted from existing tests
The `sj-propose` skill SHALL have a section on drafting specs from existing tests that names
`sj spec infer` and has the agent read `existing-tests.md` first. The section and that file together
SHALL tell the agent to run `sj spec infer` on one area at a time, read each test at the file and line
its marker names, and replace both markers with a concrete WHEN and THEN before running
`sj spec check`.

#### Scenario: SKILL-021 sj-propose names the infer workflow
- **WHEN** the installed `sj-propose` skill is read
- **THEN** it has a `From existing tests` section that names `sj spec infer`, `--write`, replacing the `[NEEDS CLARIFICATION` markers from the test, and `sj spec check`
