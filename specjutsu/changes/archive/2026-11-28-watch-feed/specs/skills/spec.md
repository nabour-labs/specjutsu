## ADDED Requirements

### Requirement: sj-propose names the Files line
The installed `sj-propose` skill SHALL tell the agent to write a `Files:` line of globs under each task group in `tasks.md`, and say that `sj watch` flags edits outside it.

#### Scenario: SKILL-023 sj-propose shows a Files line under a task group
- **WHEN** the installed `sj-propose` skill is read
- **THEN** its tasks.md example has a `Files:` line directly under a `## ` group heading, and it names `sj watch` and `out of scope`
