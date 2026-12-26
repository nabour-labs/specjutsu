## ADDED Requirements

### Requirement: sj test applies a cargo suite's env
`sj test` SHALL build and run Cargo tests with the `env` of the `cargo` suites added to its own
environment, the suite's value winning.

#### Scenario: RUN-062 The build and the tests get the cargo suite's env
- **WHEN** the `cargo` suite has `env = { GREETING = "hi" }`, a test asserts that both `env!("GREETING")` and `std::env::var("GREETING")` are `hi`, and `sj test` runs with `GREETING=outer` set
- **THEN** that test passes and `sj test` exits 0
