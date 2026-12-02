## ADDED Requirements

### Requirement: sj verify and sj status report assumed scenarios
`sj verify [<change>]` SHALL print `warn    assumed <ID> (contract not confirmed against a real sample)`
for every scenario marked `[assumed]` in the capability specs and in open changes, sorted by
ID, in every mode. An assumed scenario SHALL NOT be a problem: with no other problems,
`sj verify` SHALL still print `verify: ok` and exit 0. `sj status` SHALL print one line
`assumed: <N> (<ID>, <ID>, …)` when any scenario is assumed, including when there are no open
changes. `sj status --json` SHALL keep its shape; tools read the IDs from the `assumed` field
of `sj verify --json`.

#### Scenario: LOOP-055 Verify warns about an assumed scenario and still passes
- **WHEN** change `add-myos-feed` adds `MYOS-003 [assumed] Feed lists items by SKU` with a passing test proven red-before-green, and nothing else is wrong
- **THEN** `sj verify` prints `warn    assumed MYOS-003 (contract not confirmed against a real sample)` before `verify: ok` and exits 0

#### Scenario: LOOP-056 Verify warns about assumed scenarios already archived
- **WHEN** `specs/myos/spec.md` has `MYOS-003 [assumed] Feed lists items by SKU` and the open change `add-photo-limits` touches only the `photos` capability
- **THEN** `sj verify add-photo-limits` still prints `warn    assumed MYOS-003 (contract not confirmed against a real sample)`

#### Scenario: LOOP-057 Status counts assumed scenarios
- **WHEN** there are no open changes and `specs/myos/spec.md` has assumed scenarios MYOS-003 and MYOS-001
- **THEN** `sj status` prints `assumed: 2 (MYOS-001, MYOS-003)`

#### Scenario: LOOP-058 Confirming an assumed scenario needs no red run
- **WHEN** a change's MODIFIED requirement copies `MYOS-003 [assumed] Feed lists items by SKU` as `MYOS-003 Feed lists items by SKU` with the same steps, and its test passes with no red record in the ledger
- **THEN** `sj verify` prints neither `unproven MYOS-003` nor `assumed MYOS-003`
