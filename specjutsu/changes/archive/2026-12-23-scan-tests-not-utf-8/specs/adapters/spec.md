## ADDED Requirements

### Requirement: The pre-edit hook says why it can't compare scenarios
When the pre-edit hook refuses an edit for want of a red run and couldn't compare the scenarios with
the merge-base because a test file can't be read, its reasons SHALL name that file.

#### Scenario: ADAPT-132 The pre-edit hook names a test file it can't read
- **WHEN** the active task's scenario has no red run, a test file the scan matches can't be read, and `sj hook check-edit` runs on a source file in `guided` mode
- **THEN** it still refuses the edit, and its reasons say `cannot read` and name the file
