## MODIFIED Requirements

### Requirement: Implementing an existing scenario puts it in scope
A scenario that is unchanged in text but had no linked test on base and has one at head SHALL be
classified as **implemented** and treated like an added scenario by every gate rule, so a change
that implements a spec merged earlier must prove it. The one exception is a test that passes on
base, which is `green:linked` rather than `green-on-base`. When an implemented scenario has
several tests and at least one fails on base, that failure proves the scenario, and its tests that
pass on base are accepted. A scenario that is unfinished on the merge base (GATE-246) and that the
branch takes on is classified added or modified instead, so a test of it that passes on base is
`green-on-base`.

#### Scenario: GATE-023 Implementing a previously untested scenario is gated
- **WHEN** base already has scenario MATH-001 with no test, and the change adds a test for MATH-001 and edits `src/lib.rs`
- **THEN** MATH-001 is classified as implemented, the change is not reported as an unspecified change, and MATH-001 must pass red-on-base

### Requirement: A scenario merged ahead of its code waits for it
A scenario of the local spec root SHALL be **unfinished** on the merge base when, there, an open
change adds it, or modifies it so that it differs from the merge base's `specs/` as the gate
compares scenarios, its text without the ID isn't a scenario without an ID there (GATE-036), no
checked task of that change's `tasks.md` names its ID, and that change isn't finished there: its
`tasks.md` is missing, holds no task or holds an unchecked one. An unfinished scenario SHALL also
be **waiting for its code** when that `tasks.md` has an unchecked task naming its ID.

A scenario that such a change holds without an ID on the merge base SHALL be unfinished too, under
the ID it has at head, when its text without the ID is the same at head, the merge base's `specs/`
has no scenario with that text, and the change isn't finished there. It is never waiting, and it
is classified as **added** once taken on.

`sj gate` and `sj verify` SHALL classify an unfinished scenario as **added** when the merge base's
`specs/` lacks its ID, otherwise as **modified**, once the branch takes it on while it still
exists at head: a checked task of that change at head names it, or the branch archives that
change. A test linked to it that is new or edited since the merge base SHALL take it on too, but
only when it is waiting for its code. Until then they SHALL classify it by comparing base and
head, so a branch that leaves the change alone is not blocked.

#### Scenario: GATE-246 A scenario merged ahead of its code is proven as added
- **WHEN** `main` holds open change `add-math` adding `MATH-001` (`add(2, 3)` is 5) with unchecked task 1.1 naming it, unchecked task 1.2 naming no scenario and no `add` function, and branch `feature` adds `add` and the test `math_001_adds` under `tests/`, checks task 1.1, and runs `sj gate --base main --json`
- **THEN** the gate passes, `changes` has `MATH-001` as `added`, and `proven` lists it with `"red": "red:compile"`

#### Scenario: GATE-247 A waiting scenario's test must fail on base
- **WHEN** `main` holds open change `add-math` adding `MATH-001` with unchecked task 1.1 naming it and an `add` function that already works, and `feature` adds only the passing test `math_001_adds`
- **THEN** the gate fails with reason `green-on-base MATH-001 math_001_adds`

#### Scenario: GATE-248 Ticking a waiting scenario's task without a test fails
- **WHEN** `main` holds the waiting `MATH-001` and `feature` checks task 1.1 and adds no test
- **THEN** the gate fails with reason `untested MATH-001`

#### Scenario: GATE-249 A branch that leaves a waiting change alone is not blocked
- **WHEN** `main` holds the waiting `MATH-001` and `feature` only edits `README.md`
- **THEN** the gate passes and `changes` in `--json` doesn't list `MATH-001`

#### Scenario: GATE-250 A waiting modified scenario must fail on base
- **WHEN** `main`'s `specs/` has `MATH-002` (`mul(2, 3)` is 5) with the passing test `math_002_muls`, open change `triple` modifies it to say 6 with unchecked task 1.1 naming it, and `feature` checks task 1.1 and changes neither test nor code
- **THEN** the gate fails with reason `green-on-base MATH-002 math_002_muls`

#### Scenario: GATE-251 Archiving the change in the same branch still takes it on
- **WHEN** `main` holds the waiting `MATH-001` with task 1.1 as `add-math`'s only task, and `feature` checks task 1.1 and archives `add-math` with `sj spec archive`, adding no test
- **THEN** the gate fails with reason `untested MATH-001`

#### Scenario: GATE-252 A task checked on the merge base leaves its scenario implemented
- **WHEN** `main` holds open change `add-math` with task 1.1 checked, a working `add` function and no test, and `feature` adds the passing test `math_001_adds`
- **THEN** the gate passes and `proven` lists `MATH-001` with `"red": "green:linked"`

#### Scenario: GATE-253 An unchanged copy in a waiting change is not waiting
- **WHEN** `main`'s `specs/` has `MATH-002` with a passing test, open change `triple` copies it unchanged under `## MODIFIED Requirements` with unchecked task 1.1 naming it and unchecked task 1.2 naming no scenario, and `feature` checks task 1.1
- **THEN** the gate passes and `changes` in `--json` doesn't list `MATH-002`

#### Scenario: GATE-254 Force-archiving a waiting change still takes it on
- **WHEN** `main` holds the waiting `MATH-001`, and `feature` runs `sj spec archive add-math --force` with task 1.1 unchecked and adds no test
- **THEN** the gate fails with reason `untested MATH-001`

#### Scenario: GATE-255 Giving an existing scenario its ID in a waiting change is not waiting
- **WHEN** `main`'s `specs/` has `Adds two numbers` without an ID, open change `number` modifies its requirement only to give it the ID `MATH-001`, with unchecked task 1.1 naming it and unchecked task 1.2 naming no scenario, and `feature` checks task 1.1
- **THEN** the gate passes and `changes` in `--json` doesn't list `MATH-001`

#### Scenario: GATE-278 Naming and ticking a task in one branch without a test fails
- **WHEN** `main` holds open change `add-math` adding `MATH-001` with unchecked tasks `1.1 Add`, which names no scenario, and `1.2 Docs (no-scenario: docs)`, and no `add` function, and branch `feature` changes task 1.1 to `- [x] 1.1 Add (MATH-001)`, adds no test, and runs `sj gate --base main --json`
- **THEN** the gate fails with reason `untested MATH-001`, and `changes` has `MATH-001` as `added`

#### Scenario: GATE-279 Naming, ticking and archiving in one branch fails an untested scenario
- **WHEN** `main` holds open change `add-math` adding `MATH-001` (`add(2, 3)` is 5) and `MATH-002` (`sub(5, 3)` is 2), whose `tasks.md` holds only `- [ ] T001 Build it` and whose `legacy-tasks.txt` holds `T001 Build it`, and neither function, and `feature` adds `add` and `sub` and the test `math_001_adds`, changes the task to `- [x] T001 Build it (MATH-001, MATH-002)`, and archives `add-math` with `sj spec archive`
- **THEN** the gate fails with reason `untested MATH-002` and no warning starts with `gap MATH-002`
- **AND** `changes` has `MATH-001` as `added`, and `proven` lists it with `"red": "red:compile"`

#### Scenario: GATE-281 Archiving a change whose tasks name no scenario takes its scenarios on
- **WHEN** `main` holds open change `add-math` adding `MATH-001` with `- [ ] 1.1 Add`, which names no scenario, as its only task, and `feature` runs `sj spec archive add-math --force` and adds no test
- **THEN** the gate fails with reason `untested MATH-001`

#### Scenario: GATE-282 Archiving a change with no tasks file takes its scenarios on
- **WHEN** `main` holds open change `add-math` adding `MATH-001` with no `tasks.md`, and `feature` runs `sj spec archive add-math --force` and adds no test
- **THEN** the gate fails with reason `untested MATH-001`

#### Scenario: GATE-283 A modified scenario named and ticked in one branch must fail on base
- **WHEN** `main`'s `specs/` has `MATH-002` (`mul(2, 3)` is 5) with the passing test `math_002_muls`, open change `triple` modifies it to say 6 with unchecked tasks `1.1 Triple`, which names no scenario, and `1.2 Docs (no-scenario: docs)`, and `feature` changes task 1.1 to `- [x] 1.1 Triple (MATH-002)` and changes neither test nor code
- **THEN** the gate fails with reason `green-on-base MATH-002 math_002_muls`

#### Scenario: GATE-284 [keep] A new test alone doesn't take on a scenario no task named
- **WHEN** in mode `guided`, `main` holds open change `add-math` adding `MATH-001` with unchecked tasks `1.1 Add`, which names no scenario, and `1.2 Docs (no-scenario: docs)`, and an `add` function that already works, and `feature` changes task 1.1 to `- [ ] 1.1 Add (MATH-001)`, leaving it unchecked, and adds the passing test `math_001_adds`
- **THEN** the gate passes and `proven` lists `MATH-001` with `"red": "green:linked"`

#### Scenario: GATE-285 [keep] Archiving a change that was finished on the merge base takes nothing on
- **WHEN** in mode `guided`, `main` holds open change `add-math` adding `MATH-001` with `- [x] 1.1 Add`, which names no scenario, as its only task, a working `add` function and no test, and `feature` runs `sj spec archive add-math --force`
- **THEN** the gate passes with the warning `gap MATH-001 Adds two numbers`, and `changes` doesn't list `MATH-001`

#### Scenario: GATE-286 A scenario given its ID, named and ticked in one branch must be proven
- **WHEN** in mode `guided`, `main` holds open change `add-math` adding `Adds two numbers` (`add(2, 3)` is 5) and `Subtracts` (`sub(5, 3)` is 2), neither with an ID, with `- [ ] 1.1 Add` as its only task, and neither function, and `feature` gives them the IDs `MATH-001` and `MATH-002`, changes the task to `- [x] 1.1 Add (MATH-001, MATH-002)`, adds `add`, `sub` and the test `math_001_adds`, and archives `add-math` with `sj spec archive`
- **THEN** the gate fails with reason `untested MATH-002`, and `changes` has `MATH-001` as `added`

#### Scenario: GATE-287 [keep] Giving the scenarios of an open change their IDs takes nothing on
- **WHEN** in mode `guided`, `main` holds the change `add-math` of GATE-286, and `feature` only gives its scenarios the IDs `MATH-001` and `MATH-002` and changes the task to `- [ ] 1.1 Add (MATH-001, MATH-002)`, leaving it unchecked
- **THEN** the gate passes, and `changes` lists neither `MATH-001` nor `MATH-002`
