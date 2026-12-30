## MODIFIED Requirements

### Requirement: [gate] sets how an unarchived change counts
`specjutsu.toml` MAY have a `[gate]` table with the keys `unarchived` and `uncovered`, each either
`"fail"` (the default) or `"warn"`. Any other value or key SHALL be a config error naming it.

#### Scenario: CONF-090 The unarchived setting is read and defaults to fail
- **WHEN** `specjutsu.toml` is loaded with `[gate] unarchived = "warn"`, with
  `[gate] unarchived = "fail"`, with an empty `[gate]` table and without the table
- **THEN** the first config's setting is `warn` and the other three are `fail`

#### Scenario: CONF-091 A bad [gate] value or key is refused
- **WHEN** `specjutsu.toml` is loaded with `[gate] unarchived = "off"`, with
  `[gate] unarchived = false` and with `[gate] archive = "warn"`
- **THEN** the first two fail with `gate.unarchived must be "fail" or "warn"`, and the third fails
  with an error naming `gate.archive`

#### Scenario: CONF-115 The uncovered setting is read and defaults to fail
- **WHEN** `specjutsu.toml` is loaded with `[gate] uncovered = "warn"`, with
  `[gate] uncovered = "fail"`, with `[gate] unarchived = "warn"` alone and without the table
- **THEN** the first config's uncovered setting is `warn` and the other three are `fail`
- **AND** the third config's unarchived setting is `warn`

#### Scenario: CONF-116 A bad uncovered value is refused
- **WHEN** `specjutsu.toml` is loaded with `[gate] uncovered = "off"` and with
  `[gate] uncovered = true`
- **THEN** both fail with `gate.uncovered must be "fail" or "warn"`
