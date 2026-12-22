## ADDED Requirements

### Requirement: The reviewer agent names the skills that dispatch it
The `description` of the `.claude/agents/sj-review.md` that the Claude Code adapter writes SHALL
name `sj-propose`, `sj-clarify` and `sj-apply` as the skills that dispatch it, since the plan
review runs before `sj-apply`.

#### Scenario: ADAPT-131 The reviewer's description names its three callers
- **WHEN** `sj init --agents claude` runs and `.claude/agents/sj-review.md` is read
- **THEN** its `description:` line ends with `Dispatched by sj-propose, sj-clarify and sj-apply.`
