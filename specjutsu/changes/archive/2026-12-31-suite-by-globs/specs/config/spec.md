## MODIFIED Requirements

### Requirement: A skipped suite can declare allow_unverifiable
A `[[package.suite]]` with `red_on_base = "skip"` SHALL accept a boolean `allow_unverifiable`,
false when left out, and `sj` SHALL keep it when it writes the config back. `sj` SHALL refuse the
key, whatever its value, on a suite whose `red_on_base` is not `skip` and on a `cargo` suite.

#### Scenario: CONF-111 A skipped suite declares allow_unverifiable
- **WHEN** a `playwright` suite declares `red_on_base = "skip"`, `reason = "needs staging API"` and `allow_unverifiable = true`
- **THEN** the config loads with the setting on for that suite, and writing it back keeps `allow_unverifiable = true`

#### Scenario: CONF-112 allow_unverifiable without skip is refused
- **WHEN** a `vitest` suite of package `web` declares `allow_unverifiable = true` and no `red_on_base`
- **THEN** loading fails naming `web`, `vitest` and ``` `allow_unverifiable` is only for red_on_base = "skip" ```
- **AND** it fails the same way with `allow_unverifiable = false`

#### Scenario: CONF-113 allow_unverifiable on a cargo suite is refused
- **WHEN** a `cargo` suite declares `red_on_base = "skip"`, a `reason` and `allow_unverifiable = true`
- **THEN** loading fails naming `cargo` and ``` `allow_unverifiable` is not supported on cargo suites ```

#### Scenario: CONF-114 A second suite of a runner can declare allow_unverifiable
- **WHEN** package `web` has two `playwright` suites and only the second declares `red_on_base = "skip"`, a `reason` and `allow_unverifiable = true`
- **THEN** the config loads with the setting on for the second suite only
