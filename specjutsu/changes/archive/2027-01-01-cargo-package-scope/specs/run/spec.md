## MODIFIED Requirements

### Requirement: A scope narrows the run
`sj test SCOPE` SHALL treat a scope shaped like a scenario ID (`PREFIX-NNN`) as a scenario and run only the tests mapped to it, using the same mapping rules as `sj trace`. A scope that is a configured package path, or `<package>:<runner>`, SHALL select that package's suites. Any other scope SHALL be treated as a Cargo package name.

#### Scenario: RUN-002 A scenario ID runs only its mapped tests
- **WHEN** `sj test GATE-004` is run and two tests map to GATE-004
- **THEN** only those two tests run
- **AND** tests mapped to other scenarios do not run

#### Scenario: RUN-003 A scenario ID with no mapped test is an error
- **WHEN** `sj test` is given a well-formed scenario ID that no test maps to
- **THEN** no tests run
- **AND** sj reports that the scenario has no mapped test and exits 2

#### Scenario: RUN-004 Any other scope selects a package
- **WHEN** `sj test sj-core` is run in a workspace containing package `sj-core`
- **THEN** only the tests of package `sj-core` run

## ADDED Requirements

### Requirement: A package scope runs only that package's Cargo members
When a scope is a configured package path with a `cargo` suite, or `<package>:cargo`, the Cargo run SHALL test only the workspace members in that package. A member SHALL belong to the package with the longest path holding its folder, among the packages that have a `cargo` suite. When the package holds no member, `sj test` SHALL report it and exit 2 without running any suite. The Cargo run of a package scope SHALL be listed as `<package>:cargo` after that package, with or without another runner's suites. A `<package>:<runner>` scope that names no configured package, or a runner the package has no suite of, SHALL exit 2 without running a test.

#### Scenario: RUN-102 A package path runs only its members beside another runner
- **WHEN** members `crates/x` and `crates/y` (which depends on `crates/x`) each have one passing test and are packages with a `cargo` suite, the project also has a `vitest` suite, and `sj test crates/x --json` runs
- **THEN** `passed` is 1, and `suites` names only `crates/x:cargo`

#### Scenario: RUN-103 A package path runs its members in a Cargo-only project
- **WHEN** in the project of RUN-102 without the `vitest` suite, `sj test crates/y --json` runs
- **THEN** it exits 0, `passed` is 1, and `suites` names only `crates/y:cargo`

#### Scenario: RUN-104 A cargo suite scope runs only that package's members
- **WHEN** in the project of RUN-102, `sj test crates/y:cargo --json` runs
- **THEN** `passed` is 1, and `suites` names only `crates/y:cargo`

#### Scenario: RUN-105 The root package leaves out members of another package
- **WHEN** the root is both a member and package `.`, member `x` is package `x`, each has a `cargo` suite and one passing test, and `sj test .` runs
- **THEN** it reports 1 test passed, not 2

#### Scenario: RUN-106 A package that holds no member is an error
- **WHEN** package `tools` has a `vitest` suite and then a `cargo` suite, no workspace member is in it, and `sj test tools` runs
- **THEN** it exits 2, names `tools` as holding no Cargo member, and runs neither suite

#### Scenario: RUN-107 A cargo suite scope narrows a Cargo-only project
- **WHEN** in the project of RUN-102 without the `vitest` suite, `sj test crates/y:cargo --json` runs
- **THEN** `passed` is 1, and `suites` names only `crates/y:cargo`

#### Scenario: RUN-108 A package runs every member in it
- **WHEN** package `crates` with a `cargo` suite holds members `crates/a` and `crates/b`, member `other` is outside it, each has one passing test, and `sj test crates` runs
- **THEN** it reports 2 tests passed, not 3

#### Scenario: RUN-109 A package without a cargo suite owns no member
- **WHEN** the root member is in package `.` with a `cargo` suite, member `web/native` is under package `web`, which has only a `vitest` suite, member `x` is package `x` with a `cargo` suite, each member has one passing test, and `sj test .` runs
- **THEN** it reports 2 tests passed, not 3

#### Scenario: RUN-110 An unknown suite scope is an error in a Cargo-only project
- **WHEN** in the project of RUN-102 without the `vitest` suite, `sj test nope:cargo` or `sj test crates/x:vitest` runs
- **THEN** it exits 2 and runs no test
