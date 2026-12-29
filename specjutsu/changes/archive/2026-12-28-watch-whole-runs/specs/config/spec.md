## MODIFIED Requirements

### Requirement: The watch table sets when a scenario counts as stuck
`specjutsu.toml` MAY have a `[watch]` table with `stuck_after`, a whole number of at least 2 (default 5): the number of test runs in a row leaving a scenario not passed after which `sj watch` reports it as stuck. Any other value SHALL be a config error naming the key.

#### Scenario: CONF-042 stuck_after changes the stuck count and rejects bad values
- **WHEN** `specjutsu.toml` has `[watch] stuck_after = 3`, and in a second project `stuck_after = 1`
- **THEN** the first project's config has a stuck count of 3, and loading the second fails with `watch.stuck_after must be a whole number, at least 2`
