## ADDED Requirements

### Requirement: sj spec validate checks Files lines in tasks.md
`sj spec validate` SHALL report a `Files:` line in `tasks.md` that has no globs, and a `Files:` line that is not directly under a task group heading, each with its line number.

#### Scenario: SPEC-074 An empty or misplaced Files line is reported
- **WHEN** `tasks.md` has `Files:` with nothing after it under `## 2. Tokens` on line 8, and `Files: docs/**` after a task line on line 14
- **THEN** validate reports `tasks.md:8: Files line has no globs` and `tasks.md:14: Files line must be directly under a group heading`
