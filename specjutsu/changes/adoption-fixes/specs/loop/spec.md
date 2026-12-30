## ADDED Requirements

### Requirement: In an OpenSpec folder verify's unarchived fix names OpenSpec's command first
When the spec root's folder is named `openspec`, the fix line under an `unarchived` line of
`sj verify` SHALL be
`fix: once the final review approves, run openspec archive <change> (or sj spec archive <change>)`.

#### Scenario: LOOP-267 Verify names openspec archive in an OpenSpec folder
- **WHEN** `specjutsu.toml` has `spec_root = "openspec"`, change `add-login` under
  `openspec/changes/` has 1 of 1 tasks checked, and `sj verify` runs
- **THEN** it prints a line containing `unarchived add-login (1/1 tasks done)` followed by
  `        fix: once the final review approves, run openspec archive add-login (or sj spec archive add-login)`
