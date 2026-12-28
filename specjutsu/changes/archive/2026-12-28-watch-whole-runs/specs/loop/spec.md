## MODIFIED Requirements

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

### Requirement: sj watch warns when a scenario stays red
When each of the last `stuck_after` test runs that recorded a scenario (default 5) left its latest result other than `passed`, `sj watch` SHALL print `⚠ stuck <ID> red <n> runs in a row` once, after that run's test line that names it. It SHALL print it again for that scenario only after a run that leaves it `passed`, followed by another `stuck_after` such runs. A scenario already stuck when watch starts SHALL NOT be reported until then.

#### Scenario: LOOP-053 [keep] Five red runs in a row print stuck once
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
