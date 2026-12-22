## MODIFIED Requirements

### Requirement: sj-orchestrate goes on when sj usage can't run
The installed `sj-orchestrate/usage.md` SHALL tell the orchestrator to carry on without usage when
`sj usage` is missing or fails, for each finished feature, the token budget and the end of the batch,
and SHALL name sj 0.8.0 as the release that added the command. With a `token_budget` set, it SHALL
have the orchestrator tell the user once that the budget can't be checked. An error that names an
unknown session SHALL NOT count as such a failure: only that session goes without usage, and
only while it is unknown.

#### Scenario: SKILL-143 The batch goes on when sj usage is missing or fails
- **WHEN** the `## Without usage` section of the installed `sj-orchestrate/usage.md` is read, as by an orchestrator with `usage = true` whose sj 0.7.1 answers `unrecognized subcommand 'usage'`
- **THEN** it says "When `sj usage` is missing (it was added in sj 0.8.0) or fails, carry on without usage"
- **AND** its "Each feature" item says "write `no usage` in the batch record and archive the session as usual"
- **AND** its "The token budget" item says "with a `token_budget`, tell the user once in the batch that it can't be checked, hold no feature for it, and go on"
- **AND** its "The end of the batch" item says "show the totals you have, name what has no usage, and finish the batch"

#### Scenario: SKILL-144 A feature over budget is still held when sj usage works
- **WHEN** the `## The token budget` section of the installed `sj-orchestrate/usage.md` is read
- **THEN** it says "Hold a feature whose total passes `token_budget`" and "Send go only on the user's answer"

#### Scenario: SKILL-166 One unknown session doesn't turn usage off for the batch
- **WHEN** the `## Without usage` section of the installed `sj-orchestrate/usage.md` is read, as by an orchestrator that got `error   no Claude Code session <id> in this repository's transcripts` for one of its features
- **THEN** after the rules for a missing or failing `sj usage` it says "The error `no Claude Code session <id>` is not such a failure: only that session is unknown, perhaps because it has just started"
- **AND** it says "On a budget check, name its feature to the user once in the batch, don't hold it, keep checking the others, and try it again the next time you wake"
- **AND** it says "Write `no usage` for a session only if it is still unknown when you record its usage"
