## MODIFIED Requirements

### Requirement: Scenario headings may carry a keep marker
The spec parser SHALL accept `[keep]` or `[assumed]` between a scenario's ID and its name,
and MUST store it on the scenario as `keep` or `assumed`. Any other bracketed word in that
position SHALL be a validation error naming the file and line.

#### Scenario: SPEC-038 [keep] A keep marker is parsed
- **WHEN** a delta spec contains `#### Scenario: PAY-012 [keep] Refunds under $100 auto-approve`
- **THEN** `sj spec show PAY-012 --json` reports `"keep": true` and the name `Refunds under $100 auto-approve`

#### Scenario: SPEC-039 [keep] An unknown marker is rejected
- **WHEN** a delta spec contains `#### Scenario: PAY-013 [maybe] Partial refunds`
- **THEN** `sj spec validate` exits 1 with `unknown scenario marker [maybe]` and the file and line

#### Scenario: SPEC-075 An assumed marker is parsed
- **WHEN** a delta spec contains `#### Scenario: MYOS-003 [assumed] Feed lists items by SKU`
- **THEN** `sj spec validate` reports no problem, and `sj spec show MYOS-003 --json` reports `"assumed": true`, `"keep": false` and the name `Feed lists items by SKU`

## ADDED Requirements

### Requirement: sj spec archive keeps or drops the assumed marker
`sj spec archive` SHALL write an ADDED scenario's `[assumed]` marker into the capability spec
unchanged. A MODIFIED requirement SHALL match a scenario by its ID and name, ignoring a `[keep]` or
`[assumed]` marker on either copy, and the archived heading SHALL carry the marker only when the change's
copy does.

#### Scenario: SPEC-076 An archived assumed scenario keeps its marker
- **WHEN** change `add-myos-feed` adds `#### Scenario: MYOS-003 [assumed] Feed lists items by SKU` and is archived
- **THEN** `specs/myos/spec.md` contains `#### Scenario: MYOS-003 [assumed] Feed lists items by SKU`

#### Scenario: SPEC-077 A MODIFIED copy without the marker confirms the scenario
- **WHEN** `specs/myos/spec.md` has `MYOS-003 [assumed] Feed lists items by SKU` and a change's MODIFIED requirement copies it as `MYOS-003 Feed lists items by SKU`, then the change is archived
- **THEN** `specs/myos/spec.md` contains `#### Scenario: MYOS-003 Feed lists items by SKU` with no `[assumed]`, and the archive reports no unmatched scenario
