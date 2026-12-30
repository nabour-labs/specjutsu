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

#### Scenario: LOOP-036 [keep] An added scenario committed on the default branch still needs a red run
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

### Requirement: The gate's proof satisfies sj verify and sj task done
`sj verify` and `sj task done` SHALL accept a scenario whose red run the gate recorded. Under
each `unproven <ID> (<why>)` line whose scenario's latest run passed, they SHALL print
`        fix: run sj gate --base <base> to prove it on the base code, or mark it [keep] if its behaviour is unchanged`,
where `<base>` is the base they judge against, and `sj verify --json` SHALL hold that text
without `fix: ` as the problem's `hint`. For a waiting scenario (GATE-246)
the branch hasn't taken on, the gate has nothing to prove yet, so `sj task done` SHALL print
`        fix: add or change a test for it, then run sj gate --base <base> to prove it on the base code, or mark it [keep] if its behaviour is unchanged`
instead. They SHALL print no `fix:` line when there is no
merge-base or when it is HEAD itself, since the gate then has nothing to compare against.

#### Scenario: LOOP-060 A scenario added after its code passes verify once the gate proved it
- **WHEN** mode is `strict`, a branch commits code and a passing test for new scenario AUTH-006 with no red run recorded, and `sj gate --base main` then proves AUTH-006 `red:assert`
- **THEN** `sj verify` prints `verify: ok`, and `sj task done` checks the box of the task naming AUTH-006 and exits 0

#### Scenario: LOOP-061 Verify says how to fix an unproven scenario
- **WHEN** the branch of LOOP-060 runs `sj verify` before any gate run
- **THEN** it prints `unproven AUTH-006 (no red run recorded)` followed by a line starting `        fix: run sj gate --base main`, and exits 1
- **AND** `sj verify --json` gives that problem a `hint` starting `run sj gate --base main`

#### Scenario: LOOP-062 Strict task done says how to fix an unproven scenario
- **WHEN** mode is `strict` and `sj task done` refuses the task naming AUTH-006 on the branch of LOOP-061
- **THEN** it prints `unproven AUTH-006 (no red run recorded)` followed by a line starting `        fix: run sj gate --base main`, and exits 1

#### Scenario: LOOP-063 [keep] No fix line when there is nothing to compare against
- **WHEN** the change that adds AUTH-006 is committed on `main` itself with only `passed` records for AUTH-006, and `sj verify` runs
- **THEN** it prints `unproven AUTH-006 (no red run recorded)` and no line containing `fix: run sj gate`
