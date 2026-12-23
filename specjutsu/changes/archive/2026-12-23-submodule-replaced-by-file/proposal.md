## Why

When a branch replaces a git submodule with a plain file at a path the gate lays over the base, such
as `tests/vendor`, `sj gate` can't prove any scenario: it exits 2 with
`overlaying tests/vendor on base: Is a directory`.

**Root cause:** for red-on-base, `run_on_base` in `crates/sj-core/src/gate.rs` checks out the merge
base and copies each changed test file over it with `create_dir_all` and `fs::copy`. That assumes the
base has a file, or nothing, at the path, and folders above it. Git checks a submodule out as an empty
folder, so the copy fails. The fault isn't about submodules: a folder replaced by a file stops the
same way, a file replaced by a folder stops with `File exists`, and where the base has a symbolic
link the copy goes through it and writes outside the checkout. The test-drift replay already lays
files over a checkout without these faults (`copy_working_tree`, GATE-160).

**Why the tests missed it:** every fixture adds a test file or changes one that is a file on the base.

Kind: bug

## Current Behaviour

`main` has the entry below, and the branch adds `MATH-002` with its test and code and replaces it:

- a submodule at `tests/vendor` with a file: `sj gate --base main` exits 2,
  `overlaying tests/vendor on base: Is a directory (os error 21)`.
- a folder `tests/data` with a file: exits 2 the same way.
- a file `tests/data` with a folder: exits 2, `File exists (os error 17)`.
- a symbolic link at `tests/data.txt` to a file outside the repository, with a file: the gate passes
  and overwrites the file outside.

`sj audit` and `sj verify` are right on all of these branches.

## Expected Behaviour

- The base run has the branch's file at that path, whatever the base has there (GATE-221, GATE-223),
  and writes nothing outside its checkout (GATE-224).

## Unchanged Behaviour

- A file replaced by a submodule is gated, audited and verified as before (GATE-222).

## Impact

`crates/sj-core/src/gate.rs` and `gate/test_drift.rs`, their tests, and `CHANGELOG.md`. No new
dependency, flag or setting.
