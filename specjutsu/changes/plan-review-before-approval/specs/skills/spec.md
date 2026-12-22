## ADDED Requirements

### Requirement: sj-clarify settles the plan review before it asks for approval
The shipped sj-clarify skill SHALL have a numbered plan review step right before its approval
step. When `sj next <change>` lists `plan` in its `review:` line, the step SHALL have a fresh
`sj-review` review the change in plan mode, for `Size: small` and `Kind: bug` changes too, and
SHALL have its findings settled before the user is asked to approve. It SHALL skip the review once
a test for the change is committed or one of its tasks is closed. After the last round, findings
still open SHALL go to the user to decide. When the user asks for a change instead of approving, the
step SHALL run again before the next ask.

#### Scenario: SKILL-150 The plan review comes before the approval
- **WHEN** the shipped sj-clarify SKILL.md is read
- **THEN** the numbered step right before its last step says to start `sj-review` in plan mode when
  the `review:` line lists `plan`, "for small and bug changes too", and to skip it once a task is
  closed or a `test(<ID>): red` commit exists for the change
- **AND** the last step says to ask the user to approve once `sj spec check` is clean "and the plan
  review is settled", and, if the user asks for a change, to repeat the plan review step before
  asking again

#### Scenario: SKILL-151 Findings are fixed, reviewed again, and at the last round go to the user
- **WHEN** the plan review step of the shipped sj-clarify SKILL.md is read
- **THEN** it says to fix findings with `sj-propose`, to ask the user about a finding only the user
  can decide, and to start a fresh reviewer after the fixes, for at most the rounds in the
  `review:` line
- **AND** it says that if the last round is still `CHANGES_REQUESTED`, to tell the user the open
  findings and each side's view, and to let the user decide

#### Scenario: SKILL-152 The plan review works without named subagents
- **WHEN** the plan review step of the shipped sj-clarify SKILL.md is read
- **THEN** it says to give the reviewer the change's name and none of your reasoning, and to use a
  general subagent when the tool has no named ones
- **AND** it says that with no subagents at all, the agent reviews the plan itself from the files in
  plan mode and tells the user so when it asks for approval

### Requirement: A settled plan review is recorded as a commit
The shipped sj-clarify skill SHALL have the agent record a settled plan review by committing the
change folder, and nothing else, with the subject `spec(<change>): plan reviewed`, on the change's
branch and never on the default branch. New files in the folder SHALL be part of that commit. It
SHALL say how to find that commit and compare the change folder with it, that no such commit means
the plan has not been reviewed, and that the plan counts as reviewed and unchanged when only the `approval` file,
`Files:` lines or IDs renumbered by `sj ids rebase` differ.

#### Scenario: SKILL-153 The record is written and can be checked
- **WHEN** the plan review step of the shipped sj-clarify SKILL.md is read
- **THEN** before it starts a review it gives
  `git log -1 --format=%H --fixed-strings --grep="spec(<change>): plan reviewed"`,
  `git diff <that commit> -- <spec_root>/changes/<change>` and
  `git status --short -- <spec_root>/changes/<change>`, and says to go on to the approval step when
  only the `approval` file, `Files:` lines or IDs renumbered by `sj ids rebase` changed since that
  commit
- **AND** it says that when the first command prints nothing, the plan has not been reviewed: run
  the review
- **AND** after the review is settled it gives `git add <spec_root>/changes/<change>`, then
  `git commit --allow-empty -m "spec(<change>): plan reviewed" -- <spec_root>/changes/<change>`, and
  says to commit on the change's branch, never the default branch

### Requirement: sj-apply does not repeat a plan review
The shipped sj-apply skill SHALL, before task 1 and when the `review:` line lists `plan`, check the
plan review's record as sj-clarify's plan review step says. When the plan was reviewed and has not
changed since, it SHALL NOT review it again. Otherwise it SHALL run that step before any test.

#### Scenario: SKILL-155 sj-apply reviews only a plan with no current record
- **WHEN** the `## Plan review` section of the shipped sj-apply SKILL.md is read
- **THEN** it says to check the record before task 1 as step 5 of `sj-clarify` says, not to repeat
  the review for a plan "reviewed and unchanged since", and otherwise to run step 5 before any test
- **AND** step 5 of the shipped sj-clarify SKILL.md is the plan review step

## MODIFIED Requirements

### Requirement: sj-apply follows the project's review settings
The installed `sj-apply` skill SHALL read the `review:` line of `sj next` and SHALL: when it lists
`plan`, make sure before the first task that the plan has been reviewed with `sj-review` in plan
mode, as SKILL-155 says; send each task
to a fresh reviewer when it lists `per-task`; otherwise close a task on `sj verify` evidence
alone, except that a `(no-scenario: …)` task that edits source, a task whose `pairing:` is
`single` and a task reported `DONE_WITH_CONCERNS` are always reviewed; run the final review when
it lists `final`; and stop the fix loop after the number of rounds it gives.

#### Scenario: SKILL-035 sj-apply reads the review line
- **WHEN** the installed `sj-apply` skill is read
- **THEN** it names the `review:` line, `plan`, `per-task`, `final` and `rounds`, and says a `DONE_WITH_CONCERNS` task is always reviewed

### Requirement: sj-review has a plan mode
The installed `sj-review` skill SHALL have a plan mode that, before any code exists, checks the
change's scenarios, that every requirement has a scenario and every scenario a task, and the
order of the tasks, and answers `APPROVED` or `CHANGES_REQUESTED`. It SHALL say that
`sj-propose` and `sj-clarify` run it before the user approves, and `sj-apply` only for a plan with
no current record.

#### Scenario: SKILL-036 sj-review reviews a plan
- **WHEN** the installed `sj-review` skill is read
- **THEN** it has a `## Plan mode` section that names scenarios, task order, `APPROVED` and `CHANGES_REQUESTED`

#### Scenario: SKILL-157 Plan mode says who runs it and when
- **WHEN** the `## Plan mode` section of the installed `sj-review` skill is read
- **THEN** it says `sj-propose` and `sj-clarify` run it "before the user approves", and `sj-apply`
  runs it before task 1 only when the plan has no review on record or changed since

### Requirement: sj-propose and sj-clarify end with the user's approval
The shipped sj-propose and sj-clarify skills SHALL say that once `sj spec check <change>` reports
no `clarify` line and the plan review is settled, the agent shows the user the proposal and scenario
list, asks whether they
approve it, and runs `sj spec approve <change>` only after the user says yes; that a change
marked `Size: small` or `Kind: bug` needs no approval; and that the agent never approves on its
own judgment.

#### Scenario: SKILL-101 sj-propose asks before it approves
- **WHEN** the shipped sj-propose SKILL.md is read
- **THEN** its check step names `sj spec approve <change>`, says to run it only after the user
  says yes, and says small and bug changes skip it

#### Scenario: SKILL-102 sj-clarify ends with approval
- **WHEN** the shipped sj-clarify SKILL.md is read
- **THEN** its last step says to ask the user to approve once `sj spec check` is clean and to
  run `sj spec approve <change>` on their yes

#### Scenario: SKILL-154 sj-propose runs the plan review before it asks
- **WHEN** the check step of the shipped sj-propose SKILL.md is read
- **THEN** it says to run the plan review, step 5 of `sj-clarify`, before it says to ask the user to
  approve, and that small and bug changes skip the approval, "not the review"
- **AND** it says a change with `clarify` lines goes to `sj-clarify`, which goes on to the plan review
  and the approval

### Requirement: A feature session asks once for the user's approval of its scenarios
The feature brief SHALL tell the session to ask for approval once, at the end of `sj-clarify` and
before it sends `clarified`, leaving `sj-propose`'s own approval step for then. It SHALL have the
session settle the plan review before that request, sending a finding only the user can decide as a
`QUESTION`; a fix SHALL settle it before it sends `clarified`. The request SHALL
be a `QUESTION` with a short summary of the proposal and each scenario's ID, name, WHEN and THEN.
The session SHALL run `sj spec approve <change>` only when the answer quotes the user's yes. If
the scenarios change after approval, it SHALL ask again, marking what changed. A one-scenario fix
SHALL skip approval; a fix that grows past one scenario SHALL drop its `Size: small` line and ask
like a feature.

#### Scenario: SKILL-124 The brief asks for approval once, with the full scenarios
- **WHEN** the installed `sj-orchestrate/feature-brief.md` is read
- **THEN** it says to ask once, at the end of `sj-clarify` and before `clarified` and not in `sj-propose`, with a `QUESTION` giving a summary and each scenario's ID, name, WHEN and THEN; to run `sj spec approve <change>` only on the user's quoted yes; to ask again, marking what changed, if the scenarios change; and that a one-scenario fix skips it while one that grows drops `Size: small` and asks

#### Scenario: SKILL-156 A feature session settles the plan review before its approval question
- **WHEN** the installed `sj-orchestrate/feature-brief.md` is read
- **THEN** step 2 of its chain says the plan review and the approval wait for step 3, and step 3 names
  settling the open questions, then the plan review, then the one approval question, then
  `STATUS <feature> clarified`, in that order, and says a finding only the user can decide goes as a
  `QUESTION`
- **AND** its fix path says to run the plan review before `clarified`, and that a one-scenario fix
  skips the approval, "not the plan review"
