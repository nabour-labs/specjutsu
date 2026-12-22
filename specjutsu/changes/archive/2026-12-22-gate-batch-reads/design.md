## Context

`Git::show` runs one `git show <rev>:./<path>` per file. `gate::prepare` calls it in a loop over the
merge base's live specs, `approval` and `tasks.md` files; `base_mapped_tests` over the live specs
again and every test file; `ids::clash::find` over every `spec.md` at the base tip, archive
included. A gate run prepares twice, because the drift check prepares its own inputs, so each
archived change costs two processes. `Git::object_types` already asks one `git cat-file
--batch-check` about many objects.

## Goals / Non-Goals

**Goals:**

- The number of git processes of a gate run doesn't depend on how many files the base has.
- Gate results stay the same, and an unreadable base file still stops the gate.

**Non-Goals:**

- Preparing once instead of twice, or any other constant saving.
- The git calls made per `test(<ID>)` commit, per changed file or per merged file. They grow with
  the branch, not with the base. So the test-drift check's `list_edits`, which reads only the files
  one commit changed, stays on `git show`: listing the whole tree would cost it more processes.
- Changing what the audit does with a base file it can't read (it treats the file as absent), or
  what `base_spec_root` does with an unreadable `specjutsu.toml` on the base.

## Decisions

- **A tree reader, `Git::tree(rev)`.** It runs `git ls-tree -r -z <rev>` once and keeps each path's
  object id. `paths()` lists the paths and `show(&self, path)` returns one file's text, with bytes
  that aren't UTF-8 replaced as `Git::show` does, so a Latin-1 file on the base still doesn't stop
  the gate. The first `show` starts one `git cat-file --batch`, which serves every later one. It
  takes `&self` because the audit reads through an `impl Fn`. Callers keep their loops, and
  `testscan::scan_listed`, which asks for files one at a time through a closure, needs no change.
  Rejected: a function that takes the whole list of paths, since `scan_listed` decides what to read
  as it goes. Rejected: skipping the archive, which would allow reused IDs. Rejected: a cache on
  disk, which CI would start without.
- **One request, then its reply.** The reader writes one id, flushes, and reads the header and
  exactly the size it gives, then the newline git puts after each file. One short line is always smaller than a pipe buffer and git answers
  before it reads on, so neither side can block the other, and no writer thread is needed. Rejected:
  writing all ids first, which deadlocks once a pipe is full, sooner on Windows.
- **Ids, never paths, on git's stdin.** A path with a space, an accent or a newline can't be
  misread. `ls-tree` runs in the project root, so a project in a subfolder gets its own files with
  paths relative to it (GATE-120), as `git show <rev>:./<path>` did.
- **Fail closed.** `missing`, any type but `blob`, a header that can't be parsed, an early end
  of output and a missing newline after a file are errors that name the revision and the path, with git's stderr. After any error the
  reader drops that process, and the next `show` starts another: git exits on a corrupt object, and
  the audit goes on after a failed read (GATE-203). Git answers `missing` for a small object that is
  overwritten, and exits only when the header is readable and the content is damaged, so
  GATE-203's `a.md` is a large file damaged in the middle of its object. A path the tree doesn't list is an error too.
- **The process ends with the reader.** Dropping the reader, or a failed read, closes git's
  stdin and stdout, then reads its stderr to the end, then waits for it. In another order the wait
  can hang: git blocks on a reply nobody reads, and keeps stderr open while stdin is. So no git
  process outlives the call. On Windows a live one would keep the project's folder from
  being deleted.
- **`object_types` stays.** It asks for types only, for a list known up front.
- **Counting processes in tests.** `GIT_TRACE2_EVENT=<file>` makes every git process append a
  `start` event. It works on all three systems, where a `git` wrapper on `PATH` would not on
  Windows. Only events whose `sid` has no `/` are counted: the others are git's own children.
  The tests remove `GIT_TRACE2_PARENT_SID` from `sj`'s environment, or a run under a traced git
  would filter out every event, and assert that the count is above 0.

## Risks / Trade-offs

- [Git's stderr fills its pipe while the reader waits on stdout] -> git writes there only about an
  object it can't read, and the reader drops the process at the first such object.
- [A path that isn't UTF-8 was an error and is now read, because its id is known] -> accepted: the
  gate then checks a file it used to stop at.
