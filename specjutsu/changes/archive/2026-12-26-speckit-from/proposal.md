## Why

`sj import speckit` and `sj migrate --from speckit` read features only from `<root>/specs`. A
repository that keeps them elsewhere, such as `docs/specs`, gets `0 features` and has to move the
folder before it can switch (#266).

## What Changes

- `sj import speckit` and `sj migrate` take `--specs <dir>`: the folder holding the `NNN-<name>/`
  features, relative to `--root` or absolute. `--from` keeps naming the source tool on `migrate`.
- A chosen folder that doesn't exist or holds no feature is an error, not `0 features`.
- `sj migrate` removes only the feature folders it imported from the chosen folder, refuses one
  outside `--root`, and handles one inside `.specify/`.
- Without `--specs` nothing changes.

## Capabilities

### New Capabilities

### Modified Capabilities

- import: the Spec Kit source folder can be chosen.
- migration: removal follows the chosen folder.

## Impact

`sj-core` (`import/speckit.rs`, `migrate/mod.rs`), the two subcommands in `sj-cli`, `README.md`,
`site/manual.html` and `CHANGELOG.md`.
