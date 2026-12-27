## MODIFIED Requirements

### Requirement: Migrating from Spec Kit imports, then removes Spec Kit files
With `--from speckit`, the migration SHALL run the Spec Kit import, and only after it succeeds remove `.specify/`, each `NNN-*/` feature folder it imported from `specs/` or from the folder `--specs` names, and Spec Kit's agent command files. A failed import SHALL remove nothing.

#### Scenario: MIG-004 Spec Kit files go only after a good import
- **WHEN** `sj migrate --from speckit --write` runs in `chrome-agent`
- **THEN** `openspec/specs/001-chrome-ai-agent/spec.md` and its archived change exist, `.specify/` and `specs/001-chrome-ai-agent/` are removed, and `sj spec validate` reports no errors other than listed import gaps

#### Scenario: MIG-005 A failed import removes nothing
- **WHEN** the import fails because a target path exists
- **THEN** `.specify/` and `specs/` are unchanged and the command exits 2
