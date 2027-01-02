# gate Specification

## Purpose
Block a change unless every scenario it adds or modifies has a test that fails on the base code and passes at head, and every other behaviour change carries a scenario or an explicit, reasoned exemption.

## Requirements

### Requirement: Scenarios are classified against the base
The system SHALL compare the scenarios at head with those at the base ref by ID:
an ID absent on base is **added**; an ID present on both whose heading or step
lines differ (ignoring whitespace) is **modified**; an ID present only on base is
**removed**; otherwise **unchanged**.

#### Scenario: GATE-001 Classify added, modified, removed and unchanged scenarios
- **WHEN** base has AUTH-001, AUTH-002 and AUTH-003, and head has AUTH-001 unchanged, AUTH-002 with a reworded THEN line, no AUTH-003, and a new AUTH-004
- **THEN** the gate classifies AUTH-004 as added, AUTH-002 as modified, AUTH-003 as removed and AUTH-001 as unchanged

#### Scenario: GATE-002 Moving a scenario between spec files is not a change
- **WHEN** AUTH-001 moves from a change's delta spec into `specs/` with identical text
- **THEN** it is classified as unchanged

### Requirement: Implementing an existing scenario puts it in scope
A scenario that is unchanged in text but had no linked test on base and has one at head SHALL be
classified as **implemented** and treated like an added scenario by every gate rule, so a change
that implements a spec merged earlier must prove it. The one exception is a test that passes on
base, which is `green:linked` rather than `green-on-base`. When an implemented scenario has
several tests and at least one fails on base, that failure proves the scenario, and its tests that
pass on base are accepted. A scenario that is unfinished on the merge base (GATE-246) and that the
branch takes on is classified added or modified instead, so a test of it that passes on base is
`green-on-base`.

#### Scenario: GATE-023 Implementing a previously untested scenario is gated
- **WHEN** base already has scenario MATH-001 with no test, and the change adds a test for MATH-001 and edits `src/lib.rs`
- **THEN** MATH-001 is classified as implemented, the change is not reported as an unspecified change, and MATH-001 must pass red-on-base

### Requirement: Every added or modified scenario has a mapped test
The gate SHALL fail when an added or modified scenario has no linked test at head.

#### Scenario: GATE-003 Added scenario without a test fails the gate
- **WHEN** the change adds AUTH-004 and no test references AUTH-004
- **THEN** the gate fails with reason `untested AUTH-004`

#### Scenario: GATE-004 Unchanged scenarios without tests do not fail the gate
- **WHEN** AUTH-001 is unchanged, has no test, and is listed by `sj trace` as a gap
- **THEN** the gate does not fail because of AUTH-001 and lists it under warnings

### Requirement: Mapped tests pass at head
The gate SHALL run every test linked to an added or modified scenario at head and
SHALL fail when any of them fails or does not run.

#### Scenario: GATE-005 A failing mapped test fails the gate
- **WHEN** the test for AUTH-004 fails at head
- **THEN** the gate fails with reason `failing AUTH-004 <test name>`

#### Scenario: GATE-006 A mapped test that does not run fails the gate
- **WHEN** a test referencing AUTH-004 is found in source but the runner does not report it (e.g. ignored or not compiled)
- **THEN** the gate fails with reason `not-run AUTH-004 <test name>`

### Requirement: New tests fail on the base code (red-on-base)
For each added or modified scenario, the gate SHALL check out the base commit,
overlay only the change's added and modified test files, and run that
scenario's tests. Each test MUST fail there, except as below. A test that does not compile or is
not found on base counts as failed and is recorded as `red:compile`; an
assertion failure is recorded as `red:assert`.

A test is **untouched** when base has a test linked to the same scenario with the same text,
including the attributes and decorators directly above it, and ignoring whitespace, comments
above it and the test's own name. For a **modified** scenario, the gate SHALL
accept an untouched test that passes on base when at least one other test of the scenario, not
untouched, is red there. It SHALL list each accepted test as
`info    green-on-base <ID> <test> (untouched; <ID> is proven by <red test>)`.

#### Scenario: GATE-007 A new test that already passes on base fails the gate
- **WHEN** the test for AUTH-004 passes when run against the base code
- **THEN** the gate fails with reason `green-on-base AUTH-004 <test name>`

#### Scenario: GATE-008 Assertion failure on base is accepted as red
- **WHEN** the test for AUTH-004 compiles on base and fails an assertion, then passes on head
- **THEN** that scenario passes red-on-base, recorded as `red:assert`

#### Scenario: GATE-009 Compile failure on base is accepted as red, recorded distinctly
- **WHEN** the test for AUTH-004 calls a function that does not exist on base, so it fails to compile there
- **THEN** that scenario passes red-on-base, recorded as `red:compile`

#### Scenario: GATE-010 Only the change's test files are overlaid on base
- **WHEN** the change edits `src/auth.rs` and adds `tests/auth.rs`
- **THEN** the base run uses base's `src/auth.rs` and the head's `tests/auth.rs`, and the working tree of the head checkout is left untouched

#### Scenario: GATE-011 Tests inline in implementation files are reported as unverifiable
- **WHEN** the only test for AUTH-004 lives in a `#[cfg(test)]` module inside `src/auth.rs`
- **THEN** red-on-base for AUTH-004 is reported as `unverifiable` with a hint to move the test to `tests/`, and the gate fails unless run with `--allow-unverifiable`

#### Scenario: GATE-081 An untouched green test of a modified scenario is accepted beside a red one
- **WHEN** the change rewords modified scenario AUTH-005, adds the test `auth_005_rejects_expired`, which fails its assertion on base and passes at head, and leaves the existing test `auth_005_refreshes` unedited, which passes on base and at head
- **THEN** the gate passes AUTH-005 with evidence `red:assert` and prints `info    green-on-base AUTH-005 auth_005_refreshes (untouched; AUTH-005 is proven by auth_005_rejects_expired)`

#### Scenario: GATE-082 A renamed test with the same body is untouched
- **WHEN** the change of GATE-081 also renames `auth_005_refreshes` to `auth_005_refreshes_valid_tokens` without changing its body
- **THEN** the gate passes AUTH-005 with evidence `red:assert`

#### Scenario: GATE-083 [keep] An edited test that passes on base still fails the gate
- **WHEN** the change of GATE-081 also adds an assertion to `auth_005_refreshes`, and that test still passes on base
- **THEN** the gate fails with reason `green-on-base AUTH-005 auth_005_refreshes`

#### Scenario: GATE-084 [keep] A modified scenario whose tests all pass on base still fails the gate
- **WHEN** the change rewords AUTH-005 without `[keep]` and its two untouched tests pass on base and at head
- **THEN** the gate fails with one `green-on-base AUTH-005` reason per test

#### Scenario: GATE-085 [keep] An untouched test that is red on base does not excuse another
- **WHEN** the change rewords AUTH-005 and leaves both its tests unedited, and on base one passes and the other fails to compile because the change added another test to its file
- **THEN** the gate fails with reason `green-on-base AUTH-005` naming the test that passes

#### Scenario: GATE-086 [keep] An added scenario still needs every test red
- **WHEN** the change adds AUTH-006 with one test that fails on base and one that passes on base
- **THEN** the gate fails with reason `green-on-base AUTH-006` naming the test that passes

#### Scenario: GATE-087 [keep] A test newly linked to a modified scenario is not untouched
- **WHEN** the change rewords AUTH-005, adds a test for it that is red on base, and links the existing test `refreshes_tokens`, which base links to AUTH-001 only, to AUTH-005, where it passes on base
- **THEN** the gate fails with reason `green-on-base AUTH-005 refreshes_tokens`

#### Scenario: GATE-088 [keep] Changed parameters above a test are an edit
- **WHEN** the change of GATE-081 also changes the `@pytest.mark.parametrize` values above the pytest test `test_auth_005_refreshes`, whose body stays the same and which still passes on base
- **THEN** the gate fails with reason `green-on-base AUTH-005 test_auth_005_refreshes`

### Requirement: Tests mapped to missing scenarios fail the gate
The gate SHALL fail when a test references a scenario ID that no scenario at head defines.

#### Scenario: GATE-012 Test referencing a removed scenario fails the gate
- **WHEN** AUTH-003 is removed and a test still references AUTH-003
- **THEN** the gate fails with reason `orphan AUTH-003 <test name>`

### Requirement: Behaviour changes need a scenario or an exemption
The gate SHALL fail when the change modifies implementation files but adds or modifies no scenario and declares no exemption. Every changed file is an implementation file unless it is a test file, a file under the spec root, documentation or media (`*.md`, `*.txt`, `*.rst`, images), repository metadata (`.github/**`, `.gitignore`, `.gitattributes`, `LICENSE*`), or a package manifest or lockfile. With a `[shared]` table, the shared submodule's commit and `.gitmodules` aren't implementation files either. Changes touching only those SHALL pass without an exemption.

#### Scenario: GATE-013 Unspecified implementation change fails the gate
- **WHEN** the change edits `src/auth.rs` and adds or modifies no scenario and declares no exemption
- **THEN** the gate fails with reason `unspecified change` listing the changed source files

#### Scenario: GATE-014 Documentation-only change passes without an exemption
- **WHEN** the change edits only `README.md` and `docs/guide.md`
- **THEN** the gate passes

#### Scenario: GATE-027 A file type the gate does not recognise counts as implementation
- **WHEN** the change edits `web/app.ts` and `scripts/build.sh`, adds or modifies no scenario and declares no exemption
- **THEN** the gate fails with reason `unspecified change` listing `scripts/build.sh` and `web/app.ts`

#### Scenario: GATE-028 Manifest, lockfile and CI changes pass without an exemption
- **WHEN** the change edits only `Cargo.toml`, `Cargo.lock` and `.github/workflows/ci.yml`
- **THEN** the gate passes

### Requirement: Exemptions are explicit, reasoned and reported
A change SHALL declare an exemption with a line `Exempt: <kind> — <reason>` in
its change folder's `proposal.md`, or for changes without a change folder, a
commit trailer `Specjutsu-Exempt: <kind> — <reason>` on any commit in the range.
Kinds are `refactor`, `docs`, `config`, `chore` and `spike`. Every exemption
SHALL appear in the gate summary with its reason.

#### Scenario: GATE-015 Refactor exemption skips red-on-base but requires green
- **WHEN** a change declares `Exempt: refactor — extract token parser` and edits `src/auth.rs`
- **THEN** the gate skips red-on-base and the unspecified-change rule, runs the full test suite at head, and fails if any test fails

#### Scenario: GATE-016 An exemption without a reason is rejected
- **WHEN** a change declares `Exempt: chore` with no reason
- **THEN** the gate fails with reason `exemption needs a reason`

#### Scenario: GATE-017 Spike exemptions are blocked from main
- **WHEN** a change declares `Exempt: spike — try new parser` and the base ref is `main`
- **THEN** the gate fails with reason `spike cannot merge to main`
- **AND** with base ref `spike/parser` the gate passes the exemption

### Requirement: Gate output is compact, machine-readable and has stable exit codes
The gate SHALL print one summary line, then one line per failure, warning and
exemption. With `--json` it SHALL print the same data as JSON. It SHALL exit 0
when it passes, 1 when it fails and 2 on a usage or environment error.

#### Scenario: GATE-018 Passing gate prints one line and exits 0
- **WHEN** every added scenario is tested, red on base and green on head
- **THEN** the gate prints `gate: pass — 2 scenarios proven (1 red:assert, 1 red:compile)` and exits 0

#### Scenario: GATE-019 Failing gate lists reasons and exits 1
- **WHEN** one scenario is untested and one is green-on-base
- **THEN** the gate prints a summary line with `fail`, one line per reason, and exits 1, and `--json` prints the same reasons as JSON

#### Scenario: GATE-020 Missing base ref is an environment error
- **WHEN** `--base origin/main` does not resolve in the repository
- **THEN** the gate prints an error naming the ref and suggesting `fetch-depth: 0`, and exits 2

### Requirement: Red-before-green history can be checked retroactively
`sj gate --since <commit>` SHALL check, for every scenario ID named in a
`feat(<ID>)` commit subject after `<commit>`, that an earlier commit in the range
has subject `test(<ID>): red`. IDs may be listed as a range (`TRACE-001..006`) or
comma-separated.

#### Scenario: GATE-021 History with red before green passes
- **WHEN** the range has `test(TRACE-001..006): red` followed by `feat(TRACE-001..006): green`
- **THEN** the history check passes for TRACE-001 through TRACE-006

#### Scenario: GATE-022 Green without an earlier red fails
- **WHEN** the range has `feat(GATE-003): green` and no earlier `test(GATE-003): red`
- **THEN** the history check fails with reason `no red commit GATE-003`

### Requirement: Scenarios without an ID cannot enter a change
The gate SHALL fail for each scenario without an ID whose heading and step lines (whitespace ignored) match no scenario on base. Scenarios without an ID that match one on base SHALL NOT fail the gate; the gate SHALL report them as one warning with their count.

#### Scenario: GATE-024 A new scenario without an ID fails the gate
- **WHEN** the change adds `#### Scenario: Logout clears session` with no ID
- **THEN** the gate fails with reason `unidentified Logout clears session (<file>:<line>)`

#### Scenario: GATE-025 Existing scenarios without IDs only warn, once
- **WHEN** base and head both hold the same 3 scenarios without IDs, and the change adds a scenario with an ID that is tested, red on base and green on head
- **THEN** the gate passes and prints one warning `3 scenarios without IDs`
- **AND** a scenario without an ID whose THEN line the change rewords fails as `unidentified`

### Requirement: The gate refuses a repository it cannot test
`sj gate --base` SHALL exit 2 with an error naming the supported runners when no test suite is configured: `specjutsu.toml` lists no suite, or there is no `specjutsu.toml` and no root `Cargo.toml`. The error SHALL suggest `sj adopt`. `sj gate --since` runs no tests and is not affected.

#### Scenario: GATE-026 A repository with no supported runner is an environment error
- **WHEN** `sj gate --base main` runs in a git repository with `package.json`, no `Cargo.toml` and no `specjutsu.toml`
- **THEN** it prints an error saying no test suite is configured, naming the supported runners `cargo, jest, junit, playwright, pytest, vitest` and suggesting `sj adopt`, and exits 2

### Requirement: Exempted source changes still pass the full suite
When a change declares any exemption and modifies implementation files, the gate SHALL run the full test suite at head and SHALL fail for every failing test.

#### Scenario: GATE-029 A chore exemption does not let a failing test through
- **WHEN** a change declares `Exempt: chore — bump token lifetime`, edits `src/auth.rs`, and a test fails at head
- **THEN** the gate fails with reason `failing <test path>`

### Requirement: Red-on-base overlays each suite's test and support files
For non-Cargo suites, the gate SHALL overlay on the base worktree every changed file that matches a suite's `tests` or `support` globs. It SHALL run the suite's `setup` command in the base worktree before the first base run of that suite, and run only the target tests there. A setup failure SHALL be an environment error (exit 2), not red.

#### Scenario: GATE-030 A co-located test is overlaid without its source file
- **WHEN** the change adds `apps/api/src/auth.test.ts` for AUTH-004 and edits `apps/api/src/auth.ts`
- **THEN** the base run uses base's `auth.ts` and head's `auth.test.ts`, and AUTH-004 passes red-on-base if the test fails there

#### Scenario: GATE-031 Base dependencies are installed before the base run
- **WHEN** the vitest suite of `apps/api` declares `setup = "pnpm install --frozen-lockfile"`
- **THEN** the gate runs it once in the base worktree before running AUTH-004's test there

#### Scenario: GATE-032 A failing base setup is an environment error
- **WHEN** the base `setup` command exits non-zero
- **THEN** the gate prints the setup's last 20 lines and exits 2

#### Scenario: GATE-033 A missing symbol on base is red:compile
- **WHEN** AUTH-004's vitest test imports `refreshToken`, which does not exist on base, so the suite fails before writing a report entry for the test
- **THEN** AUTH-004 is recorded `red:compile`

### Requirement: Each suite declares its red-on-base policy
A suite SHALL accept `red_on_base = "run"` (default), `red_on_base = "assert"`, or `red_on_base = "skip"` with a `reason`. In an `assert` suite, only an assertion failure on base SHALL count as red, and a target test that fails to compile or load on base SHALL fail the gate with `compile-red <ID> <test name> (suite requires an assertion failure on base)`. Target tests in a skipped suite SHALL be reported `unverifiable (<reason>)` and fail the gate unless it runs with `--allow-unverifiable` or the suite's `allow_unverifiable` is honoured. These rules hold for every runner, `cargo` included: a skipped suite's tests are not run on base. Head runs are never skipped.

#### Scenario: GATE-034 An e2e suite that skips red-on-base is unverifiable
- **WHEN** the Playwright suite declares `red_on_base = "skip"`, `reason = "needs staging API"`, and CHAT-002's only test is in it
- **THEN** the gate fails with `unverifiable CHAT-002 sends a message (needs staging API)`
- **AND** with `--allow-unverifiable` it passes with that line as a warning, provided the test passes at head

#### Scenario: GATE-061 An assert suite rejects a compile red
- **WHEN** the vitest suite of `apps/api` declares `red_on_base = "assert"`, AUTH-004's test fails to load on base, and passes at head
- **THEN** the gate fails with reason `compile-red AUTH-004 <test name> (suite requires an assertion failure on base)`

#### Scenario: GATE-276 A cargo suite that skips red-on-base is unverifiable
- **WHEN** a `cargo` suite declares `red_on_base = "skip"`, `reason = "needs staging"`, and MATH-001's only test `math_001_adds` is in it
- **THEN** `sj gate` doesn't run the test on base and fails with `unverifiable MATH-001 math_001_adds (needs staging)`
- **AND** with `--allow-unverifiable` it passes with that line as a warning, provided the test passes at head
- **AND** MATH-002, tested in another package's `cargo` suite without `skip`, still runs on base and is proven `red:assert`

### Requirement: Implementation files come from package source globs
When `specjutsu.toml` declares a package with non-empty `sources`, the unspecified-change rule SHALL treat a changed file owned by that package as an implementation file only when it matches those globs. A file owned by no package, or by a package with empty `sources`, SHALL be classified by the built-in rule. A top-level `non_source` list of globs SHALL extend the built-in non-source list, and files matching a suite's `tests` or `support` globs SHALL never be implementation files.

#### Scenario: GATE-035 Only files matching a package's sources need a scenario
- **WHEN** package `backend` has `sources = ["backend/src/**/*.py"]` and the change edits `backend/src/diff.py` and `backend/notebooks/explore.py` with no scenario or exemption
- **THEN** the gate fails with `unspecified change: backend/src/diff.py`

#### Scenario: GATE-038 Files on the project's non_source list pass without an exemption
- **WHEN** `specjutsu.toml` sets `non_source = ["infra/**"]` and the change edits only `infra/main.tf`
- **THEN** the gate passes

### Requirement: Assigning an ID to an existing scenario is not a change
A scenario with an ID at head whose ID is absent on base SHALL be classified **unchanged**, not added, when its text without the ID matches a scenario without an ID on base. It then follows the unchanged-scenario rules, including **implemented** (GATE-023) when it gains its first test in the same change.

#### Scenario: GATE-036 An ID-only commit passes the gate
- **WHEN** base holds 300 scenarios without IDs and the change only runs `sj ids --write`, giving each an ID
- **THEN** all 300 are classified unchanged, they appear as warnings (gaps), and the gate passes

#### Scenario: GATE-037 Adding an ID and a test at once is still gated
- **WHEN** the change gives the existing scenario `Valid login` the ID AUTH-001, adds a test for AUTH-001 that passes on base, and edits `src/auth.rs`
- **THEN** AUTH-001 is classified implemented and recorded `green:linked`, and the gate fails with reason `unspecified change` listing `src/auth.rs`

### Requirement: Keep scenarios must pass on base and at head
A scenario whose heading carries `[keep]` after its ID SHALL be treated as behaviour the
change must not alter. The gate MUST require a mapped test for it, MUST run that test on the
base code with the change's test files overlaid, and MUST record it as `green:keep` when it
passes on base and at head.

#### Scenario: GATE-039 A keep test that passes on base and head is accepted
- **WHEN** a change adds `#### Scenario: PAY-012 [keep] Refunds under $100 auto-approve` and its test passes on base and at head
- **THEN** the gate passes PAY-012 with evidence `green:keep`

#### Scenario: GATE-040 A keep test that fails on base fails the gate
- **WHEN** the test for keep scenario PAY-012 fails when run against the base code
- **THEN** the gate fails with reason `keep-red-on-base PAY-012 <test name>` and a hint that the scenario describes new behaviour, not kept behaviour

#### Scenario: GATE-041 A keep test that fails at head fails the gate
- **WHEN** the test for keep scenario PAY-012 passes on base and fails at head
- **THEN** the gate fails with reason `keep-broken PAY-012 <test name>`

#### Scenario: GATE-042 A keep scenario without a test fails the gate
- **WHEN** keep scenario PAY-012 has no mapped test
- **THEN** the gate fails with reason `untested PAY-012`, the same as any other scenario

#### Scenario: GATE-043 Keep evidence appears in the JSON output and PR comment
- **WHEN** `sj gate --json` runs on a change with one keep scenario and one normal scenario
- **THEN** `proven` lists the keep scenario with `"red": "green:keep"`, and `sj gate --format markdown` lists it under a `Kept behaviour` heading, apart from the scenario table

### Requirement: Moving the spec root is not a spec change
The gate SHALL read base scenarios from the base commit's own spec root: the `spec_root` its `specjutsu.toml` sets, otherwise the default for its tree. When the head spec root holds spec files at base, the gate SHALL keep using it for both sides.

#### Scenario: GATE-044 Moving openspec/ to specjutsu/ changes no scenario
- **WHEN** base has `openspec/specs/math/spec.md` with MATH-001 and its passing test, and the change only runs `git mv openspec specjutsu`
- **THEN** `sj gate --base main` prints `gate: pass — no changed scenarios to prove` and exits 0

### Requirement: Base and head read an open change's scenarios the same way
When `specs/` and an open change both hold a scenario, `sj gate` SHALL take its text from the open change on base and at head alike, reading `specs/` first and then the open changes by name.

#### Scenario: GATE-045 A merged, unarchived change is not modified again
- **WHEN** base holds AUTH-001 in `specs/` and an open change that MODIFIES its text, with the code and test merged, and the pull request leaves AUTH-001 alone
- **THEN** AUTH-001 is unchanged and the gate passes, while a pull request that adds an open change modifying AUTH-001 still classifies it modified

### Requirement: Project and agent configuration is not source
The gate's built-in rule SHALL treat `specjutsu.toml` at the repository root, every file under
the root `.specjutsu/ledger/` folder that specjutsu writes its run records to, the coverage map
`.specjutsu/coverage-map.json`, and every file under a root `.claude/`,
`.agents/`, `.agent/`, `.codex/`, `.cursor/`, `.gemini/`, `.kiro/`, `.windsurf/` or `.clinerules/` folder, as non-source, the same as `.github/`.

#### Scenario: GATE-048 Agent and project config changes need no scenario
- **WHEN** a change edits only `specjutsu.toml`, `.claude/settings.json`, `.agents/hooks.json` and `.cursor/hooks.json`
- **THEN** the gate passes with `gate: pass — no changed scenarios to prove`

#### Scenario: GATE-049 A nested config-named folder is still source
- **WHEN** a change edits `src/.claude/tool.rs` with no scenario or exemption
- **THEN** the gate fails with `unspecified change: src/.claude/tool.rs`

#### Scenario: GATE-095 specjutsu's own ledger is not an unspecified change
- **WHEN** a repository whose `.gitignore` doesn't cover `.specjutsu/` is on a branch that only adds `notes.md`, and `sj verify` runs twice
- **THEN** both runs print `verify: ok`, and `sj gate --base main` then passes, though `.specjutsu/ledger/gain.jsonl` is an untracked file

#### Scenario: GATE-096 A nested ledger-named folder is still source
- **WHEN** a change adds `src/.specjutsu/ledger/cache.rs` with no scenario or exemption
- **THEN** the gate fails with `unspecified change: src/.specjutsu/ledger/cache.rs`

#### Scenario: GATE-097 The coverage map is not an unspecified change
- **WHEN** `.gitignore` covers only `.specjutsu/ledger/`, the root package has `sources = ["**"]`, `.specjutsu/coverage-map.json` exists, and a branch only adds `notes.md`
- **THEN** `sj verify` prints `verify: ok` and `sj gate --base main` passes

#### Scenario: GATE-098 Other files under .specjutsu are still source
- **WHEN** a change adds `.specjutsu/run.sh` and `src/coverage-map.json` with no scenario or exemption
- **THEN** the gate fails with `unspecified change: .specjutsu/run.sh, src/coverage-map.json`

### Requirement: A base suite that writes no report is an environment error
When a non-Cargo suite's base run writes no parsable report, the gate SHALL treat it as an
environment error, not red: it SHALL name the package and runner, print the runner's last 20
output lines, suggest declaring `setup` or `red_on_base = "skip"`, and exit 2.

#### Scenario: GATE-046 A base run without installed dependencies exits 2
- **WHEN** the vitest suite of `apps/api` declares no `setup`, AUTH-004's test passes on base's
  `auth.ts`, and the base run fails with `Cannot find module 'vitest'` and writes no report
- **THEN** the gate prints `apps/api:vitest`, `Cannot find module 'vitest'` and a hint to declare `setup` on stderr
- **AND** exits 2 instead of recording AUTH-004 `red:compile`

#### Scenario: GATE-047 [keep] A base report with a failed test file is still red:compile
- **WHEN** the vitest suite of `apps/api` declares no `setup`, its base run writes a report whose only entry is a failed `src/auth.test.ts` file, and AUTH-004's test passes at head
- **THEN** AUTH-004 is recorded `red:compile` and the gate passes

### Requirement: The gate honours the base branch's trace baseline
The gate SHALL read `<spec_root>/trace-baseline.txt` as it is on the merge base. Unchanged gaps it lists SHALL NOT get a warning line each. They are counted in a single warning, `known gaps: <n> (trace-baseline.txt)`. Orphans it lists SHALL NOT fail the gate. Added, modified and implemented scenarios SHALL be gated as before, whether the baseline lists them or not. A stale baseline entry SHALL be listed as a warning `stale <entry>` and SHALL NOT fail the gate.

#### Scenario: GATE-050 Baselined gaps collapse into one warning
- **WHEN** the baseline on base lists 2981 gaps, the change touches none of those scenarios, and the gate runs
- **THEN** the warnings hold `known gaps: 2981 (trace-baseline.txt)` and no `gap <ID>` line for any of them

#### Scenario: GATE-051 A baselined orphan does not fail the gate
- **WHEN** `tests/auth.rs` has `auth_009_old` naming the unknown ID AUTH-009, and the baseline on base lists `orphan AUTH-009 tests/auth.rs auth_009_old`
- **THEN** the gate does not fail with `orphan AUTH-009 auth_009_old`

#### Scenario: GATE-052 [keep] A baselined scenario that the change modifies is still gated
- **WHEN** the baseline on base lists `gap AUTH-002`, and the change modifies AUTH-002 without adding a test for it
- **THEN** the gate fails with reason `untested AUTH-002`

#### Scenario: GATE-055 A stale baseline entry only warns
- **WHEN** the baseline on base lists `gap AUTH-002`, and the change adds a test for AUTH-002 without editing the baseline
- **THEN** the gate does not fail because of the baseline and lists `stale gap AUTH-002` under warnings

### Requirement: Baseline entries added by a change need a config exemption
A baseline entry present at head but not on the merge base SHALL NOT be honoured unless the change declares a `config` exemption. Without one, the gate SHALL fail with `baseline-added <entry>` for each such entry. With one, the entries are honoured and each is listed as a warning `baseline-added <entry>`.

#### Scenario: GATE-053 Adding an orphan to the baseline fails without an exemption
- **WHEN** the change adds a test `auth_010_x` naming the unknown ID AUTH-010, and adds `orphan AUTH-010 tests/auth.rs auth_010_x` to the baseline, with no exemption
- **THEN** the gate fails with reasons `orphan AUTH-010 auth_010_x` and `baseline-added orphan AUTH-010 tests/auth.rs auth_010_x`

#### Scenario: GATE-054 Adopting a baseline passes with a config exemption
- **WHEN** base has no baseline and three orphans, and the change only adds `trace-baseline.txt` listing them, with the commit trailer `Specjutsu-Exempt: config — adopt trace baseline`
- **THEN** the gate passes and lists three `baseline-added orphan …` warnings

### Requirement: A test helper missing on base is not red
When a target test fails to load on base, the gate SHALL check every file the change added
or modified that lies in a helper folder (a path segment named `testing`, `test-utils`, `test-helpers`,
`testutils`, `fixtures`, `__fixtures__`, `mocks` or `__mocks__`) and that was not overlaid. If
the base failure message for that test names such a file, by its path from the repository, the
package or the test's folder, with or without its extension, the gate MUST fail with
`not-overlaid <ID> <test name> (<file>; add it to the suite's support globs)` instead of
recording `red:compile`. Paths in the message SHALL match with `\` or `/` as the separator.

#### Scenario: GATE-056 A helper the change added but did not overlay fails the gate
- **WHEN** the change adds `apps/api/src/testing/admin.ts` and `apps/api/src/users.test.ts`, whose test for STAFF-073 imports `./testing/admin`, no `support` glob matches `admin.ts`, and the base run reports `users.test.ts` as a failed file with the message `Failed to load url ./testing/admin`
- **THEN** the gate fails with reason `not-overlaid STAFF-073 <test name> (apps/api/src/testing/admin.ts; add it to the suite's support globs)` and does not record STAFF-073 as `red:compile`

#### Scenario: GATE-057 [keep] An overlaid helper lets the test fail on an assertion
- **WHEN** the same change runs with `support = ["apps/api/src/testing/**"]` on the vitest suite, and STAFF-073's test loads on base and fails an assertion
- **THEN** STAFF-073 is recorded `red:assert`

#### Scenario: GATE-062 A helper the change modified but did not overlay fails the gate
- **WHEN** base already has `apps/api/src/testing/index.ts`, the change adds an export `makeAdmin` to it and a test for STAFF-074 in `apps/api/src/staff.test.ts` that imports it, no `support` glob matches the file, and the base run reports `staff.test.ts` as a failed file with the message `The requested module './testing/index.ts' does not provide an export named 'makeAdmin'`
- **THEN** the gate fails with reason `not-overlaid STAFF-074 <test name> (apps/api/src/testing/index.ts; add it to the suite's support globs)`

#### Scenario: GATE-058 [keep] A new source module missing on base is still red:compile
- **WHEN** the change adds `apps/api/src/usage.ts` and a test for USAGE-001 that imports it, and the base run fails to load the test because `./usage` does not exist
- **THEN** USAGE-001 is recorded `red:compile`

### Requirement: An implemented scenario that passes on base is linked
An **implemented** scenario (GATE-023) whose tests all pass on base and at head SHALL pass the
gate, recorded as `green:linked`: the behaviour existed before the change, and the change only
links a test to it. A `green:linked` scenario SHALL NOT count as specifying a source change.
`--json` SHALL list it in `proven` with `"red": "green:linked"`, and `--format markdown` SHALL
list it under a `Linked existing behaviour` heading, apart from the scenario table.

#### Scenario: GATE-059 A test linked to existing behaviour passes the gate
- **WHEN** base has scenario STAFF-063 with no test, and the change adds a test for STAFF-063 that passes on base and at head, and changes no source file
- **THEN** the gate passes and `--json` lists STAFF-063 in `proven` with `"red": "green:linked"`

#### Scenario: GATE-060 A linked scenario does not cover a source change
- **WHEN** the same change also edits `apps/api/src/users.ts`, STAFF-063 is its only implemented, added or modified scenario, and it declares no exemption
- **THEN** the gate fails with reason `unspecified change` listing `apps/api/src/users.ts`

### Requirement: FOR ALL scenarios need a property test
For every added, modified or implemented scenario with a FOR ALL step, the gate MUST require
at least one mapped property test. When every mapped test is a non-property test, the gate
SHALL fail with `not-property <ID> <test>` and a hint naming the property library for that
test's suite (proptest for Cargo, Hypothesis for pytest, fast-check for vitest, Jest and
Playwright). Only the property tests SHALL count as evidence for the scenario: red on base
and green at head are checked on them. The pass line SHALL count proven property
scenarios after the evidence kinds, and `--json` SHALL mark each proven entry with
`"property": true` or `false`.

#### Scenario: GATE-063 A FOR ALL scenario with only example tests fails the gate
- **WHEN** a change adds FOR ALL scenario PAY-020 and its only test, `pay_020_refund_of_50_on_100` in a Cargo suite, is not a property test
- **THEN** the gate fails with reason `not-property PAY-020 pay_020_refund_of_50_on_100` and a hint that names proptest

#### Scenario: GATE-064 A FOR ALL scenario with a property test that is red on base passes
- **WHEN** a change adds FOR ALL scenario PAY-020 and normal scenario PAY-021, each test fails its assertion on base and passes at head, and PAY-020's test is a property test
- **THEN** the gate prints `gate: pass — 2 scenarios proven (2 red:assert; 1 property)`, and `--json` lists PAY-020 in `proven` with `"property": true` and PAY-021 with `"property": false`

#### Scenario: GATE-065 A kept FOR ALL scenario needs a property test
- **WHEN** a change adds `#### Scenario: PAY-022 [keep] Refund never exceeds the charge` with a FOR ALL step, and its only test is a property test that passes on base and at head
- **THEN** the gate passes PAY-022 with evidence `green:keep` and `"property": true`

#### Scenario: GATE-066 A mixed FOR ALL scenario is proven by its property test
- **WHEN** a change adds FOR ALL scenario PAY-020 with a property test that fails its assertion on base and passes at head, and an example test `pay_020_refund_of_50_on_100` that passes on base and at head
- **THEN** the gate passes PAY-020 with evidence `red:assert`, and no `green-on-base` reason names `pay_020_refund_of_50_on_100`

#### Scenario: GATE-067 [keep] An example test of a FOR ALL scenario must still pass at head
- **WHEN** a change adds FOR ALL scenario PAY-020 with a property test that is red on base and green at head, and an example test `pay_020_refund_of_50_on_100` that fails at head
- **THEN** the gate fails with reason `failing PAY-020 pay_020_refund_of_50_on_100`

### Requirement: The gate shows the counterexample a property test found on base
For each property test that fails its assertion on base, the gate SHALL read the shrunk
counterexample from that test's base failure text: the text after `minimal failing input:`
(proptest), the arguments of `Falsifying example: <test>(…)` joined on one line (Hypothesis),
or the text after `Counterexample:` (fast-check). Runs of whitespace SHALL become one space,
and an input longer than 200 characters SHALL be cut to 200 and end with `…`. The text report
SHALL print `info    counterexample <ID> <test>: <input>`, `--json` SHALL add
`"counterexample": {"test": "<test>", "input": "<input>"}` to the scenario's `proven` entry, and
`--format markdown` SHALL append `(counterexample: <input>)` to its evidence. When a scenario
has more than one, the first of its tests in trace order SHALL be shown. A counterexample is
evidence only: a missing or unreadable one MUST NOT change the gate's result.

#### Scenario: GATE-068 A proptest counterexample is shown in text and JSON
- **WHEN** a change adds FOR ALL scenario PAY-020, and its Cargo property test `pay_020_refund_never_exceeds_charge` fails on base with `Test failed: refund exceeds charge; minimal failing input: charge = 100, refund = 101` and passes at head
- **THEN** `sj gate` passes and prints `info    counterexample PAY-020 pay_020_refund_never_exceeds_charge: charge = 100, refund = 101`, and `--json` lists PAY-020 in `proven` with `"counterexample": {"test": "pay_020_refund_never_exceeds_charge", "input": "charge = 100, refund = 101"}`

#### Scenario: GATE-069 A Hypothesis falsifying example over several lines becomes one line
- **WHEN** the pytest property test `test_pay_020_refund_never_exceeds_charge` for FOR ALL scenario PAY-020 fails on base with `Falsifying example: test_pay_020_refund_never_exceeds_charge(` followed by the lines `    charge=100,`, `    refund=101,` and `)`
- **THEN** the gate reports the counterexample input `charge=100, refund=101`

#### Scenario: GATE-070 A fast-check counterexample is shown
- **WHEN** the vitest property test `PAY-020 refund never exceeds charge` fails on base with `Property failed after 4 tests`, `{ seed: 42, path: "3:0", endOnFailure: true }`, `Counterexample: [100,101]` and `Shrunk 2 time(s)`
- **THEN** the gate reports the counterexample input `[100,101]`

#### Scenario: GATE-071 A property test with no readable counterexample still proves its scenario
- **WHEN** the property test for FOR ALL scenario PAY-020 fails its assertion on base with `assertion failed: refund <= charge` and no counterexample line, and passes at head
- **THEN** the gate passes PAY-020 as `red:assert` with no `info    counterexample` line and no `counterexample` key in its `proven` entry

#### Scenario: GATE-072 Only a property test that fails its assertion on base has a counterexample
- **WHEN** a change adds scenario PAY-021 whose example test fails on base with text containing `Counterexample: [7]`, and FOR ALL scenario PAY-022 whose property test fails to compile on base
- **THEN** neither PAY-021 nor PAY-022 has a counterexample in the text or JSON report

#### Scenario: GATE-073 A long counterexample is cut to 200 characters
- **WHEN** a property test's base failure text holds `minimal failing input: items = [` followed by 300 characters and `]`
- **THEN** the reported input is the first 200 characters of `items = [...]` followed by `…`

#### Scenario: GATE-074 The PR comment shows the counterexample in the evidence cell
- **WHEN** `sj gate --format markdown` runs on the change from GATE-068
- **THEN** PAY-020's row has the evidence `red:assert (counterexample: charge = 100, refund = 101)`

#### Scenario: GATE-075 Reading a counterexample never fails and returns one short line
- **FOR ALL** failure texts of up to 10,000 characters
- **WHEN** the gate reads a counterexample from the text
- **THEN** it returns either nothing or one line with no line break and at most 200 characters plus `…`, without panicking

### Requirement: The assumed marker is not part of a scenario's text
The gate SHALL leave `[assumed]` out of a scenario's normalised text, so adding or dropping
the marker alone SHALL classify the scenario as unchanged. `[keep]` SHALL stay part of the text,
except that dropping it alone, or replacing it with `[assumed]`, SHALL classify the scenario as
unchanged (GATE-078).

#### Scenario: GATE-076 Dropping the assumed marker leaves a scenario unchanged
- **WHEN** base has `#### Scenario: MYOS-003 [assumed] Feed lists items by SKU` and head has `#### Scenario: MYOS-003 Feed lists items by SKU` with the same steps
- **THEN** `sj gate --json` classifies MYOS-003 as `unchanged` and asks for no red-on-base run for it

#### Scenario: GATE-077 [keep] Adding a keep marker still modifies a scenario
- **WHEN** base has `#### Scenario: PAY-012 Refunds under $100 auto-approve` and head has `#### Scenario: PAY-012 [keep] Refunds under $100 auto-approve` with the same steps
- **THEN** `sj gate --json` classifies PAY-012 as `modified`

### Requirement: Keep evidence survives archiving
Since `sj spec archive` removes `[keep]`, the gate SHALL read a scenario as `[keep]` when a change
folder under `changes/archive/` that the merge-base doesn't have marks it `[keep]` with the same
name and steps. Dropping `[keep]` from a scenario with the same name and steps SHALL otherwise
classify it as unchanged.

#### Scenario: GATE-078 Dropping the keep marker leaves a scenario unchanged
- **WHEN** base has `#### Scenario: PAY-012 [keep] Refunds under $100 auto-approve` in `specs/` and head has it there without `[keep]` and with the same steps
- **THEN** `sj gate --json` classifies PAY-012 as `unchanged` and asks for no red-on-base run for it

#### Scenario: GATE-079 A keep scenario archived in the same pull request is still proven as kept
- **WHEN** a pull request adds `PAY-012 [keep] Refunds under $100 auto-approve`, archives that change so `specs/pay/spec.md` has PAY-012 without the marker, and its test passes on base and at head
- **THEN** the gate passes PAY-012 with evidence `green:keep`

#### Scenario: GATE-080 A kept scenario archived in the same pull request still fails when broken
- **WHEN** the pull request of GATE-079 instead has a PAY-012 test that passes on base and fails at head
- **THEN** the gate fails with reason `keep-broken PAY-012 <test name>`

### Requirement: A workspace install runs once per base run
When a non-Cargo suite's `setup` is a lockfile install (`pnpm install --frozen-lockfile`, `npm ci`, `yarn install --frozen-lockfile`, `bun install --frozen-lockfile` or `uv sync --frozen`), and the nearest folder holding that command's lockfile, from the package folder up to the root, is a workspace root (it has `pnpm-workspace.yaml`, a `package.json` declaring `workspaces`, or a `pyproject.toml` with `[tool.uv.workspace]`), the gate SHALL run the setup in that folder of the base worktree. The gate SHALL run each (folder, command) pair at most once per base run. Any other `setup` SHALL run in the package folder, once per (package, command), as before.

#### Scenario: GATE-089 Workspace packages share one install
- **WHEN** the root has `pnpm-lock.yaml` and `pnpm-workspace.yaml`; the vitest suites of `packages/a` and `packages/b` declare `setup = "pnpm install --frozen-lockfile"`, those of `packages/c` and `packages/d` declare `setup = "./prepare.sh"`, and each holds a target test
- **THEN** the gate runs the install once, in the base worktree's root folder, runs `./prepare.sh` once in `packages/c` and once in `packages/d`, and runs all four targets' tests

### Requirement: Exemption failures say how to exempt
The `unspecified change` failure SHALL carry a fix hint that says to add or change a scenario
for the files, or to exempt the change with the commit trailer `Specjutsu-Exempt: <kind> — <why>`
or an `Exempt:` line in the change's `proposal.md`, and SHALL list the valid kinds. It SHALL also
say that files with no behaviour to test, such as infrastructure, generated or build files, can
be listed in `non_source` in `specjutsu.toml`. The failure line itself SHALL stay
`unspecified change: <files>`. An unknown exemption kind SHALL be reported with the valid kinds,
and `sj gate --help` SHALL list them.

#### Scenario: GATE-090 An unspecified change shows how to exempt it
- **WHEN** the change edits `src/auth.rs`, adds or modifies no scenario and declares no exemption, and `sj gate --base main` runs
- **THEN** the output has the line `fail    unspecified change: src/auth.rs` followed by a `fix:` line containing `Specjutsu-Exempt: <kind> — <why>`, `kinds: refactor, docs, config, chore, spike` and `for files with no behaviour to test (infrastructure, generated or build files), list them in non_source in specjutsu.toml`

#### Scenario: GATE-091 An unknown exemption kind lists the valid kinds
- **WHEN** a commit carries the trailer `Specjutsu-Exempt: hotfix — urgent`
- **THEN** the gate fails with reason ``unknown exemption `hotfix` (kinds: refactor, docs, config, chore, spike)``

#### Scenario: GATE-092 The gate's help lists the exemption kinds
- **WHEN** `sj gate --help` runs
- **THEN** the output lists `refactor`, `docs`, `config`, `chore` and `spike` and shows `Specjutsu-Exempt: <kind> — <reason>`

### Requirement: Files excluded by non_source are reported
When changed files match the project's `non_source` globs and would otherwise be implementation
files, the gate SHALL print one `info` line with their count and paths, sorted, so an exclusion
is never silent. Files left out by the built-in rules (tests, docs, manifests, configuration),
by suite test and support globs, or by package `sources` SHALL NOT be listed. With no such files
it SHALL print no line. The line SHALL NOT change the result or exit code. `--json` SHALL list the
files under `excluded`, left out when empty.

#### Scenario: GATE-093 Excluded files are listed on a passing gate
- **WHEN** `specjutsu.toml` has `non_source = ["sst.config.ts", "**/sst-env.d.ts"]` and a change edits only `sst.config.ts`, `sst-env.d.ts` and `apps/admin/sst-env.d.ts`
- **THEN** the gate passes with `gate: pass — no changed scenarios to prove` and prints `info    excluded 3 files by non_source: apps/admin/sst-env.d.ts, sst-env.d.ts, sst.config.ts`

#### Scenario: GATE-094 Built-in non-source files are not listed as excluded
- **WHEN** `specjutsu.toml` has `non_source = ["**/*.md", "Cargo.toml", "infra/**"]` and a change edits only `README.md`, `Cargo.toml` and `infra/main.tf`
- **THEN** the gate passes and prints `info    excluded 1 file by non_source: infra/main.tf`, leaving out `README.md` and `Cargo.toml`, which the built-in rules already treat as non-source

### Requirement: A project in a subfolder of its repository is gated like one at the top
The gate SHALL read every path from git relative to the project root (the folder that holds `specjutsu.toml`): changed files, untracked files, the base tree and the base copy of each file. Files outside the project root SHALL NOT count as changed. Red-on-base SHALL run in the project's folder of the base checkout.

#### Scenario: GATE-120 The gate reads the base's spec files in a subfolder project
- **WHEN** the project is in `pkg/`, the base holds `openspec/specs/math/spec.md` with MATH-001 and its test, and the branch adds MATH-002, its test `tests/two.rs` and `two()` in `src/lib.rs`
- **THEN** `sj gate --base main`, run in `pkg/`, prints `gate: pass — 1 scenario proven (1 red:compile)`, as it does with the same project at the top of its repository

#### Scenario: GATE-121 An unspecified source change is named relative to the project root
- **WHEN** the project is in `pkg/` and the branch changes no scenario, only adds `src/extra.rs`, committed, and `src/scratch.rs`, untracked
- **THEN** `sj gate --base main` fails with `unspecified change: src/extra.rs, src/scratch.rs`

#### Scenario: GATE-122 Files outside the project folder are not the project's changes
- **WHEN** the project is in `pkg/` and the branch changes no scenario, only `other/src/lib.rs` beside the project in the repository
- **THEN** `sj gate --base main`, run in `pkg/`, passes and does not mention `other/src/lib.rs`

#### Scenario: GATE-123 A project at the top of its repository is gated as before
- **WHEN** the GATE-120 and GATE-121 repositories are built with the project at the top of the repository
- **THEN** `sj gate --base main` prints `gate: pass — 1 scenario proven (1 red:compile)` for the first, and fails with `unspecified change: src/extra.rs, src/scratch.rs` for the second

### Requirement: Scenario IDs a branch adds are free on the base branch
The gate SHALL fail when the branch adds a scenario ID that the base branch's tip uses for
a different scenario, or that the head tree uses twice, and SHALL name the next free ID.
The fix line SHALL name `sj ids rebase --base <base>`, with `<base>` as given to `--base`. When
several IDs of one prefix clash, their fix lines SHALL name distinct IDs, in the order of the
clashing IDs, the same ones `sj ids rebase` gives them.

#### Scenario: GATE-099 An ID the base branch took after the fork fails the gate
- **WHEN** `main` and branch `feature` fork with `MATH-001` in `specs/math/spec.md`, `main`
  then adds `MATH-002 Subtracts` to that file, `feature` adds `MATH-002 Multiplies` in an
  open change, and `sj gate --base main` runs on `feature`
- **THEN** it fails with `id-taken MATH-002 (main: openspec/specs/math/spec.md:<line> Subtracts)`
- **AND** the fix line reads `renumber MATH-002 to MATH-003: run sj ids rebase --base main`

#### Scenario: GATE-100 An ID an open change on the base branch took fails the gate
- **WHEN** after the fork `main` adds an open change `sub` with `MATH-002 Subtracts`, and
  `feature` adds `MATH-002 Multiplies` in its own open change
- **THEN** `sj gate --base main` fails with
  `id-taken MATH-002 (main: openspec/changes/sub/specs/math/spec.md:<line> Subtracts)`

#### Scenario: GATE-101 A duplicate ID at head fails the gate
- **WHEN** `feature` adds `MATH-002 Multiplies` in an open change, merges `main`, which has
  `MATH-002 Subtracts` in `specs/`, and `sj gate --base main` runs
- **THEN** it fails with
  `duplicate-id MATH-002 (openspec/specs/math/spec.md:<line> and openspec/changes/mult/specs/math/spec.md:<line>)`
- **AND** the fix line names `MATH-003`

#### Scenario: GATE-102 The same scenario on both sides is not a clash
- **WHEN** `feature` adds `MATH-002 Subtracts` with the same steps that `main` added after the fork
- **THEN** `sj gate --base main` reports no `id-taken` or `duplicate-id` failure

#### Scenario: GATE-103 The next free ID counts both sides and their archives
- **WHEN** the clash is on `MATH-002`, the branch also has `MATH-004`, and `main`'s archive
  has `MATH-006`
- **THEN** the fix line names `MATH-007`

#### Scenario: GATE-186 Several clashes are named distinct IDs
- **WHEN** `main` has `MATH-001` to `MATH-003` after the fork, `feature` adds `MATH-002 Multiplies`
  and `MATH-003 Divides` with other text, and `sj gate --base main` runs on `feature`
- **THEN** the fix line under `id-taken MATH-002` names `MATH-004` and the one under
  `id-taken MATH-003` names `MATH-005`

### Requirement: Red-on-base runs tests in modules of a test target
A test in a file under `<package>/tests/<target>/`, where `<package>/tests/<target>/main.rs`
exists, SHALL NOT be reported as an inline test. The gate SHALL run it on base with
`--test <target>`, running only the target's tests under check, and SHALL take its result from
the test of that name in that file's module.

#### Scenario: GATE-124 A module test that fails its assertion on base is red:assert
- **WHEN** a change adds AUTH-004 with its test in `tests/it/auth.rs`, declared by `tests/it/main.rs`, and the test fails an assertion on base and passes at head
- **THEN** `sj gate --base main` prints `gate: pass — 1 scenario proven (1 red:assert)`

#### Scenario: GATE-125 A module test that passes on base fails the gate
- **WHEN** a change adds AUTH-004 with its test in `tests/it/auth.rs`, declared by `tests/it/main.rs`, and the test passes on base
- **THEN** the gate fails with reason `green-on-base AUTH-004 <test name>`

#### Scenario: GATE-126 Same-named tests in two modules are judged separately
- **WHEN** a change adds AUTH-004 with test `works` in `tests/it/a.rs`, which fails its assertion on base, and AUTH-005 with test `works` in `tests/it/b.rs`, which passes on base
- **THEN** the gate fails with `green-on-base AUTH-005 works` and reports no `green-on-base AUTH-004`

#### Scenario: GATE-127 Only the tests under check run on base
- **WHEN** a change adds AUTH-004 with its test in `tests/it/auth.rs`, and `tests/it/other.rs` holds an unchanged test that appends a line to a marker file each time it runs
- **THEN** after `sj gate --base main` the marker file has one line, from the head run

### Requirement: A missing test target on base is not proof
When cargo reports that the test target of a target test does not exist on base, the gate SHALL
report the test as `unverifiable <ID> <test name> (no test target \`<target>\` on base)` and
SHALL NOT record it as `red:compile`.

#### Scenario: GATE-128 A test whose target does not exist is unverifiable
- **WHEN** the package sets `autotests = false`, declares `[[test]]` `it` at `tests/it.rs`, and a change adds AUTH-004 with a test that passes on base in `tests/math.rs`, included by `mod math;` in `tests/it.rs`
- **THEN** the gate fails with `unverifiable AUTH-004 <test name> (no test target \`math\` on base)` and proves nothing

### Requirement: A compile failure is credited only to the modules that fail
When a test target with modules does not compile on base, the gate SHALL record `red:compile`
for the tests in the module files that do not compile, and SHALL run the tests of the other
modules on base without them. When the build fails outside the target's module files, the gate
SHALL report the target's tests as `unverifiable <ID> <test name> (<file> does not compile on base)`.

#### Scenario: GATE-129 A passing test is not proven by a sibling module's compile error
- **WHEN** a change adds AUTH-004 with its test in `tests/it/a.rs`, which calls a function that does not exist on base, and AUTH-005 with its test in `tests/it/b.rs`, which passes on base
- **THEN** the gate fails with `green-on-base AUTH-005 <test name>` and reports no failure for AUTH-004

#### Scenario: GATE-130 A shared helper that does not compile on base proves nothing
- **WHEN** a change adds AUTH-004 with a test in `tests/it/a.rs` that passes on base, and edits `tests/it/main.rs` to hold a helper that calls a function that does not exist on base
- **THEN** the gate fails with `unverifiable AUTH-004 <test name> (tests/it/main.rs does not compile on base)`

### Requirement: A module target is resolved and judged as Cargo builds it
The gate SHALL resolve a test file's target the way `sj test <ID>` does: from the nearest
package, preferring a module target `tests/<target>/main.rs` over a top-level one, and using the
`name` of a `[[test]]` declared at that `main.rs`. When a module target builds on base but its
binary ends without reporting a result for a test, the gate SHALL report the test as
`unverifiable <ID> <test name> (test target \`<target>\` ended on base before reporting a result)`
and SHALL NOT record it as `red:compile`.

#### Scenario: GATE-131 A sibling test that crashes the binary on base proves nothing
- **WHEN** a change adds AUTH-004 with a test in `tests/it/a.rs` that aborts the process on base, and AUTH-005 with a test in `tests/it/b.rs` that passes on base after sleeping 3 seconds
- **THEN** the gate fails with `unverifiable AUTH-005 <test name> (test target \`it\` ended on base before reporting a result)` and does not record AUTH-005 as `red:compile`

#### Scenario: GATE-132 A module in a folder named tests belongs to its target
- **WHEN** a change adds AUTH-004 with a test that passes on base in `tests/it/tests/math.rs`, declared by `mod tests { mod math; }` in `tests/it/main.rs`
- **THEN** the gate fails with reason `green-on-base AUTH-004 <test name>`

#### Scenario: GATE-133 A declared name for a module target is the one run on base
- **WHEN** the package sets `autotests = false`, declares `[[test]]` `integration` at `tests/it/main.rs`, and a change adds AUTH-004 with a test in `tests/it/auth.rs` that fails its assertion on base
- **THEN** `sj gate --base main` prints `gate: pass — 1 scenario proven (1 red:assert)`

### Requirement: A test keeps proving what it proved at its red commit
For each added or modified scenario that a commit between the merge base and head names in a
`test(<IDs>)` subject, the gate SHALL compare the scenario's tests at head with those at the
last such commit. When they differ, it SHALL run that commit's version of the tests against
head's code, and SHALL fail the scenario unless they pass. Files that changed only because
the base branch was merged in are not the branch's changes. Tests of a `red_on_base = "skip"`
suite, Rust tests inside source files, and changes with a `refactor` or `spike` exemption are
not checked.

#### Scenario: GATE-150 A test weakened in the green commit fails
- **WHEN** `test(TXT-002): red` asserts `slugify("  Hello,  World! ") == "hello-world"`, and `feat(TXT-002): green` changes the input to `"Hello World"` and adds `s.to_lowercase().replace(' ', "-")`
- **THEN** `sj gate --base main` exits 1 with `fail    test-weakened TXT-002` naming the test, and a `fix:` line naming the red commit

#### Scenario: GATE-151 A test weakened in any other commit fails
- **WHEN** the same edit to the test is made in a later commit with the subject `chore: tidy`
- **THEN** `sj gate --base main` exits 1 with `fail    test-weakened TXT-002`

#### Scenario: GATE-152 A renamed or reformatted test passes
- **WHEN** the `feat(TXT-002)` commit renames the test function and reformats its body, and the red commit's version passes on head's code
- **THEN** `sj gate --base main` passes and prints no `test-weakened` or `test-changed` line

#### Scenario: GATE-153 A strengthened test passes
- **WHEN** the `feat(TXT-002)` commit adds a second assertion to the test, and the red commit's version passes on head's code
- **THEN** `sj gate --base main` passes

#### Scenario: GATE-154 A test that no longer compiles needs a test commit
- **WHEN** the `feat(TXT-002)` commit renames `slugify` to `slug` in the code and in the test, so the red commit's version doesn't compile on head's code
- **THEN** `sj gate --base main` exits 1 with `fail    test-changed TXT-002` and a `fix:` line that says to commit the updated test as `test(TXT-002): …`

#### Scenario: GATE-155 A helper weakened after red fails
- **WHEN** the red commit adds a test and the support file it asserts through, and a later `feat(TXT-002)` commit edits only the support file so its assertion always holds
- **THEN** `sj gate --base main` exits 1 with `fail    test-weakened TXT-002`

#### Scenario: GATE-156 An unchanged test is not run again
- **WHEN** no test or support file of TXT-002 changed since `test(TXT-002): red`
- **THEN** the gate makes no extra test run for TXT-002

#### Scenario: GATE-157 A branch without test commits is gated as before
- **WHEN** no commit between the merge base and head has a `test(…)` subject naming TXT-002, and its test is red on base and green at head
- **THEN** `sj gate --base main` passes

#### Scenario: GATE-160 The replay writes nothing outside its checkout
- **WHEN** head tracks `data.txt` as a symlink to a file outside the repository containing `precious`, `data.txt` is a regular file containing `local` in the working tree, and a test of TXT-002 changed since its red commit
- **THEN** after `sj gate --base main` the file outside the repository still contains `precious`

#### Scenario: GATE-161 A replay that cannot run stops the gate
- **WHEN** a test of TXT-002 changed since its `test(TXT-002)` commit and the suite writes no report when run on that commit's tests
- **THEN** `sj gate --base main` exits 2 with a message naming `test-drift` and `TXT-002`

### Requirement: Tests changed by a later test commit are shown
The gate SHALL compare against the last `test(<IDs>)` commit naming the scenario, so a test
can be corrected deliberately, and SHALL warn when such a
commit changed an existing test of the
scenario after a `feat` commit naming it.

#### Scenario: GATE-158 A correction in a test commit is allowed and listed
- **WHEN** after `feat(TXT-002): green`, a commit `test(TXT-002): accept underscores` changes the test's expected value, and the code is changed to match
- **THEN** `sj gate --base main` passes with `warn    test-edited TXT-002 after its code, in <short sha> test(TXT-002): accept underscores`

#### Scenario: GATE-159 A new test added by a later test commit is not listed
- **WHEN** after `feat(TXT-002): green`, a commit `test(TXT-002): red` adds a second test and leaves the first as it was
- **THEN** the gate prints no `test-edited TXT-002` line

#### Scenario: GATE-162 An empty test commit does not hide an earlier edit
- **WHEN** `feat(TXT-002): green` weakened the test of `test(TXT-002): red`, and a later commit `test(TXT-002): red` changes no files
- **THEN** `sj gate --base main` prints `warn    test-edited TXT-002 after its code, in <short sha>`, naming the `feat` commit that changed the test

#### Scenario: GATE-163 A fixture changed on the base branch is not a weakening
- **WHEN** a test of TXT-002 reads a fixture, and after `feat(TXT-002): green` main changes that fixture together with the code that uses it and is merged into the branch
- **THEN** `sj gate --base main` passes with no `test-weakened` or `test-changed` line

#### Scenario: GATE-164 A fixture rewritten by a test commit is listed
- **WHEN** after `feat(TXT-002): green`, a commit `test(TXT-002): refresh fixture` changes the expected output in a support file the test asserts against, and no test function
- **THEN** `sj gate --base main` prints `warn    test-edited TXT-002 after its code, in <short sha> test(TXT-002): refresh fixture`

#### Scenario: GATE-166 A value shared below another scenario's test is still checked
- **WHEN** TXT-002's test asserts against a variable written below TXT-003's test in the same file, and `feat(TXT-002): green` changes that variable together with lazy code
- **THEN** `sj gate --base main` exits 1 with `fail    test-weakened TXT-002`, even though TXT-003's test sits between them

#### Scenario: GATE-167 Every commit that edited the test is named
- **WHEN** `feat(TXT-002): green` is followed by `chore: unrelated fixture` (touching only a file TXT-002 doesn't use), then `feat(TXT-002): simplify`, which weakens TXT-002's test, then an empty `test(TXT-002): red`
- **THEN** `sj gate --base main` prints `warn    test-edited TXT-002 after its code, in <short sha>` naming the `simplify` commit

#### Scenario: GATE-168 Commits before the code are not listed as after it
- **WHEN** `test(TXT-002): red` is followed by `test(TXT-003): red` (which changes only a fixture of TXT-003), then `feat(TXT-002): green`, then `test(TXT-002): add a case` which only adds a test
- **THEN** `sj gate --base main` prints no `test-edited TXT-002` line

### Requirement: A test the drift check cannot replay is named
When the test-drift check would replay a scenario's test but the test is a Rust test inside a
source file, so it cannot be restored without the code around it, the gate SHALL print
`warn    test-unchecked <ID> <test> (inline in <file>, not replayed)` and SHALL NOT fail for it.

#### Scenario: GATE-169 An inline test the replay skips is named
- **WHEN** the only test of TXT-002 is `txt_002_slugifies_a_greeting`, a `#[cfg(test)]` test in `src/lib.rs` added by `test(TXT-002): red`, and a later `feat(TXT-002): green` commit changes `src/lib.rs`, and `sj gate --base main --allow-unverifiable` runs
- **THEN** it prints `warn    test-unchecked TXT-002 txt_002_slugifies_a_greeting (inline in src/lib.rs, not replayed)`

### Requirement: A replay that ends a module test target early stops the gate
When the test-drift replay of a scenario's tests in a module of a test target ends the test
binary before it reports a result for them, the gate SHALL exit 2 with a message naming
`test-drift`, the scenario and the test target, and SHALL NOT pass the scenario.

#### Scenario: GATE-170 A replay that aborts a module test binary stops the gate
- **WHEN** `test(AUTH-004): red` adds a test of AUTH-004 in `tests/it/a.rs`, declared by `mod a;` in `tests/it/main.rs`, a later commit makes `add(2, 2)` abort and rewrites the test to call `add(1, 1)`, and `sj gate --base main` runs
- **THEN** it exits 2 with a message naming `test-drift`, `AUTH-004` and `it`, and prints no `gate: pass`

#### Scenario: GATE-171 A module test that panics on head's code is still weakened
- **WHEN** the setup of GATE-170 makes `add(2, 2)` panic instead of abort
- **THEN** `sj gate --base main` exits 1 with `fail    test-weakened AUTH-004`

#### Scenario: GATE-172 A plain test target that aborts on head's code is still weakened
- **WHEN** the setup of GATE-170 puts the test in `tests/auth.rs` instead of a module of a target
- **THEN** `sj gate --base main` exits 1 with `fail    test-weakened AUTH-004`

### Requirement: The test-drift replay of a vitest suite is checked end to end
The test-drift replay SHALL run a vitest suite's `setup` command first and the suite's runner
on the scenario's tests as its last `test(<ID>)` commit left them, and SHALL fail a test that
does not pass on head's code as `test-weakened`.

#### Scenario: GATE-173 A vitest test that still passes on head's code passes the gate
- **WHEN** `test(AUTH-004): red` adds a vitest test of AUTH-004 that fails on `src/auth.ts`, `feat(AUTH-004): green` fixes it, a later commit adds a comment line to the test file and one to `src/auth.ts`, leaving every assertion and the fix, and `sj gate --base main` runs with a fake `pnpm` whose vitest run fails unless `pnpm install` ran first
- **THEN** it exits 0 with `gate: pass`

#### Scenario: GATE-174 A vitest test weakened after its red commit fails the gate
- **WHEN** the setup of GATE-173 has a later commit that reverts `src/auth.ts` to the buggy code and rewrites the test to expect the buggy result, so the test as red left it fails on head's code
- **THEN** `sj gate --base main` exits 1 with `fail    test-weakened AUTH-004`

#### Scenario: GATE-175 A vitest run that dies before reporting the test is weakened
- **WHEN** the setup of GATE-173 has a later commit that adds a comment line to the test file and makes `src/auth.ts` crash the runner before its report names AUTH-004's test
- **THEN** `sj gate --base main` exits 1 with `fail    test-weakened AUTH-004`

### Requirement: An exemption survives archiving the change
The gate SHALL count the `Exempt:` line of a change's `proposal.md` after `sj spec archive` moves
the folder to `changes/archive/`, when the branch touched that archived folder, and SHALL NOT count
the `Exempt:` line of an archived proposal that the branch did not touch.

#### Scenario: GATE-176 An archived proposal's exemption still counts
- **WHEN** a branch changes `src/lib.rs` with no scenario and adds `changes/archive/2026-12-18-slug/proposal.md` containing `Exempt: refactor — pure`, and `sj gate --base main` runs
- **THEN** it exits 0 with `gate: pass` and an `exempt  refactor` line

#### Scenario: GATE-177 An archived proposal already on the base exempts nothing
- **WHEN** `main` already holds `changes/archive/2026-01-01-old/proposal.md` containing `Exempt: refactor — pure`, a branch changes `src/lib.rs` with no scenario and no exemption of its own, and `sj gate --base main` runs
- **THEN** it exits 1 with `unspecified change: src/lib.rs`

#### Scenario: GATE-178 An open change's proposal still exempts it
- **WHEN** a branch changes `src/lib.rs` with no scenario and adds `changes/slug/proposal.md` containing `Exempt: refactor — pure`, and `sj gate --base main` runs
- **THEN** it exits 0 with `gate: pass` and an `exempt  refactor` line

### Requirement: The test-drift replay keeps the base's changes to the test files
When a file the test-drift check would restore from a scenario's last `test(<ID>)` commit was
also changed on the base branch since that commit branched from it, and the base was merged in,
the gate SHALL replay that commit's file with the base's changes merged in (a three-way merge). If
the merged file equals head's, the file SHALL NOT count as changed since the test commit. If the
merge conflicts, the gate SHALL replay the commit's file unchanged.

#### Scenario: GATE-179 A base merge that edits the red commit's test file is not a change
- **WHEN** `test(TXT-002): red` adds TXT-002's test to `tests/slug.rs`, which also holds a test calling `demo::old_name()`, `feat(TXT-002): green` follows, and then main renames `old_name` to `new_name` in `src/extra.rs` and `tests/slug.rs` and is merged into the branch
- **THEN** `sj gate --base main` passes with no `test-changed` or `test-weakened` line

#### Scenario: GATE-180 A weakening after such a merge is still caught
- **WHEN** after the merge of GATE-179, a `chore: tidy` commit on the branch weakens TXT-002's test in `tests/slug.rs` so that lazy code passes it
- **THEN** `sj gate --base main` exits 1 with `fail    test-weakened TXT-002`, and no `test-changed` line

#### Scenario: GATE-181 A conflicting base change replays the commit's file
- **WHEN** `test(TXT-002): red` adds TXT-002's test to `tests/slug.rs` and also edits the line of the other test that calls `demo::old_name()`, `feat(TXT-002): green` follows, and then main renames `old_name` to `new_name` on that same line and in `src/extra.rs`, and is merged into the branch with the conflict resolved to `new_name`
- **THEN** the replay uses the red commit's `tests/slug.rs` as it is, so `sj gate --base main` exits 1 with `fail    test-changed TXT-002`

#### Scenario: GATE-182 A merged support file keeps its bytes
- **WHEN** TXT-002's test reads the first bytes of `tests/fixtures/name.txt`, a Latin-1 file holding `caf\xe9`, `test(TXT-002): red` edits its first line and main edits its last line and is merged into the branch
- **THEN** the replayed fixture holds the same bytes as head's, so `sj gate --base main` passes with no `test-weakened` line

#### Scenario: GATE-183 A binary fixture both sides changed is not merged
- **WHEN** `tests/fixtures/logo.bin`, a file holding NUL bytes, exists before the branch, `test(TXT-002): red` changes its bytes, `feat(TXT-002): green` follows, and main changes its bytes differently and is merged into the branch, the conflict resolved to main's bytes
- **THEN** `sj gate --base main` passes, with no `git merge-file` error

#### Scenario: GATE-184 A merged file is replayed in working-tree form
- **WHEN** `.gitattributes` sets `*.txt eol=crlf`, TXT-002's test compares the first line of `tests/fixtures/input.txt` with that of `tests/fixtures/expected.txt`, carriage return included, `test(TXT-002): red` edits `input.txt`, main edits another line of it and is merged into the branch, and a later branch commit edits a third line
- **THEN** the replayed `input.txt` has CRLF line endings like the rest of the checkout, so `sj gate --base main` passes with no `test-weakened` line

#### Scenario: GATE-185 A merged file in a subfolder project takes that folder's attributes
- **WHEN** the project of GATE-184 sits in `pkg/` of its repository and `eol=crlf` is set in `pkg/.gitattributes`
- **THEN** the replayed `pkg/tests/fixtures/input.txt` has CRLF line endings, so `sj gate --base main` passes with no `test-weakened` line

### Requirement: The gate checks the approval of each change the branch carries
`sj gate --base <base>` SHALL apply `sj verify`'s approval check, with the same lines, kinds and
mode rules, to every change open at head and to every change in `changes/archive/` at head that
is not there at base, comparing an archived change's delta specs with the `approval` file in its
archive folder. When base already has an `approval` file for a change and head's differs from
it, the gate SHALL print the info line `re-approved <change>: <differences>` listing what the
head approval changed against the base approval; it SHALL NOT fail on it.

#### Scenario: GATE-190 A scenario edited after approval fails the gate
- **WHEN** mode is `guided`, branch `feature` commits change `add-oauth-login` with an approval
  holding AUTH-006, a later commit edits AUTH-006's THEN step, and `sj gate --base main` runs
- **THEN** it fails with `spec-changed add-oauth-login: modified AUTH-006` and the fix line
  `ask the user to approve the new text, then run sj spec approve add-oauth-login`

#### Scenario: GATE-191 A change archived on the branch is still checked
- **WHEN** the branch of GATE-190 runs `sj spec archive add-oauth-login`, which moves the change
  and its approval to `changes/archive/2026-12-19-add-oauth-login/`, and `sj gate --base main` runs
- **THEN** it still fails with `spec-changed add-oauth-login: modified AUTH-006`

#### Scenario: GATE-192 An unapproved change fails the gate only in strict mode
- **WHEN** branch `feature` adds open change `add-oauth-login` with no approval, every other rule
  passes, and `sj gate --base main` runs once in mode `guided` and once in mode `strict`
- **THEN** in `guided` it prints no line containing `unapproved` and passes
- **AND** in `strict` it fails with `unapproved add-oauth-login (run sj spec approve
  add-oauth-login once the user agrees)`

#### Scenario: GATE-193 A re-approval on the branch is shown to reviewers
- **WHEN** `main` has open change `add-oauth-login` approved with AUTH-005 and AUTH-006, branch
  `feature` edits AUTH-006 and runs `sj spec approve add-oauth-login`, and `sj gate --base main` runs
- **THEN** it passes and prints the info line `re-approved add-oauth-login: modified AUTH-006`

### Requirement: The gate reports a change the branch finished but did not archive
A change is finished when its `tasks.md` has at least one task and every task is checked. For each
change open at head that is finished there and was not already finished, under the same name, in an
open change folder of the merge base's own spec root, `sj gate --base <base>` SHALL report
`unarchived <change> (<n>/<n> tasks done)`, followed by the line
`        fix: once the final review approves, run sj spec archive <change>`. When `specjutsu.toml`
sets `spec_root = "openspec"` and `openspec/config.yaml` exists, the fix line SHALL instead be
`        fix: once the final review approves, run openspec archive <change> (or sj spec archive <change>)`.
It SHALL be a failure in
mode `guided` and `strict` and a warning in `advisory`. With `[gate] unarchived = "warn"` it SHALL be a
warning in every mode. Changes marked `Size: small` or `Kind: bug` SHALL be reported too.

#### Scenario: GATE-194 A finished change left open fails the gate
- **WHEN** branch `feature` adds change `add-login` with 2 of 2 tasks checked, every other rule
  passes, and `sj gate --base main` runs once in mode `guided` and once in mode `strict`
- **THEN** both runs exit 1 and print `fail    unarchived add-login (2/2 tasks done)` followed by
  `        fix: once the final review approves, run sj spec archive add-login`
- **AND** after `sj spec archive add-login` is run and committed, the gate prints no line
  containing `unarchived` and exits 0

#### Scenario: GATE-195 Advisory mode and the setting make it a warning
- **WHEN** the branch of GATE-194 runs `sj gate --base main` once in mode `advisory`, and once in
  mode `strict` with `[gate] unarchived = "warn"` in `specjutsu.toml`
- **THEN** both runs exit 0 and print `warn    unarchived add-login (2/2 tasks done)` followed by
  `        fix: once the final review approves, run sj spec archive add-login`

#### Scenario: GATE-196 Only the branch that finishes a change is told to archive it
- **WHEN** `main` holds open change `old-search` with 2 of 2 tasks checked and open change
  `add-login` with 1 of 2 checked, branch `feature` checks the last task of `add-login`, and
  `sj gate --base main` runs in mode `guided`
- **THEN** it exits 1 with `fail    unarchived add-login (2/2 tasks done)`, and no line names
  `old-search`

#### Scenario: GATE-197 A change with an open task or no tasks is not finished
- **WHEN** branch `feature` adds change `add-login` with 1 of 2 tasks checked, change `add-logout`
  with no `tasks.md`, and change `fix-rounding`, marked `Kind: bug`, with 1 of 1 checked, and
  `sj gate --base main` runs in mode `guided`
- **THEN** the only line containing `unarchived` is
  `fail    unarchived fix-rounding (1/1 tasks done)`

#### Scenario: GATE-269 The gate names openspec archive when the config names an OpenSpec folder
- **WHEN** `specjutsu.toml` holds `spec_root = "openspec"`, `openspec/config.yaml` exists, branch `feature` adds change
  `add-login` under `openspec/changes/` with 2 of 2 tasks checked, every other rule passes, and
  `sj gate --base main` runs in mode `guided`
- **THEN** it exits 1 and prints `fail    unarchived add-login (2/2 tasks done)` followed by
  `        fix: once the final review approves, run openspec archive add-login (or sj spec archive add-login)`
- **AND** with `openspec/config.yaml` deleted and committed, as `sj migrate --from openspec` leaves
  it, the fix line is `        fix: once the final review approves, run sj spec archive add-login`

### Requirement: The gate reads the base through a fixed number of git processes
The number of git processes `sj gate --base <base>` starts SHALL NOT depend on how many archived
changes, capability specs, open changes or test files the base has. It SHALL still read them all. A
base spec file, live or archived, that can't be read SHALL be an environment error that names its
path, never an empty or absent file.

#### Scenario: GATE-198 Archived changes add no git processes
- **WHEN** two projects differ only in that `main` has 3 archived changes in one and 60 in the
  other, each with a `tasks.md` and a `spec.md`, and `sj gate --base main` runs in both on a branch
  that only adds `notes.md`
- **THEN** both runs exit 0 with the same output and start the same number of git processes

#### Scenario: GATE-199 Capabilities, open changes and test files add no git processes
- **WHEN** two projects differ only in that `main` has 2 of each in one and 20 of each in the other:
  capability specs, approved open changes with an open task in `tasks.md`, and test files; and
  `sj gate --base main` runs in both on a branch that only adds `notes.md`
- **THEN** both runs exit 0 and start the same number of git processes

#### Scenario: GATE-200 A base spec path with spaces and accents is read
- **WHEN** a branch adds `MATH-002 Multiplies` in an open change, `main` then adds
  `MATH-002 Subtracts` in `specs/calcul été/spec.md`, and `sj gate --base main` runs
- **THEN** it exits 1 with a failure that names `MATH-002` and `specs/calcul été/spec.md`

#### Scenario: GATE-201 An unreadable base spec file is an environment error
- **WHEN** the git object of `specs/math/spec.md` on `main` is missing from the repository and
  `sj gate --base main` runs, and the same again with only the object of an archived change's
  `spec.md` missing
- **THEN** each run exits 2, names the path of the file it could not read, and prints no
  `gate:` line

#### Scenario: GATE-202 A large base is read whole
- **WHEN** one commit holds 2,000 files of 4 KB, an empty file and a 1 MB file, and one reader is
  asked for each in turn
- **THEN** it returns each file's committed content, byte for byte, without hanging

#### Scenario: GATE-203 The reader goes on after a file it can't read
- **WHEN** one commit holds `a.md`, `b.md` and `c.md`, the git object of `a.md` is corrupt and that
  of `b.md` is missing, and one reader is asked for the three in turn
- **THEN** the first two are errors that name `a.md` and `b.md`, and the third returns the content
  of `c.md`

#### Scenario: GATE-204 Test files on the base add no git processes to the test-drift check
- **WHEN** two projects differ only in that `main` has 2 test files in one and 20 in the other, the
  branch in both adds `MATH-002` in an open change with a `test(MATH-002): red` commit and a
  `feat(MATH-002): green` commit, and `sj gate --base main` runs in both
- **THEN** both runs exit 0 and start the same number of git processes

### Requirement: An unreadable base file is never taken for an absent one
When a file the base has can't be read from git, `sj audit`, `sj gate`, `sj verify` and
`sj ids rebase` SHALL stop with an environment error that names its path, never go on as if the base
didn't have it. A path the base doesn't have SHALL count as absent, and so SHALL a submodule
when these commands read the files of the base or of another commit, whatever globs match its path. The one exception is the specs of the `[shared]` submodule, which
`sj gate` and `sj verify` read from the commit recorded for it. Only reading decides: a file that isn't UTF-8 or isn't valid TOML is not an unreadable one.

#### Scenario: GATE-209 The audit stops at a base file it can't read
- **WHEN** a branch cuts the test in `tests/a.rs` from 2 assertions to 1 and adds a dependency to `Cargo.toml`, and `sj audit --base main` runs with only the git object of `main`'s `tests/a.rs` missing, and `sj audit --base main --registry` with only that of `main`'s `Cargo.toml` missing
- **THEN** each run exits 2, stderr names the file it could not read (`tests/a.rs`, then `Cargo.toml`), and stdout has no `audit:` line

#### Scenario: GATE-210 An unreadable specjutsu.toml on the base is an environment error
- **WHEN** a branch moves the spec root from `myspecs` to `other` and adds `MATH-002` in an open change, `main` then adds a comment to its `specjutsu.toml` (`spec_root = "myspecs"`) and its own `MATH-002` in `myspecs/specs/math/spec.md`, the git object of `main`'s `specjutsu.toml` is missing, and `sj ids rebase --base main --dry-run`, `sj gate --base main` and `sj verify --base main` run
- **THEN** each exits 2 and says on stderr that reading `specjutsu.toml` failed, and none prints `0 clashes`, a `gate:` line or a `verify:` line

#### Scenario: GATE-211 Files the base doesn't have are not errors
- **WHEN** `main` has no `specjutsu.toml`, its specs in `openspec/` and a submodule at `vendor`, a branch adds `specjutsu.toml` with `spec_root = "specs-new"`, moves `openspec` to `specs-new`, adds `tests/new.rs` with a test that has no assertion and moves the submodule to another commit, and `sj audit --base main` and `sj gate --base main` run
- **THEN** the audit exits 1 with `assertion-free-test` for `tests/new.rs` as its only problem, and the gate exits 1 with that as its only failure: it finds no scenario added or changed

#### Scenario: GATE-212 A base file that isn't UTF-8 or valid TOML is still read
- **WHEN** `main`'s `tests/a.rs` has a byte that isn't UTF-8 and a test with 2 assertions, `main`'s `specjutsu.toml` is the line `schema = `, its specs are in `specjutsu/`, a branch makes `tests/a.rs` UTF-8 with 1 assertion in that test, repairs `specjutsu.toml` with `spec_root = "other"` and moves `specjutsu` to `other`, and `sj audit --base main` and `sj gate --base main` run
- **THEN** each exits 1 with `weakened-test` for `tests/a.rs` (`2 → 1 assertions`) as its only problem

#### Scenario: GATE-213 A submodule that a suite's tests glob matches is skipped
- **WHEN** `main` has a submodule at `tests/vendor`, whose commit this repository doesn't have, a vitest suite has `tests = ["tests/**"]`, a branch only adds `notes.md`, and `sj gate --base main` runs; and when the branch then adds `MATH-002 Multiplies` in an open change, `main` adds its own `MATH-002 Subtracts`, and `sj ids rebase --base main --dry-run` runs
- **THEN** the gate exits 0, and the rebase exits 1 and prints `would renumber MATH-002 to MATH-003 (Multiplies)`

#### Scenario: GATE-214 The test-drift check skips a submodule
- **WHEN** `main` has a submodule at `tests/js/vendor`, which a vitest suite's `tests = ["tests/js/**"]` matches, a branch adds `MATH-002` in an open change with a cargo test in a `test(MATH-002): red` commit and its code in a `feat(MATH-002): green` commit, a second `test(MATH-002): red` commit only moves the submodule to another commit, a `chore: bump` commit moves it once more, and `sj gate --base main` runs
- **THEN** it exits 0 and prints no `test-edited` line

#### Scenario: GATE-215 An unreadable test file next to a submodule still stops the gate
- **WHEN** `main` has a test file `tests/a.test.ts` and a submodule at `tests/vendor`, both matched by a vitest suite's `tests = ["tests/**"]`, the git object of `main`'s `tests/a.test.ts` is missing, a branch only adds `notes.md`, and `sj gate --base main` runs
- **THEN** it exits 2, stderr names `tests/a.test.ts`, and stdout has no `gate:` line

### Requirement: The audit reads a branch's file that isn't UTF-8
`sj audit` and the gate's test checks SHALL read a changed file of the branch that isn't valid UTF-8
as they read the base's: decoded with replacement characters, never taken for a deleted file. That
SHALL hold for the test files they compare and for the manifests `--registry` checks. A file the
branch deleted SHALL still count as absent.

#### Scenario: GATE-216 A branch's test file that isn't UTF-8 is still compared
- **WHEN** `main`'s `tests/a.rs` is UTF-8 and has one test with 2 assertions, a branch rewrites it with a byte that isn't UTF-8 in a comment and the test unchanged, and `sj audit --base main` runs; and when the branch then cuts the test to 1 assertion, and `sj audit --base main` and `sj gate --base main` run
- **THEN** the first audit prints `audit: clean` and exits 0, and the audit and the gate after it each exit 1 with `weakened-test` for `tests/a.rs` (`2 → 1 assertions`) as their only problem

#### Scenario: GATE-217 A deleted test file is still reported
- **WHEN** `main`'s `tests/a.rs` has one test, `math_001_adds`, a branch deletes the file, and `sj audit --base main` and `sj gate --base main` run
- **THEN** each exits 1 with `removed-test` for `tests/a.rs` and `math_001_adds` as its only problem

#### Scenario: GATE-218 A dependency added to a manifest that isn't UTF-8 is checked
- **WHEN** `main`'s `pyproject.toml` has `dependencies = ["requests"]`, a branch adds `no-such-package` to it and a comment with a byte that isn't UTF-8, the registry answers 404 for `no-such-package`, and `sj audit --base main --registry` runs
- **THEN** it exits 1 with `unknown-package` for `no-such-package` as its only problem

### Requirement: The gate judges tests in files that aren't UTF-8
`sj gate` SHALL count, run and compare a scenario's tests in a branch's file that isn't valid UTF-8 as
in any other file, the check for untouched tests included.

#### Scenario: GATE-219 A scenario tested in a file that isn't UTF-8 is proven
- **WHEN** a branch adds `MATH-002 Multiplies` in an open change with its code, its only test is in a vitest suite's `tests/b.test.ts`, which has a comment with the byte E9, that test fails on `main`'s code and passes on the branch's, and `sj gate --base main` runs
- **THEN** it exits 0 and says `1 scenario proven`

#### Scenario: GATE-220 An untouched test in a file that isn't UTF-8 is recognised
- **WHEN** `main` has `MATH-001` with the test `MATH-001 adds` in a vitest suite's `tests/a.test.ts`, which has a comment with the byte E9, a branch modifies the scenario, leaves that file as it is and adds the test `MATH-001 adds negatives` in `tests/c.test.ts`, which fails on `main`'s code and passes on the branch's, and `sj gate --base main` runs
- **THEN** it exits 0 and prints `info    green-on-base MATH-001 adds (untouched; MATH-001 is proven by MATH-001 adds negatives)`

### Requirement: The audit stops at a branch's file it can't read
When a test file the branch changed is there but can't be read, `sj audit` SHALL stop with exit 2 and
an error that names the file, never go on as if the branch had deleted it or had not added it. With
`--registry` that SHALL hold for a manifest too. Another file that can't be read SHALL NOT stop it. A
path that now holds a folder, or lies under one the branch replaced with a file, SHALL count as
deleted.

#### Scenario: GATE-225 The audit names a branch's file it can't read
- **WHEN** `main` has `tests/a.test.ts` with one test, one branch edits that file, a second adds `tests/n.test.ts` whose only test asserts nothing, a third adds a dependency to `package.json`, the edited or added file can't be read, as in TRACE-043, and `sj audit --base main` runs on the first two and `sj audit --base main --registry` on the third
- **THEN** each exits 2, stderr says `cannot read` and names that file, and stdout has no `audit:` line and no `removed-test`

#### Scenario: GATE-226 A test folder replaced by a file is still reported
- **WHEN** `main`'s `tests/unit/a.rs` has one test, `math_001_adds`, a branch replaces the folder `tests/unit` with a file `tests/unit`, and `sj audit --base main` runs
- **THEN** it exits 1 with `removed-test` for `tests/unit/a.rs` and `math_001_adds` as its only problem

#### Scenario: GATE-227 An unreadable file that is no test doesn't stop the audit
- **WHEN** a branch adds `notes.md` and leaves an untracked `data.db` in the project's folder, `data.db` can't be read, as in TRACE-043, and `sj audit --base main` runs
- **THEN** it prints `audit: clean` and exits 0

### Requirement: Red-on-base lays a branch's file over whatever the base has at its path
For the red-on-base run, `sj gate` SHALL put each test or support file it overlays at its path in the
base checkout, also when the base has a submodule, a folder or a symbolic link at that path, or a file
or a link where the path needs a folder. It SHALL remove what is in the way from the checkout only: it
SHALL NOT follow a link the base has there, nor write or remove anything outside the checkout.

#### Scenario: GATE-221 A submodule replaced by a plain file is gated
- **WHEN** `main` has a submodule at `tests/vendor`, whose commit this repository doesn't have, and a `mul` that returns 0, a branch replaces the submodule with a file `tests/vendor` holding `12`, makes `mul` multiply and adds `MATH-002 Multiplies` in an open change with a cargo test that compares `mul(3, 4)` with that file's number and passes when it can't read the file, and `sj gate --base main`, `sj verify --base main` and `sj audit --base main` run in turn
- **THEN** the gate exits 0 and says `1 scenario proven (1 red:assert)`, the verify ends with `verify: ok`, and the audit prints `audit: clean`

#### Scenario: GATE-222 A file replaced by a submodule is gated
- **WHEN** `main` has a file at `tests/vendor`, a branch replaces it with a submodule whose commit this repository doesn't have and adds `MATH-002 Multiplies` in an open change with its code and a cargo test that doesn't compile on `main`, and `sj gate --base main`, `sj verify --base main` and `sj audit --base main` run in turn
- **THEN** the gate exits 0 and says `1 scenario proven (1 red:compile)`, the verify ends with `verify: ok`, and the audit prints `audit: clean`

#### Scenario: GATE-223 A folder replaced by a file, and a file by a folder, are gated
- **WHEN** `main` has the files `tests/a/old.txt` and `tests/b`, and a `mul` that returns 0, a branch deletes both, adds the files `tests/a` and `tests/b/new.txt`, each holding `12`, makes `mul` multiply and adds `MATH-002 Multiplies` in an open change with a cargo test that compares `mul(3, 4)` with both files' numbers and passes when it can't read one of them, and `sj gate --base main` runs
- **THEN** it exits 0 and says `1 scenario proven (1 red:assert)`

#### Scenario: GATE-224 The base run writes nothing through a link the base has
- **WHEN** `main` has a `mul` that returns 0 and tracks two symbolic links with absolute targets, `tests/data.txt` to a file outside the repository containing `precious` and `tests/data` to a folder outside it that holds only `keep.txt`, a branch replaces them with a file `tests/data.txt` and a folder `tests/data` holding `new.txt`, each file holding `12`, makes `mul` multiply and adds `MATH-002 Multiplies` in an open change with a cargo test that compares `mul(3, 4)` with both files' numbers and passes when it can't read one of them, and `sj gate --base main` runs
- **THEN** it exits 0 and says `1 scenario proven (1 red:assert)`, the file outside the repository still contains `precious`, and the folder outside it still holds only `keep.txt`

### Requirement: The gate judges shared scenarios against the base pin
`sj gate` SHALL read the base shared specs from the submodule commit that the merge base records,
at the path the merge base's `[shared]` table names, and the head shared specs from the
checked-out folder. An owned shared scenario that the branch newly owns or rewords SHALL need the
same proof as a local one, and SHALL count as the specification of the branch's source changes. A
new owned shared scenario without an ID SHALL fail as a local one does. Listing another capability
SHALL NOT by itself make its existing scenarios new. Moving the pin, and changing `.gitmodules` in a
project with `[shared]`, SHALL NOT be source changes. When the merge base has no `[shared]` table,
nothing in the shared specs SHALL count as new. A base commit that the submodule doesn't have SHALL
be an environment error. A shared scenario whose `[keep]` marker was removed by archiving SHALL NOT
count as modified. The base run and the test-drift replay SHALL each see a copy of the shared folder
as head has it.

#### Scenario: GATE-228 Existing shared scenarios are not new
- **WHEN** `AUTH-001` is tested on `main`, a branch leaves the pin alone and adds a tested local scenario with its code, and `sj gate --base main` runs
- **THEN** it passes and names `AUTH-001` in no failure

#### Scenario: GATE-229 A new pin's new scenario needs a test
- **WHEN** a branch moves the pin to a commit whose open change adds `AUTH-002`, and no test names it
- **THEN** `sj gate --base main` fails with `untested AUTH-002`

#### Scenario: GATE-230 A new pin's scenario is proven red on base
- **WHEN** a branch moves the pin to add `AUTH-002`, adds a test that fails on `main` and the source that makes it pass
- **THEN** `sj gate --base main` passes with `AUTH-002` as `red:assert` and no `unspecified` failure

#### Scenario: GATE-231 A reworded shared scenario needs a new proof
- **WHEN** a branch moves the pin to a commit that rewords `AUTH-001`, and its only test is unchanged
- **THEN** `sj gate --base main` fails with `green-on-base AUTH-001`

#### Scenario: GATE-232 A pin move that owns nothing new passes
- **WHEN** the repo lists `auth`, a branch only moves the pin to a commit that rewords `BILL-001`, and `sj gate --base main` runs
- **THEN** it passes with no `unspecified` failure

#### Scenario: GATE-233 Adopting shared specs needs no red run
- **WHEN** a project with no package `sources` adds the submodule, `.gitmodules`, the `[shared]` table and passing tests for `AUTH-001`, which `main`'s code already satisfies, on a branch
- **THEN** `sj gate --base main` passes with `AUTH-001` as `green:linked`

#### Scenario: GATE-234 A missing base commit is an environment error
- **WHEN** the submodule lacks the commit that the merge base records, and `sj gate --base main` runs
- **THEN** it exits 2 and names that commit and `git -C contract fetch`

#### Scenario: GATE-235 Archiving a keep scenario in the shared repo changes nothing
- **WHEN** a branch moves the pin from a commit with `AUTH-003 [keep]` in an open change to one that archived it without the marker
- **THEN** `sj gate --base main` doesn't list `AUTH-003` as added or modified

#### Scenario: GATE-236 The base run can read shared files
- **WHEN** a branch moves the pin to add `AUTH-002`, whose new test reads `contract/fixtures/token.json` and is already satisfied by `main`'s source
- **THEN** `sj gate --base main` fails with `green-on-base AUTH-002`

#### Scenario: GATE-237 The test-drift replay can read shared files
- **WHEN** the test for `AUTH-002` reads `contract/fixtures/token.json`, a later commit renames a variable in it after its `test(AUTH-002): red` commit, and `sj gate --base main` runs
- **THEN** no line reports that test as edited or weakened

#### Scenario: GATE-238 Renaming the shared folder hides nothing
- **WHEN** a branch moves the submodule from `contract` to `spec-contract`, updates `path`, and moves the pin to a commit that rewords `AUTH-001`, whose test is unchanged
- **THEN** `sj gate --base main` fails with `green-on-base AUTH-001`

#### Scenario: GATE-239 A new shared scenario without an ID fails
- **WHEN** a branch moves the pin to a commit that adds a scenario without an ID under `auth`
- **THEN** `sj gate --base main` fails with `unidentified`, naming its file under `contract`

#### Scenario: GATE-240 Listing another capability makes nothing new
- **WHEN** `main` lists `auth`, a branch adds `billing` to `capabilities` at the same pin, and no test names `BILL-001`
- **THEN** `sj gate --base main` passes with no `untested BILL-001`

### Requirement: A weakened test found on CI says how to reproduce it
When a test fails as `test-weakened` and `CI` or `GITHUB_ACTIONS` is `true`, the gate's fix line
SHALL also name those that are, say that the replayed test sees them, and show the local command
that sets them.

#### Scenario: GATE-241 The fix line names the CI variable and how to set it
- **WHEN** a test of TXT-002 fails as `test-weakened` under `sj gate --base main` with `GITHUB_ACTIONS=true` and `CI` unset
- **THEN** its `fix:` line ends with ``; this run set `GITHUB_ACTIONS=true`, which the replayed test sees: if it passes on your machine, reproduce it with `GITHUB_ACTIONS=true sj gate --base <base>` ``
- **THEN** with both variables unset, the `fix:` line ends at ``commit the change as `test(TXT-002): red` ``

#### Scenario: GATE-242 Both CI variables are named
- **WHEN** the same test fails with `CI=true` and `GITHUB_ACTIONS=true`
- **THEN** its `fix:` line ends with ``; this run set `CI=true GITHUB_ACTIONS=true`, which the replayed test sees: if it passes on your machine, reproduce it with `CI=true GITHUB_ACTIONS=true sj gate --base <base>` ``

#### Scenario: GATE-243 Only a variable set to true is named
- **WHEN** the same test fails with `CI=true` and `GITHUB_ACTIONS=1`
- **THEN** its `fix:` line ends with ``; this run set `CI=true`, which the replayed test sees: if it passes on your machine, reproduce it with `CI=true sj gate --base <base>` ``

### Requirement: The gate's Cargo runs get the cargo suites' env
The gate SHALL give its head, red-on-base and replayed Cargo builds and test runs the `env` of
the `cargo` suites. In the red-on-base and replayed runs, the gate's own build folder SHALL win
over a `CARGO_TARGET_DIR` set there.

#### Scenario: GATE-244 The head and base runs get the env
- **WHEN** the `cargo` suite has `env = { GREETING = "hi", CARGO_TARGET_DIR = "suite-target" }`, a change adds FOO-001 whose test uses `env!("GREETING")` and asserts a function returns 2, the function returns 1 on `main` and 2 on the branch, and `sj gate --base main` runs with `GREETING` unset
- **THEN** the gate passes and reports FOO-001 as `red:assert`
- **AND** the head run builds in `suite-target/` and the base run in `target/sj-base`

#### Scenario: GATE-245 The replayed test gets the env
- **WHEN** the `cargo` suite has `env = { GREETING = "hi" }`, FOO-001's test asserts that `std::env::var("GREETING")` is `hi` and that a function returns 2, the function returns 1 on `main` and 2 on the branch, its `feat(FOO-001): green` commit edits the test without weakening it, and `sj gate --base main` runs with `GREETING` unset
- **THEN** the gate passes with no `test-weakened` line

### Requirement: A scenario merged ahead of its code waits for it
A scenario of the local spec root SHALL be **unfinished** on the merge base when, there, an open
change adds it, or modifies it so that it differs from the merge base's `specs/` as the gate
compares scenarios, its text without the ID isn't a scenario without an ID there (GATE-036), no
checked task of that change's `tasks.md` names its ID, and that change isn't finished there: its
`tasks.md` is missing, holds no task or holds an unchecked one. An unfinished scenario SHALL also
be **waiting for its code** when that `tasks.md` has an unchecked task naming its ID.

A scenario that such a change holds without an ID on the merge base SHALL be unfinished too, under
the ID it has at head, when its text without the ID is the same at head, the merge base's `specs/`
has no scenario with that text, and the change isn't finished there. It is never waiting.

`sj gate` and `sj verify` SHALL classify an unfinished scenario as **added** when the merge base's
`specs/` lacks its ID, otherwise as **modified**, once the branch takes it on while it still
exists at head: a checked task of that change at head names it, or the branch archives that
change. A test linked to it that is new or edited since the merge base SHALL take it on too, but
only when it is waiting for its code. Until then they SHALL classify it by comparing base and
head, so a branch that leaves the change alone is not blocked.

#### Scenario: GATE-246 A scenario merged ahead of its code is proven as added
- **WHEN** `main` holds open change `add-math` adding `MATH-001` (`add(2, 3)` is 5) with unchecked task 1.1 naming it, unchecked task 1.2 naming no scenario and no `add` function, and branch `feature` adds `add` and the test `math_001_adds` under `tests/`, checks task 1.1, and runs `sj gate --base main --json`
- **THEN** the gate passes, `changes` has `MATH-001` as `added`, and `proven` lists it with `"red": "red:compile"`

#### Scenario: GATE-247 A waiting scenario's test must fail on base
- **WHEN** `main` holds open change `add-math` adding `MATH-001` with unchecked task 1.1 naming it and an `add` function that already works, and `feature` adds only the passing test `math_001_adds`
- **THEN** the gate fails with reason `green-on-base MATH-001 math_001_adds`

#### Scenario: GATE-248 Ticking a waiting scenario's task without a test fails
- **WHEN** `main` holds the waiting `MATH-001` and `feature` checks task 1.1 and adds no test
- **THEN** the gate fails with reason `untested MATH-001`

#### Scenario: GATE-249 A branch that leaves a waiting change alone is not blocked
- **WHEN** `main` holds the waiting `MATH-001` and `feature` only edits `README.md`
- **THEN** the gate passes and `changes` in `--json` doesn't list `MATH-001`

#### Scenario: GATE-250 A waiting modified scenario must fail on base
- **WHEN** `main`'s `specs/` has `MATH-002` (`mul(2, 3)` is 5) with the passing test `math_002_muls`, open change `triple` modifies it to say 6 with unchecked task 1.1 naming it, and `feature` checks task 1.1 and changes neither test nor code
- **THEN** the gate fails with reason `green-on-base MATH-002 math_002_muls`

#### Scenario: GATE-251 Archiving the change in the same branch still takes it on
- **WHEN** `main` holds the waiting `MATH-001` with task 1.1 as `add-math`'s only task, and `feature` checks task 1.1 and archives `add-math` with `sj spec archive`, adding no test
- **THEN** the gate fails with reason `untested MATH-001`

#### Scenario: GATE-252 A task checked on the merge base leaves its scenario implemented
- **WHEN** `main` holds open change `add-math` with task 1.1 checked, a working `add` function and no test, and `feature` adds the passing test `math_001_adds`
- **THEN** the gate passes and `proven` lists `MATH-001` with `"red": "green:linked"`

#### Scenario: GATE-253 An unchanged copy in a waiting change is not waiting
- **WHEN** `main`'s `specs/` has `MATH-002` with a passing test, open change `triple` copies it unchanged under `## MODIFIED Requirements` with unchecked task 1.1 naming it and unchecked task 1.2 naming no scenario, and `feature` checks task 1.1
- **THEN** the gate passes and `changes` in `--json` doesn't list `MATH-002`

#### Scenario: GATE-254 Force-archiving a waiting change still takes it on
- **WHEN** `main` holds the waiting `MATH-001`, and `feature` runs `sj spec archive add-math --force` with task 1.1 unchecked and adds no test
- **THEN** the gate fails with reason `untested MATH-001`

#### Scenario: GATE-255 Giving an existing scenario its ID in a waiting change is not waiting
- **WHEN** `main`'s `specs/` has `Adds two numbers` without an ID, open change `number` modifies its requirement only to give it the ID `MATH-001`, with unchecked task 1.1 naming it and unchecked task 1.2 naming no scenario, and `feature` checks task 1.1
- **THEN** the gate passes and `changes` in `--json` doesn't list `MATH-001`

#### Scenario: GATE-278 Naming and ticking a task in one branch without a test fails
- **WHEN** `main` holds open change `add-math` adding `MATH-001` with unchecked tasks `1.1 Add`, which names no scenario, and `1.2 Docs (no-scenario: docs)`, and no `add` function, and branch `feature` changes task 1.1 to `- [x] 1.1 Add (MATH-001)`, adds no test, and runs `sj gate --base main --json`
- **THEN** the gate fails with reason `untested MATH-001`, and `changes` has `MATH-001` as `added`

#### Scenario: GATE-279 Naming, ticking and archiving in one branch fails an untested scenario
- **WHEN** `main` holds open change `add-math` adding `MATH-001` (`add(2, 3)` is 5) and `MATH-002` (`sub(5, 3)` is 2), whose `tasks.md` holds only `- [ ] T001 Build it` and whose `legacy-tasks.txt` holds `T001 Build it`, and neither function, and `feature` adds `add` and `sub` and the test `math_001_adds`, changes the task to `- [x] T001 Build it (MATH-001, MATH-002)`, and archives `add-math` with `sj spec archive`
- **THEN** the gate fails with reason `untested MATH-002` and no warning starts with `gap MATH-002`
- **AND** `changes` has `MATH-001` as `added`, and `proven` lists it with `"red": "red:compile"`

#### Scenario: GATE-281 Archiving a change whose tasks name no scenario takes its scenarios on
- **WHEN** `main` holds open change `add-math` adding `MATH-001` with `- [ ] 1.1 Add`, which names no scenario, as its only task, and `feature` runs `sj spec archive add-math --force` and adds no test
- **THEN** the gate fails with reason `untested MATH-001`

#### Scenario: GATE-282 Archiving a change with no tasks file takes its scenarios on
- **WHEN** `main` holds open change `add-math` adding `MATH-001` with no `tasks.md`, and `feature` runs `sj spec archive add-math --force` and adds no test
- **THEN** the gate fails with reason `untested MATH-001`

#### Scenario: GATE-283 A modified scenario named and ticked in one branch must fail on base
- **WHEN** `main`'s `specs/` has `MATH-002` (`mul(2, 3)` is 5) with the passing test `math_002_muls`, open change `triple` modifies it to say 6 with unchecked tasks `1.1 Triple`, which names no scenario, and `1.2 Docs (no-scenario: docs)`, and `feature` changes task 1.1 to `- [x] 1.1 Triple (MATH-002)` and changes neither test nor code
- **THEN** the gate fails with reason `green-on-base MATH-002 math_002_muls`

#### Scenario: GATE-284 A new test alone doesn't take on a scenario no task named
- **WHEN** in mode `guided`, `main` holds open change `add-math` adding `MATH-001` with unchecked tasks `1.1 Add`, which names no scenario, and `1.2 Docs (no-scenario: docs)`, and an `add` function that already works, and `feature` changes task 1.1 to `- [ ] 1.1 Add (MATH-001)`, leaving it unchecked, and adds the passing test `math_001_adds`
- **THEN** the gate passes and `proven` lists `MATH-001` with `"red": "green:linked"`

#### Scenario: GATE-285 Archiving a change that was finished on the merge base takes nothing on
- **WHEN** in mode `guided`, `main` holds open change `add-math` adding `MATH-001` with `- [x] 1.1 Add`, which names no scenario, as its only task, a working `add` function and no test, and `feature` runs `sj spec archive add-math --force`
- **THEN** the gate passes with the warning `gap MATH-001 Adds two numbers`, and `changes` doesn't list `MATH-001`

#### Scenario: GATE-286 A scenario given its ID, named and ticked in one branch must be proven
- **WHEN** in mode `guided`, `main` holds open change `add-math` adding `Adds two numbers` (`add(2, 3)` is 5) and `Subtracts` (`sub(5, 3)` is 2), neither with an ID, with `- [ ] 1.1 Add` as its only task, and neither function, and `feature` gives them the IDs `MATH-001` and `MATH-002`, changes the task to `- [x] 1.1 Add (MATH-001, MATH-002)`, adds `add`, `sub` and the test `math_001_adds`, and archives `add-math` with `sj spec archive`
- **THEN** the gate fails with reason `untested MATH-002`, and `changes` has `MATH-001` as `added`

#### Scenario: GATE-287 Giving the scenarios of an open change their IDs takes nothing on
- **WHEN** in mode `guided`, `main` holds the change `add-math` of GATE-286, and `feature` only gives its scenarios the IDs `MATH-001` and `MATH-002` and changes the task to `- [ ] 1.1 Add (MATH-001, MATH-002)`, leaving it unchecked
- **THEN** the gate passes, and `changes` lists neither `MATH-001` nor `MATH-002`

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

#### Scenario: GATE-301 An unchanged testDir keeps the setting
- **WHEN** the merge base's accepting `playwright` suite of `apps/app` has no `tests` and `testDir: "./smoke"`, and the change adds a `timeout` to `playwright.config.ts` and adds CHAT-002 with its only test in `apps/app/smoke/chat.spec.ts`, with no exemption
- **THEN** the gate passes with no `allow-unverifiable-added` line, and CHAT-002's `unverifiable` line is a warning

#### Scenario: GATE-302 Writing out the default glob is new
- **WHEN** the merge base's accepting `playwright` suite of `apps/app` has no `tests` and no `testDir`, and the change gives it `tests = ["apps/app/e2e/**/*.spec.ts"]`, with no exemption
- **THEN** the gate fails with `allow-unverifiable-added apps/app:playwright`

#### Scenario: GATE-303 A linked playwright.config is followed at the merge base
- **WHEN** the merge base's accepting `playwright` suite of `apps/app` has no `tests`, `apps/app/playwright.config.ts` is a symbolic link to `../../playwright.shared.ts` with `testDir: "./smoke"`, and the change replaces the link with a file that has `testDir: "./e2e"`, with no exemption
- **THEN** the gate fails with `allow-unverifiable-added apps/app:playwright`
- **AND** a change that leaves the link and its target alone and adds CHAT-002 with its only test in `apps/app/smoke/chat.spec.ts` passes with no `allow-unverifiable-added` line

### Requirement: A scenario of an open change that no task names fails the gate
For each change open in the spec root at head whose `tasks.md` holds at least one task,
`sj gate --base` SHALL report `uncovered <ID> (<change>)` for every scenario that
`sj spec check <change>` lists as uncovered, followed by the fix line
`fix: name <ID> in a task of <spec_root>/changes/<change>/tasks.md`. The report SHALL be a
failure, or a warning in mode `advisory` or with `[gate] uncovered = "warn"`. It SHALL cover a
change that was already open on the base branch, and a scenario copied unchanged into a
`## MODIFIED Requirements` block. Neither `legacy-tasks.txt` nor `trace-baseline.txt` SHALL excuse
it. A change with no task SHALL get no `uncovered` line.

#### Scenario: GATE-265 An unnamed scenario of a change already on main fails the gate
- **WHEN** `main` holds open change `add-login` under `specjutsu/changes/`, whose delta adds
  `AUTH-001` and `AUTH-002` and whose `tasks.md` holds only `- [ ] 1.1 Sign in (AUTH-001)`,
  `specjutsu.toml` has no `[gate]` table, branch `feature` changes only `README.md`, and
  `sj gate --base main` runs in mode `guided`
- **THEN** it exits 1 and prints `fail    uncovered AUTH-002 (add-login)` followed by
  `        fix: name AUTH-002 in a task of specjutsu/changes/add-login/tasks.md`, and no line
  contains `uncovered AUTH-001`
- **AND** after the task is changed to `- [ ] 1.1 Sign in (AUTH-001, AUTH-002)` and committed, the
  gate in mode `guided` prints no line containing `uncovered` and exits 0

#### Scenario: GATE-266 Advisory mode and the setting make uncovered a warning
- **WHEN** the branch of GATE-265 runs `sj gate --base main` once in mode `advisory`, and once in
  mode `guided` with `[gate] uncovered = "warn"` in `specjutsu.toml`
- **THEN** both runs exit 0 and print `warn    uncovered AUTH-002 (add-login)` followed by
  `        fix: name AUTH-002 in a task of specjutsu/changes/add-login/tasks.md`

#### Scenario: GATE-267 Only a change with a task is reported, and each change has its own line
- **WHEN** `main` holds the change `add-login` of GATE-265, open change `add-logout`, whose delta
  adds `AUTH-003`, with no `tasks.md`, open change `add-search`, whose delta adds `SEARCH-001`,
  with a `tasks.md` that holds no checkbox line, and open change `add-reset`, whose delta adds
  `AUTH-004` and whose `tasks.md` holds only `- [ ] 1.1 Reset (no-scenario: later)`, branch
  `feature` changes only `README.md`, and `sj gate --base main` runs in mode `guided`
- **THEN** it exits 1 and the only lines containing `uncovered` are
  `fail    uncovered AUTH-002 (add-login)` and `fail    uncovered AUTH-004 (add-reset)`, each
  followed by a fix line naming its own change's `tasks.md`

#### Scenario: GATE-270 Legacy tasks and a trace baseline don't excuse an uncovered scenario
- **WHEN** `main` holds open change `001-history`, whose delta adds `HISTORY-001`, whose
  `tasks.md` holds only `- [ ] T001 Ship it` and whose `legacy-tasks.txt` holds `T001 Ship it`,
  `sj trace --write-baseline` has been run and committed, branch `feature` changes only
  `README.md`, and `sj gate --base main` runs in mode `guided`
- **THEN** it exits 1 and prints `fail    uncovered HISTORY-001 (001-history)`

### Requirement: An unidentified scenario's failure says how to fix it
Under each `unidentified` failure `sj gate` SHALL print the fix line
`fix: give the scenario an ID in its heading; sj ids --write does it for this project's own specs`.

#### Scenario: GATE-268 An unidentified scenario is told how to get an ID
- **WHEN** a branch adds change `add-revocation` whose delta holds `#### Scenario: Revoked token`
  with no ID, and `sj gate --base main` runs
- **THEN** it exits 1 and prints a line starting `fail    unidentified Revoked token (` followed by
  `        fix: give the scenario an ID in its heading; sj ids --write does it for this project's own specs`
- **AND** after `sj ids --write` is run and committed, the gate prints no line containing
  `unidentified`

### Requirement: An accepted unverifiable test is not evidence
When an evidence test of a scenario is unverifiable on base and accepted, the gate SHALL NOT
report the scenario as `green:keep` or `green:linked`. A passing scenario with such a test and no
evidence test that is red on base SHALL NOT be listed in `proven`; the pass line SHALL count it
as unverifiable, and the PR comment SHALL show its evidence as `unverifiable` in the scenario
table, with no fix hint and not under `Kept behaviour`.

#### Scenario: GATE-271 A skipped suite's accepted keep test is not green:keep
- **WHEN** the merge base's Playwright suite has `red_on_base = "skip"` and `allow_unverifiable = true`, the change adds `[keep]` scenario CHAT-002 with its only test in that suite, the test passes at head, and `sj gate` runs
- **THEN** it prints `gate: pass — no scenario proven; 1 unverifiable` and the `warn    unverifiable CHAT-002 …` line, and `proven` in the JSON output doesn't list CHAT-002
- **AND** it prints the same pass line when CHAT-002 is not `[keep]`

#### Scenario: GATE-272 One unverifiable test is enough to lose green:keep
- **WHEN** `[keep]` scenario PAY-012 has one test that passes on base and at head and one unverifiable test that passes at head, and the gate runs with `--allow-unverifiable`
- **THEN** the gate passes, `proven` doesn't list PAY-012, its evidence is `unverifiable`, and the pass line is `gate: pass — no scenario proven; 1 unverifiable`

#### Scenario: GATE-273 An accepted unverifiable test is not green:linked
- **WHEN** an implemented scenario has one test that passes on base and at head and one accepted unverifiable test that passes at head
- **THEN** the gate passes, `proven` doesn't list it, and its evidence is `unverifiable`, not `green:linked`

#### Scenario: GATE-274 The PR comment doesn't list an unverifiable keep scenario as kept
- **WHEN** `sj gate --format markdown` reports `[keep]` scenario CHAT-002 whose only test is accepted as unverifiable
- **THEN** the scenario table has a CHAT-002 row with evidence `unverifiable` and an empty fix column, and there is no `Kept behaviour` heading
- **AND** the row reads the same, and never `green (exempt)`, when CHAT-002 is not `[keep]`

#### Scenario: GATE-275 A red test still proves a scenario with an unverifiable one
- **WHEN** a scenario has one test that fails an assertion on base and passes at head, and one accepted unverifiable test that passes at head
- **THEN** the gate passes it as `red:assert` with the pass line `gate: pass — 1 scenario proven (1 red:assert)`

#### Scenario: GATE-277 The pass line counts proven and unverifiable scenarios together
- **WHEN** one added scenario has a test that fails an assertion on base and passes at head, a different added scenario has only an accepted unverifiable test that passes at head, and the gate runs
- **THEN** the pass line is `gate: pass — 1 scenario proven (1 red:assert); 1 unverifiable`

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

### Requirement: Each test has its own base result
The gate SHALL judge each target test by its own base result, test-drift replay and untouched
status, even when another test of the same
scenario, in another file, has the same name. A same-named test in a running suite SHALL NOT stop
a skipped suite's test being accepted. A name shared by several skipped suites is still a warning
only when every one of them accepts (GATE-258).

#### Scenario: GATE-304 A running suite's result doesn't replace a skipped test's
- **WHEN** the Vitest suite of `apps/api` runs on base, the Playwright suite of `apps/app` has `red_on_base = "skip"`, `reason = "needs staging API"` and no `allow_unverifiable`, the change adds CHAT-002 with a test `sends a message` in each, both pass at head, and the Vitest one fails its assertion on base
- **THEN** the gate fails with `unverifiable CHAT-002 sends a message (needs staging API)`
- **AND** when the Vitest test passes on base instead, the gate fails with one `green-on-base CHAT-002 sends a message` line and that `unverifiable` line
- **AND** when the Vitest test fails on base and the merge base's Playwright suite accepts, the gate passes, that line is a warning and CHAT-002 is proven `red:assert`

#### Scenario: GATE-305 Same-named tests that all fail on base prove the scenario
- **WHEN** two Vitest suites, `apps/api` listed first and `apps/app`, each have a CHAT-002 test `sends a message`, and both fail their assertion on base and pass at head
- **THEN** the gate passes and CHAT-002 is proven `red:assert`

#### Scenario: GATE-306 A same-named passing test doesn't hide a weakened one
- **WHEN** two Vitest suites, `apps/api` listed first and `apps/app`, each have a CHAT-002 test `sends a message`, both committed as `test(CHAT-002): red`, the `apps/api` one is then weakened so that it passes at head while its committed version fails on head's code, and the `apps/app` one is unedited and passes on head's code
- **THEN** the gate fails with one `test-weakened CHAT-002 sends a message` line

#### Scenario: GATE-307 A new test isn't untouched because a same-named one is
- **WHEN** the change rewords AUTH-005, whose unedited test `refreshes` in `apps/api` passes on base, adds `rejects expired`, which fails on base and passes at head, and adds another test `refreshes` with a different body in `apps/app`, which passes on base
- **THEN** the gate fails with one `green-on-base AUTH-005 refreshes` line, and still reports the `apps/api` test as `untouched`
- **AND** when the only red test is instead the new `refreshes` in `apps/app`, with no `rejects expired`, the gate passes AUTH-005 `red:assert` and reports the `apps/api` test as `untouched`

#### Scenario: GATE-308 A running suite's green result isn't replaced by another's red one
- **WHEN** two Vitest suites, `apps/api` listed first and `apps/app`, each have a CHAT-002 test `sends a message`, the `apps/api` one passes on base and the `apps/app` one fails its assertion on base
- **THEN** the gate fails with one `green-on-base CHAT-002 sends a message` line

#### Scenario: GATE-309 A running cargo test doesn't replace a skipped one's line
- **WHEN** two `cargo` packages each have a MATH-001 test `math_001_adds`, one package's suite has `red_on_base = "skip"` with `reason = "needs staging"`, and the other's test fails its assertion on base, and both pass at head
- **THEN** the gate fails with `unverifiable MATH-001 math_001_adds (needs staging)`

### Requirement: An archive takes on by text only what specs holds
When the branch archives a change, a scenario that the change held without an ID on the merge base
(GATE-286) SHALL be taken on through that archive only under an ID that a scenario in `specs/`
has at head. An ID that only another change's copy has for the same name and steps, in that
change's folder under `changes/`, SHALL NOT be taken on through it. Which IDs a scenario without
an ID is matched to, and what a checked task takes on, SHALL stay as GATE-286 says.

#### Scenario: GATE-310 Archiving one of two changes with the same scenario takes on only its own
- **WHEN** on `main` the open changes `add-math` and `more-math` each add the scenario
  `Adds two numbers` with no ID and the same steps, with no test; the branch gives them the IDs
  MATH-001 and MATH-003, checks a task of `add-math` naming MATH-001, names MATH-003 in an
  unchecked task of `more-math`, adds `add` and a test of MATH-001 that fails on `main`, and archives
  `add-math`
- **THEN** in guided mode `sj gate --base main` passes with MATH-001 proven, and no failure names
  MATH-003

#### Scenario: GATE-311 Each of two changes with the same scenario is held to its own tick
- **WHEN** the branch of GATE-310 archives nothing and instead also checks the task of
  `more-math` that names MATH-003
- **THEN** `sj gate --base main` fails with `untested MATH-003`, and no failure is
  `untested MATH-001`

#### Scenario: GATE-313 A scenario given its ID after the archive is still taken on
- **WHEN** `main` holds the open change `add-math`, which adds the scenario `Adds two numbers`
  with no ID and no test; the branch checks its task, archives `add-math` with `--force`, then
  runs `sj ids --write`, which writes MATH-001 to `specs/` only
- **THEN** `sj gate --base main` fails with `untested MATH-001`

### Requirement: The gate says how to fix a test that passes on base
`sj gate` SHALL print, under each `fail    green-on-base <ID> <test>` line, the line
`        fix: the test passes on the base code: make it check the new behaviour, or mark <ID> [keep] if its behaviour is unchanged`.
The `info    green-on-base` line of an untouched test (GATE-081) SHALL have no `fix:` line.

#### Scenario: GATE-312 A green-on-base failure has a fix line naming keep
- **WHEN** `main` holds MATH-002 in `specs/` with the passing test `math_002_muls`, and an open
  change that modifies MATH-002 with an unchecked task naming it; the branch only checks that task
- **THEN** `sj gate --base main` prints `fail    green-on-base MATH-002 math_002_muls` and, on the
  next line,
  `        fix: the test passes on the base code: make it check the new behaviour, or mark MATH-002 [keep] if its behaviour is unchanged`

### Requirement: Each Cargo test has its own head result
A same-named Cargo test in another package, test target or module file SHALL NOT stand in, at
head, for a Cargo test of a scenario the change adds, modifies or implements whose file a test
target builds. When such a test shares its function name with another Cargo test of the project,
or with another result of the head run, the gate SHALL run the test's own target again by itself
and take the test's result from that run, among the results of that name the test's own file can
have printed: the one at the file's module path and those in its inline modules. When there are
several and they differ, a failed one SHALL be its result, then one that did not run. A test that
run has no such result for, or whose target Cargo refuses to run because its `required-features`
are not on, SHALL be `not-run`. A test in a file that no test target builds, such as a unit test
in `src/`, SHALL keep its result from the head run, looked up by name.

#### Scenario: GATE-314 A same-named passing test doesn't hide a failing one at head
- **WHEN** a change adds AUTH-004 with test `works` in `tests/a.rs`, which passes at head, and AUTH-005 with test `works` in `tests/b.rs`, which fails at head, and both fail their assertion on base
- **THEN** the gate fails with `failing AUTH-005 works` and reports no `failing AUTH-004`
- **AND** the same holds when the two tests are in `tests/it/a.rs` and `tests/it/b.rs`, modules of one test target
- **AND** the same holds when they are in `tests/it.rs` of two workspace packages, `crates/a` and `crates/b`
- **AND** in that two-package case, when the `cargo` suites' `env` has `CARGO_TARGET_DIR = "suite-target"`, the gate leaves no `suite-target` folder in `crates/a` or `crates/b`

#### Scenario: GATE-315 Same-named tests that all pass at head pass the gate
- **WHEN** a change adds AUTH-004 with test `works` in `tests/a.rs` and AUTH-005 with test `works` in `tests/b.rs`, and both fail their assertion on base and pass at head
- **THEN** the gate passes with `gate: pass — 2 scenarios proven (2 red:assert)`
- **AND** the gate passes with `gate: pass — 1 scenario proven (1 red:compile)` when the change adds only AUTH-004, with test `works` in `mod small` of `tests/it/auth.rs`, `mod large` of that file has a test `works` linked to no scenario, both call a function that is new on the branch, and both pass at head
- **AND** when the change adds only AUTH-004, whose test `works` in `tests/a.rs` fails its assertion on base, passes at head and then appends a line to a marker file, and a linked git worktree of the repository lies under the project root at `.claude/worktrees/x`, holding its own copy of `tests/a.rs`, the gate passes and the marker file has one line

#### Scenario: GATE-316 A unit test inside src keeps its head result
- **WHEN** a change adds AUTH-004 with test `works` in `mod tests` of `src/lib.rs`, which passes at head
- **THEN** the gate's only problem is `unverifiable AUTH-004 works (inline test; move it to tests/ so it can run on base)`, with no `not-run` or `failing` line

#### Scenario: GATE-317 A same-named passing test doesn't stand in for one that did not run
- **WHEN** a change adds AUTH-004 with test `works` in `tests/a.rs`, which passes at head, and AUTH-005 with test `works` in `tests/b.rs`, which is marked `#[ignore]`
- **THEN** the gate fails with `not-run AUTH-005 works` and reports no `not-run AUTH-004`
- **AND** the gate fails with `not-run AUTH-005 works` when that test is not ignored, but `Cargo.toml` declares the target `b` with `required-features = ["extra"]`, a feature that is off, so Cargo doesn't run it
- **AND** the gate fails with `not-run AUTH-005 works` when AUTH-005's `works` is in `tests/it/main.rs` under `#[cfg(any())]`, so it is compiled out, and `tests/it/child.rs`, a module of that target, has a test `works`, linked to no scenario, which passes
- **AND** the gate fails with `not-run AUTH-005 works` when AUTH-005's `works` is in `tests/b.rs` of `crates/b` under `#[cfg(any())]`, so it is compiled out, and `crates/a`, a workspace member that `specjutsu.toml` doesn't list, has a passing test `works` in `tests/a.rs`

#### Scenario: GATE-318 An integration test doesn't stand in for a same-named unit test
- **WHEN** a change adds AUTH-004 with test `works` in `mod tests` of `src/lib.rs`, which passes at head, and `tests/z.rs` has a test `works`, linked to no scenario, which fails at head
- **THEN** the gate reports no `failing AUTH-004` and no `not-run AUTH-004`
- **AND** the same holds when the package has no library and the linked `works` is in `mod tests` of `src/main.rs`

#### Scenario: GATE-319 A root test and an inline module's same-named test both count
- **WHEN** a change adds AUTH-004 with test `works` at the root of `tests/a.rs`, which passes at head, and AUTH-005 with test `works` in `mod m` of that file, which fails at head, and the tests run on one thread
- **THEN** the gate fails with `failing AUTH-005 works`
- **AND** when AUTH-005's `m::works` instead passes on base and at head, and AUTH-004's `works` fails its assertion on base, the gate fails with `green-on-base AUTH-005 works`

### Requirement: A file module's test is not the target file's
Within one test binary, on base, in the test-drift replay and at head, the gate SHALL NOT take
the result of a same-named test in a module that is a file of its own (`tests/sub.rs`,
`tests/sub/mod.rs`) for a test in a file that is its own test target (`tests/a.rs`), at its root
or in an inline module, when the binary printed a result of that name for the target file.

#### Scenario: GATE-320 A file module's same-named test doesn't stand in for the target file's
- **WHEN** a change adds AUTH-005 with test `works` in `tests/a.rs`, which fails at head, `tests/a.rs` has `mod sub;`, and `tests/sub/mod.rs` has a test `works`, linked to no scenario, which passes at head
- **THEN** the gate fails with `failing AUTH-005 works`
- **AND** when AUTH-005's `works` instead passes on base and at head, and `sub::works` fails its assertion on base and passes at head, the gate fails with `green-on-base AUTH-005 works`
- **AND** when AUTH-005's `works` instead fails its assertion on base and passes at head, and `sub::works` passes on base and at head, the gate passes and the ledger's `passed` record for AUTH-005 has the test `works`, not `sub::works`
- **AND** when AUTH-005's `works` is instead in `mod tests` of `tests/a.rs` and fails at head, and `sub::works` passes at head, the gate fails with `failing AUTH-005 works`
