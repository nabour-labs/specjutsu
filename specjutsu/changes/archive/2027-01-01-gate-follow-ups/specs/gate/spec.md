## ADDED Requirements

### Requirement: An archive takes on by text only what specs holds
When the branch archives a change, a scenario that the change held without an ID on the merge base
(GATE-286) SHALL be taken on through that archive only under an ID that a scenario in `specs/`
has at head. An ID that only another change's copy has for the same name and steps, in that
change's folder under `changes/`, SHALL NOT be taken on through it. Which IDs a scenario without
an ID is matched to, and what a checked task takes on, SHALL stay as GATE-286 says.

#### Scenario: GATE-310 Archiving one of two changes with the same scenario takes on only its own
- **WHEN** on `main` the open changes `add-math` and `more-math` each add the scenario
  `Adds two numbers` with no ID and the same steps, with no test; the branch gives them the IDs
  MATH-001 and MATH-003, checks a task of `add-math` naming MATH-001, names MATH-003 in an
  unchecked task of `more-math`, adds `add` and a test of MATH-001 that fails on `main`, and archives
  `add-math`
- **THEN** in guided mode `sj gate --base main` passes with MATH-001 proven, and no failure names
  MATH-003

#### Scenario: GATE-311 [keep] Each of two changes with the same scenario is held to its own tick
- **WHEN** the branch of GATE-310 archives nothing and instead also checks the task of
  `more-math` that names MATH-003
- **THEN** `sj gate --base main` fails with `untested MATH-003`, and no failure is
  `untested MATH-001`

#### Scenario: GATE-313 [keep] A scenario given its ID after the archive is still taken on
- **WHEN** `main` holds the open change `add-math`, which adds the scenario `Adds two numbers`
  with no ID and no test; the branch checks its task, archives `add-math` with `--force`, then
  runs `sj ids --write`, which writes MATH-001 to `specs/` only
- **THEN** `sj gate --base main` fails with `untested MATH-001`

### Requirement: The gate says how to fix a test that passes on base
`sj gate` SHALL print, under each `fail    green-on-base <ID> <test>` line, the line
`        fix: the test passes on the base code: make it check the new behaviour, or mark <ID> [keep] if its behaviour is unchanged`.
The `info    green-on-base` line of an untouched test (GATE-081) SHALL have no `fix:` line.

#### Scenario: GATE-312 A green-on-base failure has a fix line naming keep
- **WHEN** `main` holds MATH-002 in `specs/` with the passing test `math_002_muls`, and an open
  change that modifies MATH-002 with an unchecked task naming it; the branch only checks that task
- **THEN** `sj gate --base main` prints `fail    green-on-base MATH-002 math_002_muls` and, on the
  next line,
  `        fix: the test passes on the base code: make it check the new behaviour, or mark MATH-002 [keep] if its behaviour is unchanged`
