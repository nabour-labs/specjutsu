# loop Specification

## Purpose
Answer the agent's working-loop questions (where am I, what next, am I done) from files and test evidence, in a few lines, so the agent never has to read whole spec folders or raw test logs.

## Requirements

### Requirement: sj status summarises each open change
`sj status` SHALL print at most 10 lines per open change: its name, checked and total tasks, and its added or modified scenarios counted as proven (red-before-green in the ledger, latest green), green-unproven, red, and untested. It SHALL end with the next unchecked task. `sj status <change>` SHALL show only that change. `--json` SHALL print the same data.

#### Scenario: LOOP-001 Status fits in ten lines
- **WHEN** change `add-oauth-login` has 7 tasks (3 checked) and 4 scenarios: 2 proven, 1 red, 1 untested
- **THEN** `sj status add-oauth-login` prints at most 10 lines including `3/7 tasks`, `2 proven, 1 red, 1 untested` and `next 2.1 <task text>`

### Requirement: sj next gives the minimal context for one task
`sj next [<change>]` SHALL print, for the first unchecked task: the task line, the full text of each scenario it names, the paths of files changed since the merge-base, the path of `<spec_root>/principles.md` when it exists, and one `sj test <ID>` command per scenario. The output SHALL be at most 1,600 bytes plus the scenario texts.

#### Scenario: LOOP-002 Next shows one task and its scenarios
- **WHEN** the first unchecked task is `- [ ] 2.1 Refresh tokens (AUTH-005, AUTH-006)`
- **THEN** `sj next` prints that line, the WHEN/THEN steps of AUTH-005 and AUTH-006, and `sj test AUTH-005` and `sj test AUTH-006`, and no other task

#### Scenario: LOOP-003 Parallel tasks are listed only when independent
- **WHEN** open tasks 3.1 [P] (AUTH-007) and 3.2 [P] (AUTH-008) link to tests in different files, and 3.3 [P] (AUTH-009) links to a test in the same file as AUTH-007
- **THEN** `sj next --parallel` lists 3.1 and 3.2 as one batch and 3.3 separately

### Requirement: Task completion can require proof
`sj task done <change> <task-number>` SHALL check that task's box in `tasks.md` and change no other byte. In `strict` mode it SHALL refuse, exiting 1 and naming each unproven ID, unless the ledger shows red-before-green and a latest green result for every scenario the task names. A scenario that is awaiting the gate (LOOP-142) is the exception and SHALL NOT cause a refusal. In `guided` and `advisory` modes it SHALL check the box and print a warning for each unproven ID.

#### Scenario: LOOP-004 Strict mode refuses an unproven task
- **WHEN** mode is `strict` and task 2.1 names AUTH-005, which has only `passed` records in the ledger
- **THEN** `sj task done add-oauth-login 2.1` leaves `tasks.md` unchanged and prints `unproven AUTH-005 (no red run recorded)`, exiting 1

#### Scenario: LOOP-005 Guided mode warns but completes
- **WHEN** mode is `guided` with the same ledger
- **THEN** the box is checked and a warning names AUTH-005

### Requirement: sj verify is the local check before a PR
`sj verify [<change>]` SHALL run the tests linked to the change's added and modified scenarios, and report failing tests, orphans, `sj spec check` problems, unproven scenarios (per the ledger), and the gate's unspecified-change and exemption rules against the merge-base with the default branch. It SHALL NOT run red-on-base. It SHALL print `verify: ok` and exit 0 when there are no problems and no scenario is awaiting the gate (LOOP-137), and one line per problem with exit 1 when there is any problem. With no problems and a scenario awaiting the gate it SHALL end as LOOP-137 says.

#### Scenario: LOOP-006 Verify catches what the gate would catch
- **WHEN** the change adds AUTH-005 with a passing test and AUTH-006 with no test
- **THEN** `sj verify` prints `untested AUTH-006` and exits 1

#### Scenario: LOOP-007 Verify passes a finished change
- **WHEN** every added scenario has a passing test proven red-before-green and `sj spec check` is clean
- **THEN** `sj verify` prints `verify: ok` and exits 0

### Requirement: sj instructions tells an agent what to write next
`sj instructions <change> [<artifact>]` SHALL print, for one artifact of the change (`proposal`, `specs`, `design` or `tasks`): the resolved template path, the project context, the rules for that artifact, the next free ID for every prefix in use, the project language when one is set, and the command that checks the artifact. With no `<artifact>` it SHALL pick the first of `proposal`, `specs`, `design`, `tasks` that is missing or still identical to its template (for `proposal`, also the scaffold `sj spec new --bug` writes, LOOP-147), skipping `design` for a small change (LOOP-145). `--json` SHALL print the same data with the keys `change`, `artifact`, `template`, `context`, `rules`, `next_ids`, `language` and `check`. It SHALL exit 2 for an unknown change or artifact.

#### Scenario: LOOP-012 Instructions pick the first unwritten artifact
- **WHEN** change `add-oauth-login` has a written `proposal.md`, an empty `specs/` and template-only `design.md` and `tasks.md`
- **THEN** `sj instructions add-oauth-login` prints instructions for `specs` and names `changes/add-oauth-login/specs/<capability>/spec.md` as the file to write

#### Scenario: LOOP-013 JSON instructions carry every field
- **WHEN** `sj instructions add-oauth-login design --json` runs
- **THEN** it prints one JSON object with `change` = `add-oauth-login`, `artifact` = `design`, and the keys `template`, `context`, `rules`, `next_ids`, `language` and `check`, with `language` null when none is set

#### Scenario: LOOP-014 Instructions name the next free IDs
- **WHEN** AUTH-001…AUTH-004 exist in `specs/` and the open change `add-sso` adds AUTH-005
- **THEN** `sj instructions add-oauth-login specs` lists `next AUTH-006`

#### Scenario: LOOP-015 Instructions include only the artifact's own rules
- **WHEN** `principles.md` has `### tasks` and `### design` sections under `## Rules`
- **THEN** `sj instructions add-oauth-login tasks` prints the `tasks` rules and not the `design` rules

#### Scenario: LOOP-016 Each artifact names its check
- **WHEN** `sj instructions add-oauth-login <artifact>` runs for `specs`, then `tasks`
- **THEN** the check is `sj spec validate add-oauth-login` for `specs` and `sj spec check add-oauth-login` for `tasks`

#### Scenario: LOOP-017 Unknown change or artifact is an error
- **WHEN** `sj instructions no-such-change` runs, or `sj instructions add-oauth-login readme` runs
- **THEN** it prints nothing to stdout and exits 2, naming the unknown change or listing the four artifacts

#### Scenario: LOOP-018 A fully written change points to the loop
- **WHEN** all four artifacts of `add-oauth-login` are written and `sj instructions add-oauth-login` runs with no artifact
- **THEN** it prints `all artifacts written; run sj next add-oauth-login` and exits 0

#### Scenario: LOOP-019 Instructions carry the project language
- **WHEN** `specjutsu.toml` sets `language = "fr"`
- **THEN** `sj instructions add-oauth-login proposal` says to write prose in `fr` and to keep `### Requirement:`, `#### Scenario:`, `WHEN`, `THEN`, `SHALL`, `MUST` and the delta section headers in English

### Requirement: sj view prints a project dashboard
`sj view` SHALL print, in at most 40 lines for a project with up to 20 capabilities and 10 open changes: one line per capability with its scenario count; one line per open change with checked and total tasks and its scenarios counted as proven, green-unproven, red and untested (the same counts `sj status` uses); project totals for those four counts across all scenarios; the number of orphan tests (tests naming an ID that does not exist); and the number of archived changes. Beyond those sizes it SHALL show the first entries of each list and a `… +N more` line. `--json` SHALL print the same data. It SHALL read files and the ledger only, run no tests and wait for no input.

#### Scenario: LOOP-008 Dashboard shows changes and totals
- **WHEN** the project has capabilities `auth` (6 scenarios) and `billing` (4), open change `add-oauth-login` at 3/7 tasks with 2 proven and 1 untested scenario, 1 orphan test and 5 archived changes
- **THEN** `sj view` prints `auth  6 scenarios`, `billing  4 scenarios`, a line with `add-oauth-login`, `3/7 tasks`, `2 proven` and `1 untested`, `1 orphan test` and `5 archived`, and exits 0

#### Scenario: LOOP-009 Long lists are cut to fit
- **WHEN** the project has 30 capabilities
- **THEN** `sj view` prints 20 capability lines followed by `… +10 more` and at most 40 lines in all

#### Scenario: LOOP-010 JSON dashboard
- **WHEN** `sj view --json` runs on the project in LOOP-008
- **THEN** stdout is one JSON object with `capabilities`, `changes`, `totals`, `orphans` (1) and `archived` (5)

#### Scenario: LOOP-011 View never runs tests
- **WHEN** `sj view` runs with stdin closed and a runner executable that would fail if started
- **THEN** it exits 0 and the ledger file is unchanged

### Requirement: A keep scenario needs no red run
`sj verify` and `sj task done` SHALL NOT report a `[keep]` scenario as unproven, since it must pass on base and so never has a red run. Its tests SHALL still run in `sj verify`, and a failing one SHALL still be reported.

#### Scenario: LOOP-020 Verify and task done accept a passing keep scenario
- **WHEN** a change adds AUTH-005 `[keep]` and AUTH-006, both with passing tests and no red run recorded
- **THEN** neither `sj verify` nor `sj task done` prints an unproven line for AUTH-005

#### Scenario: LOOP-021 [keep] A passing scenario without a red run is still unproven
- **WHEN** a change adds AUTH-006, not `[keep]`, with a passing test and no red run recorded
- **THEN** `sj verify` and `sj task done` print `unproven AUTH-006 (no red run recorded)`

### Requirement: Agent-loop commands record their gain
Each run of `sj test`, `sj verify`, `sj next` and `sj status` that prints its report SHALL append
one record to `.specjutsu/ledger/gain.jsonl` holding the command name, a timestamp, the bytes the
command printed to stdout, and the raw-equivalent bytes. A run that exits with an error before
printing its report records nothing. For `sj test` and `sj verify` the raw-equivalent is the combined
stdout and stderr bytes of the runner processes. For `sj next` it is the total size of every file in
the change folder of the task it reports, and 0 when it reports no open task. For `sj status` it is
the total size of every file in every change folder it reports on: the named one, or every open one.
Recording SHALL NOT change the command's output or exit code.

#### Scenario: LOOP-022 sj test records printed and raw bytes
- **WHEN** `sj test` runs a suite whose runner writes 40,000 bytes of output and `sj test` prints 300 bytes
- **THEN** `gain.jsonl` gains one record with command `test`, printed 300 and raw 40,000

#### Scenario: LOOP-023 sj verify records the runner output as raw
- **WHEN** `sj verify` runs and the runners it starts write 25,000 bytes while `sj verify` prints 450 bytes
- **THEN** `gain.jsonl` gains one record with command `verify`, printed 450 and raw 25,000

#### Scenario: LOOP-024 sj next records the change folder as raw
- **WHEN** `sj next add-oauth-login` runs on a change folder whose files total 12,000 bytes and it prints 900 bytes
- **THEN** `gain.jsonl` gains one record with command `next`, printed 900 and raw 12,000

#### Scenario: LOOP-025 sj status records every open change as raw
- **WHEN** `sj status` runs with two open change folders of 8,000 and 5,000 bytes and prints 400 bytes
- **THEN** `gain.jsonl` gains one record with command `status`, printed 400 and raw 13,000

#### Scenario: LOOP-026 No record when recording is off
- **WHEN** `sj test --no-ledger` runs, or any of the four commands runs outside a git repository
- **THEN** no gain record is written and the command's output and exit code are the same as with recording on

### Requirement: sj gain reports the bytes and tokens saved
`sj gain` SHALL print one line per recorded command with its run count, printed bytes, raw bytes and
the share saved as a whole percent (rounded down), then a `total` line with the same columns and the
estimated tokens saved, computed as (raw − printed) / 4 rounded down; when printed exceeds raw, the
share and the tokens saved are 0. `sj gain --json` SHALL print the same totals as one JSON object,
with the number of unreadable records skipped as `skipped`. `sj gain --since <RFC 3339 timestamp>` SHALL count only records at or
after that time. `sj gain --reset` SHALL delete the records and print how many it removed.

#### Scenario: LOOP-027 Totals per command and overall
- **WHEN** the records are two `test` runs (300/40,000 and 200/10,000 bytes printed/raw) and one `next` run (1,000/4,000) and the user runs `sj gain`
- **THEN** it prints `test 2 500 50000 99%`, then `next 1 1000 4000 75%`, then `total 3 1500 54000 97% ~13125 tokens saved`, in columns, and exits 0

#### Scenario: LOOP-028 JSON totals for a harness
- **WHEN** the user runs `sj gain --json` over the records in LOOP-027
- **THEN** stdout is one JSON object with a `commands` array holding `test` and `next`, each with `runs`, `printed`, `raw` and `saved_pct`, a `total` object with the same fields plus `tokens_saved` 13125, and `skipped` 0

#### Scenario: LOOP-029 Count one session with --since
- **WHEN** one `test` record is at 2026-11-22T10:00:00Z and another at 2026-11-22T12:00:00Z, and the user runs `sj gain --since 2026-11-22T11:00:00Z`
- **THEN** the `test` line shows 1 run and only the later record's bytes

#### Scenario: LOOP-030 Reset clears the records
- **WHEN** `gain.jsonl` holds 7 records and the user runs `sj gain --reset`
- **THEN** it prints `removed 7 gain records`, and a following `sj gain` prints `no gain records yet` and exits 0

#### Scenario: LOOP-031 A damaged record does not block the report
- **WHEN** `gain.jsonl` holds 3 valid records and 1 line that is not valid JSON and the user runs `sj gain`
- **THEN** it reports the 3 valid records, warns on stderr `skipped 1 unreadable gain record`, and exits 0

### Requirement: sj verify honours the trace baseline as the gate does
`sj verify` SHALL apply the same baseline rules as the gate: orphans listed in the merge base's `<spec_root>/trace-baseline.txt` are not problems, and a baseline entry present at head but not on the merge base is a problem `baseline-added <entry>` unless the change declares a `config` exemption.

#### Scenario: LOOP-032 A baselined orphan is not a verify problem
- **WHEN** the merge base's baseline lists `orphan AUTH-009 tests/auth.rs auth_009_old`, that test still exists, and `sj verify` runs
- **THEN** no problem line mentions `orphan AUTH-009`

#### Scenario: LOOP-033 A baseline entry added without an exemption is a verify problem
- **WHEN** the change adds `orphan AUTH-010 tests/auth.rs auth_010_x` to the baseline with no exemption, and `sj verify` runs
- **THEN** it prints the problem line `baseline-added orphan AUTH-010 tests/auth.rs auth_010_x` and exits 1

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

#### Scenario: LOOP-269 Task done accepts a scenario no task named on the merge base with a passing run
- **WHEN** mode is `strict`, `main` holds open change `add-math` adding `MATH-001` with `- [ ] 1.1 Add`, which names no scenario and is listed in the change's `legacy-tasks.txt`, as its only task and no code, branch `feature` adds the code and then the test `math_001_adds`, which has only `passed` records in the ledger, changes the task to `- [ ] 1.1 Add (MATH-001)`, and `sj task done add-math 1.1` runs
- **THEN** it checks the box and exits 0

### Requirement: sj verify reports FOR ALL scenarios without a property test
`sj verify [<change>]` SHALL report every added, modified or implemented FOR ALL scenario
whose mapped tests are all non-property tests as `not-property <ID> <test>`, by the same rule
as the gate, and exit 1. A red-then-green ledger record from an example test SHALL NOT make
such a scenario pass verify.

#### Scenario: LOOP-038 Verify reports a FOR ALL scenario with only example tests
- **WHEN** a change adds FOR ALL scenario PAY-020, its only test `pay_020_refund_of_50_on_100` is not a property test, and the ledger shows it failed and then passed
- **THEN** `sj verify` prints `not-property PAY-020 pay_020_refund_of_50_on_100` and exits 1

#### Scenario: LOOP-040 [keep] Verify leaves an unchanged FOR ALL scenario alone
- **WHEN** a change's MODIFIED requirement carries FOR ALL scenario PAY-020 unchanged, with only an example test, next to a modified scenario PAY-021
- **THEN** `sj verify` prints no `not-property` line

### Requirement: sj task done refuses a FOR ALL scenario without a property test
In `strict` mode, `sj task done <change> <task-number>` SHALL refuse, exiting 1 and leaving
`tasks.md` unchanged, when the task names an added, modified or implemented FOR ALL scenario
whose mapped tests are all non-property tests, and print `not-property <ID> <test>` for it as
`sj verify` does, even when the ledger shows red-before-green. In `guided` and `advisory`
modes it SHALL check the box and print the same line as a warning.

#### Scenario: LOOP-039 Strict task done refuses a FOR ALL scenario with only example tests
- **WHEN** mode is `strict`, task 1.1 names FOR ALL scenario PAY-020, its only test `pay_020_refund_of_50_on_100` is not a property test, and the ledger shows it failed and then passed
- **THEN** `sj task done refunds 1.1` prints `not-property PAY-020 pay_020_refund_of_50_on_100`, exits 1 and leaves `tasks.md` unchanged

#### Scenario: LOOP-041 [keep] Strict task done accepts a FOR ALL scenario with a property test
- **WHEN** mode is `strict`, task 1.1 names FOR ALL scenario PAY-020, which has a property test and an example test, and the ledger shows red-before-green
- **THEN** `sj task done refunds 1.1` checks the box, prints no `not-property` line and exits 0

#### Scenario: LOOP-042 [keep] Strict task done accepts an unchanged FOR ALL scenario
- **WHEN** mode is `strict`, and the task names FOR ALL scenario PAY-020, carried unchanged in a MODIFIED requirement with only an example test
- **THEN** `sj task done` checks the box, prints no `not-property` line and exits 0

### Requirement: sj watch prints a live feed of the agent's work
`sj watch [<change>]` SHALL poll every `--interval` seconds (default 2, a positive whole number) and print one line, starting with the local time as `HH:MM:SS`, for each scenario that each test run added to the ledger since the last poll recorded, each task checked since the last poll, and each file whose content changed since the last poll. A test line SHALL name the scenario IDs and the scenario's latest result after that run, as the ledger capability defines it over the records watch has read, and the latest result before that run when it differs. Watch reads no `sj ids rebase` renumber line, so a renumbered scenario's earlier records don't count for its new ID. When the ledger has become shorter, watch SHALL forget what it read and read it again from the start. Scenarios that the same records of a run name, with the same result and the same previous result, SHALL share one line. A task line SHALL name the task number and the checked and total task counts. Files already changed when watch starts SHALL be printed only when they change again. With no change named and more than one open change, it SHALL exit 2 and list the open changes. It SHALL run no tests, write no ledger or gain records, and exit 0 when interrupted.

#### Scenario: LOOP-043 A recorded test run prints one line with its result change
- **WHEN** `sj watch add-oauth-login` is running and the ledger gains a record for `auth_005_refresh` (AUTH-005) with result `passed`, whose previous record was `failed`
- **THEN** watch prints one line ending in `test AUTH-005 passed (was failed)`

#### Scenario: LOOP-044 A checked task prints its number and the task count
- **WHEN** `sj watch add-oauth-login` is running on a change with 7 tasks, 2 checked, and task 2.1 is checked off
- **THEN** watch prints one line ending in `task 2.1 done 3/7`

#### Scenario: LOOP-045 An edited file prints once per change, files dirty at start stay quiet
- **WHEN** `src/auth/token.rs` is already modified when `sj watch` starts, and then `src/auth/refresh.rs` is created and `src/auth/token.rs` is not touched again
- **THEN** watch prints `edit src/auth/refresh.rs` once and no line for `src/auth/token.rs`

#### Scenario: LOOP-046 More than one open change needs a name
- **WHEN** changes `add-oauth-login` and `fix-logout` are open and `sj watch` runs with no change named
- **THEN** it exits 2 and prints `several open changes: add-oauth-login, fix-logout; name one`

#### Scenario: LOOP-047 No open change waits for one
- **WHEN** `sj watch` starts with no open change, and on a later poll change `add-oauth-login` is created
- **THEN** watch prints `no open changes, waiting` once and then reports the edits of `add-oauth-login`

#### Scenario: LOOP-048 Watch runs no tests and records nothing
- **WHEN** `sj watch add-oauth-login` polls 3 times while files change
- **THEN** no test command is started and the ledger and gain files are byte-for-byte unchanged

#### Scenario: LOOP-049 A zero interval is refused
- **WHEN** `sj watch --interval 0` runs
- **THEN** it exits 2 and prints `--interval must be a whole number of seconds, at least 1`

#### Scenario: LOOP-253 A run with a failing and a passing test prints one failed line
- **WHEN** AUTH-005's latest result is `passed`, `sj watch` is running, and one run records AUTH-005 `failed` from one test and then `passed` from another
- **THEN** watch prints one test line, ending in `test AUTH-005 failed (was passed)`

#### Scenario: LOOP-254 A run that skips the failing test keeps it failed
- **WHEN** `sj watch` is running after a run that recorded AUTH-005 `failed` from one test and `passed` from another, then a run with `"whole": []` records only the passing test, and then a run that ran AUTH-005 whole records only that test `passed`
- **THEN** watch prints a line ending in `test AUTH-005 failed` for the first of the two, then a line ending in `test AUTH-005 passed (was failed)`

#### Scenario: LOOP-255 Scenarios of the same records share a line
- **WHEN** `sj watch` is running, one run records a shared test of AUTH-005 and AUTH-006 `passed`, and the next run records a test of AUTH-005 alone `failed` and the shared test `passed`
- **THEN** watch prints a line ending in `test AUTH-005, AUTH-006 passed` for the first run, and for the second a line ending in `test AUTH-005 failed (was passed)` and one ending in `test AUTH-006 passed`
- **AND** a third run with `"whole": []` that records only the shared test `passed` prints `test AUTH-005 failed` and `test AUTH-006 passed` on two lines, and then a whole run of only the shared test prints `test AUTH-005 passed (was failed)` and `test AUTH-006 passed` on two lines

#### Scenario: LOOP-258 A shorter ledger starts the history again
- **WHEN** `sj watch` is running, AUTH-005's recorded runs left it `failed`, and the ledger is replaced by a shorter one whose only run has `"whole": []` and records AUTH-005 `passed`
- **THEN** watch prints a line ending in `test AUTH-005 passed`, with no `(was failed)`

### Requirement: sj watch warns about edits outside the current task group's files
A task group in `tasks.md` MAY have a `Files:` line of comma-separated globs directly under its heading. The current task group SHALL be the group of the first unchecked task. When a file changes that matches none of that group's globs, is not under the change's own folder, and is not the file of a test linked to a scenario of the group's tasks, `sj watch` SHALL print `⚠ out of scope <path>` followed by the group heading and its globs. When the current group has no `Files:` line, edits SHALL be printed and never flagged.

#### Scenario: LOOP-050 An edit outside the group's globs is flagged
- **WHEN** the first unchecked task is in `## 2. Tokens` with `Files: src/auth/**` and `src/billing/invoice.rs` changes
- **THEN** watch prints `⚠ out of scope src/billing/invoice.rs (2. Tokens: src/auth/**)`

#### Scenario: LOOP-051 The change folder and the task's linked tests are always in scope
- **WHEN** the current group `## 2. Tokens` has `Files: src/auth/**`, its task names AUTH-005 whose test is in `tests/refresh.rs`, and `tests/refresh.rs` and `specjutsu/changes/add-oauth-login/tasks.md` change
- **THEN** watch prints an `edit` line for each and no `⚠ out of scope` line

#### Scenario: LOOP-052 A group without a Files line never flags
- **WHEN** the current group `## 3. Docs` has no `Files:` line and `README.md` and `src/billing/invoice.rs` change
- **THEN** watch prints an `edit` line for each and no `⚠ out of scope` line

### Requirement: sj watch warns when a scenario stays red
When each of the last `stuck_after` test runs that recorded a scenario (default 5) left its latest result other than `passed`, `sj watch` SHALL print `⚠ stuck <ID> red <n> runs in a row` once, after that run's test line that names it. It SHALL print it again for that scenario only after a run that leaves it `passed`, followed by another `stuck_after` such runs. A scenario already stuck when watch starts SHALL NOT be reported until then.

#### Scenario: LOOP-053 Five red runs in a row print stuck once
- **WHEN** `sj watch` is running, 5 runs in a row each record AUTH-005 `failed`, and then a 6th does
- **THEN** watch prints `⚠ stuck AUTH-005 red 5 runs in a row` once, after the 5th run

#### Scenario: LOOP-256 A passing test beside a failing one doesn't end the streak
- **WHEN** `sj watch` is running and 5 runs in a row each record AUTH-005 `failed` from one test and then `passed` from another
- **THEN** watch prints `⚠ stuck AUTH-005 red 5 runs in a row` once, after the 5th run

#### Scenario: LOOP-257 Several failing tests in one run count once
- **WHEN** `sj watch` is running, one run records AUTH-005 `failed` from 5 tests, and then 4 runs each record those tests `failed`
- **THEN** watch prints no stuck line for the first 4 runs and `⚠ stuck AUTH-005 red 5 runs in a row` after the 5th

#### Scenario: LOOP-259 A streak from before watch starts prints only after a new one
- **WHEN** 5 runs each recorded AUTH-005 `failed` from one test and `passed` from another, then `sj watch` starts, a 6th such run is recorded, then a run that ran AUTH-005 whole records it `passed`, then 5 more runs like the first
- **THEN** watch prints no stuck line for the 6th run, and `⚠ stuck AUTH-005 red 5 runs in a row` once, after the last run

### Requirement: sj next shows the task group's files
When the group of the next task has a `Files:` line, `sj next` SHALL print it as `files: <globs>` after the task line.

#### Scenario: LOOP-054 Next prints the group's Files line
- **WHEN** the first unchecked task is in `## 2. Tokens` with `Files: src/auth/**, tests/auth/**`
- **THEN** `sj next` prints `files: src/auth/**, tests/auth/**` after the task line

### Requirement: sj verify and sj status report assumed scenarios
`sj verify [<change>]` SHALL print `warn    assumed <ID> (contract not confirmed against a real sample)`
for every scenario marked `[assumed]` in the capability specs and in open changes, sorted by
ID, in every mode. An assumed scenario SHALL NOT be a problem: with no other problems,
`sj verify` SHALL still print `verify: ok` and exit 0. `sj status` SHALL print one line
`assumed: <N> (<ID>, <ID>, …)` when any scenario is assumed, including when there are no open
changes. `sj status --json` SHALL keep its shape; tools read the IDs from the `assumed` field
of `sj verify --json`.

#### Scenario: LOOP-055 Verify warns about an assumed scenario and still passes
- **WHEN** change `add-myos-feed` adds `MYOS-003 [assumed] Feed lists items by SKU` with a passing test proven red-before-green, and nothing else is wrong
- **THEN** `sj verify` prints `warn    assumed MYOS-003 (contract not confirmed against a real sample)` before `verify: ok` and exits 0

#### Scenario: LOOP-056 Verify warns about assumed scenarios already archived
- **WHEN** `specs/myos/spec.md` has `MYOS-003 [assumed] Feed lists items by SKU` and the open change `add-photo-limits` touches only the `photos` capability
- **THEN** `sj verify add-photo-limits` still prints `warn    assumed MYOS-003 (contract not confirmed against a real sample)`

#### Scenario: LOOP-057 Status counts assumed scenarios
- **WHEN** there are no open changes and `specs/myos/spec.md` has assumed scenarios MYOS-003 and MYOS-001
- **THEN** `sj status` prints `assumed: 2 (MYOS-001, MYOS-003)`

#### Scenario: LOOP-058 Confirming an assumed scenario needs no red run
- **WHEN** a change's MODIFIED requirement copies `MYOS-003 [assumed] Feed lists items by SKU` as `MYOS-003 Feed lists items by SKU` with the same steps, and its test passes with no red record in the ledger
- **THEN** `sj verify` prints neither `unproven MYOS-003` nor `assumed MYOS-003`

### Requirement: sj verify reports what archive would refuse
For each change it checks, `sj verify` SHALL run archive's merge against `specs/` without writing,
and SHALL report a refusal as a problem of kind `archive`. Open tasks SHALL NOT count.

#### Scenario: LOOP-059 Verify fails on a change archive would refuse
- **WHEN** change `drop-login` has a MODIFIED `Login` without AUTH-002, which `specs/auth/spec.md` has, and `sj verify` runs
- **THEN** it prints a line starting `archive drop-login` containing `not present in the modified block: "AUTH-002 Wrong password"`, exits 1, and changes no spec file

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
one is in such a suite without an `allow_unverifiable = true` the gate honours (GATE-259..264). For such a scenario, under its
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
- **THEN** it prints `unproven AUTH-006 (no red run recorded)` followed by the line `        fix: sj gate doesn't run this on base (red_on_base = "skip"): run sj test AUTH-006 where the suite can run, once without your source change for a red run and once with it, or mark it [keep] if its behaviour is unchanged`, prints no line containing `run sj gate`, and exits 1
- **AND** `sj verify --json` gives that problem that line without `fix: ` and its indent as the `hint`
- **AND** `sj task done` on the task naming AUTH-006, in `strict` mode, prints the same two lines and exits 1

#### Scenario: LOOP-271 One skipped test is enough when its suite doesn't accept unverifiable
- **WHEN** AUTH-006 has a test in a suite the gate runs on base and another in a `red_on_base = "skip"` Playwright suite without `allow_unverifiable`, both passing with no red run, and `sj verify` runs
- **THEN** the line under `unproven AUTH-006 (no red run recorded)` contains `run sj test AUTH-006`

#### Scenario: LOOP-272 An accepted skipped test leaves the gate hint
- **WHEN** the suites of LOOP-271 have `allow_unverifiable = true` on the skipped one, on `main` too, and `sj verify` runs
- **THEN** the line under `unproven AUTH-006 (no red run recorded)` starts `        fix: run sj gate --base main`

#### Scenario: LOOP-273 A scenario whose every test is accepted unverifiable is sent to sj test
- **WHEN** AUTH-006's only test is in a `red_on_base = "skip"` Playwright suite with `allow_unverifiable = true`, on `main` too, and `sj verify` runs
- **THEN** the line under `unproven AUTH-006 (no red run recorded)` contains `run sj test AUTH-006`

#### Scenario: LOOP-274 A setting the gate doesn't honour doesn't count
- **WHEN** the branch of LOOP-271 adds `allow_unverifiable = true` to the skipped suite with no `config` exemption, and `sj verify` runs
- **THEN** the line under `unproven AUTH-006 (no red run recorded)` contains `run sj test AUTH-006`

#### Scenario: LOOP-275 A waiting scenario of a skipped suite is told to change a test first
- **WHEN** the branch of LOOP-263 has its suite set to `red_on_base = "skip"` with a `reason`, and `sj task done triple 1.1` runs
- **THEN** the line under `unproven MATH-002 (no red run recorded)` starts `        fix: sj gate doesn't run this on base (red_on_base = "skip"): add or change a test for it, then run sj test MATH-002 where the suite can run`

#### Scenario: LOOP-276 An awaiting-gate line of a skipped suite is sent to sj test
- **WHEN** AUTH-006's only test is in a `red_on_base = "skip"` suite, its change has a checked task naming proven AUTH-007 and an unchecked task naming AUTH-006, AUTH-006's latest red run came after `src/auth.rs` changed, and `sj verify` runs
- **THEN** it prints `awaiting-gate AUTH-006 (red only after source changed: src/auth.rs)` followed by a line containing `run sj test AUTH-006`

### Requirement: sj verify warns about slow scenarios
For each scenario `sj verify` checks, it SHALL print `warn    slow <ID> <test> <secs>s (over
<N>s)` for each of its tests whose latest ledger record has an `ms` of at least the slow
threshold, with the time to one decimal place. Its tests are the ones this run of `sj verify`
ran for that scenario; a test that no longer runs for it SHALL NOT be listed. A slow scenario
SHALL NOT be a problem: with no other problems `sj verify` SHALL still print `verify: ok` and
exit 0. `sj verify --json` SHALL list them under `slow`, each with its ID, test and `ms`.

#### Scenario: LOOP-064 Verify warns about a slow scenario and still passes
- **WHEN** change `autorun-window` adds AUTO-007, proven red-before-green, the slow threshold is 5 seconds, and the latest ledger record of its test `app/src/window.test.ts::auto_007 holds the window` has `ms` 31204
- **THEN** `sj verify autorun-window` prints `warn    slow AUTO-007 app/src/window.test.ts::auto_007 holds the window 31.2s (over 5s)` before `verify: ok` and exits 0

#### Scenario: LOOP-065 Only the latest record counts
- **WHEN** the same test's earlier record has `ms` 31204 and its latest record has `ms` 120
- **THEN** `sj verify autorun-window` prints no `slow` line for AUTO-007

#### Scenario: LOOP-066 A renamed slow test stops warning
- **WHEN** the latest record of `app/src/window.test.ts::auto_007 holds the window` has `ms` 31204, and the test is then renamed to `auto_007 keeps the window open` and runs in 0.12 s
- **THEN** `sj verify autorun-window` prints no `slow` line for AUTO-007

### Requirement: sj verify runs without a default branch
When `sj verify` gets no `--base` and none of `origin/HEAD`, `origin/main`, `origin/master`, `main` and `master` resolves, it SHALL check against HEAD instead of exiting with an error, and SHALL print `note: no default branch found, so changes already committed on this branch weren't checked for scenarios; pass --base <ref>` on stderr. Every added scenario still needs a red run in the ledger.

#### Scenario: LOOP-067 Verify before the first push
- **WHEN** a repository has only a local branch `feature` (no remote, no `main` or `master`), and an open change adds AUTH-005 with a test proven red-before-green
- **THEN** `sj verify` prints the `note: no default branch found` line on stderr, `verify: ok` on stdout, and exits 0

### Requirement: sj task done takes several tasks at once
`sj task done <change> <task>...` SHALL accept several task numbers, ranges written
`<first>-<last>` (every task from `<first>` to `<last>` in file order), and `all` (every open
task). It SHALL check each task as it checks one, in file order, printing its line per task.
A task the gate refuses SHALL leave its box unchecked without stopping the others, and the
command SHALL then exit 1. When a number or range end names no task, a range has no start or end, or a range's first
task comes after its last in the file, it SHALL exit 2 before checking any box. `all` with no
open task SHALL print `task: none open` and exit 0.

#### Scenario: LOOP-068 A range checks every task in it
- **WHEN** mode is `guided`, change `c` has open tasks 1.1, 1.2, 1.3 and 2.1, and `sj task done c 1.1-1.3` runs
- **THEN** tasks 1.1, 1.2 and 1.3 are checked, 2.1 is not, a `task: done` line is printed for each of the three, and it exits 0

#### Scenario: LOOP-069 Several numbers and all
- **WHEN** mode is `guided`, change `c` has open tasks 1.1, 1.2, 1.3 and 2.1, `sj task done c 1.1 2.1` runs, and then `sj task done c all` runs
- **THEN** the first call checks only 1.1 and 2.1, the second checks 1.2 and 1.3, and `tasks.md` differs from the original only in those four boxes

#### Scenario: LOOP-070 A refused task in a batch leaves the others checked
- **WHEN** mode is `strict`, tasks 1.1 and 1.3 name proven scenarios, task 1.2 names a scenario with no red run, and `sj task done c 1.1-1.3` runs
- **THEN** 1.1 and 1.3 are checked, 1.2 is not, the output has `task: refused` and `unproven <ID> (no red run recorded)` for 1.2, and it exits 1; once every task is checked, `sj task done c all` prints `task: none open` and exits 0

#### Scenario: LOOP-071 An unknown task number checks nothing
- **WHEN** change `c` has tasks 1.1 to 1.3 and `sj task done c 1.1-1.9` runs
- **THEN** it exits 2 with an error containing `no task 1.9`, and `tasks.md` is unchanged

#### Scenario: LOOP-072 A reversed range checks nothing
- **WHEN** change `c` has open tasks 1.1 to 1.3 and `sj task done c 1.3-1.1` runs
- **THEN** it exits 2 with an error containing `range 1.3-1.1 runs backwards`, and `tasks.md` is unchanged; likewise `sj task done c 1.1-` exits 2 with `range 1.1- has no end` and `sj task done c -1.3` with `range -1.3 has no start`

### Requirement: sj verify shows how to exempt an unspecified change
`sj verify` SHALL print the gate's fix hint under an `unspecified change` problem.

#### Scenario: LOOP-090 Verify shows the exemption hint
- **WHEN** the branch edits `src/lib.rs` with no changed scenario and no exemption, and `sj verify` runs
- **THEN** the line `unspecified change: src/lib.rs` is followed by a `        fix:` line containing `Specjutsu-Exempt: <kind> — <why>` and `kinds: refactor, docs, config, chore, spike`

### Requirement: A red run counts as red on base only before its source changed
`sj verify` and `sj task done` SHALL count a red ledger record from `sj test` as red on base
only when, at that record's tree, every source file that differs between the merge-base and
the working tree has its merge-base content. Files the branch does not change SHALL NOT be
compared. A red record the gate recorded on base SHALL count as it does today. A red record
whose tree is not in the repository SHALL NOT count. Without a merge-base, or when it is HEAD,
every red record SHALL count as today. An added or modified scenario with no counting red
record SHALL be reported `unproven <ID> (red only after source changed: <files>)`, listing the
changed source files that differed at its latest red record, or
`unproven <ID> (red run's tree is gone)`, followed by the same `fix:` line as other unproven
scenarios. Between a change's tasks, the `red only after source changed` line is printed as `awaiting-gate` and is not a problem (LOOP-137).
In verify's unspecified-change check, an implemented scenario not marked `[keep]` with no counting red
record SHALL NOT count as covering a source change, and the `unspecified change` line SHALL be
followed by a `fix:` line starting `        fix: run sj gate --base <base> to check <IDs> on the
base code; if they pass there, ` and going on with the gate's hint (LOOP-090), naming the
implemented scenarios it did not count.

#### Scenario: LOOP-080 A red run after the source changed does not prove an added scenario
- **WHEN** a branch off `main` adds AUTH-006 and AUTH-007, runs the AUTH-007 test red while `src/auth.rs` still matches `main`, merges a later `main` that changed `src/billing.rs`, edits `src/auth.rs`, runs the AUTH-006 test red, edits `src/auth.rs` again and runs both tests green, with no gate run
- **THEN** `sj verify` prints `unproven AUTH-006 (red only after source changed: src/auth.rs)` followed by a line starting `        fix: run sj gate --base main`, prints no unproven line for AUTH-007, and exits 1
- **AND** once `sj gate --base main` has proven AUTH-006 `red:assert`, `sj verify` prints `verify: ok`

#### Scenario: LOOP-082 A weak test for an existing scenario does not cover a source change
- **WHEN** `main` has scenario WEB-001 with no test and `hidden()` in `src/lib.rs` returning `(403, None)`, and a branch changes it to `(404, Some("/login"))`, adds a test for WEB-001 asserting only that the redirect is `None`, runs it red, changes `hidden()` to `(404, None)` and runs it green
- **THEN** `sj verify` prints `unspecified change: src/lib.rs` followed by a line starting `        fix: run sj gate --base main to check WEB-001 on the base code; if they pass there, `, and exits 1

#### Scenario: LOOP-085 A red run whose tree is gone does not count
- **WHEN** the only red record for AUTH-006 names no tree the repository has (a missing object, an id that isn't a full id of the repository's object format, or another kind of object), and its latest record passed
- **THEN** `sj verify` prints `unproven AUTH-006 (red run's tree is gone)` followed by a line starting `        fix: run sj gate --base main`, and exits 1

#### Scenario: LOOP-086 Strict task done refuses a red run after the source changed
- **WHEN** mode is `strict` and task 2.1 names AUTH-006 on the branch of LOOP-080
- **THEN** `sj task done <change> 2.1` leaves `tasks.md` unchanged, prints `unproven AUTH-006 (red only after source changed: src/auth.rs)` followed by a line starting `        fix: run sj gate --base main`, and exits 1

#### Scenario: LOOP-087 An implemented keep scenario still covers a source change
- **WHEN** `main` has scenario WEB-002 marked `[keep]` with no test, and a branch adds a test for WEB-002 that has only `passed` records in the ledger, edits `src/lib.rs`, and names no other scenario
- **THEN** `sj verify` prints no `unspecified change` line, as the gate never counts a `[keep]` scenario as linked

#### Scenario: LOOP-088 On the default branch a red run after a source edit still counts
- **WHEN** a change that adds AUTH-006 is worked on `main` itself, so the merge-base is HEAD, and `src/auth.rs` is edited before the AUTH-006 test runs red and then green
- **THEN** `sj verify` prints no unproven line for AUTH-006 and prints `verify: ok`

### Requirement: sj reports source edits the edit hook never checked
When at least one agent's pre-edit hook is installed (an `sj doctor` line `<agent>: hook`),
`sj verify`, `sj status` and `sj next` SHALL compare the implementation files changed since the
merge-base with the default branch, including uncommitted and untracked ones, against the paths in
`<git-dir>/specjutsu/edits`. With no trace at all and at least one changed implementation file,
they SHALL report that the edit hook has never run in this work tree. Otherwise they SHALL report
each changed implementation file the trace does not hold. A file deleted since the merge-base SHALL
NOT be reported, since no edit hook sees a deletion. Changed files and trace paths SHALL be compared
in the same frame, so a project root in a subfolder of its repository is judged like one at the top. `sj verify` SHALL print one
`notice  ` line per finding; `sj status` and `sj next` SHALL print a single `notice:` line with the
count and at most three paths, sorted. A notice SHALL NOT be a problem: it SHALL NOT change
`verify: ok` or any exit code. With no pre-edit hook installed, none of them SHALL print a notice.

#### Scenario: LOOP-073 Verify notices a source file the hook never checked and still passes
- **WHEN** the Claude adapter is installed, `src/auth.rs` and `src/token.rs` changed since the merge-base, the trace holds `src/auth.rs`, and nothing else is wrong
- **THEN** `sj verify` prints `notice  src/token.rs changed without the edit hook; start the agent in this repository so its hook runs` before `verify: ok` and exits 0

#### Scenario: LOOP-074 Verify says when the edit hook has never run
- **WHEN** the Claude adapter is installed, `src/auth.rs` changed since the merge-base, and `.git/specjutsu/edits` does not exist
- **THEN** `sj verify` prints `notice  the edit hook has never run in this work tree; start the agent in this repository so its hook runs`, and no per-file notice

#### Scenario: LOOP-078 A deleted source file is not reported
- **WHEN** the Claude adapter is installed, `src/old.rs` was deleted and `src/auth.rs` and `src/token.rs` changed since the merge-base, and the trace holds `src/auth.rs`
- **THEN** `sj verify` prints exactly one line starting with `notice`, the one for `src/token.rs`, and none for `src/old.rs`

#### Scenario: LOOP-075 Status prints one notice line with at most three paths
- **WHEN** the Claude adapter is installed and `src/a.rs`, `src/b.rs`, `src/c.rs` and `src/d.rs` changed since the merge-base with none of them in the trace, which holds `src/z.rs`
- **THEN** `sj status` prints exactly one line `notice: 4 source files changed without the edit hook (src/a.rs, src/b.rs, src/c.rs, …)`

#### Scenario: LOOP-076 Next prints the same notice line
- **WHEN** the same repository runs `sj next`
- **THEN** it prints the same `notice:` line as `sj status`

#### Scenario: LOOP-077 No notice without an installed pre-edit hook
- **WHEN** only the `agents-md` adapter is installed and `src/token.rs` changed with no trace
- **THEN** `sj verify`, `sj status` and `sj next` print no line starting with `notice`
- **AND** once the Claude adapter is installed as well, `sj status` prints `notice: the edit hook has never run in this work tree`

### Requirement: sj verify lists files excluded by non_source
`sj verify` SHALL print the gate's `excluded <n> files by non_source` info line when changed
files match `non_source`, and `--json` SHALL list them under `excluded`. The line SHALL NOT count
as a problem: with no problems `sj verify` still prints `verify: ok` and exits 0.

#### Scenario: LOOP-091 Verify lists excluded files and still passes
- **WHEN** `specjutsu.toml` has `non_source = ["infra/**"]`, the branch edits only `infra/main.tf`, and `sj verify` runs
- **THEN** it prints `info    excluded 1 file by non_source: infra/main.tf` and `verify: ok`, and exits 0

### Requirement: sj verify reports the gate's audit and drift findings
`sj verify` SHALL run the same test audit as `sj gate` (AUDIT-013), without registry lookups, over the same range: the merge-base with the default branch to the working tree, for every changed test file on the branch, whichever change or scenarios it was asked about. Each audit failure SHALL be a problem with the gate's line, followed by its fix hint and, for a kind a reason can excuse, its `Specjutsu-Allow:` trailer. Each audit warning SHALL be a verify warning. A finding allowed by a `Specjutsu-Allow:` trailer with a reason SHALL NOT be a problem. `sj verify` SHALL also run the gate's drift check: each finding that fails the gate SHALL be a problem with the gate's reason, and each finding the gate prints as a warning SHALL be a verify warning.

#### Scenario: LOOP-100 Verify fails on a test that asserts only through an unlisted helper
- **WHEN** the change adds MATH-001, whose test `math_001_two_plus_two_is_four` in `tests/math.rs` asserts only by calling a helper `common::check` defined in `tests/common/mod.rs` and not listed in `[audit] assert_helpers`, and the test was recorded red, then green
- **THEN** `sj verify` prints `assertion-free-test tests/math.rs › math_001_two_plus_two_is_four` followed by `fix: assert the behaviour the test exercises; for an assertion helper in another file, list it in `[audit] assert_helpers``, does not print `verify: ok`, and exits 1

#### Scenario: LOOP-101 Verify audits tests outside the change's scenarios
- **WHEN** the branch adds `#[ignore]` to `parses_empty_input` in `tests/parse.rs`, a test linked to no scenario of the change, and every scenario of the change is proven
- **THEN** `sj verify add-numbers` prints `skipped-test tests/parse.rs › parses_empty_input` followed by its fix hint and a `Specjutsu-Allow: skipped-test tests/parse.rs › parses_empty_input — <reason>` trailer, and exits 1

#### Scenario: LOOP-102 An allowed audit finding does not fail verify
- **WHEN** the branch from LOOP-101 also adds `#[ignore]` to `parses_whitespace` in `tests/parse.rs`, and has a commit with the trailer `Specjutsu-Allow: skipped-test tests/parse.rs › parses_empty_input — flaky on Windows, tracked in #88`
- **THEN** `sj verify add-numbers` prints `skipped-test tests/parse.rs › parses_whitespace`, prints no line naming `parses_empty_input`, and exits 1

#### Scenario: LOOP-105 An audit warning is a verify warning
- **WHEN** every scenario of the change is proven, the branch changes `src/lib.rs`, and in the existing test `doubles_two` in `tests/math.rs` it changes `assert_eq!(fx::double(2), 4)` to `assert_eq!(fx::double(2), 5)`
- **THEN** `sj verify` prints the warning `warn    rewritten-expectation tests/math.rs › doubles_two: 4 → 5`, prints `verify: ok` and exits 0

#### Scenario: LOOP-103 Verify never looks up package registries
- **WHEN** the change from LOOP-100 also adds a dependency `left-padd` to `Cargo.toml`, a name no registry has
- **THEN** `sj verify` prints `assertion-free-test tests/math.rs › math_001_two_plus_two_is_four`, prints no `unknown-package` or `new-package` line, makes no registry lookup, and exits 1

#### Scenario: LOOP-104 Verify reports drift the way the gate does
- **WHEN** every scenario of the change is proven and the change has one `code-drift` for AUTH-003 at `src/auth.rs:15`, once with default config and once with `[drift] fail = true`
- **THEN** the first `sj verify` prints `verify: ok` with the warning `warn    code-drift AUTH-003 …` and exits 0, and the second prints `code-drift AUTH-003 src/auth.rs:15` as a problem and exits 1

### Requirement: sj next prints the review settings
`sj next` SHALL print, after the scenarios and before the `principles` line, one line
`review: <parts>` joining with `, ` the parts that apply, in this order: `plan` when
`[review] plan` is true, `per-task` when `per_task` is true, `final` when `final` is true unless `per_task` is true and the change's
`tasks.md` has exactly one task, checked or not, which names a scenario (LOOP-144), and
`<max_rounds> rounds`. `sj next --json` SHALL have a `review` object with `plan`, `per_task`,
`final` and `max_rounds`.

#### Scenario: LOOP-106 Default review settings
- **WHEN** `specjutsu.toml` has no `[review]` table and `sj next` runs on a change whose only task is open and is `(no-scenario: docs)`
- **THEN** it prints the line `review: plan, per-task, final, 2 rounds`
- **AND** with `[review]` `plan = false`, it prints `review: per-task, final, 2 rounds`

#### Scenario: LOOP-107 Configured review settings
- **WHEN** `specjutsu.toml` has `[review]` with `plan = true`, `per_task = false` and `max_rounds = 3`, and `sj next --json` and `sj next` run
- **THEN** the text output has the line `review: plan, final, 3 rounds`, and the JSON has `"review": {"plan": true, "per_task": false, "final": true, "max_rounds": 3}`

#### Scenario: LOOP-144 A one-task change needs no final review
- **WHEN** `specjutsu.toml` has no `[review]` table and change `fix-typo` has one task, `- [ ] 1.1 Fix the message (AUTH-005)`, and `sj next fix-typo` and `sj next fix-typo --json` run
- **THEN** the text output has the line `review: plan, per-task, 2 rounds` and the JSON has `"final": false` under `review`
- **AND** with a second task added, `sj next fix-typo` prints `review: plan, per-task, final, 2 rounds`
- **AND** with one task again and `[review]` `per_task = false`, it prints `review: plan, final, 2 rounds`
- **AND** with no `[review]` table and the one task `- [ ] 1.1 Document UTF-8 output (no-scenario: docs)`, it prints `review: plan, per-task, final, 2 rounds`

### Requirement: The loop lists a subfolder project's files from its root
`sj verify` and `sj next` SHALL read changed files relative to the project root and leave out files outside it, so a project in a subfolder of its repository gets the same results as one at the top.

#### Scenario: LOOP-120 sj next lists changed files relative to the project root
- **WHEN** the project is in `pkg/`, the branch commits `src/lib.rs` and `tests/two.rs`, `src/scratch.rs` is untracked, and `other/notes.md` beside the project changed
- **THEN** the `files` section of `sj next` lists `src/lib.rs`, `src/scratch.rs` and `tests/two.rs`, and no path that starts with `pkg/` or `other/`

#### Scenario: LOOP-121 sj verify passes a subfolder project whose base has specs
- **WHEN** the project is in `pkg/`, the base holds `openspec/specs/math/spec.md` with MATH-001, and the branch's MATH-002 is proven red then green
- **THEN** `sj verify`, run in `pkg/`, ends with `verify: ok`

### Requirement: sj verify reports scenario ID clashes as the gate does
`sj verify` SHALL report the gate's `id-taken` and `duplicate-id` failures as problems,
each followed by its fix line, and SHALL NOT print `verify: ok` while one remains.

#### Scenario: LOOP-108 sj verify reports an ID the base branch took
- **WHEN** a branch adds `MATH-002 Multiplies` in an open change and `main` added
  `MATH-002 Subtracts` after the fork, and `sj verify --base main` runs
- **THEN** it exits 1 with the line `id-taken MATH-002 (main: openspec/specs/math/spec.md:<line> Subtracts)`
- **AND** the next line starts with `        fix: renumber MATH-002 to MATH-003`

### Requirement: sj verify builds every test target once, then runs scenarios narrowly
`sj verify` SHALL build the whole workspace's tests once (`cargo test --workspace --no-run`)
before it runs the change's scenarios, and SHALL report a test file that fails to compile as
the problem `build-failed <file>`, whether or not a scenario of the change uses it. It SHALL
then run each scenario through the same scenario-scoped selection as `sj test <ID>`.

#### Scenario: LOOP-109 verify names a broken test file the change doesn't use
- **WHEN** an open change adds FOO-001, its test `foo_001_adds` in `tests/a.rs` has a red run and now passes, `tests/b.rs`, which no scenario of the change uses, does not compile, and `sj verify` runs
- **THEN** it prints a problem line `build-failed tests/b.rs` and does not print `verify: ok`

#### Scenario: LOOP-110 A workspace member's broken test file is named from the workspace root
- **WHEN** the repository root is a Cargo workspace with members `crates/x` and `crates/y`, both configured as packages with Cargo suites, an open change's FOO-001 test passes after a red run, `crates/x/tests/b.rs` does not compile, and `sj verify` runs
- **THEN** it prints exactly one problem line `build-failed crates/x/tests/b.rs` and does not print `verify: ok`

#### Scenario: LOOP-111 A failed build with no file location is still a problem
- **WHEN** an open change's FOO-001 test passes after a red run, and the workspace's `Cargo.toml` is then changed so that `cargo test --workspace --no-run` fails with an error that names no source file, and `sj verify` runs
- **THEN** it prints a problem line `build-failed . <error>`, where `<error>` is cargo's first `error` line, with one space between the parts, and does not print `verify: ok`

### Requirement: sj verify reuses a passing run of an unchanged tree
Before it runs a scenario's tests, `sj verify` SHALL look up the scenario's latest ledger run: the
run of the scenario's most recent record. It SHALL reuse that run, and not run the tests again,
when all of these hold: the run's tree hash equals the work tree's hash now, or the two trees
differ only in Markdown files under the spec root; every test now linked to the scenario has a
record in that run; and every record of the scenario in that run passed, so a failed, skipped or
build-failed one blocks reuse; and the scenario's latest result, as `sj ledger` reports it, is
`passed`, so a failing test that run did not run blocks reuse too. A reused scenario
SHALL count as passing, and `sj verify` SHALL record no new run for it. `sj verify` SHALL print
one line `info    cached <IDs> (same tree as their last passing run; --fresh re-runs them)`
before the `verify:` line, with the reused IDs comma-separated in the order verify checked them,
and `sj verify --json` SHALL list them under `cached`. With `--fresh`, `sj verify` SHALL run
every scenario's tests and reuse none.

#### Scenario: LOOP-122 Verify reuses a passing run on the same tree
- **WHEN** change `autorun-window` adds AUTO-007, proven red-before-green, and its last `sj verify autorun-window` run passed with no file changed since
- **THEN** a second `sj verify autorun-window` prints `info    cached AUTO-007 (same tree as their last passing run; --fresh re-runs them)` and `verify: ok`, exits 0, and the ledger has no new record

#### Scenario: LOOP-123 A changed file runs the scenario again
- **WHEN** AUTO-007's last run passed and a file in the work tree changed after it
- **THEN** `sj verify autorun-window` runs AUTO-007's test, appends a record for it with the new tree hash, and prints no `cached` line

#### Scenario: LOOP-124 A failing run is never reused
- **WHEN** AUTO-007's latest run, on the current work tree, failed
- **THEN** `sj verify autorun-window` runs AUTO-007's test again and appends a record for it

#### Scenario: LOOP-125 A run that missed a linked test is not reused
- **WHEN** AUTO-007 is linked to two tests, and its latest record comes from a run of AUTO-008 on the current work tree that ran only the one test the two scenarios share
- **THEN** `sj verify autorun-window` runs AUTO-007's tests and prints no `cached` line

#### Scenario: LOOP-130 Spec and task edits keep a cached run
- **WHEN** AUTO-007's last run passed, and since then only `openspec/changes/autorun-window/tasks.md` changed (a task's checkbox was ticked)
- **THEN** `sj verify autorun-window` prints `info    cached AUTO-007 (same tree as their last passing run; --fresh re-runs them)` and the ledger has no new record

#### Scenario: LOOP-126 --fresh runs every scenario
- **WHEN** AUTO-007's last run passed on the current work tree
- **THEN** `sj verify autorun-window --fresh` runs AUTO-007's test, appends a record for it, and prints no `cached` line, and `sj verify autorun-window --json` lists `"cached": ["AUTO-007"]` before that

#### Scenario: LOOP-249 A scenario the ledger holds red is run again
- **WHEN** AUTO-007's ledger holds a `failed` record from a test it no longer has, then a run on the current work tree with `"whole": []` in which every linked test passed
- **THEN** `sj verify autorun-window` runs AUTO-007's tests and prints no `cached` line, and `sj ledger AUTO-007` then reports latest passed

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

### Requirement: sj next reports a named task
`sj next <change> --task <N>` SHALL report open task `<N>` of the change, in the same form as
the first open task. When the change has no open task `<N>`, it SHALL print
`sj: <change> has no open task <N>` and exit 2. With `--brief <stage>` and a named change, it
SHALL also accept a task `<N>` that is done, so a brief can be printed for a finished task.

#### Scenario: LOOP-131 sj next --task picks the task
- **WHEN** change `autorun-window` has open tasks 1.1 (AUTO-007) and 1.2 (AUTO-008), and `sj next autorun-window --task 1.2` and `sj next autorun-window --task 9.9` run
- **THEN** the first prints a line starting `task 1.2 ` with the text of AUTO-008 and nothing of AUTO-007, and the second prints `sj: autorun-window has no open task 9.9` and exits 2

#### Scenario: LOOP-157 A brief can be printed for a done task
- **WHEN** change `autorun-window` has task 1.1 (AUTO-007) done and task 1.2 (AUTO-008) open, after commit `B` the branch has `test(AUTO-007): red` and `feat(AUTO-007): green`, and `sj next autorun-window --task 1.1 --brief review` and `sj next autorun-window --task 1.1` run
- **THEN** the first prints a brief with `autorun-window, task 1.1` in its first line, AUTO-007's text, the short hashes of the red and green commits as `<commits>` and `B`'s short hash as `<BASE>`, and the second prints `sj: autorun-window has no open task 1.1` and exits 2

### Requirement: sj next prints a subagent's brief
`sj next [<change> [--task <N>]] --brief <stage>`, where `<stage>` is `tests`, `implement`, `single`,
`review` or `re-review`, SHALL print the stage's prompt (`test-writer-prompt.md`,
`implementer-prompt.md`, `single-prompt.md`, `task-reviewer-prompt.md` or `re-review-prompt.md`) from the
project's `sj-apply` skill, read from `.claude/skills/sj-apply/`, then
`.agents/skills/sj-apply/`, else the copy built into `sj`. It SHALL print the text after the
prompt's first line that is exactly `---`, less a last line that is the generated-file
marker `sj update` adds to an installed copy, with these fields filled in: `<change>`, `<N>` (the
task number), `<sj next output>` (what `sj next <change> --task <N>` prints, less the lines that are for the
controller: any `notice:` line, the `files` list of files changed since the merge-base, and the
`review:` and `pairing:` lines), and
`<spec_root>`; for `review` and `re-review` also `<BASE>`, `<HEAD>` (the commit `HEAD`
names) and `<commits>` (the task's commits, oldest first, as short hashes separated by
spaces). The task's commits SHALL be, when `--since <rev>` is given, the commits in
`<rev>..HEAD` less those whose subject names a scenario ID and none of the task's; otherwise
the commits since the merge-base with the base branch whose subject names one of the task's
scenario IDs, less `spec` commits (a subject whose type, the text before its first `(` or `:`,
is `spec`). `<BASE>` SHALL be `<rev>` when `--since <rev>` is given, and otherwise the parent of
the first of them. A `review` of a
task that names no scenario, and any `re-review`, SHALL need `--since`: without it `sj next`
SHALL print `sj: --brief <stage> for task <N> needs --since <commit>` and exit 2. A review
brief with no task commits SHALL print `sj: task <N> has no commits since <base>` and exit 2.
A `single` brief for a task that names no scenario SHALL print
`sj: --brief single for task <N> needs a task that names a scenario` and exit 2.

#### Scenario: LOOP-132 The tests brief is the filled-in prompt
- **WHEN** change `autorun-window` has open task 1.1 (AUTO-007) and `sj next autorun-window --brief tests` runs
- **THEN** it prints the shipped `test-writer-prompt.md` from after its `---` line, with `autorun-window, task 1.1` in its first line, the output of `sj next autorun-window --task 1.1`, less its `notice:`, `files`, `review:` and `pairing:` lines, in it, and none of `<change>`, `<N>`, `<sj next output>` or `<spec_root>` left

#### Scenario: LOOP-133 The review brief names only the task's commits
- **WHEN** after commit `B`, the branch has `test(AUTO-007): red`, then `test(AUTO-008): red` for another task, then `feat(AUTO-007): green`, and `sj next autorun-window --task 1.1 --brief review` runs
- **THEN** the brief's `<commits>` are the short hashes of the AUTO-007 red and green commits in that order and not the AUTO-008 one, `<BASE>` is `B`'s short hash and `<HEAD>` is the green commit's

#### Scenario: LOOP-134 A re-review needs the commit it starts after
- **WHEN** task 1.1 has review commits, and `sj next autorun-window --task 1.1 --brief re-review` runs without and then with `--since <R>`, where `<R>` is the green commit and one fix commit follows it
- **THEN** the first prints `sj: --brief re-review for task 1.1 needs --since <commit>` and exits 2; the second prints a brief whose `<commits>` are the fix commit's short hash alone and whose `<BASE>` is `<R>`'s

#### Scenario: LOOP-136 A brief leaves out the controller's lines
- **WHEN** the branch of change `autorun-window` has changed `app/src/window.ts` since the merge-base, and `sj next autorun-window --brief tests` runs
- **THEN** the brief has the task line, AUTO-007's text and `sj test AUTO-007`, and no line `files`, no line `  app/src/window.ts` and no line starting `review:`

#### Scenario: LOOP-135 The project's edited prompt wins
- **WHEN** `.claude/skills/sj-apply/test-writer-prompt.md` is `# Mine\n\n---\n\nTests for <change>, task <N>.\n` and `sj next autorun-window --brief tests` runs
- **THEN** it prints `Tests for autorun-window, task 1.1.` and nothing from the shipped prompt; with the line `<!-- specjutsu:generated 0123456789abcdef -->` added at the end of that file, it prints the same

#### Scenario: LOOP-153 The single brief is the filled-in prompt
- **WHEN** change `autorun-window` has open task 1.1 (AUTO-007) and `sj next autorun-window --brief single` runs
- **THEN** it prints the shipped `single-prompt.md` from after its `---` line, with `autorun-window, task 1.1` in its first line, AUTO-007's text and `sj test AUTO-007` in it, and no line starting `review:` or `pairing:`

#### Scenario: LOOP-154 A task with no scenario has no single brief
- **WHEN** the change's open task is `- [ ] 1.1 Update the README (no-scenario: docs)` and `sj next autorun-window --brief single` runs
- **THEN** it prints `sj: --brief single for task 1.1 needs a task that names a scenario` and exits 2

#### Scenario: LOOP-155 A spec commit is not a task's commit
- **WHEN** after commit `B`, the branch has `spec(autorun-window): AUTO-007 covers the empty window`, then `test(AUTO-007): red`, then `feat(AUTO-007): green`, and `sj next autorun-window --task 1.1 --brief review` runs
- **THEN** the brief's `<commits>` are the short hashes of the red and green commits only, and `<BASE>` is the short hash of the spec commit

#### Scenario: LOOP-156 A re-review leaves out another task's commits
- **WHEN** task 1.1 (AUTO-007) has a green commit `R`, and after it come `fix(AUTO-008): trim the window` for another task, `fix(AUTO-007): clamp the window`, `style: rustfmt` naming no ID and `fix(AUTO-007, AUTO-008): share the clamp`, and `sj next autorun-window --task 1.1 --brief re-review --since <R>` runs
- **THEN** the brief's `<commits>` are the short hashes of the `fix(AUTO-007)`, `style` and `fix(AUTO-007, AUTO-008)` commits in that order and not the `fix(AUTO-008)` one, and `<BASE>` is `<R>`'s

### Requirement: A red run after the source changed waits for the gate mid-change
A change is mid-change for this rule when its `tasks.md` has at least one checked task naming
a scenario and at least one unchecked task. When a scenario would be reported
`unproven <ID> (red only after source changed: <files>)` and every checked change that targets
it is mid-change, `sj verify` SHALL instead print
`awaiting-gate <ID> (red only after source changed: <files>)` with the same `fix:` line, and
SHALL NOT count it as a problem. With such lines and no problems it SHALL end with
`verify: awaiting gate (<N> scenario)`, or `scenarios` when N is not 1, SHALL NOT print
`verify: ok`, and SHALL exit 0. No other unproven reason SHALL be deferred. `sj verify --json`
SHALL list the deferred scenarios under `awaiting_gate`, each with its `id`, `message` and
`hint`, and SHALL omit the key when there are none. `sj task done` SHALL judge the change as it
is before the box is checked, SHALL NOT refuse a task for a deferred scenario in `strict` mode,
and SHALL print the same `awaiting-gate` line for it. Wherever another requirement says
`sj verify` prints or keeps `verify: ok` when there are no problems, a scenario awaiting the
gate takes precedence: the last line is `verify: awaiting gate (…)` instead. Warnings, notices
and exit codes are as those requirements say.

#### Scenario: LOOP-137 Verify waits for the gate only between the first scenario task and the last
- **WHEN** AUTH-006's only red run came after `src/auth.rs` changed, AUTH-007 is proven, and the change's tasks are 1.1 `(no-scenario: docs)`, 1.2 naming AUTH-007 and 2.1 naming AUTH-006
- **THEN** with only 1.1 checked, `sj verify` prints `unproven AUTH-006 (red only after source changed: src/auth.rs)` and exits 1
- **AND** with 1.1 and 1.2 checked, it prints `awaiting-gate AUTH-006 (red only after source changed: src/auth.rs)` followed by a line starting `        fix: run sj gate --base main`, ends with `verify: awaiting gate (1 scenario)`, prints no `verify: ok`, and exits 0
- **AND** with all three checked, it prints the `unproven AUTH-006` line again and exits 1

#### Scenario: LOOP-138 One gate run turns awaiting into ok
- **WHEN** `sj verify` has ended `verify: awaiting gate (1 scenario)` for AUTH-006, and `sj gate --base main` then proves AUTH-006 `red:assert`
- **THEN** `sj verify --fresh` prints no `awaiting-gate` line, prints `verify: ok` and exits 0

#### Scenario: LOOP-139 Other unproven reasons are not deferred
- **WHEN** a mid-change change targets AUTH-006, red only after `src/auth.rs` changed, and AUTH-008, which has only `passed` records
- **THEN** `sj verify` prints `awaiting-gate AUTH-006 (red only after source changed: src/auth.rs)` and `unproven AUTH-008 (no red run recorded)`, prints no `verify: awaiting gate` line, and exits 1

#### Scenario: LOOP-140 Another change's progress does not defer a scenario
- **WHEN** change `auth` is mid-change with AUTH-006 red only after source changed, and change `billing` has no checked task and targets BILL-001, also red only after source changed
- **THEN** `sj verify` prints `awaiting-gate AUTH-006` and `unproven BILL-001 (red only after source changed:` lines, and exits 1

#### Scenario: LOOP-141 JSON lists what is awaiting the gate
- **WHEN** `sj verify --json` runs with AUTH-006 awaiting the gate and nothing else wrong
- **THEN** the object has `ok` true, no problem of kind `unproven`, and `awaiting_gate` holding one entry with `id` `AUTH-006`, a `message` containing `red only after source changed: src/auth.rs` and a `hint` starting `run sj gate --base main`

#### Scenario: LOOP-142 Strict task done closes a task that is awaiting the gate
- **WHEN** mode is `strict`, task 1.1 naming AUTH-007 is checked, and `sj task done auth 2.1` runs for the last open task, which names AUTH-006, red only after `src/auth.rs` changed
- **THEN** the box of 2.1 is checked, the output has `awaiting-gate AUTH-006 (red only after source changed: src/auth.rs)`, and it exits 0
- **AND** `sj verify` then prints `unproven AUTH-006 (red only after source changed: src/auth.rs)` and exits 1

#### Scenario: LOOP-143 Guided task done names the gate instead of warning
- **WHEN** mode is `guided`, task 1.1 naming AUTH-007 is checked, and `sj task done auth 2.1` runs for a task naming AUTH-006, red only after `src/auth.rs` changed
- **THEN** the box of 2.1 is checked, the output has `awaiting-gate AUTH-006 (red only after source changed: src/auth.rs)` followed by a line starting `        fix: run sj gate --base main`, has no line containing `unproven AUTH-006`, and it exits 0

### Requirement: A small change is not asked for a design
While a change's `proposal.md` has a line that is exactly `Size: small`, `sj instructions` with
no artifact SHALL skip `design` when picking the first unwritten artifact, and SHALL count the
change as fully written without a design.md.

#### Scenario: LOOP-145 Instructions skip design for a small change
- **WHEN** change `fix-typo` has a written `proposal.md` containing the line `Size: small`, a written delta spec, a template-only `tasks.md` and no `design.md`
- **THEN** `sj instructions fix-typo` prints instructions for `tasks`
- **AND** once `tasks.md` is written, it prints `all artifacts written; run sj next fix-typo` and exits 0
- **AND** once the `Size: small` line is deleted, it prints instructions for `design`

#### Scenario: LOOP-146 A fresh small scaffold is asked for its proposal
- **WHEN** `sj spec new fix-typo --small` and `sj spec new fix-refund --small --bug` have just run and no file has been edited
- **THEN** `sj instructions fix-typo` and `sj instructions fix-refund` each print instructions for `proposal`

### Requirement: sj instructions asks for the proposal of a fresh bug scaffold
With no `<artifact>`, `sj instructions <change>` SHALL treat a `proposal.md` that is identical to the scaffold written by `sj spec new --bug` as unwritten, and one that differs from both that scaffold and the resolved template as written.

#### Scenario: LOOP-147 A fresh bug scaffold is asked for its proposal
- **WHEN** `sj instructions d` runs right after `sj spec new d --bug`
- **THEN** it prints `artifact proposal`

#### Scenario: LOOP-148 An edited bug proposal counts as written
- **WHEN** a line is added to the `proposal.md` of `sj spec new d --bug`, then `sj instructions d` runs
- **THEN** it prints `artifact specs`

### Requirement: sj next says how many subagents a task gets
For a task that names a scenario and is not marked `(no-scenario: …)`, `sj next` SHALL print
the line `pairing: split` or `pairing: single`, and `--json` SHALL carry the same word under
`pairing`. For any other task it SHALL print no such line and `pairing` SHALL be null. The
value SHALL come from `[apply] pairing`, `split` when unset. `auto` SHALL resolve to `single`
when the task names exactly one scenario, that scenario's text is found and it has no
`**FOR ALL**` step, and to `split` otherwise.

#### Scenario: LOOP-149 Pairing is split unless configured
- **WHEN** `specjutsu.toml` has no `[apply]` table, the next task is `- [ ] 1.1 Refresh tokens (AUTH-005)`, and `sj next` and `sj next --json` run
- **THEN** the text output has the line `pairing: split` and the JSON has `"pairing": "split"`

#### Scenario: LOOP-150 A task with no scenario has no pairing
- **WHEN** `specjutsu.toml` has `[apply]` with `pairing = "single"`, and `sj next` runs with the next task `- [ ] 1.1 Refresh tokens (AUTH-005)` and then with `- [ ] 1.1 Update the README (no-scenario: docs)`
- **THEN** the first prints `pairing: single`, the second prints no line starting `pairing:`, and its `--json` has `"pairing": null`

#### Scenario: LOOP-151 Auto picks single only for one plain scenario
- **WHEN** `specjutsu.toml` has `[apply]` with `pairing = "auto"`, AUTH-005 and AUTH-006 have only WHEN and THEN steps, and PAY-020 has a `**FOR ALL**` step
- **THEN** a next task naming `(AUTH-005)` prints `pairing: single`, one naming `(AUTH-005, AUTH-006)` prints `pairing: split`, and one naming `(PAY-020)` prints `pairing: split`

#### Scenario: LOOP-152 Auto picks split when it cannot read the scenario
- **WHEN** `specjutsu.toml` has `[apply]` with `pairing = "auto"` and the next task names `(AUTH-099)`, which no spec defines
- **THEN** `sj next` prints `pairing: split`

### Requirement: sj usage reports the tokens a change cost
`sj usage` SHALL read the Claude Code session transcripts of this repository and print, for the
selected work, the API call count and the input, output, cache-write and cache-read tokens with
their sum, grouped by stage, by model and by task, each group ending in a `total` row. The main
conversation SHALL be the stage `main`; a subagent's stage SHALL be its agent type. An assistant
message SHALL be counted once, however many transcript lines repeat it. `sj usage` SHALL NOT print
any message text, and SHALL NOT report a dollar cost.

#### Scenario: LOOP-158 Totals per stage
- **WHEN** branch `feat/x` has a main session with two API calls (input 10/output 100/cache write 1,000/cache read 5,000 and 20/200/2,000/10,000) and an `sj-tests` subagent with one call (5/50/500/2,500), and the user runs `sj usage --branch feat/x`
- **THEN** the stage table shows `main 2 30 300 3000 15000 18330`, then `sj-tests 1 5 50 500 2500 3055`, then `total 3 35 350 3500 17500 21385`, in columns, and it exits 0

#### Scenario: LOOP-159 A message split over several lines counts once
- **WHEN** one assistant message with id `msg_1` and usage 10/100/1,000/5,000 is written on three transcript lines, and a forked session file repeats the same `msg_1` line
- **THEN** `sj usage` counts 1 call and 10/100/1,000/5,000 tokens for it

#### Scenario: LOOP-160 Totals per model
- **WHEN** the selected work has two calls on `claude-opus-5-5` and one on `claude-haiku-5-5`
- **THEN** the model table has one row per model, with 2 and 1 calls and each model's tokens, then a `total` row

#### Scenario: LOOP-161 Totals per task from the subagent's brief
- **WHEN** an `sj-tests` subagent's first prompt contains `specjutsu change: feat-x, task 2.1`, an `sj-review` subagent has none but was dispatched with the description `Review task 1.3`, and the main conversation also made calls
- **THEN** the task table shows rows `1.3`, `2.1` and `-` (the main conversation and any subagent with no task) in that order, then `total`

#### Scenario: LOOP-162 No message text is printed
- **WHEN** a transcript line's message text is `SECRET-PROMPT-TEXT` and the user runs `sj usage` and `sj usage --json`
- **THEN** neither output contains `SECRET-PROMPT-TEXT`

### Requirement: sj usage selects the work by change, branch, session and time
`sj usage` SHALL count an assistant message when its own `gitBranch` is one of the selected
branches or its session is one of the `--session` ids, and its time is at or after `--since` when
given. The branches SHALL be the `--branch` values plus, when a change is named, every
branch on which a transcript ran an `sj` command other than `sj usage` naming that change, or
dispatched a subagent whose brief names it, except the repository's default branch, `main`, `master` and `HEAD`. With no change,
no `--branch` and no `--session`, the branch SHALL be the current git branch. A subagent's messages
SHALL belong to the session that started it.

#### Scenario: LOOP-163 A change maps to the branches that worked on it
- **WHEN** a session on `claude/feat-x-1` ran `sj next feat-x`, another on `claude/feat-x-2` ran `sj task done feat-x 1.1`, a session on `main` ran `sj spec new feat-x`, and the user runs `sj usage feat-x`
- **THEN** it counts the messages on `claude/feat-x-1` and `claude/feat-x-2`, not those on `main`, and names both branches in its header

#### Scenario: LOOP-173 Only sj commands, not sj usage, tie a branch to a change
- **WHEN** a session on `claude/other` ran `sj usage feat-x` and `cargo build --bin sj && echo feat-x`, a session on `claude/feat-x-1` ran `cd app && sj next feat-x`, and the user runs `sj usage feat-x`
- **THEN** it counts the messages on `claude/feat-x-1` and none on `claude/other`

#### Scenario: LOOP-174 A subagent's brief ties its branch to the change
- **WHEN** no Bash command on `claude/wt-7` names `feat-x`, but an `sj-implement` subagent on `claude/wt-7` got a first prompt containing `specjutsu change: feat-x, task 1.1`, and the user runs `sj usage feat-x`
- **THEN** it counts the messages on `claude/wt-7`, the subagent's and its session's

#### Scenario: LOOP-164 An unknown change is an error
- **WHEN** no transcript of the repository ran an `sj` command naming `nope` and the user runs `sj usage nope`
- **THEN** it prints `error   no Claude Code session ran sj for change nope; pass --branch` on stderr and exits 1

#### Scenario: LOOP-165 Each message counts toward its own branch
- **WHEN** one session made 2 calls on branch `a` and then 3 calls on branch `b`, and the user runs `sj usage --branch b`
- **THEN** it counts 3 calls

#### Scenario: LOOP-166 Select by session, or'd with the branches
- **WHEN** sessions `s1` and `s2` both worked on branch `a`, `s1` started an `sj-review` subagent, session `s3` worked on branch `b`, and the user runs `sj usage --session s1`
- **THEN** it counts `s1`'s calls and its subagent's calls and none of `s2`'s or `s3`'s; and `sj usage --session s1 --branch b` counts `s1`'s, its subagent's and `s3`'s calls, and none of `s2`'s

#### Scenario: LOOP-167 The current branch by default
- **WHEN** the repository is on branch `feat/y`, transcripts hold calls on `feat/y` and on `main`, and the user runs `sj usage` with no change, branch or session
- **THEN** it counts only the calls on `feat/y`

#### Scenario: LOOP-168 Count from a time with --since
- **WHEN** one call is at 2026-12-01T10:00:00Z and another at 2026-12-01T12:00:00Z, both on branch `a`, and the user runs `sj usage --branch a --since 2026-12-01T11:00:00Z`
- **THEN** it counts 1 call, the later one

#### Scenario: LOOP-169 Nothing selected
- **WHEN** no transcript holds a call on branch `empty` and the user runs `sj usage --branch empty`
- **THEN** it prints `no usage recorded for the selected work` and exits 0

### Requirement: sj usage reads only this repository's transcripts
`sj usage` SHALL read transcripts from the `projects` folder of `$CLAUDE_CONFIG_DIR`, or of
`~/.claude` when it is unset, and only from the folders whose sessions ran in this repository's
working tree or one of its worktrees, as recorded in the transcript's `cwd`. A line it cannot
read SHALL be skipped and counted, with a warning on stderr; lines of kinds it does not use SHALL be
ignored.

#### Scenario: LOOP-170 Only this repository's folders
- **WHEN** the projects folder holds a folder for the repository at `/w/app`, one for its worktree at `/w/app/.claude/worktrees/t1`, and one for a sibling repository at `/w/app-bench` whose encoded name starts the same way, each with calls on branch `a`
- **THEN** `sj usage --branch a` counts the calls of the first two folders only

#### Scenario: LOOP-171 An unreadable line does not block the report
- **WHEN** a transcript holds 2 valid assistant lines, 1 line that is not JSON and 1 assistant line whose usage has a non-number `output_tokens`
- **THEN** `sj usage` reports the 2 valid calls, warns on stderr `skipped 2 unreadable transcript lines`, and exits 0

### Requirement: sj usage --json is a stable record for scripts
`sj usage --json` SHALL print one JSON object with `v` 1, `change` (or null), `branches`,
`sessions` (the session ids counted, sorted), `since` (or null), `total`, `stages`, `models`, `tasks`
and `skipped`. Each totals object SHALL hold `calls`, `input`, `output`, `cache_write`, `cache_read`
and `total`; each entry of `stages`, `models` and `tasks` SHALL add its key as `stage`, `model` or
`task`, in the same order as the text tables.

#### Scenario: LOOP-172 JSON report
- **WHEN** the user runs `sj usage --branch feat/x --json` over the transcripts of LOOP-158
- **THEN** stdout is one JSON object with `v` 1, `change` null, `branches` `["feat/x"]`, the main session id in `sessions`, `stages` holding `main` and `sj-tests` with the LOOP-158 numbers, `total.total` 21385 and `skipped` 0

### Requirement: sj status --worktrees shows every worktree's open changes
`sj status --worktrees` SHALL list each worktree that `git worktree list --porcelain` reports
for the repository, the current one marked, with its path and branch, then the status line of
each open change in that worktree (name, checked and total tasks, scenario evidence, next task),
read from that worktree's spec root and `.specjutsu/ledger/`, or `no open changes`. A worktree
whose folder no longer exists SHALL be shown as `missing (git worktree prune removes it)` and
SHALL NOT make the command fail. `sj status --worktrees --json` SHALL print the same data as one
JSON object with a `worktrees` array.

#### Scenario: LOOP-180 Each worktree shows its own changes and ledger
- **WHEN** the main checkout on `main` has no open change, worktree `../app-a` on `spec/a` has change `a` with 2 of 4 tasks checked and one proven scenario in its own ledger, and worktree `../app-b` on `spec/b` has change `b` with 0 of 3 tasks checked, and the user runs `sj status --worktrees` in the main checkout
- **THEN** it prints a block for `main` with `no open changes`, a block for `../app-a` (`spec/a`) with `a 2/4 tasks` and `1 proven`, and a block for `../app-b` (`spec/b`) with `b 0/3 tasks`, and exits 0

#### Scenario: LOOP-181 A worktree whose folder is gone is reported
- **WHEN** git still lists worktree `../app-c` on `spec/c` but its folder was deleted
- **THEN** `sj status --worktrees` shows `../app-c` (`spec/c`) as `missing (git worktree prune removes it)`, still shows the other worktrees, and exits 0

#### Scenario: LOOP-182 JSON lists the worktrees
- **WHEN** the user runs `sj status --worktrees --json` in the setup of LOOP-180
- **THEN** stdout is one JSON object whose `worktrees` array has three objects, each with `path`, `branch`, `current`, `missing` and `changes`, where `changes` holds the same objects as `sj status --json` for that worktree

### Requirement: sj status --worktrees names overlapping files between parallel changes
`sj status --worktrees` SHALL compare the `Files:` globs of the open changes' `tasks.md` across
different worktrees, and print one `overlap <change> <change>: <glob> ~ <glob>` line for each
pair of globs that can match the same path, once per pair even when a glob repeats across task
groups, except a pair that meets only on `[overlap] shared` files. The same change open in two worktrees (a branch stacked on another) SHALL NOT be
compared with itself. Two globs SHALL be taken to overlap when the part of
one before its first `*`, `?` or `[` is a prefix of the other's, or the reverse. A change with no
`Files:` line SHALL be named in one `no Files: line in <change>` line, since its reach is unknown.
The JSON SHALL have an `overlaps` array with `changes` and `globs` per such pair.

#### Scenario: LOOP-183 Overlapping globs in two worktrees are named
- **WHEN** change `a` in `../app-a` has `Files: crates/sj-core/src/gain.rs, README.md`, change `b` in `../app-b` has `Files: crates/sj-core/src/**`, and change `c` in `../app-c` has `Files: site/**`
- **THEN** `sj status --worktrees` prints `overlap a b: crates/sj-core/src/gain.rs ~ crates/sj-core/src/**` and no overlap line naming `c`

#### Scenario: LOOP-185 No repeated lines and no change against itself
- **WHEN** change `a` is open in both `../app-a` and `../app-s` (a branch stacked on `spec/a`), its `tasks.md` lists `crates/sj-core/src/gain.rs` in two task groups, and change `b` in `../app-b` has `Files: crates/sj-core/src/**`
- **THEN** `sj status --worktrees` prints no `overlap a a:` line, and the line `overlap a b: crates/sj-core/src/gain.rs ~ crates/sj-core/src/**` appears once for each worktree holding `a`, never twice for the same worktree

#### Scenario: LOOP-186 JSON lists the overlaps
- **WHEN** the user runs `sj status --worktrees --json` in the setup of LOOP-183
- **THEN** the object has an `overlaps` array with one entry whose `changes` is `["a", "b"]` and whose `globs` is `["crates/sj-core/src/gain.rs", "crates/sj-core/src/**"]`

#### Scenario: LOOP-184 A change without a Files line is named
- **WHEN** change `d` in `../app-d` has a `tasks.md` with no `Files:` line
- **THEN** `sj status --worktrees` prints `no Files: line in d`

### Requirement: sj verify checks each open change against its approval
For each open change it checks, `sj verify` SHALL compare the change's delta-spec scenarios and
REMOVED requirements with its `approval` file using the gate's classification. When they
differ it SHALL report `spec-changed <change>: <differences>`, the differences as
`modified <ID>`, `added <ID>` and `removed <ID>` joined by `, `, modified, then added, then removed, each in ID order,
then `removed <capability>: <name>` for a REMOVED requirement the approval lacks and
`restored <capability>: <name>` for one the approval holds that the change no longer removes, with the fix line
`        fix: ask the user to approve the new text, then run sj spec approve <change>`.
A change with no `approval` file SHALL be reported as
`unapproved <change> (run sj spec approve <change> once the user agrees)`. An `approval` line
that is neither the header, the `approved` line, `<ID> <16 hex digits>` nor
`removed <capability>: <name>` SHALL be reported as `spec-changed <change>: approval line <n>
unreadable`. In mode `guided` and `strict` `spec-changed` SHALL be a problem; in `advisory` a
warning. `unapproved` SHALL be a problem in `strict`, and nothing SHALL be printed for it in `guided` or
`advisory`. Changes whose
proposal has `Size: small` or `Kind: bug` SHALL be skipped. `sj verify --json` SHALL give each
problem or warning kind `spec-changed` or `unapproved`, the change name and the IDs.

#### Scenario: LOOP-205 A scenario edited after approval fails verify
- **WHEN** mode is `guided`, change `add-oauth-login` was approved with AUTH-005 and AUTH-006,
  AUTH-006's THEN step was then edited from `is 200` to `is 2xx`, and `sj verify` runs
- **THEN** it prints `spec-changed add-oauth-login: modified AUTH-006` followed by
  `        fix: ask the user to approve the new text, then run sj spec approve add-oauth-login`,
  and exits 1
- **AND** `sj verify --json` has a problem of kind `spec-changed` with change
  `add-oauth-login` and ids `["AUTH-006"]`

#### Scenario: LOOP-206 Added and removed scenarios count as changes
- **WHEN** mode is `strict`, the approval of `add-oauth-login` holds AUTH-005 and AUTH-006, and
  the delta spec now has AUTH-006 and AUTH-007 with AUTH-006 unchanged
- **THEN** `sj verify` prints `spec-changed add-oauth-login: added AUTH-007, removed AUTH-005`
  and exits 1

#### Scenario: LOOP-213 Withdrawing an approved removal counts as a change
- **WHEN** change `add-oauth-login` was approved with `removed auth: SMS login`, its REMOVED
  requirement `SMS login` is then deleted from the delta spec, and `sj verify` runs in mode `guided`
- **THEN** it prints `spec-changed add-oauth-login: restored auth: SMS login` and exits 1

#### Scenario: LOOP-207 A change with no approval follows the mode
- **WHEN** change `add-oauth-login` has no `approval` file, every other check passes, and
  `sj verify` runs once in mode `guided` and once in mode `strict`
- **THEN** in `guided` it prints no line containing `unapproved` and prints `verify: ok`, and
  exits 0
- **AND** in `strict` it prints the problem
  `unapproved add-oauth-login (run sj spec approve add-oauth-login once the user agrees)` and
  exits 1

#### Scenario: LOOP-208 Advisory mode only warns about a changed spec
- **WHEN** mode is `advisory` and the change of LOOP-205 runs `sj verify` with every other
  check passing
- **THEN** it prints the `spec-changed add-oauth-login: modified AUTH-006` line as a warning and
  `verify: ok`, and exits 0

#### Scenario: LOOP-209 Small and bug changes skip the approval check
- **WHEN** mode is `strict`, open change `fix-rounding` has `Kind: bug` and open change
  `tweak-help` has `Size: small`, neither has an `approval` file, and `sj verify` runs
- **THEN** it prints no `unapproved` or `spec-changed` line for either change
- **AND** it prints `unapproved add-oauth-login (run sj spec approve add-oauth-login once the user agrees)`
  for a third open change `add-oauth-login` in the same project that has neither marker nor approval

#### Scenario: LOOP-210 A hand-edited approval file is reported
- **WHEN** mode is `guided` and line 4 of the approval of `add-oauth-login` reads
  `AUTH-005 looks fine`
- **THEN** `sj verify` prints `spec-changed add-oauth-login: approval line 4 unreadable` with
  the approve fix line, and exits 1

### Requirement: sj status and sj next show the approval
`sj status` SHALL add one line `  approval: unapproved` or
`  approval: changed (<differences>)` to a change's block when that applies, within its 10
lines, and nothing when the approval matches or the change is skipped. `sj status --json`
SHALL give each change an `approval` field: `approved`, `unapproved`, `changed` or `skipped`. An unreadable approval file SHALL show as `changed`, with
`approval line <n> unreadable` as its difference.
`sj next` SHALL print as its first line, when the active change's specs differ from its approval,
`⚠ specs changed since approval: <differences> (ask the user, then sj spec approve <change>)`.

#### Scenario: LOOP-211 Status shows a changed approval
- **WHEN** the change of LOOP-205 runs `sj status add-oauth-login` and `sj status --json`
- **THEN** the text has the line `  approval: changed (modified AUTH-006)` and at most 10 lines,
  and the JSON change has `"approval": "changed"`

#### Scenario: LOOP-212 Next warns before the task when the specs changed
- **WHEN** the change of LOOP-205 is active and `sj next` runs
- **THEN** its first line is
  `⚠ specs changed since approval: modified AUTH-006 (ask the user, then sj spec approve add-oauth-login)`
  and the task line follows

### Requirement: sj status --worktrees names a requirement two changes edit
`sj status --worktrees` SHALL print `overlap <a> <b>: requirement <capability>: <name>` when two
changes in different worktrees both have that requirement of that capability under MODIFIED or
REMOVED, or as the FROM name under RENAMED. It SHALL compare open changes and the changes archived
on an unmerged branch. Two changes that only add requirements to the same capability SHALL NOT
overlap for that.

#### Scenario: LOOP-214 Two changes edit the same requirement
- **WHEN** capability `auth` has the requirements `Login tokens expire` and `Logout`; change `a` in `../app-a` has both under MODIFIED; `b` in `../app-b` has the first under REMOVED and renames the second FROM `Logout`; `c` in `../app-c` only adds a requirement to `auth`; and no `Files:` globs meet
- **THEN** `sj status --worktrees` prints `overlap a b: requirement auth: Login tokens expire` and `overlap a b: requirement auth: Logout`, and no `overlap` line naming `c`

#### Scenario: LOOP-222 A requirement edited by a change archived on an unmerged branch
- **WHEN** the branch of `a` in `../app-a` archived `a`, whose delta has `Login tokens expire` under MODIFIED, and the open change `b` in `../app-b` has it under MODIFIED too
- **THEN** `sj status --worktrees` prints `overlap a b: requirement auth: Login tokens expire`, and no longer prints it once the base contains that branch

### Requirement: sj status --worktrees names files a branch changed without listing them
For each worktree, `sj status --worktrees` SHALL take the files that differ from its merge-base
with the base, committed, uncommitted and untracked, and leave out everything under the spec root.
The base is the one `sj next` uses by default. The files belong to the one change the worktree
works on: the change whose folder under `changes/` differs too, or whose folder under
`changes/archive/` is new since the merge-base; a change the branch moved from one to the other is
one change. For an open change, the files its own `Files:` globs match, as `sj watch` matches them,
SHALL be left out, since the globs are compared already. Where such a file is matched by a `Files:` glob of another change in another
worktree, or is such a file of that change too, sj SHALL print one line per pair of changes,
`overlap <a> <b>: changed <path>, <path>`, the paths sorted and at most three, then ` +<n> more`.

#### Scenario: LOOP-215 Unlisted changed files count
- **WHEN** `a` in `../app-a` has `Files: src/a.rs` and its worktree committed `README.md`, edited the tracked `docs/a.md`, added the untracked `docs/b.md` and `docs/c.md`, and committed `src/a.rs`; `b` in `../app-b` has `Files: README.md, docs/**`; and `c` in `../app-c` has `Files: site/**` and also committed `README.md`
- **THEN** `sj status --worktrees` prints `overlap a b: changed README.md, docs/a.md, docs/b.md +1 more`, `overlap a c: changed README.md` and `overlap b c: changed README.md`

#### Scenario: LOOP-216 A change archived on an unmerged branch still counts
- **WHEN** the branch of `a` in `../app-a` changed `src/a.rs` and archived `a`, a branch in `../app-x` with no change of its own changed `src/x.rs` and edited a file in the archived folder of `old`, which was there before its merge-base, and `b` in `../app-b` has `Files: src/**`
- **THEN** `sj status --worktrees` prints `overlap a b: changed src/a.rs` and no line naming `old`, and once the base contains the branch of `a` it prints no `overlap` line

### Requirement: sj status --worktrees says which changed files it could not compare
When `sj next` would have no base sj SHALL print `changed files not compared: no base`. A worktree
whose changed files can't be compared SHALL be named in a line `changed files not compared in
<path>: <reason>`: `no merge-base with <base>`, or `it works on <a>, <s>` when it works on more than
one change, as a branch stacked on another does. With no base or no merge-base, changes archived on
that branch SHALL NOT be looked for either. A worktree whose folder is gone SHALL be skipped. The rest of
the output SHALL stay as usual, and the exit code 0.

#### Scenario: LOOP-217 No default base
- **WHEN** `sj status --worktrees` runs in a repository where none of the default bases resolves, with the changes of LOOP-183
- **THEN** it prints `changed files not compared: no base`, still prints the `overlap a b` line of LOOP-183, and exits 0; with `--json`, `not_compared` has one entry with `path` null and `reason` `no base`

#### Scenario: LOOP-224 A worktree that can't be compared is named
- **WHEN** `s` in `../app-s` is stacked on `spec/a`, whose worktree is `../app-a`, each changed its own file under `src/` and lists it in `Files:`, and the branch in `../app-o` shares no history with `main`
- **THEN** `sj status --worktrees` prints `changed files not compared in ../app-s: it works on a, s` and `changed files not compared in ../app-o: no merge-base with main`, no `overlap` line, and exits 0

### Requirement: Shared files do not make an overlap
`[overlap] shared` SHALL be read from the worktree sj runs in, and its globs match paths as `sj
watch` matches `Files:`. A pair of `Files:` globs SHALL be shared, not an `overlap` line, when one
side is a path that a listed glob matches, or is written exactly as a listed glob. A path that
would be in a `changed` line and that a listed glob matches SHALL be shared too, and left out of
that line. sj SHALL print one `shared <a> <b>: <path>, <path>` line per pair of changes, sorted,
each entry once: the side that is a path, or the listed glob when neither is.

#### Scenario: LOOP-218 A shared file is named apart
- **WHEN** `specjutsu.toml` has `[overlap] shared = ["CHANGELOG.md", "docs/*.md"]`, `a` in `../app-a` has `Files: CHANGELOG.md, docs/a.md, src/**`, and `b` in `../app-b` has `Files: CHANGELOG.md, docs/**, src/b.rs`
- **THEN** `sj status --worktrees` prints `overlap a b: src/** ~ src/b.rs` as the only `overlap` line, and `shared a b: CHANGELOG.md, docs/a.md`

#### Scenario: LOOP-225 A shared file leaves the changed line
- **WHEN** `specjutsu.toml` has `[overlap] shared = ["CHANGELOG.md"]`, `a` in `../app-a` changed `CHANGELOG.md` and `src/a.rs` without listing them, and `b` in `../app-b` has `Files: CHANGELOG.md, src/**`
- **THEN** `sj status --worktrees` prints `overlap a b: changed src/a.rs` and `shared a b: CHANGELOG.md`

### Requirement: The worktrees output has one order and the JSON gives each overlap its kind
After the worktree blocks, `sj status --worktrees` SHALL print the `Files:` glob overlaps as today,
then the requirement, changed and shared lines, each kind sorted by change names, then by the rest
of the line, and each of these once however many worktrees hold the change; then the `no Files:`
lines and the `changed files not compared` lines. With `--json`, each `overlaps` entry SHALL have
`changes` and `kind`: `files` with `globs`, `requirement` with `capability` and `requirement`, or `changed` with `paths`, all of them. The
object SHALL also have `shared` (`changes` and `paths`), `no_files` (change names) and
`not_compared` (`path`, null when there is no base, and `reason`).

#### Scenario: LOOP-219 The order of the lines and the JSON
- **WHEN** worktrees of `a`, `b` and `d` have one overlap of each kind between `a` and `b`, the last with four paths, a shared `CHANGELOG.md`, no `Files:` line in `d`, and a stacked `../app-s` as in LOOP-224
- **THEN** the lines come in the order `Files:` globs, requirement, changed, shared, `no Files:`, not compared; and with `--json` the `overlaps` have `kind` `files` (once for each worktree holding `a`), `requirement` (`capability` `auth`, `requirement` `Login tokens expire`) and `changed` (four `paths`), `shared` has `CHANGELOG.md`, `no_files` is `["d"]`, and `not_compared` has `../app-s` with its reason

### Requirement: A planned feature's files can be checked before it has a change
`sj status --worktrees --planned <glob>` (repeatable) SHALL compare the globs, as if they were the
`Files:` of a change in a worktree of its own, with the changes of every worktree, the current one
included. It SHALL print only the lines that name `planned`, always first in its pair, each once;
`no overlap with planned` after them when none is an `overlap` line; then the `no Files:` and the
`changed files not compared` lines. `--planned` without `--worktrees`, or with `--json`, SHALL be a
usage error.

#### Scenario: LOOP-220 A planned feature that overlaps
- **WHEN** `a` in `../app-a` and in `../app-b` has `Files: src/ids.rs` and `../app-a` also changed the unlisted `site/index.html`, and `sj status --worktrees --planned 'src/ids*' --planned site/index.html` runs
- **THEN** it prints `overlap planned a: src/ids* ~ src/ids.rs` once and `overlap planned a: changed site/index.html`, no worktree block and no `no overlap with planned`; the same command without `--worktrees`, or with `--json`, fails as a usage error

#### Scenario: LOOP-221 A planned feature that is clear
- **WHEN** `[overlap] shared` lists `CHANGELOG.md`, `a` in `../app-a` has `Files: src/ids.rs, CHANGELOG.md`, `d` in `../app-d` has no `Files:` line, and `sj status --worktrees --planned site/index.html --planned CHANGELOG.md` runs
- **THEN** it prints `shared planned a: CHANGELOG.md`, `no overlap with planned` and `no Files: line in d`

### Requirement: sj verify warns about a finished change that is not archived
For each open change it checks whose `tasks.md` has at least one task and every task checked,
`sj verify` SHALL print `warn    unarchived <change> (<n>/<n> tasks done)`, followed by the line
`        fix: once the final review approves, run sj spec archive <change>`, before the `verify:`
line. When `specjutsu.toml` sets `spec_root = "openspec"` and `openspec/config.yaml` exists, the fix line and the JSON `hint` SHALL
instead read `once the final review approves, run openspec archive <change> (or sj spec archive <change>)`. It SHALL do so in every mode, whatever `[gate] unarchived` says, and also for a change that was already
finished on the merge base. The warning SHALL NOT be a problem or change the exit code.
`sj verify --json` SHALL list these changes under `unarchived`, each with `kind`, `change`,
`message` and `hint`, and SHALL omit the key when there are none.

#### Scenario: LOOP-226 A finished change is a warning, not a problem
- **WHEN** change `add-login` has 2 of 2 tasks checked, every other check passes, and
  `sj verify add-login` runs once in each of the modes `advisory`, `guided` and `strict`
- **THEN** each run prints `warn    unarchived add-login (2/2 tasks done)`, then
  `        fix: once the final review approves, run sj spec archive add-login`, then `verify: ok`, and
  exits 0

#### Scenario: LOOP-227 Only finished changes among those checked are warned about
- **WHEN** open change `add-login` has 1 of 2 tasks checked, open change `add-search` has 2 of 2
  checked, and `sj verify` and `sj verify add-login` run
- **THEN** `sj verify` prints one line containing `unarchived`, the one for `add-search`, and
  `sj verify add-login` prints none

#### Scenario: LOOP-228 A leftover on the default branch is still warned about
- **WHEN** `main` holds open change `old-search` with 2 of 2 tasks checked, branch `feature` edits
  only `README.md`, and `sj verify` runs there
- **THEN** it prints `warn    unarchived old-search (2/2 tasks done)`

#### Scenario: LOOP-229 The JSON report lists unarchived changes
- **WHEN** `sj verify --json` runs with `add-login` at 2 of 2 tasks and nothing else wrong, and
  again after `sj spec archive add-login`
- **THEN** the first report has `"ok": true` and one `unarchived` entry with kind `unarchived`, change
  `add-login`, message `unarchived add-login (2/2 tasks done)` and hint
  `once the final review approves, run sj spec archive add-login`
- **AND** the second report has no `unarchived` key

#### Scenario: LOOP-230 A gate that fails only on unarchived still records its proof
- **WHEN** AUTH-006's only red run came after `src/auth.rs` changed, its change `add-login` has all
  tasks checked, and `sj gate --base main` exits 1 with
  `fail    unarchived add-login (1/1 tasks done)` as its only failure
- **THEN** `sj verify add-login` then prints no `unproven` line, ends with `verify: ok` and exits 0

#### Scenario: LOOP-267 Verify names openspec archive when the config names an OpenSpec folder
- **WHEN** `specjutsu.toml` holds `spec_root = "openspec"`, `openspec/config.yaml` exists, change `add-login` under
  `openspec/changes/` has 1 of 1 tasks checked, every other check passes, and `sj verify` and
  `sj verify --json` run
- **THEN** `sj verify` prints `warn    unarchived add-login (1/1 tasks done)` followed by
  `        fix: once the final review approves, run openspec archive add-login (or sj spec archive add-login)`
- **AND** the JSON entry under `unarchived` has the `hint`
  `once the final review approves, run openspec archive add-login (or sj spec archive add-login)`
- **AND** with `openspec/config.yaml` deleted, the fix line is
  `        fix: once the final review approves, run sj spec archive add-login`

### Requirement: sj usage refuses a session it can't find
`sj usage` SHALL exit 1, with one error line on stderr per unknown id and nothing on stdout, when a
`--session` id has no transcript, main or subagent, among the repository's transcripts, with and
without `--json` and whatever the other `--session` and `--branch` values match. A session with a
transcript SHALL be known even when none of its calls are counted.

#### Scenario: LOOP-231 An unknown session is an error
- **WHEN** the repository's transcripts hold session `s1` with a call on branch `a` and no session `ghost`, and the user runs `sj usage --session ghost`, `sj usage --session s1 --session ghost` or `sj usage --session ghost --branch a`, each with and without `--json`; or `sj usage --session ghost --session ghoul`
- **THEN** each prints `error   no Claude Code session ghost in this repository's transcripts; check --session` on stderr, prints nothing on stdout and exits 1, and the last also prints that line for `ghoul`

#### Scenario: LOOP-232 A known session with no call since the given time is not an error
- **WHEN** all of session `s1`'s calls are at 2026-12-01T10:00:00Z and the user runs `sj usage --session s1 --since 2026-12-01T11:00:00Z`
- **THEN** it prints `no usage recorded for the selected work` and exits 0, and with `--json` it prints a report with `total.calls` 0 and exits 0

### Requirement: sj verify reports a feat commit without a red commit before it is pushed
`sj verify` SHALL read the subject of each unpushed commit: one reachable from HEAD, but not from the
base or any remote-tracking branch. For each subject that starts with `feat(<IDs>)` it SHALL look, in
HEAD's whole history, for an earlier commit with the subject `test(<IDs>): red` for every ID whose
prefix a scenario of the specs or open changes uses, reading IDs, ranges and order as
`sj gate --since` does. When any ID has none it SHALL report
`no-red-commit <IDs> (<short hash> <subject>)`, those IDs joined by `, `, followed by this fix line:
`        fix: before you push, reword it to name only IDs with an earlier test(<ID>): red commit, or as refactor(<ID>): … for [keep] scenarios alone`.
In mode `guided` and `strict` it SHALL be a problem; in `advisory` a warning. `sj verify --json` SHALL
give it kind `no-red-commit` and the IDs under `ids`, among `problems` or, in `advisory`, under
`history_warnings`, a key it SHALL omit when empty. In a shallow clone an ID with no red commit in
reach SHALL NOT be reported; `sj verify` SHALL print one note naming those IDs instead.

#### Scenario: LOOP-233 An unpushed feat commit that names a scenario with no red commit fails verify
- **WHEN** the unpushed commits are `test(AUTH-005): red` and then `feat(AUTH-005, AUTH-006): green`
  with short hash `1a2b3c4`, AUTH-006 is marked `[keep]`, every other check passes, and `sj verify`
  and `sj verify --json` run in mode `guided` and in mode `advisory`
- **THEN** in `guided` it prints `no-red-commit AUTH-006 (1a2b3c4 feat(AUTH-005, AUTH-006): green)`,
  then `        fix: before you push, reword it to name only IDs with an earlier test(<ID>): red commit, or as refactor(<ID>): … for [keep] scenarios alone`,
  and exits 1, and the JSON problem has kind `no-red-commit` and `ids` `["AUTH-006"]`
- **AND** in `advisory` it prints the same line after `warn    `, the same fix line and `verify: ok`,
  and exits 0, and the JSON has the entry under `history_warnings`
- **AND** once the commit is amended to `feat(AUTH-005): green`, `guided` prints `verify: ok`

#### Scenario: LOOP-234 Only unpushed commits that name a scenario prefix are judged
- **WHEN** no commit has a `test(…): red` subject, `feat(AUTH-005): green` is on `origin/main`,
  `feat(AUTH-006): green` is on `origin/spec/login` only, and HEAD adds the unpushed commits
  `fix(AUTH-005): trim`, `feat(JIRA-123): banner`, `feat(AUTH-007): green` and `feat(AUTH-999): green`
  on top of both, where no scenario has the prefix JIRA and none is AUTH-999
- **THEN** `sj verify` prints exactly two lines containing `no-red-commit`, one naming AUTH-007 only and
  one naming AUTH-999 only

#### Scenario: LOOP-235 A red commit counts wherever it comes earlier in the history
- **WHEN** `test(AUTH-005..006): red` is pushed to `origin/spec/login`, and the unpushed commits on
  top of it are `feat(AUTH-005): green`, `feat(AUTH-006..007): green` and then `test(AUTH-007): red`
- **THEN** `sj verify` prints exactly one line containing `no-red-commit`, and it names AUTH-007 only

#### Scenario: LOOP-236 A shallow clone gets a note instead
- **WHEN** a clone made with `--depth 1` holds none of the `test(…): red` commits of its origin, its
  unpushed commits are `feat(AUTH-005): green`, `test(AUTH-006): red` and `feat(AUTH-006): green`, every
  other check passes, and `sj verify` runs
- **THEN** it prints `note: shallow clone: no red commit in reach for AUTH-005; run git fetch --unshallow to check it`
  on stderr, no line containing `no-red-commit`, and `verify: ok`, and exits 0

### Requirement: Closing a task needs every test file to be readable
When a task names a scenario and a test file the scan matches is there but can't be read, `sj task
done` SHALL stop with exit 2 and an error that names the file, in every mode, and SHALL NOT check the
task's box.

#### Scenario: LOOP-237 Closing a task stops at a test file that can't be read
- **WHEN** a task names a scenario, a test file the scan matches can't be read, and `sj task done` runs in any mode
- **THEN** it exits 2, stderr says `cannot read` and names the file, and the task's box stays unticked

### Requirement: Tasks can name shared scenarios
A task of a local change SHALL be able to name an owned shared scenario, whether it is in the shared
`specs/` or in a shared open change. `sj test`, `sj next`,
`sj task done`, `sj spec check`, `sj spec show`, `sj verify` and the pre-edit hook SHALL treat it as
they treat a local one. A task that names a shared ID of a capability the repo doesn't own SHALL be
reported as unknown.

#### Scenario: LOOP-238 A shared scenario's test runs by ID
- **WHEN** `AUTH-001` is an owned shared scenario with a test, and `sj test AUTH-001` runs
- **THEN** it runs that test and records the result for `AUTH-001`

#### Scenario: LOOP-239 A task for a new shared scenario needs a red run
- **WHEN** in strict mode, one local task names the unchanged and tested shared `AUTH-001`, another the new `AUTH-002` whose test has never run, and `sj task done` runs for each
- **THEN** the first closes without a red run and the second is refused, naming `AUTH-002`

#### Scenario: LOOP-240 Next prints a shared scenario
- **WHEN** the next local task names the shared `AUTH-001`, and `sj next` runs
- **THEN** it prints `AUTH-001` with its WHEN and THEN lines

#### Scenario: LOOP-241 The hook holds source until a shared scenario is red
- **WHEN** the active local task names the new shared `AUTH-002`, which has no red run, and an agent edits a source file
- **THEN** the pre-edit hook blocks the edit and names `AUTH-002`

#### Scenario: LOOP-242 Check and verify accept an owned shared ID
- **WHEN** a local change's tasks name the owned shared `AUTH-001` in `specs/` and `AUTH-002` in a shared open change, and `sj spec check` and `sj verify` run
- **THEN** neither reports either ID as unknown

#### Scenario: LOOP-243 An unowned shared ID is unknown to a task
- **WHEN** a local change's task names `BILL-001`, whose capability the repo doesn't list, and `sj spec check` runs
- **THEN** it reports `unknown BILL-001`

#### Scenario: LOOP-244 Show prints a shared scenario
- **WHEN** `sj spec show AUTH-001` runs for an owned shared scenario
- **THEN** it prints its text and its file under `contract`

#### Scenario: LOOP-245 A finished shared scenario waits for the gate
- **WHEN** two local tasks name the new shared `AUTH-002` and `AUTH-004`, the first is closed, source has changed for the second, and `sj verify` runs
- **THEN** it lists `AUTH-002` as `awaiting-gate` and not as `unproven`

### Requirement: The verify build check gets the cargo suites' env
`sj verify` SHALL build the Cargo tests with the `env` of the `cargo` suites.

#### Scenario: LOOP-246 A test that needs the env at compile time builds
- **WHEN** the `cargo` suite has `env = { GREETING = "hi" }`, an open change's FOO-001 test uses `env!("GREETING")` and has passed after a red run, and `sj verify` runs with `GREETING` unset
- **THEN** it reports no file that fails to compile and prints `verify: ok`

### Requirement: A failing linked test keeps a scenario red
`sj status` and `sj task done` SHALL judge a scenario by its latest result across all its
tests, so one failing test keeps it red and unproven.

#### Scenario: LOOP-247 Status counts a scenario with one failing test as red
- **WHEN** an open change adds AUTH-001, its ledger holds a `failed` record on tree A, and then one run on tree B records a `failed` and a `passed` record for it from two tests, in that order
- **THEN** `sj status` counts AUTH-001 as red, not proven

#### Scenario: LOOP-248 Strict task done refuses a scenario with one failing test
- **WHEN** mode is `strict`, the ledger is as in LOOP-247, and task 1.1 names AUTH-001
- **THEN** `sj task done <change> 1.1` exits 1, names AUTH-001 with `latest failed`, and leaves the box unchecked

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

### Requirement: sj verify reports a scenario whose tests didn't run
When a scenario's run in `sj verify` does not pass and has no failing test, no lost test and no build failure,
because it ran none of a suite's mapped tests, `sj verify` SHALL print the problem line
`not-run <ID>` with the fix `no linked test ran: un-skip it, check the runner's config or
run on a platform that builds it, then run sj test <ID>`, and SHALL NOT count older ledger records as proof of the scenario.

#### Scenario: LOOP-252 A test that stopped being built is not proven by its old runs
- **WHEN** an open change adds FOO-001, its test `foo_001_adds` has a red run and a passing run, the test then gets `#[cfg(any())]`, and `sj verify` runs
- **THEN** it prints a problem line `not-run FOO-001` with its fix line, does not print `verify: ok`, and exits 1

#### Scenario: LOOP-260 A lost test gets no not-run line
- **WHEN** an open change adds FOO-001, its only test `foo_001_aborts` calls `std::process::abort`, and `sj verify` runs
- **THEN** it prints a problem line `lost foo_001_aborts  FOO-001` and no `not-run` line

### Requirement: sj next and session-start take the branch's own change first
When no change is named, `sj next` (also with `--brief` or `--parallel`) and the
session-start line that names the active change SHALL take the first open change, by name, that
belongs to the branch and has an open task, and without one the first open change by name that
has an open task. A change belongs to the branch as the edit hooks decide it, against the
default branch; `--base` does not change which change is taken.

#### Scenario: LOOP-261 Next shows the branch's change
- **WHEN** `main` holds the open change `add-api`, branch `feature` commits the change `fix-token`, both with open tasks, and `sj next`, `sj next --parallel`, `sj next --brief tests` and `sj hook claude session-start` run
- **THEN** the three `sj next` runs are about `fix-token`, and the session-start text has the line `active fix-token: next` followed by its task
- **AND** on a branch from `main` whose one commit touches no change folder, plain `sj next` and session-start name `add-api`

### Requirement: sj verify honours allow_unverifiable as the gate does
`sj verify` SHALL compare each suite's `allow_unverifiable` with the merge base as the gate does:
a setting the gate wouldn't honour from the merge base is a problem
`allow-unverifiable-added <package>:<runner>` unless the change declares a `config` exemption, and
a warning with one.

#### Scenario: LOOP-265 A setting added without an exemption is a verify problem
- **WHEN** the change adds `allow_unverifiable = true` to the skipped Playwright suite of `apps/app` with no exemption, and `sj verify` runs
- **THEN** it prints the problem line `allow-unverifiable-added apps/app:playwright` and exits 1

#### Scenario: LOOP-266 With a config exemption it only warns
- **WHEN** the change of LOOP-265 also has a commit trailer `Specjutsu-Exempt: config — browser tests need staging`
- **THEN** `sj verify` lists `allow-unverifiable-added apps/app:playwright` as a warning, not a problem

### Requirement: sj verify reuses a result only for the scenario it was recorded under
`sj verify` SHALL reuse a recorded result as a scenario's test only when that record carries the scenario's ID, so a sibling suite's run of the same file is not taken for the test's own.

#### Scenario: LOOP-277 A sibling suite's pass isn't reused as a test's own
- **WHEN** two `vitest` suites of package `.` each hold a CHAT-002 test, the first suite's command reports the whole package, the second's writes no report, `sj test` has run, and then `sj verify` runs
- **THEN** `sj verify` runs CHAT-002 again instead of printing `info cached CHAT-002`, and fails with `build-failed CHAT-002`

### Requirement: sj verify checks the changes the branch archived
`sj verify` SHALL check each scenario of a change the branch archived that the gate classifies as
added or modified, as it checks the scenarios of an open change: it runs the scenario's tests and
reports `untested`, a failing test and `unproven`, with the same `fix:` lines. A change is archived
by the branch when its folder under `changes/archive/` is not on the merge base. Its scenarios are
the scenarios in `specs/` at head that have the ID of a scenario of its delta, or the name and
steps of one, ignoring the ID and a `[keep]` marker, so one that got its ID only after the archive
is checked too. A scenario of such a change that the gate classifies otherwise SHALL NOT be
checked. A scenario of such a change SHALL count as kept when the gate counts it as kept
(GATE-079), though `sj spec archive` removes the `[keep]` marker from `specs/`: it then needs a
passing run and no red run.

`sj verify <change>` SHALL accept the name of a change the branch archived and check only that
change's scenarios. A name that is neither an open change nor a change the branch archived SHALL
stay the error `no open change`, with exit 2.

#### Scenario: LOOP-278 Verify reports an untested scenario of a change the branch archived
- **WHEN** `main` holds the open change `add-math`, which adds MATH-001 with an unchecked task
  naming it and no test; the branch checks the task and archives `add-math`
- **THEN** `sj verify` prints `untested MATH-001` and exits 1

#### Scenario: LOOP-279 Verify asks for the red run of an archived change's scenario
- **WHEN** `main` holds the open change `add-math`, which adds MATH-001; the branch adds the code
  and then a test of MATH-001, so the ledger has only passing runs, checks a task naming MATH-001
  and archives `add-math` with `--force`
- **THEN** `sj verify` prints `unproven MATH-001 (no red run recorded)`, then
  `        fix: run sj gate --base main to prove it on the base code, or mark it [keep] if its behaviour is unchanged`,
  and exits 1

#### Scenario: LOOP-280 Verify passes after archiving a change finished on the merge base
- **WHEN** in guided mode `main` holds the open change `add-math`, which adds MATH-001 with its
  only task checked and no test; the branch archives `add-math` with `--force`
- **THEN** `sj verify` prints `verify: ok` and exits 0

#### Scenario: LOOP-281 Verify accepts the name of a change the branch archived
- **WHEN** the branch of LOOP-278 runs `sj verify add-math`
- **THEN** it prints `untested MATH-001` and exits 1

#### Scenario: LOOP-282 A change archived on the merge base is not a change to verify
- **WHEN** `main` archived `add-math`, and a branch runs `sj verify add-math`
- **THEN** it exits 2 with an error containing ``no open change `add-math` ``

#### Scenario: LOOP-283 A kept scenario of an archived change needs no red run
- **WHEN** `main` holds the open change `add-math`, which adds `MATH-001 [keep]` with an unchecked
  task naming it; the branch adds a test of MATH-001 that passes on `main`, so the ledger has only
  passing runs, checks the task and archives `add-math`
- **THEN** `sj verify` prints `verify: ok` and exits 0

#### Scenario: LOOP-284 Verify checks a change the branch created and archived
- **WHEN** `main` has no open change; the branch creates the change `add-math`, which adds
  MATH-001 with a checked task naming it and no test, and archives it with `--force`
- **THEN** `sj verify` prints `untested MATH-001` and exits 1

#### Scenario: LOOP-285 Verify checks a scenario given its ID after the archive
- **WHEN** `main` holds the open change `add-math`, which adds the scenario `Adds two numbers`
  with no ID and no test; the branch checks its task, archives `add-math` with `--force`, then
  runs `sj ids --write`, which writes MATH-001 to `specs/` only
- **THEN** `sj verify` prints `untested MATH-001` and exits 1
