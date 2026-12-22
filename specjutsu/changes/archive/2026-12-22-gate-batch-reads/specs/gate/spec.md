## ADDED Requirements

### Requirement: The gate reads the base through a fixed number of git processes
The number of git processes `sj gate --base <base>` starts SHALL NOT depend on how many archived
changes, capability specs, open changes or test files the base has. It SHALL still read them all. A
base spec file, live or archived, that can't be read SHALL be an environment error that names its
path, never an empty or absent file.

#### Scenario: GATE-198 Archived changes add no git processes
- **WHEN** two projects differ only in that `main` has 3 archived changes in one and 60 in the
  other, each with a `tasks.md` and a `spec.md`, and `sj gate --base main` runs in both on a branch
  that only adds `notes.md`
- **THEN** both runs exit 0 with the same output and start the same number of git processes

#### Scenario: GATE-199 Capabilities, open changes and test files add no git processes
- **WHEN** two projects differ only in that `main` has 2 of each in one and 20 of each in the other:
  capability specs, approved open changes with an open task in `tasks.md`, and test files; and
  `sj gate --base main` runs in both on a branch that only adds `notes.md`
- **THEN** both runs exit 0 and start the same number of git processes

#### Scenario: GATE-200 [keep] A base spec path with spaces and accents is read
- **WHEN** a branch adds `MATH-002 Multiplies` in an open change, `main` then adds
  `MATH-002 Subtracts` in `specs/calcul été/spec.md`, and `sj gate --base main` runs
- **THEN** it exits 1 with a failure that names `MATH-002` and `specs/calcul été/spec.md`

#### Scenario: GATE-201 [keep] An unreadable base spec file is an environment error
- **WHEN** the git object of `specs/math/spec.md` on `main` is missing from the repository and
  `sj gate --base main` runs, and the same again with only the object of an archived change's
  `spec.md` missing
- **THEN** each run exits 2, names the path of the file it could not read, and prints no
  `gate:` line

#### Scenario: GATE-202 A large base is read whole
- **WHEN** one commit holds 2,000 files of 4 KB, an empty file and a 1 MB file, and one reader is
  asked for each in turn
- **THEN** it returns each file's committed content, byte for byte, without hanging

#### Scenario: GATE-203 The reader goes on after a file it can't read
- **WHEN** one commit holds `a.md`, `b.md` and `c.md`, the git object of `a.md` is corrupt and that
  of `b.md` is missing, and one reader is asked for the three in turn
- **THEN** the first two are errors that name `a.md` and `b.md`, and the third returns the content
  of `c.md`

#### Scenario: GATE-204 Test files on the base add no git processes to the test-drift check
- **WHEN** two projects differ only in that `main` has 2 test files in one and 20 in the other, the
  branch in both adds `MATH-002` in an open change with a `test(MATH-002): red` commit and a
  `feat(MATH-002): green` commit, and `sj gate --base main` runs in both
- **THEN** both runs exit 0 and start the same number of git processes
