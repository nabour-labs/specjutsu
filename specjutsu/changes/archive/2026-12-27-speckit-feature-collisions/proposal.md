## Why

The import takes a feature's name from `NNN-<name>/` without the number, so `specs/001-portal/` and
`specs/002-portal/` write the same target paths. The second silently overwrites the first, and
`sj migrate --from speckit --write` then removes both source folders. Names that differ only in
case do the same on a case-insensitive disk.

Size: small

## What Changes

- `sj import speckit` and `sj migrate --from speckit` exit 2, naming both folders, and write and
  remove nothing, when two features would write the same path, ignoring ASCII case. `--force`
  doesn't change this. The user renames one folder and reruns.
- A finished and an unfinished feature of one name share no path and still import.

## Capabilities

### New Capabilities

### Modified Capabilities

- `import`

## Impact

`crates/sj-core/src/import/speckit.rs`, the `migrate` CLI tests, README, manual and changelog. It
follows `speckit-source-collisions`, which left this collision between features out of scope.
