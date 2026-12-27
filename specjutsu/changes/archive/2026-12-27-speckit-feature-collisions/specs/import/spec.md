## ADDED Requirements

### Requirement: Two features never share a path
When two feature folders would write the same path, ignoring ASCII case, `sj import speckit` and `sj migrate --from speckit` SHALL exit 2, naming both folders, with or without `--write` or `--force`, and nothing SHALL be written or removed.

#### Scenario: IMP-027 Two features with one name stop the import
- **WHEN** `sj migrate --from speckit --write` runs, in turn, on `specs/001-portal/` and `specs/002-portal/` both unfinished, on both finished with different `**Created**` dates, and on `specs/001-portal/` and `specs/002-Portal/` both unfinished
- **THEN** each run exits 2 naming both folders, and `git status` shows no change
- **AND** `sj import speckit`, with no flag and with `--write --force`, on the first pair, and `sj migrate --from speckit` with no flag, also exit 2 naming both folders, and `git status` shows no change
- **AND** `sj migrate --from speckit --write` on a finished `specs/001-portal/` with an unfinished `specs/002-portal/` imports both, and each change folder's `speckit-spec.txt` is byte-identical to its `spec.md`
