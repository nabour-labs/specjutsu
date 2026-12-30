## ADDED Requirements

### Requirement: A skipped suite can declare allow_unverifiable
A `[[package.suite]]` with `red_on_base = "skip"` SHALL accept a boolean `allow_unverifiable`,
false when left out, and `sj` SHALL keep it when it writes the config back. `sj` SHALL refuse the
key, whatever its value, on a suite whose `red_on_base` is not `skip`, on a `cargo` suite, which
always runs on base, and on a suite that follows another of the same runner in its package, since
the first one sets the policy for all of them.

#### Scenario: CONF-111 A skipped suite declares allow_unverifiable
- **WHEN** a `playwright` suite declares `red_on_base = "skip"`, `reason = "needs staging API"` and `allow_unverifiable = true`
- **THEN** the config loads with the setting on for that suite, and writing it back keeps `allow_unverifiable = true`

#### Scenario: CONF-112 allow_unverifiable without skip is refused
- **WHEN** a `vitest` suite of package `web` declares `allow_unverifiable = true` and no `red_on_base`
- **THEN** loading fails naming `web`, `vitest` and ``` `allow_unverifiable` is only for red_on_base = "skip" ```
- **AND** it fails the same way with `allow_unverifiable = false`

#### Scenario: CONF-113 allow_unverifiable on a cargo suite is refused
- **WHEN** a `cargo` suite declares `red_on_base = "skip"`, a `reason` and `allow_unverifiable = true`
- **THEN** loading fails naming `cargo` and ``` `allow_unverifiable` is not for cargo suites, which always run on base ```

#### Scenario: CONF-114 allow_unverifiable on a second suite of a runner is refused
- **WHEN** package `web` has two `playwright` suites and only the second declares `red_on_base = "skip"`, a `reason` and `allow_unverifiable = true`
- **THEN** loading fails naming `web` and ``` `allow_unverifiable` belongs on the first playwright suite of the package ```
