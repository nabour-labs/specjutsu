## ADDED Requirements

### Requirement: A scenario merged ahead of its code waits for it
A scenario of the local spec root SHALL be **waiting for its code** when, on the merge base, an
open change adds it, or modifies it so that it differs from the merge base's `specs/` as the gate
compares scenarios, its text without the ID isn't a scenario without an ID there (GATE-036), and
that change's `tasks.md` has an unchecked task naming its ID and no checked task
naming it.

`sj gate` and `sj verify` SHALL classify a waiting scenario as **added** when the merge base's
`specs/` lacks its ID, otherwise as **modified**, once the branch takes it on while it still
exists at head: a checked task of that change at head names it, the branch archives that change, or
a test linked to it is new or edited since the merge base. Until then they SHALL classify it by comparing base and head, so a
branch that leaves the change alone is not blocked.

#### Scenario: GATE-246 A scenario merged ahead of its code is proven as added
- **WHEN** `main` holds open change `add-math` adding `MATH-001` (`add(2, 3)` is 5) with unchecked task 1.1 naming it, unchecked task 1.2 naming no scenario and no `add` function, and branch `feature` adds `add` and the test `math_001_adds` under `tests/`, checks task 1.1, and runs `sj gate --base main --json`
- **THEN** the gate passes, `changes` has `MATH-001` as `added`, and `proven` lists it with `"red": "red:compile"`

#### Scenario: GATE-247 A waiting scenario's test must fail on base
- **WHEN** `main` holds open change `add-math` adding `MATH-001` with unchecked task 1.1 naming it and an `add` function that already works, and `feature` adds only the passing test `math_001_adds`
- **THEN** the gate fails with reason `green-on-base MATH-001 math_001_adds`

#### Scenario: GATE-248 Ticking a waiting scenario's task without a test fails
- **WHEN** `main` holds the waiting `MATH-001` and `feature` checks task 1.1 and adds no test
- **THEN** the gate fails with reason `untested MATH-001`

#### Scenario: GATE-249 [keep] A branch that leaves a waiting change alone is not blocked
- **WHEN** `main` holds the waiting `MATH-001` and `feature` only edits `README.md`
- **THEN** the gate passes and `changes` in `--json` doesn't list `MATH-001`

#### Scenario: GATE-250 A waiting modified scenario must fail on base
- **WHEN** `main`'s `specs/` has `MATH-002` (`mul(2, 3)` is 5) with the passing test `math_002_muls`, open change `triple` modifies it to say 6 with unchecked task 1.1 naming it, and `feature` checks task 1.1 and changes neither test nor code
- **THEN** the gate fails with reason `green-on-base MATH-002 math_002_muls`

#### Scenario: GATE-251 Archiving the change in the same branch still takes it on
- **WHEN** `main` holds the waiting `MATH-001` with task 1.1 as `add-math`'s only task, and `feature` checks task 1.1 and archives `add-math` with `sj spec archive`, adding no test
- **THEN** the gate fails with reason `untested MATH-001`

#### Scenario: GATE-252 [keep] A task checked on the merge base leaves its scenario implemented
- **WHEN** `main` holds open change `add-math` with task 1.1 checked, a working `add` function and no test, and `feature` adds the passing test `math_001_adds`
- **THEN** the gate passes and `proven` lists `MATH-001` with `"red": "green:linked"`

#### Scenario: GATE-253 [keep] An unchanged copy in a waiting change is not waiting
- **WHEN** `main`'s `specs/` has `MATH-002` with a passing test, open change `triple` copies it unchanged under `## MODIFIED Requirements` with unchecked task 1.1 naming it and unchecked task 1.2 naming no scenario, and `feature` checks task 1.1
- **THEN** the gate passes and `changes` in `--json` doesn't list `MATH-002`

#### Scenario: GATE-254 Force-archiving a waiting change still takes it on
- **WHEN** `main` holds the waiting `MATH-001`, and `feature` runs `sj spec archive add-math --force` with task 1.1 unchecked and adds no test
- **THEN** the gate fails with reason `untested MATH-001`

#### Scenario: GATE-255 [keep] Giving an existing scenario its ID in a waiting change is not waiting
- **WHEN** `main`'s `specs/` has `Adds two numbers` without an ID, open change `number` modifies its requirement only to give it the ID `MATH-001`, with unchecked task 1.1 naming it and unchecked task 1.2 naming no scenario, and `feature` checks task 1.1
- **THEN** the gate passes and `changes` in `--json` doesn't list `MATH-001`

## MODIFIED Requirements

### Requirement: Implementing an existing scenario puts it in scope
A scenario that is unchanged in text but had no linked test on base and has one at head SHALL be
classified as **implemented** and treated like an added scenario by every gate rule, so a change
that implements a spec merged earlier must prove it. The one exception is a test that passes on
base, which is `green:linked` rather than `green-on-base`. When an implemented scenario has
several tests and at least one fails on base, that failure proves the scenario, and its tests that
pass on base are accepted. A scenario that is waiting for its code (GATE-246) and that the branch
takes on is classified added or modified instead, so a test of it that passes on base is
`green-on-base`.

#### Scenario: GATE-023 Implementing a previously untested scenario is gated
- **WHEN** base already has scenario MATH-001 with no test, and the change adds a test for MATH-001 and edits `src/lib.rs`
- **THEN** MATH-001 is classified as implemented, the change is not reported as an unspecified change, and MATH-001 must pass red-on-base
