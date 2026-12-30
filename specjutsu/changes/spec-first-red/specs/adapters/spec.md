## MODIFIED Requirements

### Requirement: The pre-edit hook needs no red run for an unchanged scenario
The pre-edit hook SHALL NOT require a red ledger record for a scenario named by the active task that the gate classifies as `unchanged` or `implemented` against the merge-base with the default branch, since such a scenario never has a red run. Added and modified scenarios, and every waiting scenario (GATE-246) whether or not the branch has taken it on, SHALL still need one, and without a classification every non-`[keep]` scenario SHALL need one.

#### Scenario: ADAPT-048 A task naming an unchanged scenario allows source edits
- **WHEN** mode is `strict`, base `main` has AUTH-002, branch `feature` commits a change that copies AUTH-002 with the same text under `## MODIFIED Requirements`, its active task names AUTH-002, the ledger has no red record for AUTH-002, and the agent edits `src/lib.rs`
- **THEN** the hook exits 0, and when the task also names AUTH-003, added by the change with no red record, the block names only AUTH-003

#### Scenario: ADAPT-049 [keep] An added scenario without a red run still blocks beside an unchanged one
- **WHEN** mode is `strict`, the change copies AUTH-002 unchanged and adds AUTH-003, the active task names AUTH-002 and AUTH-003, the ledger has no red record for either, and the agent edits `src/lib.rs`
- **THEN** the hook exits 2 with `write a failing test for AUTH-003 first (sj test AUTH-003)`

#### Scenario: ADAPT-138 A waiting scenario blocks source edits until it has a red run
- **WHEN** mode is `strict`, `main` holds open change `add-math` adding `MATH-001` with unchecked task 1.1 naming it, branch `feature` commits an edit to `add-math`'s `design.md`, the ledger has no red record for `MATH-001`, and the agent edits `src/lib.rs`
- **THEN** the hook exits 2 with `write a failing test for MATH-001 first (sj test MATH-001)`

#### Scenario: ADAPT-139 A waiting modified scenario blocks source edits too
- **WHEN** mode is `strict`, `main`'s `specs/` has `MATH-002` with a passing test, `main` holds open change `triple` modifying it with unchecked task 1.1 naming it, `feature` commits an edit to `triple`'s `design.md`, the ledger has no red record for `MATH-002`, and the agent edits `src/lib.rs`
- **THEN** the hook exits 2 with `write a failing test for MATH-002 first (sj test MATH-002)`
