## ADDED Requirements

### Requirement: Failing audit findings show how to fix them
In text output, `sj audit` and `sj gate` SHALL print, under each failing audit finding, a line
indented eight spaces with `fix: <hint>`. For `removed-test`, `skipped-test` and `weakened-test`
they SHALL also print a second indented line, `Specjutsu-Allow: <kind> <target> — <reason>`,
that can be pasted into a commit message once `<reason>` is replaced. `sj audit --json` SHALL
give each finding a `hint` field and, for those three kinds, an `allow` field holding the
trailer. `sj gate --json` SHALL give a `fixes` object that maps each audit failure line to its
`hint` and `allow`.

#### Scenario: AUDIT-022 A removed test shows its fix and a trailer to paste
- **WHEN** the change deletes `it("adds tax")` from `src/cart.test.ts`
- **THEN** `sj audit` prints `fail    removed-test src/cart.test.ts › adds tax`, then `        fix: restore the test, or allow the removal with a `Specjutsu-Allow:` trailer and a reason`, then `        Specjutsu-Allow: removed-test src/cart.test.ts › adds tax — <reason>`

#### Scenario: AUDIT-023 A focused test shows its fix but no trailer
- **WHEN** the change turns `describe("cart")` into `describe.only("cart")` in `src/cart.test.ts`
- **THEN** `sj audit` prints `        fix: remove .only; it stops every other test in the file from running` under the `focused-test` line and prints no `Specjutsu-Allow:` line

#### Scenario: AUDIT-024 Audit JSON carries the hint and trailer
- **WHEN** the change deletes `it("adds tax")` from `src/cart.test.ts` and `sj audit --json` runs
- **THEN** the `removed-test` finding has `"allow": "Specjutsu-Allow: removed-test src/cart.test.ts › adds tax — <reason>"` and a non-empty `hint`

#### Scenario: AUDIT-025 The gate shows the fix under an audit failure
- **WHEN** every changed scenario is proven, but the change also adds `#[ignore]` to `trace_004_matches_ids` in `tests/trace.rs`
- **THEN** `sj gate` prints `        Specjutsu-Allow: skipped-test tests/trace.rs › trace_004_matches_ids — <reason>` under the `skipped-test` failure, and `sj gate --json` has that trailer in `fixes["skipped-test tests/trace.rs › trace_004_matches_ids"].allow`

### Requirement: A placeholder reason does not allow a finding
A `Specjutsu-Allow:` trailer whose reason is exactly `<reason>` SHALL be treated as a trailer
without a reason: the finding stays a failure and the audit adds the failure
`allow without reason`.

#### Scenario: AUDIT-026 Pasting the suggested trailer unchanged does not allow the removal
- **WHEN** the change deletes `test_legacy_export` and a commit carries `Specjutsu-Allow: removed-test tests/test_export.py › test_legacy_export — <reason>`
- **THEN** `sj audit` reports `allow without reason` and `fail    removed-test tests/test_export.py › test_legacy_export`, and exits 1
