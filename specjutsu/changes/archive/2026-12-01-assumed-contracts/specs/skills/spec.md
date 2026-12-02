## ADDED Requirements

### Requirement: The planning skills describe assumed contracts
The installed `sj-propose` skill SHALL show a scenario heading with `[assumed]`, say to use it
when a behaviour depends on an outside system's contract that nobody has checked against a
real sample, and say how to confirm it: record a real sample as a fixture, test the scenario
against it, then drop the marker. The installed `sj-clarify` skill SHALL tell the agent to
ask whether each outside contract a change relies on has been confirmed, and to mark the
scenarios `[assumed]` when it hasn't.

#### Scenario: SKILL-024 sj-propose explains the assumed marker
- **WHEN** the installed `sj-propose` skill is read
- **THEN** it shows a `#### Scenario:` heading with `[assumed]` after the ID, and names `fixture`, `real sample` and `sj verify`

#### Scenario: SKILL-025 sj-clarify asks whether outside contracts are confirmed
- **WHEN** the installed `sj-clarify` skill is read
- **THEN** it tells the agent to ask whether each outside contract is confirmed and names `[assumed]`
