## Why

A repository that adopts specjutsu late has many scenarios without tests, and tests that name
IDs no scenario defines. After `sj import speckit --write`, accepting that debt is a second
step, `sj trace --write-baseline`, with its own commit and `config` exemption (issue 271).

## What Changes

- `sj import speckit --write --baseline` adds to `<spec_root>/trace-baseline.txt` a `gap` line
  for each untested scenario of the finished features it imported, and an `orphan` line for
  every orphan `sj trace` lists.
- Lines already in the file are kept.
- `--baseline` refuses to re-import a feature that was already imported, since `--force` would
  renumber its scenarios and the baseline would accept the broken test links.
- Unfinished features' gaps and the gaps of specs that were not imported are not added.
- The output names the commit trailer the gate needs for the new lines.
- The gate does not change: a finished feature's untested scenario still fails it as
  `untested`, with or without the baseline. That is a follow-up.
- `sj migrate --from speckit` does not take the flag.

## Clarifications

- Which entries? → gaps of imported finished features, plus every orphan.
- An existing baseline? → keep its lines and add to them.
- Should the gate change too? → no, a separate follow-up.
- `--force` re-import with `--baseline`? → refuse it.

## Capabilities

### Modified Capabilities

- `import`

## Impact

`sj import speckit` in `crates/sj-cli/src/main.rs`, using `sj_core::trace::Baseline`. README,
manual and CHANGELOG. No new dependency.
