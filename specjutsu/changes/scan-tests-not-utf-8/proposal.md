## Why

A test file with a byte that isn't UTF-8, such as a Latin-1 `é` in a comment, is invisible to the scan
of the working tree. A scenario tested only there shows as untested in `sj trace`, `sj gate` and every
other command that scans, though its test exists and its runner runs it. The scan of the base decodes
the same bytes and finds the test, so the two sides disagree. In a Cargo project one such `.rs` file
stops every `sj test`, with an error that doesn't name it.

**Root cause:** `crates/sj-core/src/testscan/mod.rs` reads the working tree's files with
`read_to_string`, which refuses a file that isn't UTF-8. `scan_project` drops the error
(`if let Ok(content) = …`), so the file looks like one with no tests, and so does a file that can't be
read at all. `scan_tree`, which `sj test` uses for Cargo, returns the error without the path. The base
is read through `Tree::show`, which decodes with replacement characters (GATE-212). The code that
reads a scanned test's file again has the same call: the gate's check for untouched tests
(`gate.rs`), `sj spec infer` (`authoring/infer.rs`) and `sj ids rebase` (`ids/rebase.rs`).

**Why the tests missed it:** GATE-212 and GATE-216 cover the base's files and the audit's. The change
that added GATE-216 named this scan as another fault with callers of its own.

Kind: bug

## Current Behaviour

- `tests/a.test.ts` has the line `// caf\xe9` and the test `MATH-001 adds`: `sj trace` prints
  `gap     MATH-001 Adds`, `sj test MATH-001` says no test maps to it, and `sj gate` finds no test.
- A Cargo project has a `.rs` file with such a byte, compiled or not: `sj test MATH-001` and
  `sj test` exit 2 with `stream did not contain valid UTF-8`.
- `sj spec infer` drafts nothing from such a file, and `sj ids rebase` leaves its tests on the old ID
  without a word.
- A test file without read permission: `sj trace` and `sj gate` skip it silently; `sj test` in a Cargo
  project exits 2 without its name. `sj audit` takes it for deleted: it reports the tests of a changed
  one as `removed-test`, and prints `audit: clean` for a new one whose test asserts nothing.
  `sj migrate --write` counts its scenarios as having no test.

## Expected Behaviour

- The scan finds the tests of a file that isn't UTF-8, as the base's scan does (TRACE-042, RUN-059,
  RUN-060, GATE-219, GATE-220).
- The commands that write to a test file change only the bytes they mean to (SPEC-118, IDS-063).
- A test file that can't be read stops the command with exit 2 and its name (TRACE-043, RUN-061,
  GATE-225). `sj migrate --write`, which scans once its work is done, warns instead (MIG-028).
- `sj task done` stops the same way and leaves the box unticked (LOOP-237), and the pre-edit hook names
  the file when it refuses an edit (ADAPT-132).

## Unchanged Behaviour

- No test is found in a UTF-16 file, and it stops nothing (TRACE-044).
- A test file deleted while the scan runs counts as absent (TRACE-045), and the tests of a folder
  replaced by a file are still reported as removed (GATE-226).
- A file that can't be read and is no test doesn't stop the audit (GATE-227).
- A failed `sj spec infer --write` leaves the test files as they were (SPEC-119).

## Clarifications

- What should happen when a test file exists but can't be read? → Stop with exit 2 and name the file,
  in every command that scans tests; `sj watch` prints the error and goes on. (`sj migrate --write`
  scans only after it has written everything, so it warns: design.md, decision 5.)

## Impact

`crates/sj-core/src/testscan/mod.rs`, `gate.rs`, `authoring/infer.rs`, `ids/rebase.rs`, `audit.rs`,
`migrate/mod.rs`, `agent_loop/task.rs`, `hook.rs`, `crates/sj-cli/src/main.rs` and a small new module for the decoding, their tests,
`README.md`, `site/manual.html` and `CHANGELOG.md`. No new dependency, flag or setting. A project
with an unreadable file that a suite's `tests` glob matches now gets exit 2 from the commands that
scan, where they skipped it.
