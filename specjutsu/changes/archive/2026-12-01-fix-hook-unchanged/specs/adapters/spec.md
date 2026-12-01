## ADDED Requirements

### Requirement: The pre-edit hook needs no red run for an unchanged scenario
The pre-edit hook SHALL NOT require a red ledger record for a scenario named by the active task that the gate classifies as `unchanged` or `implemented` against the merge-base with the default branch, since such a scenario never has a red run. Added and modified scenarios SHALL still need one, and without a classification every non-`[keep]` scenario SHALL need one.

#### Scenario: ADAPT-048 A task naming an unchanged scenario allows source edits
- **WHEN** mode is `strict`, base `main` has AUTH-002, branch `feature` commits a change that copies AUTH-002 with the same text under `## MODIFIED Requirements`, its active task names AUTH-002, the ledger has no red record for AUTH-002, and the agent edits `src/lib.rs`
- **THEN** the hook exits 0, and when the task also names AUTH-003, added by the change with no red record, the block names only AUTH-003

#### Scenario: ADAPT-049 [keep] An added scenario without a red run still blocks beside an unchanged one
- **WHEN** mode is `strict`, the change copies AUTH-002 unchanged and adds AUTH-003, the active task names AUTH-002 and AUTH-003, the ledger has no red record for either, and the agent edits `src/lib.rs`
- **THEN** the hook exits 2 with `write a failing test for AUTH-003 first (sj test AUTH-003)`
