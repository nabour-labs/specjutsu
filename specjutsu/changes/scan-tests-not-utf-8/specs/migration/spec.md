## ADDED Requirements

### Requirement: A migration says when it couldn't count the scenarios with no test
When `sj migrate --write` has written the migration but can't scan the project's tests, it SHALL print
the reason as a warning on stderr in place of the `next:` line that counts scenarios with no test, and
SHALL keep the exit code it would have had.

#### Scenario: MIG-028 An unreadable test file is named after a migration
- **WHEN** an OpenSpec project with one scenario has a test file `tests/a.rs` that can't be read, as in TRACE-043, git sees no uncommitted change, `sj doctor` would find no problem in the migrated project, and `sj migrate --from openspec --write` runs
- **THEN** it migrates the project and exits 0, stderr has a warning that says `cannot read tests/a.rs`, stdout has no `next:` line, and its last line is the `rollback:` line
