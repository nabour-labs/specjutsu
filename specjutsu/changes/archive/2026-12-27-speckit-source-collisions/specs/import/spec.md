## ADDED Requirements

### Requirement: A feature's own files never share a path with what the import writes
A feature folder that holds a file or folder in the way of `proposal.md`, of `specs/<name>/spec.md` when the feature is unfinished, or of `design.md` when it also holds `plan.md`, ignoring ASCII case, SHALL exit 2, naming it, with or without `--write` or `--force`, and nothing SHALL be written or removed.

#### Scenario: IMP-026 A source file in the way of another output stops the import
- **WHEN** `sj migrate --from speckit --write` runs on `specs/001-portal/` holding `spec.md` and, in turn, `plan.md` with `Design.md`, then `proposal.md`, then `specs/portal/spec.md` with an open task in `tasks.md`, then a file `specs` with an open task
- **THEN** each run exits 2 naming `specs/001-portal/Design.md`, `specs/001-portal/proposal.md`, `specs/001-portal/specs/portal/spec.md` or `specs/001-portal/specs`, and `git status` shows no change
- **AND** `sj import speckit --write --force` on the `plan.md` with `Design.md` folder also exits 2 naming `specs/001-portal/Design.md`, and `git status` shows no change
- **AND** a finished feature holding `design.md` without `plan.md`, and `specs/portal/spec.md`, is imported, with both files byte-identical in its archived change folder
