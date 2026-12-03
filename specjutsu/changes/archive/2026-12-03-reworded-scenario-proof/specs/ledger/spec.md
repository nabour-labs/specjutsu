## ADDED Requirements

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
