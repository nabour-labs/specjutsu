## MODIFIED Requirements

### Requirement: Migrating from Spec Kit imports, then removes Spec Kit files
With `--from speckit`, the migration SHALL run the Spec Kit import, and only after it succeeds remove `.specify/`, each `NNN-*/` feature folder it imported or found already imported in `specs/` or in the folder `--specs` names, and Spec Kit's agent command files. A feature that is already imported SHALL be skipped by the import, as `sj import speckit` skips it, SHALL count as a feature found, and SHALL NOT stop the migration, unless its `spec.md` changed since the import: then the migration SHALL exit 2, naming that file, and change nothing. When `<spec_root>/principles.md` exists and differs from `.specify/memory/constitution.md`, the migration SHALL keep `principles.md` and print `note    .specify/memory/constitution.md was not converted: <spec_root>/principles.md exists and differs`. A failed import SHALL remove nothing.

#### Scenario: MIG-004 Spec Kit files go only after a good import
- **WHEN** `sj migrate --from speckit --write` runs in `chrome-agent`
- **THEN** `openspec/specs/001-chrome-ai-agent/spec.md` and its archived change exist, `.specify/` and `specs/001-chrome-ai-agent/` are removed, and `sj spec validate` reports no errors other than listed import gaps

#### Scenario: MIG-005 [keep] A failed import removes nothing
- **WHEN** `sj migrate --from speckit --write` runs and the import fails because an unfinished feature folder holds its own `legacy-tasks.txt`
- **THEN** `.specify/` and `specs/` are unchanged and the command exits 2

#### Scenario: MIG-029 Migrating after an import removes Spec Kit and converts nothing twice
- **WHEN** `sj import speckit --write` has converted an unfinished `specs/001-token-expiry/` into `specjutsu/`, the result is committed, and `sj migrate --from speckit --write` runs
- **THEN** it exits 0, `.specify/` and `specs/001-token-expiry/` are removed, the files under `specjutsu/changes/001-token-expiry/` are byte-identical to what the import wrote, and no line of the output contains `would overwrite`
- **AND** `sj migrate --undo` restores `.specify/` and `specs/001-token-expiry/`
- **AND** the same migration in a project whose `.specify/` folder was deleted and committed first also exits 0 and removes `specs/001-token-expiry/`

#### Scenario: MIG-030 Migrating refuses when an imported feature's source changed
- **WHEN** `specs/001-token-expiry/spec.md` gains an acceptance item after its import, all is committed, and `sj migrate --from speckit --write` runs
- **THEN** it exits 2 with an error naming `specs/001-token-expiry/spec.md` as changed since its import, and `git status` shows no change

#### Scenario: MIG-031 A principles file that differs is kept and the constitution is named
- **WHEN** `specjutsu/principles.md` was edited after the import of MIG-029, all is committed, and `sj migrate --from speckit --write` runs
- **THEN** it exits 0, `specjutsu/principles.md` is unchanged, and the output holds `note    .specify/memory/constitution.md was not converted: specjutsu/principles.md exists and differs`
