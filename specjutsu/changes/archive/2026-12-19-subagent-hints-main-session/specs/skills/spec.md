## ADDED Requirements

### Requirement: Subagent hints apply only in the main session
The generated subagents cannot start subagents, so a skill that a generated subagent also
runs SHALL say that its hint to hand work to a subagent applies only when the skill runs in
the main session, and that inside the subagent the work is done there. The `sj-review` skill's
"Delegate" hint and the `sj-finish` skill's hint to hand mechanical fixes to the `sj-finish`
subagent SHALL each say this.

#### Scenario: SKILL-067 Delegation hints are limited to the main session
- **WHEN** the installed `sj-review/SKILL.md` and `sj-finish/SKILL.md` are read
- **THEN** the sentence in `sj-review` that hands diff reading to subagents and the sentence in `sj-finish` that hands mechanical fixes to the `sj-finish` subagent each say it applies only in the main session, and each skill says that inside its own subagent the work is done there instead
