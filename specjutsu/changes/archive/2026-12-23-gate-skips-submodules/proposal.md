## Why

A project with a git submodule in a folder that a suite's `tests` glob matches can't run `sj gate` at
all: every run exits 2, whatever the branch changes. `sj ids rebase` stops the same way once there is
an ID clash to resolve.

**Root cause:** `Git::tree` lists a submodule among the tree's files, and `Tree::paths()` returns it
as one. `testscan::scan_listed` then reads every listed path a suite matches, and a submodule can't
be read: its entry names a commit of another repository. Only `Tree::read`, which the audit uses,
knows a submodule from a file. Every caller that pairs `paths()` with `show` has the fault: the
gate's scan of the base's tests, the test-drift check's scan of a `test(<ID>)` commit, and
`sj ids rebase`'s scan of the base tip. The test-drift check has it a second time where it doesn't
use `Tree`: it reads the paths of a `git diff --name-status`, submodules included, with `git show`.

**Why the tests missed it:** GATE-211 puts its submodule at `vendor`, which no suite matches.

Kind: bug

## Current Behaviour

- `main` has a submodule at `tests/vendor`, a vitest suite has `tests = ["tests/**"]`, and the branch
  only adds `notes.md`: `sj gate --base main` exits 2 with `reading <sha>:tests/vendor failed:
  git cat-file answered <id> missing`. `sj audit --base main` prints `audit: clean`.
- With an ID clash, `sj ids rebase --base main --dry-run` exits 2 with the same error.
- With a scenario proven on the branch, the test-drift check stops on the submodule too.

## Expected Behaviour

- A submodule counts as absent wherever these commands read a commit: the gate and `sj ids rebase`
  go on without it (GATE-213), and so does the test-drift check, which doesn't take a moved
  submodule for an edited test (GATE-214).

## Unchanged Behaviour

- A test file git can't read still ends the gate with exit 2 and its name, next to a submodule too
  (GATE-215). GATE-209 to GATE-212 stay as they are.

## Impact

`crates/sj-core/src/git.rs` and `gate/test_drift.rs`, their tests, `README.md`, `site/manual.html`
and `CHANGELOG.md`. No new dependency, flag or setting.
