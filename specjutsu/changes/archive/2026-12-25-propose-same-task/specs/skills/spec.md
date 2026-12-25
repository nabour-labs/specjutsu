## ADDED Requirements

### Requirement: sj-propose keeps one code path's success and failure cases together
The `tasks.md` section of the installed `sj-propose/SKILL.md` SHALL tell the agent to keep a
success case and the failure case the same code path handles in one task, so both can go red
together.

#### Scenario: SKILL-167 A success case and its failure case share a task
- **WHEN** the `## 5. tasks.md` section of the installed `sj-propose/SKILL.md` is read
- **THEN** it says "Keep a success case and the failure case the same code path handles in one
  task, so both can go red together"
