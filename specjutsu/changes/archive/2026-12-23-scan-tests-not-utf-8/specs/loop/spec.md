## ADDED Requirements

### Requirement: Closing a task needs every test file to be readable
When a task names a scenario and a test file the scan matches is there but can't be read, `sj task
done` SHALL stop with exit 2 and an error that names the file, in every mode, and SHALL NOT check the
task's box.

#### Scenario: LOOP-237 Closing a task stops at a test file that can't be read
- **WHEN** a task names a scenario, a test file the scan matches can't be read, and `sj task done` runs in any mode
- **THEN** it exits 2, stderr says `cannot read` and names the file, and the task's box stays unticked
