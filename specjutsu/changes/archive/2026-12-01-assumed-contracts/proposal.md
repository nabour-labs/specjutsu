## Why

A strict-mode `verify: ok` proves that each scenario's test went red and then green: the code
matches the spec. It says nothing about whether the spec matches the outside world. A user's
inventory feed suite was fully green, yet every feed scenario described a MyOS export
contract the team had assumed and never checked against a real export. specjutsu showed
those scenarios exactly like confirmed ones, so the riskiest part of the project looked the
safest.

specjutsu can't tell on its own whether a contract is real. It can let the author say a
scenario rests on an unconfirmed contract, and keep saying so in `sj verify` and `sj status`
until someone checks it against a real sample and removes the marker.

## What Changes

- Scenario headings accept an `[assumed]` marker after the ID, next to `[keep]`:
  `#### Scenario: MYOS-003 [assumed] Feed lists items by SKU`.
- `sj verify` prints `warn    assumed <ID> (contract not confirmed against a real sample)`
  for every assumed scenario in the project, in every mode, and still prints `verify: ok`.
- `sj status` prints a line counting assumed scenarios, even with no open changes. `sj verify --json`
  lists the IDs under `assumed`; `sj status --json` keeps its array shape.
- The `[assumed]` marker is not part of a scenario's text for the gate and verify: adding or
  dropping it alone leaves the scenario unchanged, so confirming a contract needs no new red run.
- `sj spec archive` carries the marker into `specs/`, and a MODIFIED copy without it removes it.
- `sj-propose` and `sj-clarify` tell agents when to mark a scenario `[assumed]` and how to
  confirm it: record a real sample as a fixture, test against it, drop the marker.

## Capabilities

### New Capabilities

### Modified Capabilities

- `authoring`: the scenario marker accepts `[assumed]`; archive keeps or drops it.
- `gate`: the `[assumed]` marker is left out of scenario fingerprints.
- `loop`: `sj verify` and `sj status` report assumed scenarios.
- `skills`: `sj-propose` and `sj-clarify` describe `[assumed]`.

## Impact

- `crates/sj-core/src/spec.rs` (marker parsing, `Scenario.assumed`, fingerprint text),
  `authoring/validate.rs`, `authoring/archive.rs`, `authoring/show.rs`.
- `crates/sj-core/src/agent_loop/` and `crates/sj-cli/src/main.rs` (verify, status output and JSON).
- Skill assets in `crates/sj-adapters/assets/skills/` and the installed copies.
- Docs: `README.md`, `site/manual.html`.
- No new dependencies. Existing `[keep]` behaviour and output are unchanged.
