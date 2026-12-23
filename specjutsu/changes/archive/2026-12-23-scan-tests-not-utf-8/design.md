## Context

Two functions scan the working tree: `scan_tree` (every `.rs` file, for a Cargo `sj test`) and
`scan_project` (the files each suite's globs match, for everything else). `scan_listed` scans a commit
through a reader that decodes with `String::from_utf8_lossy`. `sj audit` reads the branch's changed
files the same way since GATE-216.

Three callers read a scanned test's file again: `untouched_tests` in `gate.rs`, `dry_run` and
`plan_links` in `authoring/infer.rs`, and `TestLinks::rewrite` in `ids/rebase.rs`. The last two write
it back. While the scan skipped the file, none of them met one that isn't UTF-8. Once the scan finds
its tests, `sj spec infer <folder>` and `sj ids rebase` would stop on it, so they are part of the fix.

## Goals / Non-Goals

- Goal: the same bytes give the same tests in the working tree and in a commit.
- Goal: a file that can't be read never looks like one with no tests, nor like a deleted one.
- Goal: no command changes a byte of a test file that it didn't mean to change.
- Non-goal: UTF-16. Decoded this way its letters have NULs between them, so no test is found in it,
  as the README says.
- Non-goal: the `still names` list of `sj ids rebase`, which covers UTF-8 text files (IDS-061). A test
  file that isn't UTF-8 stays out of it, also once the rebase has edited it (IDS-063).
- Non-goal: spec files, `tasks.md`, configs and other text that isn't a test file.

## Decisions

1. **One function reads a test file of the working tree.** It decodes with replacement characters,
   gives nothing for a file that isn't there any more, and turns any other failure into an error
   `cannot read <path>: <reason>`, with the path relative to the project. A path that holds a folder,
   as a submodule's does, has no file, so it counts as absent too, and so does one below a folder that
   is now a file. On Unix opening that one fails with `Not a directory`; `ErrorKind::NotADirectory` is
   newer than the workspace's Rust 1.80, so the reader checks the folders above the path. Both scans, the three callers
   above and `sj audit`'s read of the branch's changed files use it. For the scans an absent file has
   no tests; for the audit it is a deleted one (GATE-217). `sj spec infer` and `sj ids rebase` stop
   with `cannot read <path>` when a file whose tests the scan has just found is gone: they never edit
   an empty text. Rejected: fixing each `read_to_string` in place, which leaves the next caller
   free to differ again.
2. **An unreadable file is an error, not a warning.** The user chose this (proposal, Clarifications).
   The base side stops the same way (GATE-209, GATE-215), and a warning would leave the gate judging a
   branch by an incomplete scan. Only a file that the scan reads counts: one no suite matches is never
   opened. The audit reads every file the branch changed, untracked ones too, but stops only at one it
   uses: a test file, or with `--registry` a manifest. Another one, such as a locked database, counts
   as absent there, as before (GATE-227). `sj watch` prints a poll's error and polls again, as it does for any other.
3. **A file deleted between the listing and the read is absent.** An editor or a test run may remove
   one at any moment, and a scan a moment later wouldn't list it. `scan_project` works this way today;
   for `scan_tree` it is new.
4. **An edited file is written back with its own bytes.** Each invalid sequence becomes one U+FFFD on
   reading. Writing puts the original sequences back in order, the n-th U+FFFD of the edited text
   standing for the n-th of the original; one that was in the file as valid UTF-8 counts too. The two
   commands only insert a comment line or replace an ASCII ID, so the count can't change; if it does,
   the command stops before it writes anything. `sj spec infer --write` undoes its writes when one
   fails, and that must restore the original bytes as well. Rejected: refusing such a file, which
   would block `sj ids rebase` for the whole branch.
5. **`sj migrate --write` warns instead of stopping.** It scans after it has written the migration,
   only to count the scenarios with no test, and drops any error there. Exit 2 would say that a
   finished migration failed. It prints the error as a warning on stderr in place of the count, and
   keeps its other output and its exit code (MIG-028).
6. **The tests of an unreadable file check it for real, also as root.** On Unix they take the read
   permission away. Root reads the file anyway, so there the child `sj` runs through `setpriv`
   without the capabilities that allow it. When the file is still readable the test fails with that
   reason: it never returns early and passes. On Windows the test holds the file open without sharing. SPEC-119's file
   that can't be written uses the same `setpriv` run, and on Windows the read-only attribute. Taking
   the permission away changes a file's ctime, so git would call it modified and `sj migrate` would
   refuse: MIG-028's repository sets `core.trustctime false`.
7. **`sj task done` stops, and the pre-edit hook adds the reason.** Both compare the scenarios with the
   merge-base and went on when that failed: `sj task done` with a note, the hook with nothing. For a
   test file that can't be read, `sj task done` now returns the error before it changes anything
   (LOOP-237); any other failure to classify keeps its note. Where there is no base to compare with,
   nothing else would scan the tests, so the shared comparison scans them itself. The hook still refuses an edit whose
   scenario has no red run, so an unreadable file is no way round the rule, and adds the error to its
   reasons (ADAPT-132); in `advisory` mode it warns with them. Rejected: letting the hook's own error
   through, which would warn and allow the edit.

## Principles

- **P2 (Windows file behaviour has a scenario).** Followed: TRACE-043 names a file that another
  process holds open on Windows. A file whose delete is still pending there can fail to open with
  `Access is denied`, not as missing. It then stops the command with exit 2 and its name: the two
  can't be told apart, the state lasts moments, and running the command again settles it.

## Risks / Trade-offs

- A suite whose glob matches everything in a folder, such as `tests/**`, now has the images in it
  decoded and scanned too. The scan of the base has always done so. A test title would have to stand
  in the image as plain text to be found.
- A project with an unreadable file under a suite's glob gets exit 2 until the file is readable or
  the glob leaves it out. The error names it.
- When a poll of `sj watch` fails on such a file, the lines that poll had collected are lost, as with
  any other error of a poll.
