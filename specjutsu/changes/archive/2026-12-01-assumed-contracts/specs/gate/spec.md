## ADDED Requirements

### Requirement: The assumed marker is not part of a scenario's text
The gate SHALL leave `[assumed]` out of a scenario's normalised text, so adding or dropping
the marker alone SHALL classify the scenario as unchanged. `[keep]` SHALL stay part of the text.

#### Scenario: GATE-076 Dropping the assumed marker leaves a scenario unchanged
- **WHEN** base has `#### Scenario: MYOS-003 [assumed] Feed lists items by SKU` and head has `#### Scenario: MYOS-003 Feed lists items by SKU` with the same steps
- **THEN** `sj gate --json` classifies MYOS-003 as `unchanged` and asks for no red-on-base run for it

#### Scenario: GATE-077 [keep] Adding a keep marker still modifies a scenario
- **WHEN** base has `#### Scenario: PAY-012 Refunds under $100 auto-approve` and head has `#### Scenario: PAY-012 [keep] Refunds under $100 auto-approve` with the same steps
- **THEN** `sj gate --json` classifies PAY-012 as `modified`
