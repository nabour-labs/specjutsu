## ADDED Requirements

### Requirement: Writing good tests keeps tests fast
The installed `sj-apply/writing-good-tests.md` SHALL have a section on fast tests. It SHALL tell
the agent to inject a clock or scheduler and advance it instead of waiting for real time, never
to raise a timeout to make a test pass, and that `sj test` and `sj verify` list a test that
takes at least `slow_after` seconds as slow.

#### Scenario: SKILL-031 Writing good tests says to keep tests fast
- **WHEN** the installed `sj-apply/writing-good-tests.md` is read
- **THEN** it has a section on fast tests that says to inject a clock or scheduler and advance it, says never to raise a timeout to make a test pass, and names `slow_after`
