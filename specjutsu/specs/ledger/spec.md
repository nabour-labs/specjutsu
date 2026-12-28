# ledger Specification

## Purpose
Keep a local, append-only record of every `sj test` run, so it is possible to show which scenarios had a failing test before a passing one, and on which code.

## Requirements

### Requirement: Every test run is recorded
Each `sj test` run SHALL append one record per test that ran to the ledger under `.specjutsu/ledger/` in the project root. Every record SHALL hold the run ID, a timestamp, the git tree hash of the working tree at the time of the run, the test path, the scenario IDs the test maps to, and the result: `passed`, `failed`, `ignored` or `build-failed`.

#### Scenario: LEDGER-001 A run appends one record per test
- **WHEN** `sj test` runs three tests
- **THEN** three records are appended to the ledger
- **AND** all three share one run ID, timestamp and tree hash
- **AND** each holds its own test path, scenario IDs and result

#### Scenario: LEDGER-002 Records accumulate across runs
- **WHEN** `sj test` is run twice
- **THEN** the ledger holds the records of both runs
- **AND** the records of the first run are unchanged

### Requirement: A build failure is recorded against the tests in scope
When the build fails, the run SHALL record a `build-failed` record for each test the run selected that can be found in source, so a compile failure counts as red.

#### Scenario: LEDGER-003 A compile failure records build-failed for the scoped tests
- **WHEN** `sj test AUTH-003` fails to compile and one test in source maps to AUTH-003
- **THEN** the ledger gains one `build-failed` record for that test with AUTH-003

### Requirement: The tree hash identifies the code that ran
The tree hash SHALL identify the working tree's contents, including uncommitted and untracked files that git does not ignore, and SHALL leave out the project's own `.specjutsu/ledger/` folder and `.specjutsu/coverage-map.json` whether or not git ignores them. Computing it SHALL NOT change the user's index, staged changes or working tree.

#### Scenario: LEDGER-004 Uncommitted edits change the tree hash
- **WHEN** `sj test` runs, a source file is edited without committing, and `sj test` runs again
- **THEN** the two runs record different tree hashes

#### Scenario: LEDGER-005 Recording leaves the index untouched
- **WHEN** `sj test` runs in a repository with some changes staged and some unstaged
- **THEN** after the run, `git status` shows exactly the same staged and unstaged changes as before

#### Scenario: LEDGER-023 Red then green without a code change is not proven when the ledger isn't ignored
- **WHEN** `.gitignore` doesn't cover `.specjutsu/`, `sj test` fails FOO-001 because of a file outside the repository, and `sj test` passes once that file is removed, with no edit in between
- **THEN** both runs record the same tree hash, and `sj ledger FOO-001` prints `open    FOO-001  latest passed`

#### Scenario: LEDGER-024 A committed ledger or a project in a subfolder doesn't change the hash
- **WHEN** `runs.jsonl` grows after it was committed, or belongs to a project in the subfolder `app/` of the git repository
- **THEN** the project's tree hash is the same before and after

### Requirement: Recording can be turned off
`sj test --no-ledger` SHALL run the tests without writing to the ledger. Outside a git repository `sj test` SHALL still run the tests, and SHALL skip recording with a warning instead of failing.

#### Scenario: LEDGER-006 --no-ledger writes nothing
- **WHEN** `sj test --no-ledger` runs
- **THEN** the ledger is unchanged

#### Scenario: LEDGER-007 Outside git, tests run and recording is skipped
- **WHEN** `sj test` runs in a Cargo project that is not a git repository
- **THEN** the tests run and the exit code reflects their results
- **AND** a warning says the run was not recorded

### Requirement: The ledger reports red-before-green per scenario
`sj ledger` SHALL report, for each scenario ID in the ledger, its latest result and whether red-before-green is proven. Records that share a run ID and a tree hash are one run. It is proven when a run with a `failed` or `build-failed` record for the scenario comes before a run that holds a `passed` record for it and leaves its latest result `passed`, on a different tree hash. `sj ledger ID` SHALL report only that scenario.

#### Scenario: LEDGER-008 Red then green on different trees is proven
- **WHEN** the ledger holds a `failed` record for AUTH-003 on tree A and a later `passed` record for AUTH-003 on tree B
- **THEN** `sj ledger AUTH-003` reports AUTH-003 as red-before-green proven, latest result passed

#### Scenario: LEDGER-009 Green only, or green before red, is not proven
- **WHEN** the ledger holds only `passed` records for AUTH-004, and for AUTH-005 a `passed` record followed by a later `failed` one
- **THEN** `sj ledger` reports neither AUTH-004 nor AUTH-005 as proven
- **AND** reports AUTH-005's latest result as failed

#### Scenario: LEDGER-010 Red and green on the same tree is not proven
- **WHEN** the ledger holds a `failed` and a later `passed` record for AUTH-006, both on the same tree hash
- **THEN** `sj ledger` does not report AUTH-006 as proven

#### Scenario: LEDGER-011 sj ledger supports JSON
- **WHEN** `sj ledger --json` runs
- **THEN** stdout is one JSON object with an entry per scenario holding its latest result and proven flag

### Requirement: A damaged ledger does not block work
`sj ledger` and `sj test` SHALL skip ledger lines they cannot parse, warn with the count of skipped lines, and continue.

#### Scenario: LEDGER-012 An unparsable line is skipped with a warning
- **WHEN** the ledger holds one corrupt line among valid records
- **THEN** `sj ledger` reports from the valid records
- **AND** warns that one line was skipped

### Requirement: Red records of property tests keep their counterexample
When `sj test` records a `failed` result for a property test, the record SHALL hold an
optional `counterexample` with the input read from the test's failure output, following the
gate's rules for counterexamples. `sj ledger` SHALL show the counterexample of a scenario's
latest red record as `(counterexample: <input>)` after its status, and `sj ledger --json`
SHALL include it as `"counterexample"` in the scenario's entry. Records without the field
SHALL load as before, and the ledger format version SHALL NOT change.

#### Scenario: LEDGER-013 A failing property test's record holds its counterexample
- **WHEN** `sj test PAY-020` runs and the proptest test `pay_020_refund_never_exceeds_charge` fails with `minimal failing input: charge = 100, refund = 101`
- **THEN** its ledger record has result `failed` and `"counterexample": "charge = 100, refund = 101"`

#### Scenario: LEDGER-014 sj ledger shows the latest red counterexample
- **WHEN** the ledger holds a `failed` record for PAY-020 with counterexample `charge = 100, refund = 101` on tree A and a later `passed` record on tree B
- **THEN** `sj ledger PAY-020` reports PAY-020 as proven with `(counterexample: charge = 100, refund = 101)`, and `sj ledger --json` has `"counterexample": "charge = 100, refund = 101"` in its entry

#### Scenario: LEDGER-015 Records without a counterexample stay as they are
- **WHEN** the ledger holds a record written before this change and `sj test` records a failure of an example test
- **THEN** both records load, neither has a `counterexample` key, and `sj ledger` shows no counterexample for their scenarios

### Requirement: The gate's red-on-base proof is recorded
For each scenario `sj gate` proves `red:assert` or `red:compile`, it SHALL append to the ledger
a `failed` or `build-failed` record for each test that was red on base, holding the merge-base's
tree hash and a `base` field with the merge-base commit, and then a `passed` record per test
holding the working tree's hash. It SHALL do so whether or not the rest of the gate passes.

It SHALL record nothing when there is no default branch, or when the gate's merge-base is neither
the merge-base with the default branch nor a descendant of it, so an older base can't stand in as
proof. It SHALL also record nothing when git does not ignore `.specjutsu/ledger/`, so the gate
never leaves the working tree changed (GATE-010). A failure to write SHALL be a warning and SHALL NOT change the gate's result. Records
without `base` SHALL load as before, and the ledger format version SHALL NOT change.

#### Scenario: LEDGER-016 A scenario the gate proves is red-before-green in the ledger
- **WHEN** the ledger is empty and `sj gate --base main` proves AUTH-006 `red:assert` on a branch from `main`
- **THEN** `sj ledger AUTH-006` reports AUTH-006 as red-before-green proven with latest result passed, and the `failed` record's `base` is the merge-base commit

#### Scenario: LEDGER-017 [keep] A scenario the gate does not prove is not recorded
- **WHEN** `sj gate --base main` fails AUTH-006 as `green-on-base`
- **THEN** the ledger holds no record for AUTH-006

#### Scenario: LEDGER-018 [keep] A base older than the branch point records nothing
- **WHEN** the branch starts at the tip of `main` and `sj gate --base main~1` proves AUTH-006 `red:compile`
- **THEN** the ledger holds no record for AUTH-006

#### Scenario: LEDGER-020 [keep] The gate does not write a ledger git would show
- **WHEN** the repository's `.gitignore` does not list `.specjutsu/ledger/` and `sj gate --base main` proves AUTH-006 `red:assert`
- **THEN** `.specjutsu/ledger/` does not exist after the gate, and `git status --porcelain` is empty

#### Scenario: LEDGER-019 An unwritable ledger does not change the gate's result
- **WHEN** `.specjutsu/ledger` is a file, so nothing can be written under it, and `sj gate --base main` proves AUTH-006 `red:assert`
- **THEN** the gate exits 0 and prints a warning starting `proof not recorded`

### Requirement: Records keep the test's time
When the runner reports how long a test took, its ledger record SHALL hold that time in whole
milliseconds as `ms`. A record SHALL have no `ms` when the runner reports none, such as a Cargo
test or a `build-failed` record. Records without `ms` SHALL still be read.

#### Scenario: LEDGER-021 A JUnit test's time is recorded
- **WHEN** `sj test` runs a vitest suite whose JUnit report gives test `auto_007 holds the window` a `time` of `31.204`
- **THEN** that test's ledger record has `"ms": 31204`

#### Scenario: LEDGER-022 [keep] A Cargo test has no time, and old records still load
- **WHEN** `sj test` runs a Cargo test, and the ledger also holds a record written before this change, with no `ms`
- **THEN** the new Cargo record has no `ms` field, and `sj ledger` reads both records

### Requirement: A renumber carries a test's records to the new ID
When `sj ids rebase` renumbers a scenario, it SHALL append one `renumbered` record to the ledger
naming the old ID, the new ID and the paths of the tests it moved. `sj ledger` SHALL count every
earlier record of those tests under the old ID as a record of the new ID. Records of other
tests SHALL keep the old ID. A moved test SHALL match its records by `<file>::<name>`, or by a
`::<name>` suffix whose prefix is the Rust module path of the moved test's file or of a module
inside it, as cargo records. The file's module path is its path after the first `src/` folder, or
after `tests/<binary>/`, with `/` read as `::` and `.rs` dropped; `lib.rs`, `main.rs` and `mod.rs`
stand for their folder, and a crate root (`src/lib.rs`, `src/main.rs`, `src/bin/*`, `tests/<name>.rs`,
`tests/<binary>/main.rs`) has none. When the file has no module path, any prefix that is a module path
rather than another test file SHALL match. The ledger SHALL stay append-only: no earlier record changes.

#### Scenario: LEDGER-025 Red before green survives a renumber
- **WHEN** the ledger holds a `failed` record for `MATH-002` from test `math_002_multiplies` on
  tree A and a later `passed` record on tree B, and `sj ids rebase` then renumbers `MATH-002`
  to `MATH-003` for that test
- **THEN** `sj ledger MATH-003` reports `MATH-003` as red-before-green proven, latest result
  passed
- **AND** the ledger's earlier records are byte-identical

#### Scenario: LEDGER-026 Other tests' records keep the old ID
- **WHEN** the ledger also holds, after the LEDGER-025 records, a `failed` record for `MATH-002`
  from test `math_002_subtracts`, which the renumber did not move
- **THEN** `sj ledger MATH-002` reports `MATH-002` latest failed, and `sj ledger MATH-003` still
  reports `MATH-003` proven, latest passed

#### Scenario: LEDGER-027 A same-named test in another file keeps the old ID
- **WHEN** the ledger holds a `failed` record for `MATH-002` from `tests/test_mult.py::TestMath::test_by_one`
  and a later `failed` record for `MATH-002` from `tests/test_sub.py::TestMath::test_by_one`, and
  `sj ids rebase` renumbers `MATH-002` to `MATH-003` only for the first
- **THEN** `sj ledger MATH-002` still reports `MATH-002` latest failed from the second test's record,
  and the `renumbered` record names `tests/test_mult.py::TestMath::test_by_one` only

#### Scenario: LEDGER-028 A cargo test recorded by module path carries over
- **WHEN** the ledger holds a `failed` record for `MATH-002` from `mult::math_002_multiplies` (the
  shape cargo records for `tests/it/mult.rs`), and `sj ids rebase` renumbers `MATH-002` to
  `MATH-003` and moves `math_002_multiplies` to `math_003_multiplies`
- **THEN** `sj ledger MATH-003` counts that `failed` record, and `sj ledger MATH-002` no longer lists it

#### Scenario: LEDGER-029 A same-named test in another Rust module keeps the old ID
- **WHEN** the ledger holds a `failed` record for `MATH-002` from `mult::math_002_multiplies` and a
  later `failed` record for `MATH-002` from `sub::math_002_multiplies`, and `sj ids rebase` moves only
  the test in `tests/it/mult.rs` to `math_003_multiplies`
- **THEN** `sj ledger MATH-003` counts the first record only, `sj ledger MATH-002` still reports
  `MATH-002` latest failed, and the `renumbered` record does not name `sub::math_002_multiplies`

#### Scenario: LEDGER-030 A test in a module inside the moved file carries over
- **WHEN** the ledger holds a `failed` record for `MATH-002` from `mult::tests::math_002_multiplies`,
  and `sj ids rebase` moves the test in `tests/it/mult.rs` to `math_003_multiplies`
- **THEN** `sj ledger MATH-003` counts that record and the `renumbered` record names
  `mult::tests::math_002_multiplies`

#### Scenario: LEDGER-031 A module path is derived from the test's file
- **WHEN** the module path is derived for `tests/it/mult.rs`, `crates/core/src/a/b.rs`, `src/a/mod.rs`,
  `src/lib.rs`, `tests/it/main.rs` and `scripts/check.rs`
- **THEN** they are `mult`, `a::b`, `a`, none, none and none

### Requirement: A scenario's latest result comes from all its tests
A scenario's latest result SHALL be the worst of the current results of its tests: `failed`,
then `build-failed`, then `passed`, then `ignored`. A test is known by the path its records
carry. Its current result is that of the newest run that recorded it, and when one run holds
several records of one path, the worst of them.
A run that ran a scenario whole SHALL replace all of that scenario's results, so a test it did
not run, such as a renamed or deleted one, no longer counts. A run that did not SHALL replace
only the results of the tests it ran. A later result of a test with the same function name
SHALL replace a `build-failed` record that names a test by that name alone.

A record's optional `whole` list SHALL name the scenarios its run ran whole. A run is whole
for a scenario when it ran the scenario's full set of tests, `sj` reports it passed, and it
lost no result: the runner exited successfully, or every test the run selected reported one.
The list SHALL be absent for an unscoped `sj test` that was whole, for `sj gate`, and for
every record written before this rule. It SHALL hold the one ID for a whole `sj test <ID>` or
`sj verify` run, and SHALL be empty for every other run: one with `--affected`, a package or a
suite, or one that was not whole. After `sj ids rebase` renumbers a test, the old ID in
`whole` SHALL be read as the new one. The ledger format version SHALL NOT change.

#### Scenario: LEDGER-032 A failing test outranks the tests recorded after it
- **WHEN** one run records, from a different test each, AUTH-007 `failed`, `passed`, `passed`, in that order, AUTH-008 `build-failed`, `passed`, and AUTH-009 `failed`, `build-failed`, and records AUTH-010 `failed` then `passed` from one test path
- **THEN** `sj ledger` reports AUTH-007 latest failed, AUTH-008 latest build-failed, and AUTH-009 and AUTH-010 latest failed

#### Scenario: LEDGER-033 A passing test outranks an ignored one
- **WHEN** one run records AUTH-007 `passed` then `ignored`, from two tests, and AUTH-008 `ignored` only
- **THEN** `sj ledger` reports AUTH-007 latest passed and AUTH-008 latest ignored

#### Scenario: LEDGER-034 A run with a failing test proves nothing
- **WHEN** the ledger holds a `failed` record for AUTH-007 on tree A, then one run on tree B with a `failed` and a `passed` record for it from two tests
- **THEN** `sj ledger AUTH-007` prints `open    AUTH-007  latest failed`, and `sj ledger --json` has `"proven": false` in its entry
- **AND** AUTH-008, with a `failed` and a `passed` record from two tests in one run on tree A, then a run with `"whole": []` on tree B holding only an `ignored` record of the failed test, is latest passed and not proven

#### Scenario: LEDGER-035 A run of another scenario keeps a failing test it didn't run
- **WHEN** AUTH-007 has a failing test of its own and a passing test it shares with AUTH-008, `sj test AUTH-007` runs, and then `sj test AUTH-008` runs, which runs only the shared test
- **THEN** `sj ledger AUTH-007` reports latest failed

#### Scenario: LEDGER-036 A whole run drops a test it no longer ran
- **WHEN** the ledger holds a `failed` record for AUTH-007 from test `auth_007_old` on tree A, then a run on tree B with no `whole` and one `passed` record, from `auth_007_new`
- **THEN** `sj ledger AUTH-007` reports AUTH-007 proven, latest passed

#### Scenario: LEDGER-037 sj test records what each run ran whole
- **WHEN** `sj test`, `sj test AUTH-007`, `sj verify`, `sj test --affected`, `sj test <package>` and `sj test <package>:cargo` each run AUTH-007's passing test
- **THEN** the records of the first have no `whole`, of the second and third `"whole": ["AUTH-007"]`, and of the other three `"whole": []`
- **AND** once the test fails, the records of `sj test` and `sj test AUTH-007` have `"whole": []`

#### Scenario: LEDGER-038 A later result replaces a build failure recorded by name
- **WHEN** the ledger holds a `build-failed` record for MATH-001 from `math_001_adds`, then a run with `"whole": []` and a `passed` record from `mult::math_001_adds`
- **THEN** `sj ledger MATH-001` reports latest passed

#### Scenario: LEDGER-039 A run where a suite did not build is not whole
- **WHEN** a project has two suites, one of which fails to build, and `sj test` runs
- **THEN** every record of the run has `"whole": []`

#### Scenario: LEDGER-040 A renumber keeps a run whole for the new ID
- **WHEN** the ledger holds a `failed` record for MATH-002 from `mult::tests::math_002_multiplies`, then a run with `"whole": ["MATH-002"]` and a `passed` record from `mult::math_002_multiplies`, and `sj ids rebase` renumbers MATH-002 to MATH-003 for the test in `tests/it/mult.rs`
- **THEN** `sj ledger MATH-003` reports latest passed

#### Scenario: LEDGER-041 A run that lost a test's result is not whole
- **WHEN** AUTH-007 has a test that fails and a passing one with another name in another test binary, `sj test AUTH-007` runs, the failing test is changed to abort its process, and `sj test AUTH-007` runs again
- **THEN** the second run's records have `"whole": []`, and `sj ledger AUTH-007` reports latest failed

#### Scenario: LEDGER-042 A passing run stays whole when its filter matched another failing test
- **WHEN** AUTH-007's test is `adds`, marked `// spec: AUTH-007`, a failing test `adds_badly` with no ID is in the same file, and `sj test AUTH-007` passes
- **THEN** its records have `"whole": ["AUTH-007"]`

#### Scenario: LEDGER-043 A gate proof drops a test that is gone
- **WHEN** the ledger holds a `failed` record for AUTH-006 from test `auth_006_old`, which no longer exists, and `sj gate --base main` proves AUTH-006 `red:assert`
- **THEN** `sj ledger AUTH-006` reports AUTH-006 proven, latest passed
