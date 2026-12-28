# trace Specification

## Purpose
Map every spec scenario to the tests that cover it, by stable scenario ID, and report scenarios that have no test (gaps) and tests that name an unknown ID (orphans).

## Requirements

### Requirement: Scenario IDs are parsed from spec headings
The system SHALL extract a scenario ID from every `#### Scenario:` heading whose
name begins with an ID of the form `PREFIX-NNN` (uppercase letters, a hyphen,
one or more digits), recording the spec file and line.

#### Scenario: TRACE-001 Parse scenario IDs from headings
- **WHEN** a spec file contains `#### Scenario: AUTH-003 Reject expired token`
- **THEN** the parser returns scenario `AUTH-003` named `Reject expired token` with its file path and line number

#### Scenario: TRACE-002 Headings without an ID are reported, not dropped
- **WHEN** a spec file contains `#### Scenario: Reject expired token` with no ID
- **THEN** the parser returns it as an unidentified scenario with its file and line

### Requirement: Spec files are discovered under the spec root
The system SHALL read `specs/**/spec.md` and `changes/*/specs/**/spec.md` under
the spec root and SHALL ignore `changes/archive/`.

#### Scenario: TRACE-003 Discover current and change specs, skip archive
- **WHEN** the spec root holds `specs/a/spec.md`, `changes/x/specs/b/spec.md` and `changes/archive/old/specs/c/spec.md`
- **THEN** scenarios from the first two files are returned and none from the archive

### Requirement: Tests are matched to scenario IDs
The system SHALL match a Rust test to a scenario when the test function name
contains the ID with `-` replaced by `_`, compared case-insensitively, or when a
`// spec: <ID>` comment appears within the lines directly above the test.

#### Scenario: TRACE-004 Match IDs in Rust test names and spec comments
- **WHEN** a test file contains `fn auth_003_rejects_expired()` and another test preceded by `// spec: AUTH-004`
- **THEN** the matcher returns links AUTH-003 → `auth_003_rejects_expired` and AUTH-004 → that test, each with file and line

### Requirement: The trace report lists gaps and orphans
The system SHALL report every scenario with its linked tests, every scenario with
no test, and every test linked to an ID that no scenario defines.

#### Scenario: TRACE-005 Report mapped, gaps and orphans
- **WHEN** scenarios AUTH-001 and AUTH-002 exist and tests reference AUTH-001 and AUTH-009
- **THEN** the report shows AUTH-001 as mapped, AUTH-002 as a gap and AUTH-009 as an orphan

#### Scenario: TRACE-006 sj trace prints a compact report and supports JSON
- **WHEN** `sj trace` runs in a repo with one gap
- **THEN** it prints a summary line with counts and one line per gap, exiting 0, and `--json` prints the same data as JSON
- **AND** with `--strict` it exits 1

### Requirement: Test files are found through each suite's globs
The system SHALL find test files for each configured suite by matching its `tests` globs under the package path, respecting `.gitignore`. When a suite declares no globs, the runner's defaults SHALL apply: vitest and Jest `**/*.{test,spec}.{ts,tsx,js,jsx,mts,cts}`, Playwright `**/*.spec.ts` under its configured test directory, pytest `**/test_*.py` and `**/*_test.py`, and cargo the current Rust rule.

#### Scenario: TRACE-007 Co-located and tests-folder files are both found
- **WHEN** package `apps/api` has a vitest suite with default globs and contains `src/auth.test.ts` and `tests/unit/models.test.ts`
- **THEN** both files are scanned and their tests belong to package `apps/api`, suite `vitest`

#### Scenario: TRACE-008 Files outside every suite are not scanned
- **WHEN** `scripts/seed.ts` contains a call `test("AUTH-003 x")` and matches no suite's globs
- **THEN** it produces no test and no orphan

### Requirement: TypeScript and JavaScript tests link by title, describe or comment
In vitest, Jest and Playwright files the system SHALL treat each `it(…)`, `test(…)` and their `.only`/`.skip`/`.each` forms with a string-literal title as a test. A test SHALL link to every scenario ID that appears in its own title, in the title of any enclosing `describe(…)`, or in a `// spec: <IDs>` comment on the lines directly above the test or its `describe`. A test's name is its titles joined with ` > `.

#### Scenario: TRACE-009 ID in an it() title
- **WHEN** `auth.test.ts` contains `it("AUTH-003 rejects expired token", …)`
- **THEN** the trace links AUTH-003 to the test `AUTH-003 rejects expired token` with its file and line

#### Scenario: TRACE-010 ID in a describe() title applies to every test inside
- **WHEN** `describe("AUTH-004 refresh", () => { it("issues a new token"); it("revokes the old one") })`
- **THEN** both tests link to AUTH-004, named `AUTH-004 refresh > issues a new token` and `AUTH-004 refresh > revokes the old one`

#### Scenario: TRACE-011 Spec comment above a Playwright test
- **WHEN** an e2e file has `// spec: CHAT-002, CHAT-003` on the line above `test("sends a message", …)`
- **THEN** that test links to CHAT-002 and CHAT-003

#### Scenario: TRACE-012 Skipped tests are found and marked
- **WHEN** a file contains `it.skip("AUTH-005 pending case", …)`
- **THEN** the trace links AUTH-005 to that test and marks it `skipped`

### Requirement: Python tests link by name, marker or comment
In pytest files the system SHALL treat functions named `test*` at module level or inside `Test*` classes as tests. A test SHALL link to a scenario ID that appears in its name (`-` written as `_`, any case), in a `@pytest.mark.spec("<ID>", …)` decorator, or in a `# spec: <IDs>` comment on the lines directly above the function or its class.

#### Scenario: TRACE-013 ID in a pytest function name
- **WHEN** `tests/test_inventory.py` defines `def test_inv_002_removes_item():`
- **THEN** the trace links INV-002 to `test_inv_002_removes_item`

#### Scenario: TRACE-014 pytest marker and class-level comment
- **WHEN** `# spec: INV-003` sits above `class TestDiff:`, whose method `test_added` also has `@pytest.mark.spec("INV-004")`
- **THEN** `TestDiff::test_added` links to INV-003 and INV-004

### Requirement: Trace reports which package and suite each test belongs to
Every linked test in the trace report SHALL carry its package path and suite runner. `sj trace` SHALL warn once per package that has files matching its `sources` globs but no suite.

#### Scenario: TRACE-015 Package and suite appear in JSON
- **WHEN** `sj trace --json` runs in the polyglot fixture
- **THEN** each test entry has `package` and `suite` fields, e.g. `apps/api` and `vitest`

#### Scenario: TRACE-016 A package without a suite warns
- **WHEN** package `packages/ui` has `src/button.tsx` and no suite
- **THEN** `sj trace` prints `warn    no test suite: packages/ui`

### Requirement: A trace baseline records known gaps and orphans
`sj trace --write-baseline` SHALL write every current gap and orphan to `<spec_root>/trace-baseline.txt`, one entry per line, sorted. A gap is written as `gap <ID>`. An orphan is written as `orphan <ID> <test file> <test name>`. It SHALL replace any existing baseline and exit 0.

#### Scenario: TRACE-017 Writing the baseline lists every gap and orphan
- **WHEN** AUTH-005 and AUTH-002 are gaps and `tests/auth.rs` has `auth_009_old` naming the unknown ID AUTH-009, and `sj trace --write-baseline` runs
- **THEN** `specjutsu/trace-baseline.txt` holds exactly the lines `gap AUTH-002`, `gap AUTH-005` and `orphan AUTH-009 tests/auth.rs auth_009_old`, in that order, and the command exits 0

### Requirement: Baselined entries are counted, not listed
When `<spec_root>/trace-baseline.txt` exists, `sj trace` SHALL print one line only for each gap or orphan the baseline doesn't list. Its summary line SHALL give the total count with the number known from the baseline in parentheses. `--json` SHALL mark each gap and orphan with `"known": true` or `false`. `--strict` SHALL exit 1 only when there is an entry the baseline doesn't list, or a stale baseline entry.

#### Scenario: TRACE-018 Only new gaps get a line
- **WHEN** the baseline lists `gap AUTH-002` and `gap AUTH-005`, AUTH-006 is also a gap, and `sj trace --strict` runs
- **THEN** it prints one gap line, for AUTH-006, and a summary containing `3 gaps (2 known)`, and exits 1
- **AND** with `--json` AUTH-006 has `"known": false` and AUTH-002 has `"known": true`

#### Scenario: TRACE-019 Known entries alone pass --strict
- **WHEN** the baseline lists `gap AUTH-002` and `orphan AUTH-009 tests/auth.rs auth_009_old`, those are the only gap and orphan, and `sj trace --strict` runs
- **THEN** it prints no gap or orphan line and exits 0

### Requirement: Stale baseline entries are reported
A baseline entry that is no longer a gap or orphan SHALL be reported as `stale <entry> (remove from trace-baseline.txt)`, and `sj trace --strict` SHALL exit 1 when there is one. `--json` SHALL list them in a `stale` array, as their baseline lines. `sj trace --write-baseline` drops stale entries.

#### Scenario: TRACE-020 A gap that gained a test is stale
- **WHEN** the baseline lists `gap AUTH-002`, a test now names AUTH-002, and `sj trace --strict` runs
- **THEN** it prints `stale gap AUTH-002 (remove from trace-baseline.txt)` and exits 1
- **AND** with `--json` the `stale` array is exactly `["gap AUTH-002"]`
- **AND** after `sj trace --write-baseline` the baseline no longer lists AUTH-002

### Requirement: Ignored Rust tests are marked skipped
The Rust test scanner SHALL mark a test `skipped` when an `#[ignore]` or `#[ignore = "<reason>"]`
attribute appears among the attributes directly above it, as the JS and Python scanners do for
their skip markers.

#### Scenario: TRACE-021 An ignored Rust test is marked skipped
- **WHEN** AUTH-006 exists and a test file has, on separate lines, `#[test]`, `#[ignore = "slow integration test"]` and `fn auth_006_bulk_import()`
- **THEN** `sj trace --json` links AUTH-006 to `auth_006_bulk_import` with `"skipped": true`

### Requirement: Rust property tests are marked
The Rust test scanner SHALL mark a test `property` when the test function is inside a
`proptest!` block or carries a `#[proptest]` attribute. `sj trace --json` SHALL report
`"property": true` on such a test and `"property": false` on every other test.

#### Scenario: TRACE-022 A test inside a proptest block is a property test
- **WHEN** PAY-020 exists and a Rust test file has `proptest! {` followed by `#[test]` and `fn pay_020_refund_le_charge(charge in 0u64..10_000, refund in 0u64..10_000)`
- **THEN** `sj trace --json` links PAY-020 to `pay_020_refund_le_charge` with `"property": true`

#### Scenario: TRACE-023 A proptest attribute marks a property test
- **WHEN** PAY-020 exists and a Rust test file has `#[proptest]` directly above `fn pay_020_refund_le_charge(charge: u64, refund: u64)`
- **THEN** `sj trace --json` links PAY-020 to `pay_020_refund_le_charge` with `"property": true`

### Requirement: Python property tests are marked
The Python test scanner SHALL mark a test `property` when a `@given(...)` or
`@hypothesis.given(...)` decorator is among its decorators and the file imports
`hypothesis` (`import hypothesis` or `from hypothesis import ...`).

#### Scenario: TRACE-024 A Hypothesis test is a property test
- **WHEN** PAY-020 exists and a Python test file has `from hypothesis import given, strategies as st` and `@given(st.integers(), st.integers())` directly above `def test_pay_020_refund_le_charge(charge, refund):`
- **THEN** `sj trace --json` links PAY-020 to `test_pay_020_refund_le_charge` with `"property": true`

### Requirement: TypeScript and JavaScript property tests are marked
The JS/TS test scanner SHALL mark a test `property` when its body calls `<name>.assert(` or
`<name>.property(` or `<name>.asyncProperty(`, where `<name>` is bound by an import or
`require` of `fast-check` in the same file. A call through any other name SHALL NOT mark the
test.

#### Scenario: TRACE-025 A fast-check test is a property test
- **WHEN** PAY-020 exists and a test file has `import fc from 'fast-check'` and `it('PAY-020 refund never exceeds the charge', () => { fc.assert(fc.property(fc.nat(), fc.nat(), check)) })`
- **THEN** `sj trace --json` links PAY-020 to that test with `"property": true`

#### Scenario: TRACE-026 A property call through another name is not a property test
- **WHEN** PAY-020 exists, a test file imports nothing from `fast-check`, and its test `PAY-020 refund never exceeds the charge` calls `helpers.property(check)`
- **THEN** `sj trace --json` links PAY-020 to that test with `"property": false`

### Requirement: FOR ALL scenarios without a property test are listed
`sj trace` SHALL list every FOR ALL scenario whose linked tests are all non-property tests
as `not-property <ID> <test>...`, and `sj trace --json` SHALL list those IDs under
`not_property`. A FOR ALL scenario with no test at all SHALL be a gap, as before, and not
listed as `not-property`. `--strict` SHALL exit 1 when any are listed. Whether a scenario is FOR ALL SHALL
be read from an open change's copy of it when there is one, as the gate does.

#### Scenario: TRACE-027 A FOR ALL scenario with only example tests is listed
- **WHEN** FOR ALL scenario PAY-020 is linked only to `pay_020_refund_of_50_on_100` and that test is not a property test
- **THEN** `sj trace` prints `not-property PAY-020 pay_020_refund_of_50_on_100`, `sj trace --json` lists `PAY-020` under `not_property`, and `sj trace --strict` exits 1

#### Scenario: TRACE-028 A change that adds FOR ALL to a scenario is checked by its copy
- **WHEN** `specs/pay/spec.md` has PAY-020 without a FOR ALL step, an open change MODIFIES PAY-020 to add `- **FOR ALL** charges and refund requests`, and its only test `pay_020_refund_of_50_on_100` is not a property test
- **THEN** `sj trace` prints `not-property PAY-020 pay_020_refund_of_50_on_100`

#### Scenario: TRACE-029 [keep] A change that removes FOR ALL from a scenario is not listed
- **WHEN** `specs/pay/spec.md` has PAY-020 with a FOR ALL step, an open change MODIFIES PAY-020 to drop it, and its only test is not a property test
- **THEN** `sj trace` lists no `not-property` line and `sj trace --strict` exits 0

### Requirement: Tests in other languages link by spec comment or test name
For a test file in a `junit` suite that no dedicated reader handles (any extension other than
Rust, JS/TS and Python), the system SHALL find tests with the suite's `test_pattern`, or the
built-in default `^\s*(?:(?:@[\w.:]+(?:\([^)]*\))?|\[[^\]]*\])\s*)*(?:func|fun|def|fn|function)\s+(?:\([^)]*\)\s*)?([A-Za-z_][A-Za-z0-9_]*)`
when none is set; each line it matches is a test named by its capture group, also when the line
starts with an annotation. A `spec: ID`
comment written with any line-comment marker (`//`, `#`, `--`, `;`) SHALL link the next test
when only blank lines, comment lines and annotation lines lie between them. An annotation line
SHALL hold nothing but annotations and an optional trailing comment (line or `/* */`), where an annotation
is `@name` with optional arguments in balanced parentheses, also after a space, `[...]` or `#[...]`, and brackets
inside quotes don't count; a line with an annotation followed by other code breaks the link
unless the pattern matches it. A line starting with `#[` is not a comment line; a line holding only a
`/* */` comment is one. The system SHALL also read IDs from the test's name: `AUTH-003` written as is,
or a run of capital letters closing a name segment followed by a number segment, so
`Test_AUTH_003_x` and `TestAUTH_003_x` give AUTH-003; lowercase segments such as
`test_refund_2` give no ID. A match that carries no ID SHALL NOT be reported as a test. A
test's body SHALL run from its matched line to the line before the next declaration, or to
the end of the file, leaving out blank, comment and annotation lines at its
end. A declaration is a line, other than a comment line, that the suite's pattern matches,
that the default pattern matches, or that the default pattern matches once leading modifiers
(`public`, `private`, `protected`, `internal`, `static`, `final`, `open`, `override`,
`suspend`, `async`, `inline`, `export`, `local`) are dropped; only lines the suite's pattern matches
can be tests.

#### Scenario: TRACE-030 A spec comment links a Go test
- **WHEN** a junit suite with tests `**/*_test.go` holds `pay/refund_test.go` whose line 7 is `// spec: PAY-001` and line 8 is `func TestRefund(t *testing.T) {`
- **THEN** `sj trace --json` lists test `TestRefund` at `pay/refund_test.go` line 8, suite `junit`, linked to PAY-001

#### Scenario: TRACE-031 Any comment marker introduces a spec comment
- **WHEN** a junit suite holds `spec/refund.rb` with `# spec: PAY-002` above `def test_refund` and `test/refund.lua` with `-- spec: PAY-003` above `function test_refund()`
- **THEN** `sj trace` links the Ruby test to PAY-002 and the Lua test to PAY-003

#### Scenario: TRACE-032 IDs in a configured test-name pattern
- **WHEN** a junit suite sets `test_pattern = '^\s*it\s+"([^"]+)"'` and `spec/refund_spec.rb` contains `it "PAY-004 refunds the charge" do`
- **THEN** `sj trace` links test `PAY-004 refunds the charge` to PAY-004

#### Scenario: TRACE-033 An ID in a Go test's name links it
- **WHEN** `pay/refund_test.go` in a junit suite contains `func TestPAY_005_partial(t *testing.T) {` with no spec comment
- **THEN** `sj trace` links test `TestPAY_005_partial` to PAY-005

#### Scenario: TRACE-034 Annotations between the comment and the test keep the link
- **WHEN** `src/test/kotlin/RefundTest.kt` in a junit suite has `// spec: PAY-006`, then `@Test`, then `fun refundsTwice() {`
- **THEN** `sj trace` links test `refundsTwice` to PAY-006

#### Scenario: TRACE-035 Code between the comment and the test breaks the link
- **WHEN** `pay/refund_test.go` has `// spec: PAY-007`, then `var fixture = 1`, then `func TestRefund(t *testing.T) {`
- **THEN** `sj trace` reports no test linked to PAY-007

#### Scenario: TRACE-036 Functions without an ID are not tests
- **WHEN** `pay/refund_test.go` in a junit suite contains only `func helper() int {` and `func TestRefund(t *testing.T) {`, neither with an ID
- **THEN** `sj trace --json` lists no test from that file

#### Scenario: TRACE-037 A generic test's body runs until the next declaration
- **WHEN** the change adds `pay/refund_test.go` to a junit suite with, in order, the lines `// spec: PAY-001`, `func TestRefund(t *testing.T) {`, `got := refund(5)`, `assert.Equal(t, 5, got)`, `}`, a blank line, `// spec: PAY-002`, `func TestVoid(t *testing.T) {`, `void(5)` and `}`
- **THEN** `sj audit` reports `assertion-free-test pay/refund_test.go › TestVoid` and no finding for `TestRefund`

#### Scenario: TRACE-038 Lowercase name segments carry no ID
- **WHEN** `spec/refund.rb` in a junit suite contains `def test_refund_2` and `def helper_v_2`, with no spec comment
- **THEN** `sj trace --json` lists no test from that file, and `sj audit` on a change adding the file reports no finding for it

#### Scenario: TRACE-039 An annotation on the declaration line keeps the link
- **WHEN** `src/test/kotlin/RefundTest.kt` in a junit suite has `// spec: PAY-001`, then `@Test fun refundsFive() { refund(5) }`, then `fun other() { refund(6) }`
- **THEN** `sj trace` links test `refundsFive` to PAY-001 and links no test named `other`

#### Scenario: TRACE-040 An annotated declaration the pattern misses breaks the link
- **WHEN** Kotlin files in a junit suite each have `// spec: PAY-001`, then one of ``@Test fun `refunds five`() { refund(5) }``, `@Test private fun refundsFive() { refund(5) }` or `#[Test] public function refundsFive() { refund(5); }`, then `fun other() {`
- **THEN** `sj trace` links no test to PAY-001

#### Scenario: TRACE-041 Brackets inside annotation arguments keep the link
- **WHEN** `src/test/kotlin/RefundTest.kt` in a junit suite has `// spec: PAY-001`, then `@DisplayName("refund :) (five)") @Tag(name(1)) // slow`, then `#[Group("a]")]`, then `fun refundsFive() {`
- **THEN** `sj trace` links test `refundsFive` to PAY-001

### Requirement: The scan reads every test file it matches
Wherever it looks for tests in the working tree, the system SHALL read a test file that isn't valid
UTF-8 as it reads one of a commit: decoded with replacement characters, so the same bytes give the
same tests on both sides. When a test file it matches is there but can't be read, the command SHALL
stop with exit 2 and an error that names the file, never go on as if it held no test;
`sj migrate --write` SHALL warn instead, since it scans after its work is done, `sj watch` SHALL print
the error and go on, and the pre-edit hook SHALL give it as a reason (ADAPT-132). A file that is gone
when the scan comes to read it SHALL count as absent.

#### Scenario: TRACE-042 Tests in a file that isn't UTF-8 are found
- **WHEN** a cargo suite's `tests/a.rs` has the comment `// caf` followed by the byte E9 above `fn math_001_adds()`, a vitest suite's `tests/b.test.ts` has the same comment above `test('MATH-002 multiplies', …)`, and `sj trace` runs
- **THEN** it exits 0 and prints `trace: 2 mapped, 0 gaps, 0 orphans, 0 without ID`

#### Scenario: TRACE-043 A test file that can't be read stops the command
- **WHEN** a vitest suite's `tests/a.test.ts`, which holds the test `MATH-001 adds`, has no read permission (on Windows: another process holds it open without sharing it), and `sj trace`, `sj test MATH-001` and `sj gate --base main` run
- **THEN** each exits 2, stderr says `cannot read tests/a.test.ts`, and none prints a `trace:`, `test:` or `gate:` line

#### Scenario: TRACE-044 No test is found in a UTF-16 file
- **WHEN** a vitest suite's `tests/a.test.ts` holds `test('MATH-001 adds', …)` in UTF-16 with a byte order mark, and `sj trace` runs
- **THEN** it exits 0 and lists `gap     MATH-001 Adds`

#### Scenario: TRACE-045 A test file deleted during the scan counts as absent
- **WHEN** the reader of the working tree's test files is given `tests/a.test.ts`, which is no longer there
- **THEN** it returns nothing, and no error, which both scans of the working tree take for a file with no tests

### Requirement: Trace covers the shared scenarios this repo owns
`sj trace` SHALL join tests with the local scenarios and with the shared scenarios of the listed
capabilities, from `specs/` and open changes. A shared scenario of another capability SHALL be
neither a gap, nor make a test that names it an orphan. Files in the shared folder SHALL NOT be
read as tests. A shared folder that is not checked out SHALL be an environment error, never an
empty set of specs.

#### Scenario: TRACE-046 Only owned shared scenarios are gaps
- **WHEN** the shared specs have `AUTH-001` under `auth` and `BILL-001` under `billing`, the repo lists `auth`, no test names either, and `sj trace` runs
- **THEN** `AUTH-001` is a gap and no line names `BILL-001`

#### Scenario: TRACE-047 A test of a shared scenario the repo doesn't own is not an orphan
- **WHEN** the repo lists `auth` only, a test is named `bill_001_charges_once`, and `sj trace` runs
- **THEN** no orphan is reported

#### Scenario: TRACE-048 A submodule that isn't checked out stops the run
- **WHEN** `contract` is a submodule that was never initialised, and `sj trace` runs
- **THEN** it exits 2 and prints `git submodule update --init contract`

#### Scenario: TRACE-049 Tests inside the shared folder are not the repo's tests
- **WHEN** `contract/tests/a.rs` has a test named `auth_001_expired`, the repo has no test for `AUTH-001`, and `sj trace` runs
- **THEN** `AUTH-001` is a gap

### Requirement: JSX, regex literals and stray quotes don't hide a test
When reading vitest, Jest and Playwright files the system SHALL find a test that follows or surrounds the JSX tags, regex literals, apostrophes and unclosed quotes, backticks and slashes of the scenarios below.

#### Scenario: TRACE-050 A JSX closing tag is not a regex
- **WHEN** a test is `it("AUTH-001 x", () => { render(<div>x</div>) });`, the same with `render(<>x</>)`, or written without semicolons on the line after `const ui = <p>x</p>` inside a `describe` or after `const ui = <App />`
- **THEN** the trace links AUTH-001 to the test `AUTH-001 x`

#### Scenario: TRACE-051 A regex after a condition or a block is read as a regex
- **WHEN** inside `it("AUTH-002 y", …)`, a ``/\(/`` follows `if (x)`, `while (x)`, `for await (a of b)` or `with (o)`, or stands first on its line after a block's `}`
- **THEN** the trace links AUTH-002 to `AUTH-002 y`, as it does when the call holds `((a) / 2) / 3`, `(x.if(a) / 2) / 3`, `({a}/{b}) / 2`, `({n}` then `/ total) / 2` on the next line, or `{xs.map(() => <A b={x}` then `/>)}</ul>`

#### Scenario: TRACE-052 An apostrophe in JSX text is not a string
- **WHEN** a test is `it("AUTH-003 z", () => { render(wrap(<p>don't</p>)); t('a') });`, or one whose body is `return'a('`
- **THEN** the trace links AUTH-003 to `AUTH-003 z`

#### Scenario: TRACE-053 A quote, backtick or slash with no closer is a plain character
- **WHEN** a lone backtick stands in JSX text above `it("AUTH-004 w", …)`, or its call holds `<p>"</p>)`, JSX text `(/ month)` on a line of its own or as `<p>(/ month)</p>`, or a `'…(…'` string continued with `\` over an LF or CRLF line break
- **THEN** the trace links AUTH-004 to `AUTH-004 w`, and an `it(` inside a template literal closed on a later line is still not a test
