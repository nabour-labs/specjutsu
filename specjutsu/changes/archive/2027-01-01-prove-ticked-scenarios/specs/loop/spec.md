## MODIFIED Requirements

### Requirement: Only added and modified scenarios need a red run
`sj verify` and `sj task done` SHALL judge each scenario against a merge-base, classifying it
the same way the gate does. For `sj verify` that is the merge-base with `--base` when given,
otherwise with the default branch. `sj task done` always uses the default branch.

They SHALL require a red run only for **added** and **modified** scenarios. The following need
only a green latest run, and SHALL NOT be reported as unproven when they have one:

- an **unchanged** scenario, such as one copied without edits into a MODIFIED requirement;
- an **implemented** scenario (GATE-023). Its behaviour may predate the change, and the gate
  checks it on base.

A **waiting** scenario (GATE-246) is judged as added or modified instead. `sj task done` SHALL
judge every waiting scenario so, whether or not the branch has taken it on, since it is about to
check off its task. `sj verify` does so once the branch takes it on.

A scenario that is unfinished on the merge base but not waiting (GATE-246) SHALL be judged as added
or modified by both only once the branch takes it on. Before that `sj task done` judges it by
comparing base and head, as the gate would then.

The tests of these scenarios SHALL still run in `sj verify`, and a failing one SHALL still be
reported.

Every scenario in the change SHALL need a red run, as before, when there is no merge-base or
when the merge-base is HEAD itself (HEAD is already on the default branch). The same applies
when `sj task done` can't read the classification, and it then prints a warning. In `sj verify`,
an error while classifying is an environment error, as it is for the gate rules verify runs.

In its unspecified-change check, `sj verify` SHALL NOT count an implemented scenario as covering
a source change unless the ledger shows it red before green, since without a base run it can't
tell whether the gate will record it `green:linked` (GATE-060).

#### Scenario: LOOP-034 Verify and task done accept a linked existing scenario
- **WHEN** mode is `strict`, the merge-base has scenario STAFF-063 with no test, and task 4.1 of the change names STAFF-063 and adds its first test, which has only `passed` records in the ledger
- **THEN** `sj verify` prints no unproven line for STAFF-063, and `sj task done <change> 4.1` checks the box and exits 0

#### Scenario: LOOP-035 An unchanged scenario in a MODIFIED requirement needs no red run
- **WHEN** a change's `## MODIFIED Requirements` copies AUTH-002 with the same text as on the merge-base, where AUTH-002 already has a passing test, and the ledger has only `passed` records for it
- **THEN** `sj verify` prints no unproven line for AUTH-002, and still reports `failing … AUTH-002` if its test fails

#### Scenario: LOOP-036 An added scenario committed on the default branch still needs a red run
- **WHEN** mode is `strict`, a change that adds MATH-001 is committed on `main` itself, and MATH-001's test has only `passed` records in the ledger
- **THEN** `sj verify` prints `unproven MATH-001 (no red run recorded)`, and `sj task done` refuses the task naming MATH-001 and exits 1

#### Scenario: LOOP-037 Verify does not let a never-red implemented scenario cover source
- **WHEN** the merge-base has scenario STAFF-063 with no test, the change adds its first test, which has only `passed` records in the ledger, edits `src/lib.rs`, and names no other scenario
- **THEN** `sj verify` reports `unspecified change` listing `src/lib.rs` and exits 1

#### Scenario: LOOP-262 Task done refuses a test written after the code of a waiting scenario
- **WHEN** mode is `strict`, `main` holds open change `add-math` adding `MATH-001` with unchecked task 1.1 naming it and no code, branch `feature` adds the code and then the test `math_001_adds`, which has only `passed` records in the ledger, and `sj task done add-math 1.1` runs
- **THEN** it prints `unproven MATH-001 (no red run recorded)`, leaves the box unchecked and exits 1

#### Scenario: LOOP-263 Task done refuses a waiting modified scenario proven only by its old test
- **WHEN** mode is `strict`, `main`'s `specs/` has `MATH-002` with a passing test, open change `triple` modifies it with unchecked task 1.1 naming it, `feature` changes `src/lib.rs` but no test, the ledger has only `passed` records for `MATH-002`, and `sj task done triple 1.1` runs
- **THEN** it prints `unproven MATH-002 (no red run recorded)` with `        fix: add or change a test for it, then run sj gate --base main to prove it on the base code, or mark it [keep] if its behaviour is unchanged` under it, leaves the box unchecked and exits 1

#### Scenario: LOOP-264 Verify reports a taken-on waiting scenario with no red run
- **WHEN** the branch of LOOP-262 has task 1.1 checked by hand and `sj verify` runs
- **THEN** it prints `unproven MATH-001 (no red run recorded)` and exits 1

#### Scenario: LOOP-268 Verify reports a scenario named and ticked in one branch with no red run
- **WHEN** `main` holds open change `add-math` adding `MATH-001` with `- [ ] 1.1 Add`, which names no scenario, as its only task and no code, branch `feature` adds the code and then the test `math_001_adds`, which has only `passed` records in the ledger, changes the task to `- [x] 1.1 Add (MATH-001)`, and `sj verify` runs
- **THEN** it prints `unproven MATH-001 (no red run recorded)` with `        fix: run sj gate --base main to prove it on the base code, or mark it [keep] if its behaviour is unchanged` under it, and exits 1

#### Scenario: LOOP-269 [keep] Task done accepts a scenario no task named on the merge base with a passing run
- **WHEN** mode is `strict`, `main` holds open change `add-math` adding `MATH-001` with `- [ ] 1.1 Add`, which names no scenario and is listed in the change's `legacy-tasks.txt`, as its only task and no code, branch `feature` adds the code and then the test `math_001_adds`, which has only `passed` records in the ledger, changes the task to `- [ ] 1.1 Add (MATH-001)`, and `sj task done add-math 1.1` runs
- **THEN** it checks the box and exits 0

