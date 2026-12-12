## MODIFIED Requirements

### Requirement: Inferred headings come from the test name
The scenario name SHALL be the test's name made into words: a leading `test` word dropped (`test_`,
or `test` followed by an upper-case letter, never `test` inside a longer word),
`_` and `-` turned into spaces, the first letter upper-cased. When nothing is left after the
`test` word is dropped, the heading SHALL be `Test`. A pytest `Class::func` (or
`Outer::Inner::func`) SHALL become each class name, in order, with a leading `Test` word dropped
by the same rule, followed by the function's words. A JS or TS test SHALL be named by its own
title, without the titles of the groups around it, unless another selected test in the same
file would then get the same heading; those tests SHALL keep every title, joined with a space.
In JS and TS titles, `it.each`/`test.each` placeholders SHALL become words: `%s`, `%d`, `%i`,
`%f`, `%j`, `%o`, `%O`, `%p` and `%c` become `value`, `%#` becomes `case`, `%%` becomes `%`,
and `$name` or `$a.b` becomes its key's words (`name`, `a b`).

#### Scenario: SPEC-052 Names from Rust, pytest and JS become headings
- **WHEN** the selected tests are Rust `refund_under_100_auto_approves`, pytest `TestRefunds::test_partial_refund`, JS `Refunds > auto-approves under $100`, Rust `testimony_is_recorded`, pytest `TestimonyRecords::test_saved`, pytest `TestOuter::TestInner::test_x`, and Rust `test_`
- **THEN** their headings are `Refund under 100 auto approves`, `Refunds partial refund`, `Auto-approves under $100`, `Testimony is recorded`, `TestimonyRecords saved`, `Outer Inner x` and `Test`

#### Scenario: SPEC-086 Group titles stay only to tell tests apart
- **WHEN** one JS file holds untraced tests `Cart > adds an item`, `Wishlist > adds an item`, `Cart > empties` and `Identity verification (SPEC 4.11) > T08: rejects expired`, and `sj spec infer` runs on it
- **THEN** their headings are `Cart adds an item`, `Wishlist adds an item`, `Empties` and `T08: rejects expired`

#### Scenario: SPEC-087 Each placeholders become words
- **WHEN** the selected JS tests are `NormalizeCode %s → %s`, `adds $a and $b.total` and `row %# rounds 5%%`
- **THEN** their headings are `NormalizeCode value → value`, `Adds a and b total` and `Row case rounds 5%`

### Requirement: Inferred scenario bodies ask for the behaviour
Each drafted scenario's WHEN SHALL read `the test runs` followed by the last two statements
before the test's first assertion, each as inline code, joined with `, then `. Its THEN SHALL be
the test's assertions as sentences joined with `, ` and a final `, and `; when there are more
than three, the first three joined with `, ` followed by `, and <n> more checks`: `assert_eq!(a, b)`, `self.assertEqual(a, b)` and
`assert a == b` as `` `a` equals `b` ``; `assert_ne!` and `!=` as `` `a` does not equal `b` ``;
`assert!(x)` and `assert x` as `` `x` is true ``, `assert!(!x)` and `assert not x` as
`` `x` is false ``; `expect(a).<matcher>(b)` as `` `a` <matcher words> `b` `` (`toBe` → `is`,
`toHaveLength` → `has length`, `.not.toContain` → `does not contain`); `with pytest.raises(E)` as
`` it raises `E` ``; any other assertion as its statement in inline code. A test whose body
sits on its declaration line (`it('x', () => expect(a).toBe(1))`, `fn x() { assert!(y); }`)
SHALL be read from the text after its opening brace or arrow on that line. A step with
nothing to draft from SHALL instead be
`[NEEDS CLARIFICATION: <what the test sets up | what the test checks> — see <file>:<line>]`.
Every drafted scenario SHALL end with the line
`- [NEEDS CLARIFICATION: confirm the drafted steps — see <file>:<line>]`, so `sj spec check`
reports it until a reader removes it. With `--write`, `<line>` SHALL be the test's
line after the spec comments are inserted, and the lines `--write` prints SHALL use the same lines.
The drafted `proposal.md` SHALL NOT contain the text `NEEDS CLARIFICATION`.

#### Scenario: SPEC-053 Check reports the drafted markers
- **WHEN** `sj spec check infer-refunds` runs on the change written above, whose tests each set up a value and assert on it
- **THEN** it prints one `clarify` line per scenario, each naming `tests/refunds.rs:<line>`, and exits 1

#### Scenario: SPEC-067 Markers point at the test after the comments shift it
- **WHEN** `tests/refunds.rs` declares `fn refund_under_100_auto_approves` on line 2 and `fn refund_over_limit_needs_review` on line 5, each preceded by `#[test]`, and `--write` runs
- **THEN** the markers for REFUNDS-001 and REFUNDS-002 name `tests/refunds.rs:3` and `tests/refunds.rs:7`, the lines where those `fn` declarations now are

#### Scenario: SPEC-088 A Rust test's statements and assertions become WHEN and THEN
- **WHEN** `--write` drafts a Rust test whose body is `let shop = Shop::new();`, `let r = shop.refund(50);`, `assert_eq!(r.status, Status::Approved);` and `assert!(r.notified);`
- **THEN** its steps are ``- **WHEN** the test runs `let shop = Shop::new()`, then `let r = shop.refund(50)` ``, ``- **THEN** `r.status` equals `Status::Approved`, and `r.notified` is true`` and `- [NEEDS CLARIFICATION: confirm the drafted steps — see tests/refunds.rs:<line>]`

#### Scenario: SPEC-089 JS expect chains become THEN sentences
- **WHEN** a drafted JS test has `const cart = makeCart([10, 32]);`, `expect(total(cart)).toBe(42);`, `expect(cart.items).not.toContain('x');` and `expect(cart.items).toHaveLength(2);`
- **THEN** its THEN is ``- **THEN** `total(cart)` is `42`, `cart.items` does not contain `'x'`, and `cart.items` has length `2` ``

#### Scenario: SPEC-090 Pytest asserts and raises become THEN sentences
- **WHEN** a drafted pytest test has `order = make_order(100)`, `result = refund(order, 30)`, `assert result == 70`, `assert not order.closed` and `with pytest.raises(ValueError):`
- **THEN** its WHEN is ``- **WHEN** the test runs `order = make_order(100)`, then `result = refund(order, 30)` `` and its THEN is ``- **THEN** `result` equals `70`, `order.closed` is false, and it raises `ValueError` ``

#### Scenario: SPEC-091 A step with nothing to draft from keeps its marker
- **WHEN** one drafted Rust test's body is only `check_invariants();` and another's is only `assert!(ready());`
- **THEN** the first has a drafted WHEN and THEN `[NEEDS CLARIFICATION: what the test checks — see <file>:<line>]`, the second has WHEN `[NEEDS CLARIFICATION: what the test sets up — see <file>:<line>]` and THEN `` `ready()` is true ``, and `sj spec check` prints two `clarify` lines for each

#### Scenario: SPEC-092 The drafted proposal has no open marker
- **WHEN** `sj spec infer tests/refunds.rs --capability refunds --write` runs
- **THEN** `changes/infer-refunds/proposal.md` does not contain `NEEDS CLARIFICATION`, and no `clarify` line from `sj spec check infer-refunds` names `proposal.md`

#### Scenario: SPEC-093 Long assertion lists are cut after three
- **WHEN** a drafted Rust test asserts `assert_eq!(v[0], 0);` through `assert_eq!(v[4], 4);`
- **THEN** its THEN is ``- **THEN** `v[0]` equals `0`, `v[1]` equals `1`, `v[2]` equals `2`, and 2 more checks``

#### Scenario: SPEC-094 A one-line test is drafted from its own line
- **WHEN** a drafted JS test is `it('adds', () => expect(add(1, 2)).toBe(3));`, another is `it('subtracts', () => { const r = sub(3, 1); expect(r).toBe(2); });`, and a Rust test is `fn ready_now() { assert!(ready()); }`
- **THEN** their THEN steps are `` `add(1, 2)` is `3` ``, `` `r` is `2` `` and `` `ready()` is true ``, and the second's WHEN is ``the test runs `const r = sub(3, 1)` ``
