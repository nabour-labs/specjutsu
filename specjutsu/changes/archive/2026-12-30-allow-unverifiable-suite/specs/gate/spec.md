## ADDED Requirements

### Requirement: A skipped suite can accept its unverifiable tests
When a suite has `allow_unverifiable = true`, the gate SHALL list the `unverifiable` line of each
of its target tests as a warning instead of a failure, without `--allow-unverifiable`. Head runs
are never skipped, and tests of other suites are unaffected: a scenario's test name found in more
than one skipped suite is a warning only when every one of them accepts.

The first suite of a package and runner sets that pair's policy, on base and on head. The gate
SHALL honour the setting from the head config only when the merge base's `specjutsu.toml` has it
for the same package path and runner, and head adds no test glob to that package's suites of that
runner; removing a glob keeps it. A merge base with no
`specjutsu.toml`, or one `sj` can't parse, honours nothing. A setting that isn't honoured this
way SHALL fail the gate with `allow-unverifiable-added <package>:<runner>`, and its tests'
`unverifiable` lines stay failures unless the gate runs with `--allow-unverifiable`, which never
excuses the `allow-unverifiable-added` line. With a `config` exemption the setting is honoured and
that line is a warning.

#### Scenario: GATE-256 An accepting suite's tests are warnings
- **WHEN** the merge base's Playwright suite has `red_on_base = "skip"`, `reason = "needs staging API"` and `allow_unverifiable = true`, the change adds CHAT-002 with its only test in that suite, and the test passes at head
- **THEN** `sj gate` passes without `--allow-unverifiable` and prints `warn    unverifiable CHAT-002 sends a message (needs staging API)`

#### Scenario: GATE-257 An accepted test still has to pass at head
- **WHEN** the suite of GATE-256 accepts, and CHAT-002's test fails at head
- **THEN** the gate fails with a `failing` line naming that test, and CHAT-002's `unverifiable` line is a warning, not a failure

#### Scenario: GATE-258 Accepting is per suite
- **WHEN** the merge base has the skipped Playwright suite of `apps/app` with `allow_unverifiable = true` and a skipped Vitest suite of `apps/api` with `reason = "needs staging database"` and without it, and the change adds CHAT-002 tested in the first and AUTH-004, test `refreshes`, in the second
- **THEN** the gate fails with `unverifiable AUTH-004 refreshes (needs staging database)`, and CHAT-002's `unverifiable` line is a warning
- **AND** when the second suite also has a CHAT-002 test named `sends a message`, that name's line is a failure

#### Scenario: GATE-259 A change can't turn the setting on for itself
- **WHEN** the merge base's Playwright suite is skipped without `allow_unverifiable`, and the change adds `allow_unverifiable = true` to it and adds CHAT-002 tested there, with no exemption
- **THEN** the gate fails with `allow-unverifiable-added apps/app:playwright` and `unverifiable CHAT-002 sends a message (needs staging API)`
- **AND** with `--allow-unverifiable` it still fails with `allow-unverifiable-added apps/app:playwright`, and CHAT-002's line is a warning

#### Scenario: GATE-260 A config exemption honours a new setting
- **WHEN** the change of GATE-259 also has a commit trailer `Specjutsu-Exempt: config — browser tests need staging`
- **THEN** the gate passes and lists `allow-unverifiable-added apps/app:playwright` and CHAT-002's `unverifiable` line as warnings

#### Scenario: GATE-261 Adding a test glob to an accepting suite is new
- **WHEN** the merge base accepts for the Playwright suite's `tests = ["apps/app/e2e/**"]`, and the change adds `apps/app/smoke/**` to them, with no exemption
- **THEN** the gate fails with `allow-unverifiable-added apps/app:playwright`

#### Scenario: GATE-262 A second suite of the same runner is new too
- **WHEN** the merge base accepts for the Playwright suite of `apps/app`, and the change adds a second `playwright` suite there with `tests = ["apps/app/smoke/**"]` and no `red_on_base`, with no exemption
- **THEN** the gate fails with `allow-unverifiable-added apps/app:playwright`

#### Scenario: GATE-263 Removing a test glob keeps the setting
- **WHEN** the merge base accepts for `tests = ["apps/app/e2e/**", "apps/app/smoke/**"]`, and the change removes `apps/app/smoke/**` and adds CHAT-002 tested under `e2e`
- **THEN** the gate passes, with no `allow-unverifiable-added` line

#### Scenario: GATE-264 A base config sj can't read honours nothing
- **WHEN** the merge base's `specjutsu.toml` has `red_on_base = "sometimes"`, and the change fixes it and sets `allow_unverifiable = true` on the Playwright suite
- **THEN** the gate fails with `allow-unverifiable-added apps/app:playwright`, not with a configuration error
- **AND** it does the same when the merge base has no `specjutsu.toml`

## MODIFIED Requirements

### Requirement: Each suite declares its red-on-base policy
A suite SHALL accept `red_on_base = "run"` (default), `red_on_base = "assert"`, or `red_on_base = "skip"` with a `reason`. In an `assert` suite, only an assertion failure on base SHALL count as red, and a target test that fails to compile or load on base SHALL fail the gate with `compile-red <ID> <test name> (suite requires an assertion failure on base)`. Target tests in a skipped suite SHALL be reported `unverifiable (<reason>)` and fail the gate unless it runs with `--allow-unverifiable` or the suite's `allow_unverifiable` is honoured. Head runs are never skipped.

#### Scenario: GATE-034 An e2e suite that skips red-on-base is unverifiable
- **WHEN** the Playwright suite declares `red_on_base = "skip"`, `reason = "needs staging API"`, and CHAT-002's only test is in it
- **THEN** the gate fails with `unverifiable CHAT-002 sends a message (needs staging API)`
- **AND** with `--allow-unverifiable` it passes with that line as a warning, provided the test passes at head

#### Scenario: GATE-061 An assert suite rejects a compile red
- **WHEN** the vitest suite of `apps/api` declares `red_on_base = "assert"`, AUTH-004's test fails to load on base, and passes at head
- **THEN** the gate fails with reason `compile-red AUTH-004 <test name> (suite requires an assertion failure on base)`
