## ADDED Requirements

### Requirement: The verify build check gets the cargo suites' env
`sj verify` SHALL build the Cargo tests with the `env` of the `cargo` suites.

#### Scenario: LOOP-246 A test that needs the env at compile time builds
- **WHEN** the `cargo` suite has `env = { GREETING = "hi" }`, an open change's FOO-001 test uses `env!("GREETING")` and has passed after a red run, and `sj verify` runs with `GREETING` unset
- **THEN** it reports no file that fails to compile and prints `verify: ok`
