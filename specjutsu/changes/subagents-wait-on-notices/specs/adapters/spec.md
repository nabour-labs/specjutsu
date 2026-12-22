## ADDED Requirements

### Requirement: The agent files say how to wait for a run
The Claude Code adapter SHALL write `.claude/agents/sj-tests.md`, `sj-implement.md`, `sj-single.md`
and `sj-review.md` so that each tells the subagent to start nothing to wait for a run, and to end
its turn without a report until the run's completion notice arrives. Each SHALL keep telling it that
it can run a command in the foreground with a timeout long enough.

#### Scenario: ADAPT-130 The agent files say how to wait
- **WHEN** `sj init --agents claude` runs and `.claude/agents/sj-tests.md`, `sj-implement.md`, `sj-single.md` and `sj-review.md` are read
- **THEN** each says "Start nothing to wait for a run: no monitor, timer, `sleep` or process watch. End your turn without a report and go on when the run's completion notice arrives", and still says to run a command "in the foreground with a timeout long enough"

## MODIFIED Requirements

### Requirement: The Claude Code subagents work from the brief
The `sj-tests`, `sj-implement` and `sj-review` agents the Claude Code adapter writes SHALL say
that the brief the controller sends (from `sj next --brief`) is complete, so they open no
prompt file and read no change folder beyond it, and SHALL say never to wait on a command with
`sleep`: run it in the foreground with a timeout long enough, or in the background, waiting
for it as ADAPT-130 says.

#### Scenario: ADAPT-088 The agents name the brief and forbid sleep-polling
- **WHEN** `sj init --agents claude` runs
- **THEN** `.claude/agents/sj-tests.md`, `sj-implement.md` and `sj-review.md` each name `sj next --brief` and `sleep`, and none names a file ending in `-prompt.md`
