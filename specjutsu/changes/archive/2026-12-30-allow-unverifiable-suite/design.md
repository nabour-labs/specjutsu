## Context

`gate::run` marks every target test of a `red_on_base = "skip"` suite `Red::Unverifiable`, and
`evaluate` fails it unless `--allow-unverifiable` is set. The gate reads `specjutsu.toml` from
the working tree, so a change can edit the config that judges it.

## Goals / Non-Goals

**Goals:** a per-suite way to report a skipped suite's tests instead of failing them, that a
change cannot switch on or widen by editing the setting or the runner's test globs.

**Non-Goals:** CI that can't run the suite at head either (the head run stays); an `action.yml` input for `--allow-unverifiable`; accepting inline Rust tests or
missing test targets; changing how `skip` itself works.

## Decisions

- **Key:** `allow_unverifiable = true` beside `red_on_base = "skip"`, named like the flag.
  Rejected: a fourth `red_on_base` value (the user chose the boolean).
- **Trust:** honoured from the merge base, or with a `config` exemption, like baseline entries
  (GATE-053/054). Rejected: trusting the head config (user's choice).
- **Same suite:** the gate picks a test's policy by package and runner (the first such suite),
  so "the same suite" is the package path and runner, plus: head's union of test globs over that
  package's suites of that runner adds nothing to base's. A suite with no `tests` counts as one
  marker glob for the runner's defaults. Rejected: comparing only the accepting suite's globs,
  which a second suite of the same runner would get around.
- **Later suites:** the key is refused on a package's second suite of a runner, where it would
  do nothing. Rejected: ignoring it, as `red_on_base` is there today.
- **Where:** `gate::prepare` compares head and base configs, so `gate` and `verify` share the
  result, as they do the baseline rules (LOOP-033). `gate::Input` carries the accepted test keys
  and the added lines, so `evaluate` stays pure. The base config is `specjutsu.toml` read from the
  merge base's tree with `Config::parse`; an error there honours nothing.
- **The `unverifiable` fix hint** in `ci.rs` stays: it is printed for every unverifiable row,
  including inline tests, where the setting does nothing.

## Risks / Trade-offs

- A change can still move tests under an accepting suite without adding a glob to its runner:
  by narrowing or removing another runner's overlapping globs (files go to the longest matching
  prefix), by removing a nested package, whose files fall to the parent, or, for a Playwright
  suite with no `tests`, by changing `testDir` in `playwright.config`. The gate prints
  nothing then; only review of the config diff catches it.
- Accepted tests give no red-on-base proof; only their head run is checked.
