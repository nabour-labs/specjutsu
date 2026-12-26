## ADDED Requirements

### Requirement: The gate's Cargo runs get the cargo suites' env
The gate SHALL give its head, red-on-base and replayed Cargo builds and test runs the `env` of
the `cargo` suites. In the red-on-base and replayed runs, the gate's own build folder SHALL win
over a `CARGO_TARGET_DIR` set there.

#### Scenario: GATE-244 The head and base runs get the env
- **WHEN** the `cargo` suite has `env = { GREETING = "hi", CARGO_TARGET_DIR = "suite-target" }`, a change adds FOO-001 whose test uses `env!("GREETING")` and asserts a function returns 2, the function returns 1 on `main` and 2 on the branch, and `sj gate --base main` runs with `GREETING` unset
- **THEN** the gate passes and reports FOO-001 as `red:assert`
- **AND** the head run builds in `suite-target/` and the base run in `target/sj-base`

#### Scenario: GATE-245 The replayed test gets the env
- **WHEN** the `cargo` suite has `env = { GREETING = "hi" }`, FOO-001's test asserts that `std::env::var("GREETING")` is `hi` and that a function returns 2, the function returns 1 on `main` and 2 on the branch, its `feat(FOO-001): green` commit edits the test without weakening it, and `sj gate --base main` runs with `GREETING` unset
- **THEN** the gate passes with no `test-weakened` line
