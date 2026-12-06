## MODIFIED Requirements

### Requirement: Inferred IDs follow the ID rules
The capability SHALL be `--capability`, or else the name of the nearest folder above the test file
that is not `tests`, `test`, `__tests__`, `spec`, `unit`, `integration`, `e2e` or `src` (compared
case-insensitively), in kebab-case. All selected tests SHALL name the same capability: tests whose
folders name different capabilities, or a test with no such folder above it, stop the run with
exit 2 and a hint to pass `--capability`. Its prefix and numbering SHALL follow the `ids` rules: a
configured `[ids.prefixes]` entry wins, then the prefix the capability's existing IDs
use, then its folder name, numbers continue after the capability's current,
open-change and archived IDs, a prefix that collides with another capability's stops the run with
exit 2, and a capability with no letters to make a prefix stops the run with exit 2 as `sj ids`
does. Numbering SHALL also continue after the highest number with that prefix in any scanned
test's name or `spec:` comment, so a drafted ID never matches an ID a test already carries. A
selected test whose name already carries an ID with the capability's prefix SHALL be drafted under
that ID when no other scanned test carries it and no current, open-change or archived scenario has
ever used it; otherwise the run SHALL stop with exit 2 before writing, naming the test and the ID
and asking for the test to be renamed. Drafts SHALL be listed in file order. A
`--capability` value that is not kebab-case SHALL stop the run with exit 2 before anything is
written.

#### Scenario: SPEC-057 An existing capability keeps its prefix and numbering
- **WHEN** `specjutsu.toml` maps `billing = "BILL"`, `specs/billing/spec.md` ends at BILL-014, an archived change used BILL-015, and `sj spec infer tests/invoices.rs --capability billing` runs
- **THEN** the first draft is `BILL-016`

#### Scenario: SPEC-058 The capability is taken from the folder
- **WHEN** `sj spec infer packages/checkout/tests/cart.test.ts` runs without `--capability`
- **THEN** the drafts use capability `checkout` and prefix `CHECKOUT`

#### Scenario: SPEC-061 Test folders are skipped and the name is kebab-cased
- **WHEN** `sj spec infer packages/CartItems/Tests/unit/cart.test.ts` runs without `--capability`
- **THEN** the capability is `cart-items` and the first draft is `CARTITEMS-001`

#### Scenario: SPEC-059 A colliding prefix stops the run
- **WHEN** `specjutsu.toml` maps `payments = "PAY"`, `specs/payments/spec.md` has PAY-001, and `sj spec infer tests/pay --capability pay` runs, whose derived prefix is also `PAY`
- **THEN** it exits 2 naming both capabilities and the prefix, and writes nothing

#### Scenario: SPEC-062 Tests in different capability folders need --capability
- **WHEN** `sj spec infer packages/cart packages/orders` runs without `--capability`, and both folders hold untraced tests
- **THEN** it exits 2 with `the tests' folders name capabilities cart, orders; pass --capability to pick one`, and writes nothing

#### Scenario: SPEC-063 A test with no capability folder needs --capability
- **WHEN** `sj spec infer tests/top.rs` runs without `--capability`
- **THEN** it exits 2 with `tests/top.rs is in no capability folder; pass --capability`, and writes nothing

#### Scenario: SPEC-068 Drafted IDs skip numbers tests already carry
- **WHEN** no `billing` spec exists, `tests/billing.rs` has `fn billing_007_named_early()` and an untraced `fn counts_invoices()`, and `sj spec infer tests/billing.rs --capability billing` runs
- **THEN** `billing_007_named_early` is drafted as `BILLING-007` and `counts_invoices` as `BILLING-008`, in that order

#### Scenario: SPEC-071 A name ID that is shared or was used before is refused
- **WHEN** `tests/billing.rs` has `fn billing_007_inside()` and `tests/other.rs` has `fn billing_007_outside()`, and `sj spec infer tests/billing.rs --capability billing` runs; or an archived change once added BILLING-015 and `tests/billing.rs` has `fn billing_015_revived()`
- **THEN** it exits 2 naming the test and the ID (`BILLING-007` or `BILLING-015`) and asking for the test to be renamed, and writes nothing

#### Scenario: SPEC-070 A capability that is not kebab-case is refused
- **WHEN** `sj spec infer tests/x.rs --capability ../../oops --write` runs, or `--capability "Billing Stuff"`
- **THEN** it exits 2 with ``capability `<value>` must be kebab-case``, and writes nothing

#### Scenario: SPEC-064 A capability with no letters is refused
- **WHEN** `sj spec infer tests/x.rs --capability 2024` runs
- **THEN** it exits 2 with ``capability `2024` has no letters to make a prefix; map it in [ids.prefixes]``, and writes nothing

#### Scenario: SPEC-083 An unmapped capability keeps the prefix its IDs use
- **WHEN** there is no `[ids.prefixes]` entry for `authoring`, `specs/authoring/spec.md` ends at SPEC-012, and `sj spec infer tests/authoring.rs --capability authoring` runs
- **THEN** the first draft is `SPEC-013`, not `AUTHORING-001`

#### Scenario: SPEC-084 An inferred capability cannot take a reused prefix
- **WHEN** every scenario in `specs/skills/spec.md` has an ID (SKILL-001), neither `skills` nor `skill` is in `[ids.prefixes]`, and `sj spec infer tests/skill.rs --capability skill` runs, whose derived prefix is `SKILL`
- **THEN** it exits 2 naming `skill`, `skills` and the prefix, and writes nothing
