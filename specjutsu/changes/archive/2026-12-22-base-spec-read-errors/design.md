# Design

## Context

`Git::tree(rev)` lists a commit once and reads its files through one `git cat-file --batch`.
`Tree::show` fails for a path the tree doesn't have and for an object git can't read.

## Goals / Non-Goals

- Goal: no reader of the base takes an unreadable file for an absent one.
- Non-goal: the head side. `audit::run` skips a working-tree file that isn't UTF-8, which is
  another fault with another fix.
- Non-goal: a submodule that a suite's `tests` glob matches. `sj gate` and `sj ids rebase` already
  exit 2 on it, which is the opposite fault, and it needs a scenario of its own.

## Decisions

1. **The tree says which files are absent.** `Tree` gets a reader that returns `Ok(None)` when the
   tree has no file at the path and an error when it has one that can't be read. The callers that
   expect absent files use it with `?`. Rejected: matching on the error's text, and checking
   `paths()` in each caller, which the next caller would forget.
2. **A submodule entry is absent.** `git ls-tree` lists it with the type `commit`, and that commit
   is not an object of this repository, so reading it always fails. A bumped submodule is a changed
   file, so without this every such branch would exit 2. Symbolic links stay as they are: blobs that
   hold their target.
3. **`base_spec_root` takes the tree its callers already hold** and returns a `Result`. That also
   saves the `git show` process it starts.
4. **A base file that isn't UTF-8 stays readable.** It is decoded with replacement characters, as
   every base reader does, so its tests are still compared. Tried: a base test file with a Latin-1
   byte still gives `weakened-test`.
5. **A base `specjutsu.toml` that isn't valid TOML still means the default spec root.** The file was
   read, so this is not the same fault, and an error would refuse the very branch that repairs the
   file, with nothing the author could do about the base.
6. **Any changed file the base can't give is an error in the audit**, test or not: which files hold
   tests is worked out from the content it reads.

7. **The `--registry` check takes the base's manifests from what the audit has read.** A changed
   manifest is a changed file, so its read error has already stopped the run, and a second read
   could only differ by mistake.
8. **`sj ids rebase refuses what it can't renumber safely` (IDS) stays as it is.** It lists what
   rebase refuses in a readable repository; the new gate requirement covers reading for all four
   commands.

## Tests

- GATE-209's `--registry` run points `SJ_REGISTRY_CRATES` at a local address, so it uses no network.
- GATE-210's fixture has a valid head `specjutsu.toml` with a cargo suite, so its exit 2 can only come
  from the base's file, and its test asserts the read error, not only the file's name.

## Risks / Trade-offs

- A repository with a missing object now fails `sj audit` and `sj verify` where it passed. That is
  the point; the message names the file. A partial clone fetches missing objects on demand, so it
  isn't affected while its remote can be reached.
