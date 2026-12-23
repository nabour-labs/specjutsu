## Context

`audit::run` reads each changed file twice, once per side, through a closure that returns
`Ok(None)` for an absent file. The base side reads through `Tree::read`, which decodes a file with
`String::from_utf8_lossy` (GATE-212).

## Goals / Non-Goals

- Goal: both sides decode a file the same way, so only its content can differ.
- Non-goal: a file of the working tree that exists but can't be opened, for lack of permission say.
  It still counts as absent, so its tests show as removed and the audit fails.
- Non-goal: `testscan::scan_project`, which finds the working tree's tests for `sj trace`, `sj test`
  and the gate's scenario checks. It skips a file that isn't UTF-8, so a scenario tested only there
  shows as untested: the gate still warns `gap MATH-001 Adds` for it. That is another reader with
  callers of its own.
- Non-goal: UTF-16. Decoded this way its letters have NULs between them, so no test is found in it and
  its tests still show as removed. On the base side it has always been so.

## Decisions

1. **The head side reads bytes and decodes them with replacement characters.** In an encoding
   that keeps ASCII as it is, such as Latin-1 or Windows-1252, a byte that isn't UTF-8 stands in a
   comment, a string or a name, so tests, assertions and dependencies are still found. Rejected: an error that names the file, which would refuse a branch for a file its runner
   may accept, and which the base side doesn't do.
2. **The `--registry` check takes the branch's manifests from what the audit has read,** as it takes
   the base's. The second read goes away, and with it the chance that the two differ.

## Risks / Trade-offs

- A branch that converts a file from UTF-8 to Latin-1 changes the text of an assertion that holds an
  accent, so it can get the `rewritten-expectation` warning. The assertion's bytes did change, and it
  is a warning; the base side has worked this way since GATE-212.
