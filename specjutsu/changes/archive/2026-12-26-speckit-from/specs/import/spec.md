## ADDED Requirements

### Requirement: The Spec Kit source folder can be chosen
`sj import speckit` and `sj migrate --from speckit` SHALL accept `--specs <dir>`, a path relative to `--root` or absolute, and read features from the `NNN-<name>/` folders directly under it instead of `<root>/specs`. A folder that doesn't exist or holds no `NNN-<name>/spec.md` SHALL exit 2 and write nothing. Of the chosen folder, the migration SHALL remove only the feature folders it imported, including ones under `.specify/`, and folders left empty by that; it SHALL list them relative to `--root`, and `sj migrate --undo` SHALL restore them. It SHALL exit 2 and change nothing when the folder, with symlinks followed, lies outside `--root`, or when `--specs` is given without `--from speckit`. Its `--diff` preview SHALL read the chosen folder even when `.gitignore` excludes it.

#### Scenario: IMP-012 The import reads features from the chosen folder
- **WHEN** `sj import speckit --root app --specs docs/specs --write` runs from the parent of `app`, a git repository holding `docs/specs/001-chrome-ai-agent/` (all tasks checked, `**Created**: 2026-09-27`) and `specs/002-history/`
- **THEN** `app/openspec/specs/chrome-ai-agent/spec.md` and `app/openspec/changes/archive/2026-09-27-chrome-ai-agent/design.md` exist, nothing is created for `history`, and `git status` shows no modified or deleted file under `docs/specs/`

#### Scenario: IMP-013 A chosen folder without features is an error
- **WHEN** `sj import speckit --specs docs/spec --write` runs where `docs/spec` doesn't exist, or `--specs docs --write` where no `docs/NNN-<name>/spec.md` exists
- **THEN** each exits 2 naming the folder, and `git status` shows no change

#### Scenario: IMP-014 Migrating removes only what it imported from the chosen folder
- **WHEN** `sj migrate --from speckit --specs <absolute path of docs/specs> --write` runs in a repository with `.specify/`, `docs/specs/001-chrome-ai-agent/`, `docs/specs/README.md` and `specs/002-history/`, where `.gitignore` excludes `docs/`
- **THEN** `chrome-ai-agent` is imported, the output lists `remove docs/specs/001-chrome-ai-agent/`, `.specify/` and that folder are removed, and `docs/specs/README.md` and `specs/002-history/` are unchanged
- **AND** `sj migrate --undo` then restores `docs/specs/001-chrome-ai-agent/` byte for byte

#### Scenario: IMP-015 Migrating refuses a chosen folder it cannot use
- **WHEN** `sj migrate --from speckit --specs <dir> --write` runs in a repository with `.specify/`, with `<dir>` a missing `docs/spec`, a `docs` holding no feature, `../shared` holding `001-chrome-ai-agent/` outside the project, or a symlink in the project that points there; or `sj migrate --from openspec --specs docs/specs --write` or `sj migrate --undo --specs docs/specs` runs
- **THEN** each exits 2, naming the folder or saying `--specs` needs `--from speckit`, and neither the project, `.specify/` included, nor `../shared` changes

#### Scenario: IMP-016 Migrating imports features kept inside .specify
- **WHEN** `sj migrate --from speckit --specs .specify/specs --write` runs in a repository with `.specify/specs/001-chrome-ai-agent/`
- **THEN** `openspec/specs/chrome-ai-agent/spec.md` exists, the output lists `remove .specify/` and no `remove .specify/specs/001-chrome-ai-agent/`, and the run reaches `rollback: sj migrate --undo`

#### Scenario: IMP-017 The diff preview reads an ignored chosen folder
- **WHEN** `sj migrate --from speckit --specs docs/specs --diff` runs in a repository whose `.gitignore` excludes `docs/`, with `docs/specs/001-chrome-ai-agent/`
- **THEN** the diff shows the new `openspec/specs/chrome-ai-agent/spec.md`, and nothing changes

## MODIFIED Requirements

### Requirement: Clarifications, edge cases and principles are preserved
The `## Clarifications` and `### Edge Cases` sections SHALL be copied verbatim into the change's `proposal.md`. `.specify/memory/constitution.md` SHALL be copied to `<spec_root>/principles.md`. The import SHALL NOT delete or modify any file under `specs/`, the folder `--specs` names, or `.specify/`.

#### Scenario: IMP-006 Sources are untouched and principles kept
- **WHEN** `sj import speckit --write` completes
- **THEN** `openspec/principles.md` equals `.specify/memory/constitution.md`, and `git status` shows no modified or deleted file under `specs/` or `.specify/`
