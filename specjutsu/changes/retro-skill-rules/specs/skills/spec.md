## ADDED Requirements

### Requirement: The approved commit is the PR's head
The installed `sj-finish/SKILL.md` SHALL say, between the last merge of the default branch and the
push, that when `review:` lists `final` and the archive or a merge came after the final review, a fresh
`sj-review` approves the last commit first. The `sj-finish` subagent, which can't start a reviewer,
SHALL hand that step back.

#### Scenario: SKILL-161 The last commit is approved before the push
- **WHEN** the `## 3. Open the PR` section of the installed `sj-finish/SKILL.md` and the agent file
  `sj-finish.md` are read
- **THEN** after the item on `git fetch origin` and before the one that pushes the branch, the section
  says "When `review:` lists `final` and the archive or a merge came after the final review, have a
  fresh `sj-review` approve the last commit before the push, so the approved commit is the PR's
  head", and the agent file says "If the last commit has no approval, stop before the push and report
  it back"

### Requirement: A fix covers the finding's whole class
The installed `sj-apply` skill SHALL have a fix for a review finding cover every case of the finding's
class within the task, not only the case it names, and SHALL have the re-review check the class.

#### Scenario: SKILL-162 The fix covers every case of the class
- **WHEN** the `### 5. The fix loop` section of the installed `sj-apply/SKILL.md`, the installed
  `implementer-prompt.md`, and the agent files `sj-implement.md` and `sj-tests.md` are read
- **THEN** the section says "A fix covers every case of the finding's class, not only the one named",
  and the prompt and both agent files say "Fix every case of a finding's class in this task, not only
  the one named" and "name a case outside the task in your report"

#### Scenario: SKILL-163 The re-review checks the class
- **WHEN** the installed `sj-apply/re-review-prompt.md` is read
- **THEN** it says "Look for other cases of the finding's class in this task: one left makes it
  `not fixed`", and its rule on not reopening accepted parts says "except for another case of an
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
