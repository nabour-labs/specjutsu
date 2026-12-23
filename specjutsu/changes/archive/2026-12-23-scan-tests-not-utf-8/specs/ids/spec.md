## ADDED Requirements

### Requirement: sj ids rebase keeps the bytes of a test file that isn't UTF-8
When a test linked to a renumbered ID is in a file that isn't valid UTF-8, `sj ids rebase` SHALL
rewrite the link there as in any other test file, and change no other byte of the file.

#### Scenario: IDS-063 A test in a file that isn't UTF-8 follows its new ID
- **WHEN** after the IDS-029 setup `feature`'s test of `MATH-002 Multiplies` is in `tests/mult.rs`, which has a comment with the byte E9 before the test `math_002_multiplies`, a comment `// Not MATH-002's sum.` that is no link, and one with a U+FFFD in valid UTF-8 followed by the bytes FC and E8 after it, and `sj ids rebase --base main` runs
- **THEN** it exits 0 and lists `tests/mult.rs` under the renumber, and the file differs from before only in `math_002_multiplies` being `math_003_multiplies`, and no `still names` line lists it
