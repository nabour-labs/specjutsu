## Why

`sj gate` starts one `git show` process for every spec file it reads from the base, archived
changes included, so it gets slower with every change a project archives. On sj 0.8.0 a run with 3
archived changes started 37 git processes and took 1.8 s; the same run with 60 started 151 and took
8.1 s. A potential user with 66 capabilities and 136 archived changes measured 46 s and 1,343 git
processes, 1,318 of them `git show`.

The archive has to be read, because a scenario ID is never reused. Only the process per file is
waste. Base test files and, since PR 242, the `approval` and `tasks.md` of open changes are read the
same way.

## What Changes

- `sj gate` reads the base's files through a fixed number of git processes, however many archived
  changes, capabilities, open changes or test files the base has. `sj verify` gains the same, as it
  gathers its inputs through the gate.
- The audit, the test-drift check and `sj ids rebase` read files at a commit the same way.
- No result, output line, exit code or setting changes. A base spec file that can't be read is
  still an environment error that names its path.

## Capabilities

### Modified Capabilities

- `gate`

## Impact

`crates/sj-core/src/git.rs`, `gate.rs`, `gate/test_drift.rs`, `audit.rs`, `ids/clash.rs` and
`ids/rebase.rs`, their tests, and `CHANGELOG.md`. No new dependency.
