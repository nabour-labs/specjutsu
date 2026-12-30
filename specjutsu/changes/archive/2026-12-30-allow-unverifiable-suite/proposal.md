## Why

A new test in a suite with `red_on_base = "skip"` fails as `unverifiable` unless the gate runs
with `--allow-unverifiable`. That flag covers the whole run, and `action.yml` has no input for
it, so a repository whose CI can run its browser suite on the pull request but not against the
base code cannot add browser tests under a blocking gate (issue 273). CI that can't run the
suite at all stays uncovered: the head run is still required.

## What Changes

- A suite with `red_on_base = "skip"` takes `allow_unverifiable = true`: the gate reports its
  tests' `unverifiable` lines as warnings instead of failures. Head runs are not skipped.
- The gate honours the setting only when the merge base already has it for the same package and
  runner, with no test glob added since, or when the change declares a `config` exemption.
  Otherwise it fails with `allow-unverifiable-added <package>:<runner>`.
- `sj verify` applies the same rule, with the same `allow-unverifiable-added` line.
- `allow_unverifiable` is refused on a suite that isn't `skip`, on a `cargo` suite, and on any
  but a package's first suite of a runner.
- The `sj-apply` skill's test-writing guide, the README, the manual and the changelog name it.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `gate`: skipped suites can accept their unverifiable tests.
- `config`: the new suite key.
- `loop`: `sj verify` applies the merge-base rule.
- `skills`: the infrastructure section of `writing-good-tests.md`.

## Clarifications

- When does the gate honour the setting? → From the merge base, or with a `config` exemption.
- What does the setting look like? → `allow_unverifiable = true` beside `red_on_base = "skip"`.
- Is the head run waived too? → No, it stays required.

## Impact

`sj-core` (`config.rs`, `gate.rs`, `agent_loop/verify.rs`), one skill reference file and its installed copies, docs.
A `specjutsu.toml` with the new key is refused by older `sj` releases, as any new key is.
