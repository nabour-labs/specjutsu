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
keeps it. A suite without `tests`
has its runner's default globs, which match only another suite's default globs, not ones written
out in `tests`. A Playwright one takes them from the `testDir` of its own side's
`playwright.config`, following a symbolic link: head's from the checkout, the merge base's from
the merge base, both when globs are compared and when files are placed.
These conditions hold or fail for the pair as a whole: when one fails, no suite of the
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

#### Scenario: GATE-299 A new testDir is a new test glob
- **WHEN** the merge base's accepting `playwright` suite of `apps/app` has no `tests` and `apps/app/playwright.config.ts` has `testDir: "./e2e"`, and the change sets `testDir: "./smoke"` and adds CHAT-002 with its only test in `apps/app/smoke/chat.spec.ts`, with no exemption
- **THEN** the gate fails with `allow-unverifiable-added apps/app:playwright`, and CHAT-002's `unverifiable` line is a failure
- **AND** it fails with the same `allow-unverifiable-added` line when the change only sets `testDir: "./smoke"`

#### Scenario: GATE-300 The merge base places files by its own testDir
- **WHEN** the merge base's accepting `playwright` suite of `apps/app` has `tests = ["apps/app/**/*.spec.ts"]`, a second `playwright` suite there has no `tests` and no `allow_unverifiable`, `testDir` is `./smoke` and `apps/app/smoke/chat.spec.ts` exists, and the change removes the second suite and sets `testDir: "./e2e"`, with no exemption
- **THEN** the gate fails with `allow-unverifiable-added apps/app:playwright`

#### Scenario: GATE-301 [keep] An unchanged testDir keeps the setting
- **WHEN** the merge base's accepting `playwright` suite of `apps/app` has no `tests` and `testDir: "./smoke"`, and the change adds a `timeout` to `playwright.config.ts` and adds CHAT-002 with its only test in `apps/app/smoke/chat.spec.ts`, with no exemption
- **THEN** the gate passes with no `allow-unverifiable-added` line, and CHAT-002's `unverifiable` line is a warning

#### Scenario: GATE-302 [keep] Writing out the default glob is new
- **WHEN** the merge base's accepting `playwright` suite of `apps/app` has no `tests` and no `testDir`, and the change gives it `tests = ["apps/app/e2e/**/*.spec.ts"]`, with no exemption
- **THEN** the gate fails with `allow-unverifiable-added apps/app:playwright`

#### Scenario: GATE-303 A linked playwright.config is followed at the merge base
- **WHEN** the merge base's accepting `playwright` suite of `apps/app` has no `tests`, `apps/app/playwright.config.ts` is a symbolic link to `../../playwright.shared.ts` with `testDir: "./smoke"`, and the change replaces the link with a file that has `testDir: "./e2e"`, with no exemption
- **THEN** the gate fails with `allow-unverifiable-added apps/app:playwright`
- **AND** a change that leaves the link and its target alone and adds CHAT-002 with its only test in `apps/app/smoke/chat.spec.ts` passes with no `allow-unverifiable-added` line
