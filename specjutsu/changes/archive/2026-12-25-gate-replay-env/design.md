## Context

`check` in `test_drift.rs` builds one hint string for `test-weakened`. The replay's test
processes inherit the gate's environment, apart from git's own variables.

## Goals / Non-Goals

**Goals:** someone reading the failure on CI learns that the environment may be the cause and
how to reproduce it.

**Non-Goals:** changing what the replay runs or what passes; finding which variable a test
reads; other variables a CI sets; a new way to accept head's tests.

## Decisions

- **Add to the fix line only when the run has a CI variable set.** Rejected: always adding it,
  which lengthens every local failure where the environment isn't the difference.
- **`CI` and `GITHUB_ACTIONS`, and only the value `true`.** GitHub Actions sets both and most
  other CI systems set `CI`. Rejected: echoing any value or listing other variables, which could
  print something private into a CI log.
- **`<base>` stays a placeholder**, as `<reason>` does in other hints. Rejected: the merge base's
  SHA, which is all `check` has and isn't what the reader typed.
- **The empty `test(<ID>)` commit is documented in the README only** (the user's choice).
  Rejected: printing it in the fix line, which would offer a reader of CI output a way past a
  test that really was weakened. The `test-changed` hint
  does print `git commit --allow-empty`, because a test that no longer compiles can't be
  compared at all.

## Risks / Trade-offs

- The hint shows when the cause is not the environment too. It says "if it passes on your
  machine".
- A suite's `env` setting overrides what the replayed test sees. The hint describes the run;
  accepted.
- `NAME=value command` is shell syntax; in PowerShell the reader sets the variable first.
