## Why

A file on the base that exists but can't be read, because its git object is missing or corrupt, is
taken for a file the base doesn't have, and `sj` gives a wrong answer without a word. `sj gate`
already treats an unreadable base spec file as an environment error (GATE-201).

**Root cause:** the readers of the base turn every error into "no such file" with `.ok()`:
`audit::run` in `crates/sj-core/src/audit.rs` twice (the changed files, and the package manifests
under `--registry`) and `base_spec_root` in `crates/sj-core/src/spec.rs` (the base's
`specjutsu.toml`). `Tree::show` returns the same kind of error for "the tree has no such file" and
"git can't read it", so a caller that expects absent files can't tell the two apart. Every other
reader of the base passes the error on.

**Why the tests missed it:** GATE-201 covers spec files only, and gate-batch-reads left what the
audit and `sj ids rebase` do with an unreadable file as it was.

Kind: bug

## Current Behaviour

- `tests/a.rs` loses an assertion on the branch, and the object of its base version is missing:
  `sj audit --base main` prints `audit: clean` and exits 0. With the object there it exits 1 with
  `weakened-test`.
- The branch moved the spec root and added a scenario ID that `main` has since taken, and the object
  of `main`'s `specjutsu.toml` is missing: `sj ids rebase --base main` prints `0 clashes` and exits
  0, and `sj gate --base main` and `sj verify` don't print their `id-taken` failure. All look for the base's
  specs in the default folder.
- With `--registry`, an unreadable base manifest makes every dependency look new.

## Expected Behaviour

- Each of them exits 2 and names the file it could not read (GATE-209, GATE-210).

## Unchanged Behaviour

- A file the base doesn't have, a base with no `specjutsu.toml`, and a submodule, whose commit is
  never in the project's own repository, are not errors (GATE-211).
- A base file that isn't UTF-8 is still compared, and a base `specjutsu.toml` that isn't valid TOML
  still means the default spec root (GATE-212). design.md says why.

## Impact

`crates/sj-core/src/git.rs`, `audit.rs`, `spec.rs`, `gate.rs`, `ids/clash.rs` and `ids/rebase.rs`,
their tests, `README.md`, `site/manual.html` and `CHANGELOG.md`. No new dependency, flag or setting.
