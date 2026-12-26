## ADDED Requirements

### Requirement: Cargo suites agree on their environment
`specjutsu.toml` SHALL be refused, as an environment error naming the file, the variable and the
suites' packages, when two `cargo` suites give one `env` variable different values, in two packages or in one.

#### Scenario: CONF-110 Two cargo suites that disagree are refused
- **WHEN** packages `crates/x` and `crates/y` each have a `cargo` suite, with `env = { GREETING = "hi" }` and `env = { GREETING = "yo" }`, and `sj trace` runs
- **THEN** it exits 2 with an error naming `specjutsu.toml`, `GREETING`, `crates/x` and `crates/y`
- **AND** when both suites say `GREETING = "hi"`, the file is accepted
