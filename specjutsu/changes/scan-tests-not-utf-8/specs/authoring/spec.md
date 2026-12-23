## ADDED Requirements

### Requirement: sj spec infer drafts from a test file that isn't UTF-8
`sj spec infer` SHALL draft scenarios for the untraced tests of a file that isn't valid UTF-8 as for
any other. With `--write` it SHALL change no byte of the file but the comment lines it adds.

#### Scenario: SPEC-118 A test file that isn't UTF-8 gains a spec comment and nothing else
- **WHEN** `tests/cart.rs` has a comment with the byte E9 before the untraced test `adds_an_item` and one with the bytes FC and E8 after it, and `sj spec infer tests --capability cart` runs, then the same with `--write`
- **THEN** both exit 0 and draft `CART-001`, the first leaves the file as it was, and after the second the file is the same bytes plus the line `// spec: CART-001` above its `#[test]`
