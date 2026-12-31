## ADDED Requirements

### Requirement: A test follows the suite whose globs matched it
Where a package has several suites of one runner, a test file SHALL belong to the suite whose matching `tests` glob has the longest fixed prefix, and on a tie to the one listed first. The gate SHALL give each test that suite's `red_on_base` and `reason`, on head, on base and in the test-drift replay. A non-Cargo suite's tests SHALL also run with that suite's `command` and `env` (a command that reports the whole package may also run a sibling suite's tests), after its `setup` in a base worktree, where a `setup` still runs once per folder and command. Cargo suites SHALL still run as one workspace with one environment.

#### Scenario: GATE-288 skip on a second suite is honoured
- **WHEN** package `apps/app` has a `playwright` suite for `apps/app/e2e/**` and a second one for `apps/app/smoke/**` with `red_on_base = "skip"` and `reason = "needs staging"`, the change adds a passing test to each, and `sj gate` runs
- **THEN** the `smoke` test is `unverifiable (needs staging)`, and the `e2e` test is run on base

#### Scenario: GATE-289 skip on a first suite doesn't cover the second's tests
- **WHEN** the suites of GATE-288 have the `skip` on the `e2e` suite instead
- **THEN** only the `e2e` test is `unverifiable`, and the `smoke` test is run on base

#### Scenario: GATE-290 assert on a second suite is honoured
- **WHEN** only the second suite has `red_on_base = "assert"`, and its new test fails to load on base
- **THEN** the gate fails with `compile-red <ID> <test name> (suite requires an assertion failure on base)` for that test

#### Scenario: GATE-291 Each test runs with its own suite's command, env and setup
- **WHEN** two `playwright` suites of one package set different `command`, `env` and `setup` values, the change adds a test to the second only, and `sj gate` runs
- **THEN** its head and base runs use the second suite's `command` and `env`, and the base worktree runs the second suite's `setup`

#### Scenario: GATE-292 The more specific glob wins
- **WHEN** the first suite's `tests` is `apps/app/**/*.spec.ts`, the second's is `apps/app/smoke/**` with `red_on_base = "skip"`, and the change adds a test under `apps/app/smoke/`
- **THEN** that test is `unverifiable` with the second suite's reason

#### Scenario: GATE-293 Two cargo suites each keep their policy
- **WHEN** a package has two `cargo` suites with different `tests` globs, only the second is `skip`, and the change adds a test under each
- **THEN** only the second suite's test is `unverifiable`

#### Scenario: GATE-294 A skipped second suite's test is not replayed
- **WHEN** a test in a skipped second suite is edited after its `test(ID)` commit, and `sj gate` runs
- **THEN** the test-drift replay does not run that test

#### Scenario: GATE-297 A replayed test runs with its own suite's command
- **WHEN** a test in a second suite that isn't skipped, with its own `command`, is edited after its `test(ID)` commit, and `sj gate` runs
- **THEN** the test-drift replay runs it with the second suite's `command`

## MODIFIED Requirements

### Requirement: A skipped suite can accept its unverifiable tests
When a suite has `allow_unverifiable = true`, the gate SHALL list the `unverifiable` line of each
of its target tests as a warning instead of a failure, without `--allow-unverifiable`. Head runs
are never skipped, and tests of other suites are unaffected: a scenario's test name found in more
than one skipped suite is a warning only when every one of them accepts.

Each suite sets the policy of its own tests, on base and on head. The gate
SHALL honour the setting from the head config only when the merge base's `specjutsu.toml` has it
for a suite of the same package path and runner, head adds no test glob to that package's suites
of that runner, every test glob of an accepting suite of the pair at head is a test glob of an
accepting one at the merge base, and every test file that head places in an accepting suite of the pair is placed in
an accepting one by the merge base's `specjutsu.toml` too; removing a glob that moves no such file
keeps it. These conditions hold or fail for the pair as a whole: when one fails, no suite of the
pair is honoured. A merge base with no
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

#### Scenario: GATE-295 A second suite can accept
- **WHEN** the merge base has two skipped `playwright` suites in `apps/app` and only the second has `allow_unverifiable = true`, and the change adds a passing test to each
- **THEN** the second suite's `unverifiable` line is a warning, and the first suite's is a failure

#### Scenario: GATE-296 Moving test files into an accepting suite is new
- **WHEN** the merge base's accepting `playwright` suite has `tests = ["apps/app/**/*.spec.ts"]` and a second suite without the setting has `tests = ["apps/app/smoke/**"]`, and the change removes the second suite and has a test under `apps/app/smoke/`, with no exemption
- **THEN** the gate fails with `allow-unverifiable-added apps/app:playwright`

#### Scenario: GATE-298 Turning the setting on for another suite is new
- **WHEN** the merge base has two skipped `playwright` suites in `apps/app`, only the first with `allow_unverifiable = true` and no test file under the second's globs, and the change turns it on for the second too and adds a passing test to the first, with no exemption
- **THEN** the gate fails with `allow-unverifiable-added apps/app:playwright`, and the first suite's `unverifiable` line is a failure
