## ADDED Requirements

### Requirement: sj verify reports a lost test result
When a scenario's run in `sj verify` fails because it lost a test's result, `sj verify` SHALL
report a problem for each lost test, `lost <name>  <ID>`, and SHALL NOT count the scenario as
passing.

#### Scenario: LOOP-250 A lost test is a verify problem
- **WHEN** FOO-001 maps to passing test `foo_001_adds` in `tests/a.rs` and to `foo_001_aborts` in `tests/b.rs`, which calls `std::process::abort`, and `sj verify` runs
- **THEN** it is not `verify: ok` and prints `lost foo_001_aborts  FOO-001` followed by `        fix: run sj test FOO-001; a test binary stopped early (a crash or std::process::exit), so fix that`

#### Scenario: LOOP-251 A run with a lost same-named test isn't reused
- **WHEN** FOO-001 maps to two tests named `foo_001_adds`, one of which calls `std::process::abort`, and `sj verify` runs twice on the same tree
- **THEN** the second `sj verify` runs the tests again and reports `foo_001_adds` as lost

## MODIFIED Requirements

### Requirement: sj verify says how to fix each problem line of the common kinds
`sj verify` SHALL print a `fix:` line under every problem line of kind `untested`, `failing`,
`build-failed`, `orphan`, `uncovered`, `unknown`, `clarify`, `archive` and `lost`, in addition to the
kinds that print one today. The fixes SHALL be:

- `untested <ID>`: `write a test that names <ID> (in its name or a spec: <ID> comment), then run sj test <ID>`
- `failing <test>  <ID>`: `run sj test <ID> to see the failure; fix the code, not the test (sj-debug if it is unexpected)`
- `build-failed <ID>` and `build-failed <file>`: `run sj test <ID> to see the compile error` and `fix the compile error in <file>`
- `lost <name>  <ID>`: `run sj test <ID>; a test binary stopped early (a crash or std::process::exit), so fix that`
- `orphan <ID> <test>`: `correct the ID in the test, or add scenario <ID> to a spec`
- `uncovered <ID>`: `name <ID> in a task of the change's tasks.md`
- `unknown <ID> (…)`: `a task names <ID>, which no scenario defines: correct the ID or add the scenario`
- `clarify <question> (…)`: `answer it with the user (sj-clarify), then replace the marker`
- `archive <change>: …`: `correct the delta spec so sj spec archive can merge it (sj spec validate <change> shows the same)`

`sj verify --json` SHALL carry each as the problem's `hint`.

#### Scenario: LOOP-127 An untested scenario says how to test it
- **WHEN** change `autorun-window` adds AUTO-007 and no test names it
- **THEN** `sj verify autorun-window` prints `untested AUTO-007` followed by `        fix: write a test that names AUTO-007 (in its name or a spec: AUTO-007 comment), then run sj test AUTO-007`

#### Scenario: LOOP-128 A failing test and an orphan say how to fix them
- **WHEN** AUTO-007's test fails, and a test `auto_099_ghost` names AUTO-099, which no spec defines
- **THEN** `failing … AUTO-007` is followed by `        fix: run sj test AUTO-007 to see the failure; fix the code, not the test (sj-debug if it is unexpected)`, and `orphan AUTO-099 …` is followed by `        fix: correct the ID in the test, or add scenario AUTO-099 to a spec`

#### Scenario: LOOP-129 Spec-check problems say how to fix them
- **WHEN** change `autorun-window` adds AUTO-008 that no task names, and its proposal.md has `[NEEDS CLARIFICATION: which window?]`
- **THEN** `uncovered AUTO-008` is followed by `        fix: name AUTO-008 in a task of the change's tasks.md`, and the `clarify which window? (…)` line is followed by `        fix: answer it with the user (sj-clarify), then replace the marker`
