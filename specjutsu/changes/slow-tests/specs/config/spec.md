## ADDED Requirements

### Requirement: The test table sets the slow threshold
`specjutsu.toml` MAY have a `[test]` table with `slow_after`, a whole number of seconds, at
least 1 (default 5): a test that takes at least this long is slow. Any other value SHALL be a
config error naming the key.

#### Scenario: CONF-043 slow_after sets the threshold and rejects bad values
- **WHEN** `specjutsu.toml` has `[test] slow_after = 10`, a second project has `slow_after = 0`, and a third has no `[test]` table
- **THEN** the first project's slow threshold is 10 seconds, loading the second fails with `test.slow_after must be a whole number of seconds, at least 1`, and the third's threshold is 5 seconds
