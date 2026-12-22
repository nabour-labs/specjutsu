## ADDED Requirements

### Requirement: The agent files say how to wait for a run
The Claude Code adapter SHALL write `.claude/agents/sj-tests.md`, `sj-implement.md`, `sj-single.md`
and `sj-review.md` so that each tells the subagent to start nothing to wait for a run, and to end
its turn without a report until the run's completion notice arrives. Each SHALL keep telling it that
it can run a command in the foreground with a timeout long enough.

#### Scenario: ADAPT-130 The agent files say how to wait
- **WHEN** `sj init --agents claude` runs and `.claude/agents/sj-tests.md`, `sj-implement.md`, `sj-single.md` and `sj-review.md` are read
- **THEN** each says "Start nothing to wait for a run: no monitor, timer, `sleep` or process watch. End your turn without a report and go on when the run's completion notice arrives", and still says to run a command "in the foreground with a timeout long enough"
