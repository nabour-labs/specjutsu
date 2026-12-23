## ADDED Requirements

### Requirement: sj spec infer drafts from a test file that isn't UTF-8
`sj spec infer` SHALL draft scenarios for the untraced tests of a file that isn't valid UTF-8 as for
any other. With `--write` it SHALL change no byte of the file but the comment lines it adds. When it can't write one of the test
files, it SHALL give each file it had already written its original bytes back.

#### Scenario: SPEC-118 A test file that isn't UTF-8 gains a spec comment and nothing else
- **WHEN** `tests/cart.rs` has a comment with the byte E9 before the untraced test `adds_an_item` and one with a U+FFFD in valid UTF-8 followed by the bytes FC and E8 after it, and `sj spec infer tests --capability cart` runs, then the same with `--write`
- **THEN** both exit 0 and draft `CART-001`, the first leaves the file as it was, and after the second the file is the same bytes plus the line `// spec: CART-001` above its `#[test]`

#### Scenario: SPEC-119 [keep] A failed write restores a file that isn't UTF-8
- **WHEN** `tests/a.rs` has a comment with the byte E9 and an untraced test, `tests/b.rs` has another untraced test and can't be written, and `sj spec infer tests --capability cart --write` runs
- **THEN** it exits 2, stderr says `cannot write` and names `tests/b.rs`, and `tests/a.rs` has the bytes it had before
