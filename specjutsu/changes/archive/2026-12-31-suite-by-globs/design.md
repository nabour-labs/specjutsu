## Context

`Placer` in `testscan/mod.rs` picks a file's suite by glob (longest fixed prefix, ties to the first listed) but records only the runner on each `TestFn`. `gate.rs` (`suite_of`, `traced_in`), `gate/test_drift.rs`, `run/mod.rs` and `drift.rs` then take the package's first suite of that runner.

## Goals / Non-Goals

**Goals:** one placement decision, made by the scan, used everywhere.

**Non-Goals:** suite labels stay `<package>:<runner>` in output, so two suites of a runner share a label. The commands an unscoped `sj test` runs are unchanged, but where a command reports the whole package, each suite joins only its own tests, so a sibling's cases are results with no scenario ID.

## Decisions

- `TestFn` and `TestRef` carry the index of their suite within the package, set by the scan and left out of JSON. Rejected: matching the globs again in each consumer, a second copy of the placement rule.
- Cargo suites run as one workspace, so a scenario run still runs Cargo once for a package however many of its suites hold the tests.
- `allow_unverifiable` is per suite, but it is honoured or not for the `<package>:<runner>` pair, which is what the output names. Besides the existing rule (no test glob added for the runner), two checks are needed: each glob of head's accepting suites is a glob of an accepting suite at the merge base (catches the setting or a glob moving where no file is yet), and the gate places each head test file with the merge base's config, so a file head puts in an accepting suite must be in one there too (catches a narrowed glob, a removed suite and a reordering, which the glob check misses). `sj verify` shares the function, as today.
- `testscan::suite_files` stays per runner: the report join needs the sibling suites' files to recognise their cases.
- A `setup` command still runs once per folder and command (GATE-089), so two suites with the same `setup` and different `env` share one run, as two packages of a workspace already do. Rejected: keying on `env` too, which would repeat installs.

## Risks / Trade-offs

- [A project relied on the first suite's settings for the second's tests] → **BREAKING** entry in the changelog saying to repeat them on the second suite.
