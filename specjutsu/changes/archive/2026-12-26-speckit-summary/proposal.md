## Why

A trial `sj import speckit` of a Spec Kit style repository with about 200 features printed
920 lines, mostly file moves, and nothing about the content it could not read (issue #270).
Its specs list `- **FR-NNN:**` and `- **AC-NNN** (FR-NNN):` items, which the importer skips
without saying so. A dry run has to end with what was read and what was not.

## What Changes

- `sj import speckit` ends with a summary, dry run or `--write`: the features, requirements
  and scenarios imported, the `FR-`/`AC-` lines it did not use (file and line numbers, one
  line per feature), and the IDs a feature defines more than once.
- **BREAKING**: the per-file list (`source → target`) is printed only with the new `--files` flag.
- `--json` gives each feature its `unrecognised` line numbers and its `duplicates`.
- The importer reads the same content as before.

## Capabilities

### Modified Capabilities

- `import`: the summary, `--files`, and the new `--json` fields.

## Impact

`crates/sj-core/src/import/speckit.rs`, `import_speckit_cmd` in `crates/sj-cli/src/main.rs`,
their tests, README, the manual and CHANGELOG. `sj migrate --from speckit` output is unchanged.
