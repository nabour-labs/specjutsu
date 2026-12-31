## Why

`sj gate` can report a `[keep]` scenario as `green:keep`, which means its tests passed on base
and at head, when one of those tests never ran on base: the test is `unverifiable` and was
accepted, by `--allow-unverifiable` or by the suite's `allow_unverifiable`. The report then
claims a proof that doesn't exist (#321).

Kind: bug

## Current Behaviour

- A `[keep]` scenario whose only test is in an accepting `red_on_base = "skip"` suite passes with
  `gate: pass — 1 scenario proven (1 green:keep)` beside its own `warn    unverifiable …` line.
- The same happens when only one of its tests is unverifiable.
- An implemented scenario with one test that passes on base and one accepted unverifiable test is
  reported `green:linked`, the same false claim under the other name.

## Expected Behaviour

- A scenario with an accepted unverifiable test is never `green:keep` or `green:linked`. With no
  test red on base it isn't proven: the PR comment row says `unverifiable`, and the pass line
  counts it, for example `gate: pass — no scenario proven; 1 unverifiable`.
- A plain scenario with nothing but accepted unverifiable tests reads the same way. Today its row
  says `green (exempt)`, and the pass line says `no changed scenarios to prove`.

## Unchanged Behaviour

- Whether the gate passes or fails.
- A scenario with a test that is red on base stays proven `red:assert` or `red:compile`.

## Impact

`crates/sj-core/src/gate.rs` (evidence and pass line), `crates/sj-core/src/ci.rs` (PR comment),
`README.md`, `site/manual.html`, `CHANGELOG.md`.
