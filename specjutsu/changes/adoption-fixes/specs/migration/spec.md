## MODIFIED Requirements

### Requirement: Migrating from Spec Kit imports, then removes Spec Kit files
With `--from speckit`, the migration SHALL run the Spec Kit import, and only after it succeeds remove `.specify/`, each `NNN-*/` feature folder it imported from `specs/` or from the folder `--specs` names, and Spec Kit's agent command files. A failed import SHALL remove nothing. When a feature is already imported, as `sj import speckit` decides it, the migration SHALL exit 2 and change nothing, with or without `--write`, with the error `already imported: <names>; sj migrate converts and removes Spec Kit in one step, so after sj import speckit remove .specify/ and the feature folders yourself`, the names separated by `, `.

#### Scenario: MIG-004 Spec Kit files go only after a good import
- **WHEN** `sj migrate --from speckit --write` runs in `chrome-agent`
- **THEN** `openspec/specs/001-chrome-ai-agent/spec.md` and its archived change exist, `.specify/` and `specs/001-chrome-ai-agent/` are removed, and `sj spec validate` reports no errors other than listed import gaps

#### Scenario: MIG-005 A failed import removes nothing
- **WHEN** the import fails because a target path exists
- **THEN** `.specify/` and `specs/` are unchanged and the command exits 2

#### Scenario: MIG-029 Migrating after an import says what to do
- **WHEN** `sj import speckit --write` has converted `specs/001-token-expiry/` and `specs/002-refresh/` into `specjutsu/`, the result is committed, and `sj migrate --from speckit --write` and `sj migrate --from speckit` each run
- **THEN** each exits 2 with `already imported: 001-token-expiry, 002-refresh; sj migrate converts and removes Spec Kit in one step, so after sj import speckit remove .specify/ and the feature folders yourself`, no line of the output contains `would overwrite`, and `git status` shows no change
