## Context

`match_cases` compares a report's file with a traced test's path by either one ending the other.
empty-scoped-run tried to match by the file found on disk at the package or repository root and
backed it out (`632cb477`): runners name files from their own root, so an unrelated file found
there took the results of the suite's file.

## Goals / Non-Goals

**Goals:** a report's file name reaches the traced tests of one file only.

**Non-Goals:** reading the runners' configs to learn their roots. Titles are matched as before.

## Decisions

- **Resolve names against the suite's test files, not the disk.** The candidates are the files
  the suite's `tests` globs take (including files with no traced test), so a file outside them
  can't attract a name. Rejected: looking the name up at the package and repository roots, which
  broke runners rooted elsewhere. Also rejected: the files of traced tests only, which don't
  show that `app/a.test.ts` exists when all its tests are dynamic.
- **Judge the whole report.** A runner names every file from one root, so two different names
  are two different files, and the root that explains the most names is the runner's. Rejected:
  judging each case alone, which can't tell `a.test.ts` from `src/sub/a.test.ts`.
- **On a tie, a picked file, then the file nearest the package folder** (the runner's working
  directory and default root). A scoped run often reports one file, and `sj` passed the picked
  ones to the runner. Files equally near all take the name, as before, so no result is lost.
- **The disk is read only for a name longer than a suite file** (`sub/a.test.ts` against
  `a.test.ts`): the name itself when absolute, else the name under the repository root and under
  the package folder. A file found there that isn't the suite's file (compared canonically)
  means the name is that other file. In `sj gate` the root is its temporary worktree, where the
  runner ran.
- **Resolve once, in `run_suite`**, and use it for results, hooks and load errors, so `sj test`,
  `sj verify` and `sj gate` agree. `match_cases` alone, with no file list, behaves as before.

## Risks / Trade-offs

- A runner rooted below the package, a suite whose globs also take a same-named file the runner
  never runs, and an unscoped report that names no other file to show the root: the name goes to
  the nearer file, so the scenario's test has no result instead of passing. Narrow the globs.
- Files equally near the package folder can still be confused when nothing else in the report
  or the run tells them apart.
- A file outside the suite's globs that the runner runs under the same name as a suite file,
  in a report that doesn't also name the longer path, is still taken for the suite's file.
- A `junit` command that merges reports of several folders may use one name for two files. It
  goes to one of them, so the other's tests have no result.
