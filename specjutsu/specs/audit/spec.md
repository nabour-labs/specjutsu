# audit Specification

## Purpose
Catch the ways an agent makes checks pass without doing the work, such as deleting, skipping, focusing or weakening tests, and catch dependencies it invented. Do it from the diff alone, so it works on any repository, with or without specs.

## Requirements

### Requirement: sj audit runs on any repository
`sj audit --base <ref>` SHALL compare the test functions and dependency manifests at the base ref with those at head. It SHALL work without `specjutsu.toml` and without a spec root. Without a config, it SHALL find tests with default globs: `**/tests/**/*.rs` and `**/*.rs` files containing `#[test]`; `**/*.{test,spec}.{ts,tsx,js,jsx,mjs,cjs}`; `**/test_*.py` and `**/*_test.py`. With a config, it SHALL use each suite's globs.

#### Scenario: AUDIT-001 Audit a repository with no specjutsu setup
- **WHEN** a TypeScript repository has no `specjutsu.toml` and no `openspec/`, and the change deletes `it("adds tax")` from `src/cart.test.ts`
- **THEN** `sj audit --base origin/main` reports `removed-test src/cart.test.ts › adds tax` and exits 1

### Requirement: Removed tests are reported, moved tests are not
A test present at base whose name and body (whitespace ignored) appear in no test at head SHALL be reported as `removed-test <file> › <name>`. A test whose body appears at head under another name or file SHALL NOT be reported.

#### Scenario: AUDIT-002 Moving or renaming a test is not a removal
- **WHEN** the change moves `fn parses_header()` from `tests/a.rs` to `tests/b.rs` and renames it `fn parses_the_header()`, with the same body
- **THEN** `sj audit` reports no finding for it

### Requirement: Added skip and focus markers are reported
For a test present at base and at head, the audit SHALL report `skipped-test` when a skip marker was added (`#[ignore]`; `.skip`, `.todo`, `.fixme`, `xit`, `xdescribe`, `xtest`; `@pytest.mark.skip`, `@pytest.mark.skipif`, `@pytest.mark.xfail`, a `pytest.skip(` call), and `focused-test` when a focus marker was added (`.only`, `fit`, `fdescribe`). A marker on a `describe` block SHALL be reported once for the block. A `pytest.skip(` inside a comment, on its own line or after code, SHALL NOT mark a test skipped.

#### Scenario: AUDIT-003 A newly skipped test is reported
- **WHEN** the change turns `it("rejects expired token")` into `it.skip("rejects expired token")`
- **THEN** `sj audit` reports `skipped-test src/auth.test.ts › rejects expired token`

#### Scenario: AUDIT-004 A newly focused test is reported
- **WHEN** the change turns `describe("cart")` into `describe.only("cart")` in a file with four other `describe` blocks
- **THEN** `sj audit` reports exactly one `focused-test src/cart.test.ts › cart` finding

#### Scenario: AUDIT-060 A commented-out pytest.skip does not skip a test
- **WHEN** the change adds `# pytest.skip("flaky")` on its own line to `test_total` in `tests/test_cart.py`, and `x = 1  # pytest.skip("later")` to `test_b`, both of which keep their `assert`
- **THEN** `sj audit` prints `audit: clean` and exits 0

#### Scenario: AUDIT-061 A live pytest.skip call is still reported
- **WHEN** the change adds `pytest.skip("flaky")` as the first line of `test_total` in `tests/test_cart.py`
- **THEN** `sj audit` reports `skipped-test tests/test_cart.py › test_total` and exits 1

### Requirement: Tests that lose or lack assertions are reported
The audit SHALL count assertions in each test body: Rust `assert*!`, `debug_assert*!`, `prop_assert*!` (proptest) and `panic!` macros, `#[should_panic]` and `.assert()` method calls (assert_cmd's entry point); JS/TS `expect(` and `assert` calls; Python `assert` statements, `pytest.raises` and `self.assert*` calls; in any other language, `expect`, `assert*` and `should*` words and Go's `t.Error`, `t.Errorf`, `t.Fatal`, `t.Fatalf`, `t.Fail` and `t.FailNow` calls, leaving out the test's own name and comment lines (`//`, `#`, `--` and `;`, but not `#` in Swift, where it starts a macro such as `#expect`, nor `#[` in any language, where it starts an attribute). A test present at base and head whose count dropped SHALL be reported as `weakened-test <file> › <name> (<before> → <after> assertions)`. A test added at head with a count of zero SHALL be reported as `assertion-free-test`. A helper named in the config's `[audit] assert_helpers` list, and a call to a same-file assertion helper, SHALL each count as an assertion. In a file the generic reader reads, a same-file helper is any declaration as the trace requirement defines it, and a call is its name followed by `(`.

#### Scenario: AUDIT-005 Removing assertions weakens a test
- **WHEN** the change edits `test_total_with_discount` from five `assert` statements to two
- **THEN** `sj audit` reports `weakened-test tests/test_cart.py › test_total_with_discount (5 → 2 assertions)`

#### Scenario: AUDIT-006 A new test without assertions is reported
- **WHEN** the change adds `#[test] fn computes_total() { let _ = total(&cart); }`
- **THEN** `sj audit` reports `assertion-free-test tests/cart.rs › computes_total`

#### Scenario: AUDIT-007 A configured assertion helper counts
- **WHEN** `specjutsu.toml` has `[audit] assert_helpers = ["assert_snapshot"]` and a new test's only check is `assert_snapshot(out)`
- **THEN** `sj audit` reports no `assertion-free-test` for it

#### Scenario: AUDIT-014 An assert_cmd chain counts as an assertion
- **WHEN** the change adds `#[test] fn runs() { Command::cargo_bin("x").unwrap().assert().success(); }` to `tests/cli.rs`
- **THEN** `sj audit` prints `audit: clean` and exits 0

#### Scenario: AUDIT-027 A proptest assertion counts as an assertion
- **WHEN** the change adds a `proptest!` test to `tests/props.rs` whose body asserts only with `prop_assert!(x > 0)`, and another that uses only `prop_assert_eq!(a, b)` and `prop_assert_ne!(a, c)`, and a third test with no assertion
- **THEN** `sj audit` reports `assertion-free-test` for the third test only

#### Scenario: AUDIT-028 Go testing failures count as assertions
- **WHEN** the change adds to `pay/refund_test.go` in a junit suite `// spec: PAY-001` above `func TestRefund(t *testing.T) {` whose body's only check is `if got := refund(5); got != 5 { t.Errorf("got %d", got) }`
- **THEN** `sj audit` prints `audit: clean` and exits 0

#### Scenario: AUDIT-029 Ruby and Kotlin assertions count
- **WHEN** the change adds a Ruby test whose only check is `assert_equal 5, refund(5)` and a Kotlin test whose only check is `assertEquals(5, refund(5))`, each in a junit suite with a spec comment
- **THEN** `sj audit` prints `audit: clean` and exits 0

#### Scenario: AUDIT-038 A test's own name and comments are not assertions
- **WHEN** the change adds, each in a junit suite with a spec comment, a Kotlin test `@Test fun shouldRefundFive() { refund(5) }` and a Go test `func TestRefund(t *testing.T) {` whose body is only `refund(5)` and `// TODO: assert the result`
- **THEN** `sj audit` reports `assertion-free-test` for both tests

#### Scenario: AUDIT-040 A test's own name is not a rewritten expectation
- **WHEN** a one-line Kotlin test `@Test fun shouldRefund() { refund(5) }` in a junit suite with a spec comment changes to `refund(6)` in the same change as a source file
- **THEN** `sj audit` reports no `rewritten-expectation` for `shouldRefund`

#### Scenario: AUDIT-041 A same-file helper counts in a Go test
- **WHEN** the change adds `pay/refund_test.go` to a junit suite with `// spec: PAY-001` above `func TestRefund(t *testing.T) { checkRefund(t, 5) }`, and, in the same file, `func checkRefund(t *testing.T, n int) {` whose body calls `t.Errorf`
- **THEN** `sj audit` reports no `assertion-free-test` for `TestRefund`

#### Scenario: AUDIT-042 A same-file helper on the line after a Ruby def counts
- **WHEN** the change adds `spec/refund.rb` to a junit suite with `# spec: PAY-001` above `def test_refund`, whose next line is `check_refund(5)`, and, in the same file, `def check_refund(n)` whose body is `assert_equal n, refund(n)`
- **THEN** `sj audit` reports no `assertion-free-test` for `test_refund`

#### Scenario: AUDIT-043 A private Kotlin helper counts and its body is not the test above
- **WHEN** the change adds `src/test/kotlin/RefundTest.kt` to a junit suite with `// spec: PAY-001` above `@Test fun refundsFive() { checkRefund(5) }`, then `// spec: PAY-002` above `@Test fun refundsQuietly() { refund(6) }`, then `private fun checkRefund(n: Int) { assertEquals(n, refund(n)) }`
- **THEN** `sj audit` reports `assertion-free-test src/test/kotlin/RefundTest.kt › refundsQuietly` and no finding for `refundsFive`

#### Scenario: AUDIT-044 A def helper counts under a custom test_pattern
- **WHEN** a junit suite sets `test_pattern = '^\s*it\s+"([^"]+)"'` and the change adds `spec/refund_spec.rb` with `it "PAY-001 refunds five" do`, `check_refund(5)`, `end`, then `it "PAY-002 refunds six" do`, `refund(6)`, `end`, then `def check_refund(n)`, `assert_equal n, refund(n)`, `end`
- **THEN** `sj audit` reports `assertion-free-test spec/refund_spec.rb › PAY-002 refunds six` and no finding for `PAY-001 refunds five`

#### Scenario: AUDIT-045 A Lua local function helper counts and its body is not the test above
- **WHEN** the change adds `test/refund.lua` to a junit suite with `-- spec: PAY-001` above `function test_refund()`, `check(5)`, `end`, then `-- spec: PAY-002` above `function test_quiet()`, `refund(6)`, `end`, then `local function check(n)`, `assert(refund(n) == n)`, `end`
- **THEN** `sj audit` reports `assertion-free-test test/refund.lua › test_quiet` and no finding for `test_refund`

#### Scenario: AUDIT-039 A Swift #expect counts as an assertion
- **WHEN** the change adds to `Tests/RefundTests.swift` in a junit suite `// spec: PAY-001` above `func refundsFive() {` whose body's only check is `#expect(refund(5) == 5)`
- **THEN** `sj audit` prints `audit: clean` and exits 0

### Requirement: Rewritten expectations are flagged when source also changed
For a test present at base and head, when a literal argument of an assertion changed and the same change modifies at least one non-test source file, the audit SHALL report `rewritten-expectation <file> › <name>` as a warning, not a failure, showing the old and new literal.

#### Scenario: AUDIT-008 Editing the expected value next to a source change warns
- **WHEN** the change edits `src/cart.ts` and, in `it("adds tax")`, changes `expect(total).toBe(108)` to `expect(total).toBe(110)`
- **THEN** `sj audit` prints `warn rewritten-expectation src/cart.test.ts › adds tax: 108 → 110` and the warning alone does not make it exit 1

### Requirement: Invented dependencies are reported with --registry
With `--registry`, the audit SHALL look up every dependency added at head in `Cargo.toml` (crates.io), `package.json` (npm) and `pyproject.toml` (PyPI). A name the registry does not know SHALL be reported as `unknown-package`, a failure. A package first published less than 30 days before the run SHALL be reported as `new-package`, a warning. When a registry cannot be reached, the audit SHALL warn `registry unreachable: <registry>` and continue. Without `--registry`, the audit SHALL make no network request.

#### Scenario: AUDIT-009 A dependency that does not exist fails
- **WHEN** the change adds `"left-padx": "^1.0.0"` to `package.json` and the npm registry answers 404 for `left-padx`
- **THEN** `sj audit --registry` reports `unknown-package npm left-padx` and exits 1

#### Scenario: AUDIT-010 A brand-new dependency warns
- **WHEN** the change adds `fastjsonx` to `pyproject.toml` and PyPI reports its first release 9 days ago
- **THEN** `sj audit --registry` prints `warn new-package pypi fastjsonx (first published 9 days ago)`

### Requirement: Findings can be allowed with a reason
A commit in the range with a trailer `Specjutsu-Allow: <kind> <target> — <reason>` SHALL turn the matching finding into an `allowed` line that names the reason. A trailer without a reason SHALL be rejected as a failure `allow without reason`.

#### Scenario: AUDIT-011 An allowed removal is reported, not failed
- **WHEN** the change deletes `test_legacy_export` and a commit carries `Specjutsu-Allow: removed-test tests/test_export.py › test_legacy_export — legacy export removed in #212`
- **THEN** `sj audit` prints `allowed removed-test tests/test_export.py › test_legacy_export (legacy export removed in #212)` and exits 0

### Requirement: Audit output and exit codes match the gate's
`sj audit` SHALL print `audit: clean` when there is nothing to report, otherwise a summary line with the failure and warning counts followed by one line per finding, and `--json` SHALL print the same data. It SHALL exit 0 with no failures, 1 with failures and 2 on a usage or environment error such as a missing base ref.

#### Scenario: AUDIT-012 A clean change prints one line
- **WHEN** the change only adds a test with two assertions and edits source
- **THEN** `sj audit --base origin/main` prints `audit: clean` and exits 0

### Requirement: The gate includes the test checks
`sj gate` SHALL run the audit's test checks (not the registry checks) over the same range and SHALL report each audit failure and warning in its own output. Each audit failure SHALL fail the gate.

#### Scenario: AUDIT-013 Skipping a test fails the gate
- **WHEN** every changed scenario is proven, but the change also adds `#[ignore]` to an existing test
- **THEN** `sj gate` fails with the reason `skipped-test tests/trace.rs › trace_004_matches_ids`

### Requirement: Rust test bodies end at their own closing brace
The scanner SHALL find the end of a Rust test at the `}` that closes its body, skipping braces
and quotes inside string literals that span lines (normal strings, `\` continuations, raw strings
`r"…"` and `r#"…"#`, and their byte forms), inside char literals and inside comments.

#### Scenario: AUDIT-015 A multi-line raw string fixture keeps the test's asserts
- **WHEN** the change adds `#[test] fn parses()` to `tests/cfg.rs` whose body holds `let j = r#"{` and `  "k": "v \" }"` and `}"#;` on three lines, then `assert!(j.contains("k"));`
- **THEN** `sj audit` prints `audit: clean` and exits 0

#### Scenario: AUDIT-016 A string continued with a backslash keeps the test's asserts
- **WHEN** the change adds `#[test] fn reads()` to `tests/cfg.rs` whose body holds `let t = "{\` and `    \"x\": 1\` and `}";` on three lines, then `assert!(t.contains("x"));`
- **THEN** `sj audit` prints `audit: clean` and exits 0

#### Scenario: AUDIT-017 [keep] Char literals of braces and quotes do not move the body end
- **WHEN** the change adds `#[test] fn chars()` to `tests/cfg.rs` whose body holds `let cs = ['{', '"', '}'];` and then `assert_eq!(cs.len(), 3);` on the next line
- **THEN** `sj audit` prints `audit: clean` and exits 0

#### Scenario: AUDIT-018 [keep] A fixture-only test stays assertion-free
- **WHEN** the change adds `#[test] fn only_fixture()` whose body is just `let _j = r#"{` and `}"#;` over two lines, followed by `#[test] fn checks() { assert!(true); }`
- **THEN** `sj audit` reports `assertion-free-test tests/cfg.rs › only_fixture` and no finding for `checks`

### Requirement: Python and JS test bodies are read past multi-line strings
The Python scanner SHALL end a test at the first line indented no deeper than its `def` that is
not inside a triple-quoted string. The JS/TS scanner SHALL count the newline a `\` continues a
quoted string over, so test line numbers after it stay right.

#### Scenario: AUDIT-019 A column-0 triple-quoted fixture keeps a pytest test's asserts
- **WHEN** the change adds `def test_parses():` to `tests/test_cfg.py` whose body holds `data = """` and then `[tool]`, `name = "x"` and `"""` at column 0, then `    assert "x" in data`
- **THEN** `sj audit` prints `audit: clean` and exits 0

#### Scenario: AUDIT-020 A backslash-continued JS string does not shift later tests
- **WHEN** the change adds to `src/a.test.js` `it("first", …)` holding `const s = "a\` and `b"` on two lines with `expect(s).toBe("ab")`, then `it("second", () => {` with `const y = 2` and `expect(y).toBe(2) })`
- **THEN** `sj audit` prints `audit: clean` and exits 0

#### Scenario: AUDIT-021 [keep] A pytest test still ends at the next top-level def
- **WHEN** the change adds `def test_a():` with body `x = 1`, then `def test_b():` with body `assert True`, to `tests/test_cfg.py`
- **THEN** `sj audit` reports `assertion-free-test tests/test_cfg.py › test_a` and no finding for `test_b`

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

### Requirement: Calls to same-file assertion helpers count as assertions
A same-file helper SHALL be a function defined in the same file as the test, that is not itself a test, and whose text after its own name holds an assertion the audit counts or a call to another same-file helper; helpers SHALL be found transitively, and a helper that calls itself or sits in a cycle SHALL be a helper only if some function in the cycle asserts. Rust helpers are `fn` items; Python helpers are `def`s at any depth, called by name or as `self.<name>(`; JS/TS helpers are `function <name>(` declarations, with or without type parameters, and `const`, `let` or `var` bindings to an arrow or `function` expression. Each call to a helper in a test or helper body SHALL count as one assertion; a call on a comment line, and the declaration of a function with that name, SHALL NOT. A Rust call written `<Type>::<name>(`, where the type's name starts with an uppercase letter, SHALL count only when the type is `Self` or the file has an `impl` block for it. Helpers in other files SHALL NOT be followed. The `assertion-free-test` fix line SHALL read `assert the behaviour the test exercises; for an assertion helper in another file, list it in `[audit] assert_helpers``.

#### Scenario: AUDIT-030 A Rust test that asserts through a same-file helper is not assertion-free
- **WHEN** the change adds to `tests/cart.rs` `fn check(got: u32, want: u32) { assert_eq!(got, want); }`, `fn setup() -> Cart { Cart::default() }`, `#[test] fn totals() { check(total(&setup()), 0); }` and `#[test] fn builds() { let _ = setup(); }`
- **THEN** `sj audit` reports `assertion-free-test tests/cart.rs › builds` and no finding for `totals`

#### Scenario: AUDIT-031 Helpers are followed through other helpers but not into other files
- **WHEN** the change adds to `tests/cart.rs` `fn check(got: u32, want: u32) { assert_eq!(got, want); }`, `fn check_all(xs: &[u32]) { for x in xs { check(*x, 1); } }` and `#[test] fn ones() { check_all(&[1, 1]); }`, and adds `#[test] fn shared() { common::check_cart(&cart()); }` to `tests/orders.rs`, where `check_cart` is defined in `tests/common/mod.rs`
- **THEN** `sj audit` reports `assertion-free-test tests/orders.rs › shared` with the line `        fix: assert the behaviour the test exercises; for an assertion helper in another file, list it in `[audit] assert_helpers`` under it, and no finding for `ones`

#### Scenario: AUDIT-032 Python and JS/TS tests that assert through same-file helpers are not assertion-free
- **WHEN** the change adds to `tests/test_cart.py` `def check(got, want):` with body `assert got == want` and `def test_total():` with body `check(total([]), 0)`, and adds to `src/cart.test.ts` `const check = (got: number, want: number) => { expect(got).toBe(want) }` and `it("totals", () => { check(total([]), 0) })`
- **THEN** `sj audit` prints `audit: clean` and exits 0

#### Scenario: AUDIT-037 A constructor that asserts does not make other types' constructors count
- **WHEN** the change adds to `tests/cart.rs` `struct Fx;`, `impl Fx { fn new() -> Self { assert!(ready()); Fx } }`, `#[test] fn lists() { let v: Vec<u32> = Vec::new(); let _ = v; }` and `#[test] fn fixture() { let _ = Fx::new(); }`
- **THEN** `sj audit` reports `assertion-free-test tests/cart.rs › lists` and no finding for `fixture`

### Requirement: Helper calls and helpers themselves can be weakened
A test present at base and head SHALL count each helper call as one assertion on both sides, so removing calls reports `weakened-test` for the test. A call SHALL count on a side when its function is a same-file helper at base or at head and the file defines a function of that name on that side, so a helper that stops asserting does not lower its callers' counts, while callers of a helper whose definition was removed lose those calls. A same-file helper present in the same file at base and head whose own count dropped SHALL be reported once as `weakened-test <file> › <helper> (<before> → <after> assertions)`, which a `Specjutsu-Allow:` trailer may allow like any `weakened-test`. A head helper with no helper of its name in its own file at base, in a file git reports as renamed from a base file that has a helper of that name, SHALL be compared with that helper alone and reported the same way, under its head file, when its count is lower. Any other head helper with no helper of its name in its own file at base SHALL be compared with the base helpers of that name in other files that no longer define a helper of that name at head, using the one with the most assertions, and SHALL be reported the same way, under its head file, when its count is lower. A head test that matches base tests only by its body (moved or renamed) SHALL be compared with the matching base test in the same file, or else with the matching base test that has the most assertions, and SHALL be reported as `weakened-test` under its head file and name when its count is lower.

#### Scenario: AUDIT-033 Dropping helper calls weakens the test
- **WHEN** `tests/cart.rs` has `fn check(got: u32, want: u32) { assert_eq!(got, want); }` and the change edits `#[test] fn totals()`, which makes three `check(…)` calls, deleting one call and putting `// ` in front of another
- **THEN** `sj audit` reports `weakened-test tests/cart.rs › totals (3 → 1 assertions)`

#### Scenario: AUDIT-034 A helper that loses assertions is reported once
- **WHEN** `tests/cart.rs` has `fn check(got: u32, want: u32) { assert_eq!(got, want); }` called once by each of four tests, and the change replaces the body of `check` with `let _ = (got, want);`
- **THEN** `sj audit` reports exactly one finding, `weakened-test tests/cart.rs › check (1 → 0 assertions)`, and exits 1

#### Scenario: AUDIT-035 Callers of a deleted helper are weakened
- **WHEN** `tests/cart.rs` has `fn check(got: u32, want: u32) { assert_eq!(got, want); }` and `#[test] fn totals() { check(total(&Cart::default()), 0); }`, and the change deletes `check` and adds `use cart::check;`, leaving `totals` unchanged
- **THEN** `sj audit` reports `weakened-test tests/cart.rs › totals (1 → 0 assertions)` and exits 1

#### Scenario: AUDIT-036 Moving or renaming a test does not hide its helper's lost assertions
- **WHEN** `tests/a.rs` has `fn check(got: u32, want: u32) { assert_eq!(got, want); }` and `#[test] fn totals() { check(1, 2); }`, and the change moves both to `tests/b.rs`, where the body of `check` is `let _ = (got, want);`
- **THEN** `sj audit` reports exactly one finding, `weakened-test tests/b.rs › totals (1 → 0 assertions)`, and exits 1

#### Scenario: AUDIT-064 Renaming a helper's file does not hide a partial loss
- **WHEN** `tests/a.rs` has `fn check(got: u32, want: u32)` with body `assert_eq!(got, want);` and `assert!(got > 0);`, and `#[test] fn totals() { check(1, 1); }`, and the change runs `git mv tests/a.rs tests/b.rs` and deletes `assert!(got > 0);`
- **THEN** `sj audit` reports exactly one finding, `weakened-test tests/b.rs › check (2 → 1 assertions)`, and exits 1

#### Scenario: AUDIT-065 A helper moved into another existing file is compared by name
- **WHEN** `tests/a.rs` has that two-assertion `check` and `#[test] fn totals() { check(1, 1); }`, `tests/b.rs` has `#[test] fn other() { assert!(true); }`, and the change moves `check` and `totals` into `tests/b.rs`, deletes `tests/a.rs` and deletes `assert!(got > 0);`
- **THEN** `sj audit` reports exactly one finding, `weakened-test tests/b.rs › check (2 → 1 assertions)`, and exits 1

#### Scenario: AUDIT-066 A new helper is not compared with one that stays in its file
- **WHEN** `tests/a.rs` has that two-assertion `check` and `#[test] fn totals() { check(1, 1); }`, and the change adds `tests/b.rs` with `fn check(got: u32) { assert!(got > 0); }` and `#[test] fn positive() { check(1); }`, leaving `tests/a.rs` unchanged
- **THEN** `sj audit` prints `audit: clean` and exits 0

#### Scenario: AUDIT-081 Renaming several files does not compare their same-named helpers with each other
- **WHEN** `tests/a.rs` has `fn answer(x: u32) { assert!(x > 0); assert!(x < 9); }` and `#[test] fn one() { answer(1); }`, `tests/b.rs` has `fn answer(x: u32) { assert!(x > 0); }` and `#[test] fn two() { answer(1); }`, and the change runs `git mv tests/a.rs tests/it/a.rs` and `git mv tests/b.rs tests/it/b.rs`, editing neither
- **THEN** `sj audit` prints `audit: clean` and exits 0

#### Scenario: AUDIT-082 A renamed file's helper is still compared with its own base helper
- **WHEN** `tests/a.rs` has `fn answer(x: u32) { assert!(x > 0); assert!(x < 9); }` and `#[test] fn one() { answer(1); }`, `tests/b.rs` has `fn answer(x: u32) { assert!(x > 0); assert!(x < 9); assert!(x != 5); }` and `#[test] fn two() { answer(1); }`, and the change runs `git mv tests/a.rs tests/it/a.rs` and `git mv tests/b.rs tests/it/b.rs` and deletes `assert!(x != 5);` from `answer` in `tests/it/b.rs` only
- **THEN** `sj audit` reports exactly one finding, `weakened-test tests/it/b.rs › answer (3 → 2 assertions)`, and exits 1

### Requirement: Assertions in comments do not count
The audit SHALL leave out comments when it counts a test's or helper's assertions, its calls to configured assertion helpers and its calls to same-file helpers, on both sides of the change: Rust and JS/TS line and block comments, and Python `#` comments, on their own line or after code. A comment marker inside a string literal SHALL NOT start a comment. A commented-out `#[should_panic]` SHALL NOT count. A change to an assertion in a comment SHALL NOT be reported as `rewritten-expectation`.

#### Scenario: AUDIT-046 Commenting out an assertion weakens a Rust or TypeScript test
- **WHEN** the change turns the only assertion of `totals` in `tests/cart.rs` into `// assert_eq!(total(), 5);` and the only one of `adds` in `cart.test.ts` into `// expect(add(2, 3)).toBe(5);`
- **THEN** `sj audit` reports `weakened-test tests/cart.rs › totals (1 → 0 assertions)` and `weakened-test cart.test.ts › adds (1 → 0 assertions)`, and exits 1

#### Scenario: AUDIT-047 Trailing and block comments do not count
- **WHEN** the change turns the only assertion of `trailing` in `tests/cart.rs` into `run(); // assert_eq!(total(), 5);`, that of `nested` into `/* a /* b */ assert_eq!(total(), 5); */`, and that of `block` in `cart.test.ts` into a `/* … */` comment over three lines with `expect(add(2, 3)).toBe(5);` on the second
- **THEN** `sj audit` reports `weakened-test` with `(1 → 0 assertions)` for `trailing`, `nested` and `block`

#### Scenario: AUDIT-048 Commented-out Python checks do not count
- **WHEN** the change turns the only check of `test_rejects` in `tests/test_cart.py` into `# with pytest.raises(ValueError):` and that of `test_total` into `pass  # self.assertEqual(total(), 5)`
- **THEN** `sj audit` reports `weakened-test` with `(1 → 0 assertions)` for both tests

#### Scenario: AUDIT-049 A comment marker inside a string hides nothing
- **WHEN** the change adds to `tests/urls.rs` the test `links` with `let u = "http://x"; assert_eq!(u, link());` on one line and the test `unchecked` with `let u = "http://x"; // assert_eq!(u, link());`, and the same pair with `"#1"` to `tests/test_tags.py` as `test_tag` (`tag = "#1"; self.assertEqual(tag, first())`) and `test_unchecked` (`tag = "#1"  # self.assertEqual(tag, first())`)
- **THEN** `sj audit` reports `assertion-free-test` for `unchecked` and `test_unchecked`, and nothing for `links` or `test_tag`

#### Scenario: AUDIT-050 A helper call or helper assertion in a comment does not count
- **WHEN** `tests/cart.rs` defines `fn check(got: u32) { assert_eq!(got, 5); }` and the change turns the only `check(total());` of `totals` into `run(); // check(total());`, and, in a second repository with the same files, the change turns the body of `check` into `// assert_eq!(got, 5);`
- **THEN** `sj audit` reports `weakened-test tests/cart.rs › totals (1 → 0 assertions)` in the first repository and `weakened-test tests/cart.rs › check (1 → 0 assertions)` in the second

#### Scenario: AUDIT-051 A commented-out should_panic does not count
- **WHEN** the change turns `#[should_panic]` above the test `rejects` in `tests/cart.rs`, its only check, into `// #[should_panic]`
- **THEN** `sj audit` reports `weakened-test tests/cart.rs › rejects (1 → 0 assertions)`

#### Scenario: AUDIT-052 Editing a commented-out assertion is not a rewritten expectation
- **WHEN** the change edits `src/lib.rs` and, in the test `totals`, changes `// assert_eq!(total(), 4);` to `// assert_eq!(total(), 5);` and leaves its live assertion as it was
- **THEN** `sj audit` prints `audit: clean` and exits 0

### Requirement: The audit reads a subfolder project's files from its root
The audit SHALL match changed files to test files relative to the project root, so a project in a subfolder of its repository is audited like one at the top.

#### Scenario: AUDIT-080 A weakened test is found in a subfolder project
- **WHEN** the project is in `pkg/` and the change removes the only assertion of `math_001_one` in `tests/one.rs`
- **THEN** `sj audit --base main`, run in `pkg/`, reports `weakened-test tests/one.rs › math_001_one (1 → 0 assertions)` and exits 1

### Requirement: Rust attributes inside string literals do not make tests
The Rust scanner SHALL ignore attributes, `fn` headers and `// spec:` comments on lines that lie inside a string literal (normal strings, raw strings `r"…"` and `r#"…"#`, and their byte forms) or inside a `/* … */` block comment, so text in a fixture or a commented-out block never becomes a test or marks one skipped. A `fn` item inside a string literal or a comment SHALL NOT be a same-file helper.

#### Scenario: AUDIT-062 A #[test] line inside a string is not a test
- **WHEN** the change adds to `tests/gen.rs` `const SRC: &str = "` and `const RAW: &str = r#"`, each followed by lines `#[test]` and `fn x() {}` (`fn y() {}` in the raw string) and a closing `";` or `"#;`, and `#[test] fn renders() { assert!(SRC.contains("x") && RAW.contains("y")); }`
- **THEN** `sj audit` prints `audit: clean` and exits 0

#### Scenario: AUDIT-063 A test after a multi-line raw string is still found
- **WHEN** the change adds to `tests/gen.rs` `const RAW: &str = r#"` with lines `{` and `}"#;`, then `#[test] fn bare() { let _ = RAW; }`
- **THEN** `sj audit` reports `assertion-free-test tests/gen.rs › bare` and exits 1

#### Scenario: AUDIT-067 A #[test] inside a block comment is not a test
- **WHEN** `tests/cart.rs` has `#[test] fn totals()` asserting `assert_eq!(1, 1);`, and the change adds above it the lines `/*`, `#[test]`, `fn old() {}` and `*/`
- **THEN** `sj audit` prints `audit: clean` and exits 0

#### Scenario: AUDIT-068 An #[ignore] that ends a block comment does not skip the test below
- **WHEN** `tests/cart.rs` has `#[test] fn totals()` asserting `assert_eq!(1, 1);`, and the change adds directly above `#[test]` the lines `/* disabled while flaky:` and `#[ignore] */`
- **THEN** `sj audit` prints `audit: clean` and exits 0

#### Scenario: AUDIT-070 A test below a block comment is still found
- **WHEN** the change adds to `tests/cart.rs` the lines `/* checks the empty cart */`, `#[test]` and `fn bare() { let _ = 1; }`
- **THEN** `sj audit` reports `assertion-free-test tests/cart.rs › bare` and exits 1

#### Scenario: AUDIT-069 A fn inside a string is not a same-file helper
- **WHEN** the change adds to `tests/gen.rs` `const SRC: &str = "`, `fn check(x: u32) { assert!(x > 0); }` and `";` on three lines, then `fn check(x: u32) -> u32 { x }` and `#[test] fn uses() { check(1); }`
- **THEN** `sj audit` reports `assertion-free-test tests/gen.rs › uses` and exits 1

### Requirement: A JS function whose body is JSX ends at its last tag
The audit SHALL end an arrow function whose unparenthesised body is JSX at its closing or self-closing tag, so a helper takes no assertion from the statements after it.

#### Scenario: AUDIT-083 A JSX helper without a semicolon takes no later assertion
- **WHEN** a test file has `const ui = () => <p>x</p>`, `() => <>x</>` or `() => <App />` without a semicolon, then a test holding `expect(1).toBe(1)`, then `it('A-1 renders', () => { render(ui()) })`
- **THEN** `sj audit` reports `assertion-free-test` for `A-1 renders`
