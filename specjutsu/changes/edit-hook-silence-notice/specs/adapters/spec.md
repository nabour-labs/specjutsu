## ADDED Requirements

### Requirement: The pre-edit decision records the source files it judged
Every pre-edit hook and `sj hook check-edit` SHALL append one line, the path relative to the work
tree, to `<git-dir>/specjutsu/edits` for each implementation file it decides on, whether it
allows, warns or blocks. `<git-dir>` is the git directory of the work tree that judged the file
(ADAPT-040), so a linked worktree keeps its own trace. Test files, files under the spec root and
non-source files SHALL NOT be recorded. A trace that cannot be written SHALL NOT change the
decision, its output or its exit code.

#### Scenario: ADAPT-062 The edit check records a source file and skips a test file
- **WHEN** `sj hook check-edit src/auth.rs` blocks for AUTH-005 and `sj hook check-edit tests/auth.rs` allows
- **THEN** `.git/specjutsu/edits` holds exactly one line, `src/auth.rs`

#### Scenario: ADAPT-063 An edit in a linked worktree is recorded in that worktree
- **WHEN** the Claude hook runs with `CLAUDE_PROJECT_DIR` set to the main checkout for an edit to `.claude/worktrees/fix/src/auth.rs`
- **THEN** the worktree's git directory gains `specjutsu/edits` with the line `src/auth.rs`, and the main checkout's `.git/specjutsu/edits` is unchanged

#### Scenario: ADAPT-064 An unwritable trace changes nothing
- **WHEN** `.git/specjutsu` is a file, so the trace cannot be created, and `sj hook check-edit src/auth.rs` runs with AUTH-005 red in the ledger
- **THEN** it exits 0 and prints nothing, as it does with a writable trace
- **AND** once that file is removed, the same check exits 0 and `.git/specjutsu/edits` holds `src/auth.rs`
