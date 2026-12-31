## MODIFIED Requirements

### Requirement: The gate's proof satisfies sj verify and sj task done
`sj verify` and `sj task done` SHALL accept a scenario whose red run the gate recorded. Under
each `unproven <ID> (<why>)` line whose scenario's latest run passed, they SHALL print
`        fix: run sj gate --base <base> to prove it on the base code, or mark it [keep] if its behaviour is unchanged`,
where `<base>` is the base they judge against, and `sj verify --json` SHALL hold that text
without `fix: ` as the problem's `hint`. For a waiting scenario (GATE-246)
the branch hasn't taken on, the gate has nothing to prove yet, so `sj task done` SHALL print
`        fix: add or change a test for it, then run sj gate --base <base> to prove it on the base code, or mark it [keep] if its behaviour is unchanged`
instead.

The gate can't prove a scenario when every test of it is in a `red_on_base = "skip"` suite, or
one is in such a suite without `allow_unverifiable = true`. For such a scenario, under its
`unproven` or `awaiting-gate` line, they SHALL instead print
`        fix: sj gate doesn't run this on base (red_on_base = "skip"): run sj test <ID> where the suite can run, once without your source change for a red run and once with it, or mark it [keep] if its behaviour is unchanged`,
with the same `add or change a test for it, then ` before `run sj test` for a waiting scenario
the branch hasn't taken on, and `sj verify --json` SHALL hold that text without `fix: ` as the
problem's `hint`.

They SHALL print no `fix:` line when there is no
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

#### Scenario: LOOP-063 No fix line when there is nothing to compare against
- **WHEN** the change that adds AUTH-006 is committed on `main` itself with only `passed` records for AUTH-006, and `sj verify` runs
- **THEN** it prints `unproven AUTH-006 (no red run recorded)` and no line containing `fix: run sj gate`

#### Scenario: LOOP-270 A skipped suite's scenario is sent to sj test
- **WHEN** the branch of LOOP-060 has its suite set to `red_on_base = "skip"` with a `reason`, and `sj verify` runs
- **THEN** it prints `unproven AUTH-006 (no red run recorded)` followed by a line starting `        fix: sj gate doesn't run this on base (red_on_base = "skip"): run sj test AUTH-006 where the suite can run`, prints no line containing `run sj gate`, and exits 1
- **AND** `sj verify --json` gives that problem a `hint` containing `run sj test AUTH-006`

#### Scenario: LOOP-271 One skipped test is enough when its suite doesn't accept unverifiable
- **WHEN** AUTH-006 has a test in a suite the gate runs on base and another in a `red_on_base = "skip"` suite without `allow_unverifiable`, both passing with no red run, and `sj verify` runs
- **THEN** the line under `unproven AUTH-006 (no red run recorded)` contains `run sj test AUTH-006`

#### Scenario: LOOP-272 An accepted skipped test leaves the gate hint
- **WHEN** the suites of LOOP-271 have `allow_unverifiable = true` on the skipped one, on `main` too, and `sj verify` runs
- **THEN** the line under `unproven AUTH-006 (no red run recorded)` starts `        fix: run sj gate --base main`

