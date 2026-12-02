## ADDED Requirements

### Requirement: Keep evidence survives archiving
Since `sj spec archive` removes `[keep]`, the gate SHALL read a scenario as `[keep]` when a change
folder under `changes/archive/` that the merge-base doesn't have marks it `[keep]` with the same
name and steps. Dropping `[keep]` from a scenario with the same name and steps SHALL otherwise
classify it as unchanged.

#### Scenario: GATE-078 Dropping the keep marker leaves a scenario unchanged
- **WHEN** base has `#### Scenario: PAY-012 [keep] Refunds under $100 auto-approve` in `specs/` and head has it there without `[keep]` and with the same steps
- **THEN** `sj gate --json` classifies PAY-012 as `unchanged` and asks for no red-on-base run for it

#### Scenario: GATE-079 A keep scenario archived in the same pull request is still proven as kept
- **WHEN** a pull request adds `PAY-012 [keep] Refunds under $100 auto-approve`, archives that change so `specs/pay/spec.md` has PAY-012 without the marker, and its test passes on base and at head
- **THEN** the gate passes PAY-012 with evidence `green:keep`

#### Scenario: GATE-080 A kept scenario archived in the same pull request still fails when broken
- **WHEN** the pull request of GATE-079 instead has a PAY-012 test that passes on base and fails at head
- **THEN** the gate fails with reason `keep-broken PAY-012 <test name>`

## MODIFIED Requirements

### Requirement: The assumed marker is not part of a scenario's text
The gate SHALL leave `[assumed]` out of a scenario's normalised text, so adding or dropping
the marker alone SHALL classify the scenario as unchanged. `[keep]` SHALL stay part of the text,
except that dropping it alone, or replacing it with `[assumed]`, SHALL classify the scenario as
unchanged (GATE-078).

#### Scenario: GATE-076 Dropping the assumed marker leaves a scenario unchanged
- **WHEN** base has `#### Scenario: MYOS-003 [assumed] Feed lists items by SKU` and head has `#### Scenario: MYOS-003 Feed lists items by SKU` with the same steps
- **THEN** `sj gate --json` classifies MYOS-003 as `unchanged` and asks for no red-on-base run for it

#### Scenario: GATE-077 [keep] Adding a keep marker still modifies a scenario
- **WHEN** base has `#### Scenario: PAY-012 Refunds under $100 auto-approve` and head has `#### Scenario: PAY-012 [keep] Refunds under $100 auto-approve` with the same steps
- **THEN** `sj gate --json` classifies PAY-012 as `modified`
