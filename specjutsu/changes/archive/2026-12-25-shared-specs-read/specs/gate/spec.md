## ADDED Requirements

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

## MODIFIED Requirements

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
