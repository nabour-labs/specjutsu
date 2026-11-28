## ADDED Requirements

### Requirement: sj watch prints a live feed of the agent's work
`sj watch [<change>]` SHALL poll every `--interval` seconds (default 2, a positive whole number) and print one line, starting with the local time as `HH:MM:SS`, for each ledger record added since the last poll, each task checked since the last poll, and each file whose content changed since the last poll. A test line SHALL name the scenario IDs, the result, and the previous result when it differs. A task line SHALL name the task number and the checked and total task counts. Files already changed when watch starts SHALL be printed only when they change again. With no change named and more than one open change, it SHALL exit 2 and list the open changes. It SHALL run no tests, write no ledger or gain records, and exit 0 when interrupted.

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
When the last `stuck_after` ledger records for a scenario (default 5) all have a result other than `passed`, `sj watch` SHALL print `⚠ stuck <ID> red <n> runs in a row` once. It SHALL print it again for that scenario only after a `passed` record followed by another `stuck_after` failing records.

#### Scenario: LOOP-053 Five red runs in a row print stuck once
- **WHEN** `sj watch` is running and AUTH-005 gets 5 `failed` records in a row, then a 6th `failed` record
- **THEN** watch prints `⚠ stuck AUTH-005 red 5 runs in a row` once, after the 5th record

### Requirement: sj next shows the task group's files
When the group of the next task has a `Files:` line, `sj next` SHALL print it as `files: <globs>` after the task line.

#### Scenario: LOOP-054 Next prints the group's Files line
- **WHEN** the first unchecked task is in `## 2. Tokens` with `Files: src/auth/**, tests/auth/**`
- **THEN** `sj next` prints `files: src/auth/**, tests/auth/**` after the task line
