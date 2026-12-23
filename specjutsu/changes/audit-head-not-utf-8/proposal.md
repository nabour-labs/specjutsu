## Why

When a branch saves a test file in Latin-1 or another encoding that isn't UTF-8, `sj audit` and
`sj gate` report every test in it as removed, though all of them are still there. The author is told
to restore tests that exist, or to allow a removal that didn't happen.

**Root cause:** `audit::run` in `crates/sj-core/src/audit.rs` reads the branch's files with
`std::fs::read_to_string(…).ok()`. That fails for a file that isn't UTF-8, and `.ok()` makes the
failure the same `None` as a file that isn't there. The `--registry` check reads the branch's
manifests a second time with the same call, so a dependency added to one is never looked up.

**Why the tests missed it:** GATE-212 covers the base side only, and base-spec-read-errors named the
head side as another fault with another fix.

Kind: bug

## Current Behaviour

- `tests/a.rs` gets a Latin-1 `é` in a comment on the branch, its test unchanged:
  `sj audit --base main` exits 1 with `removed-test`. With the assertions cut from 2 to 1 it says
  `removed-test` too, not `weakened-test`.
- `requirements.txt` gets such a comment and an unknown package:
  `sj audit --base main --registry` prints `audit: clean`.

## Expected Behaviour

- The file is read as the base's is (GATE-212): its tests are compared (GATE-216) and its
  dependencies checked (GATE-218).

## Unchanged Behaviour

- A test file the branch deleted is still `removed-test` (GATE-217).

## Impact

`crates/sj-core/src/audit.rs`, its tests, `README.md` and `CHANGELOG.md`. No new dependency, flag or
setting.
