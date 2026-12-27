## Why

`sj import speckit` writes some files itself: `proposal.md` and, for an unfinished feature,
`specs/<name>/spec.md`, and it copies `plan.md` to `design.md`. A feature folder that holds its own
file at one of those paths gives the plan two outputs with one path, and the second silently
overwrites the first. A feature's own `design.md` is lost that way when it also has `plan.md`, and
`sj migrate --from speckit --write` then removes the source folder. A source `proposal.md` or
`specs/<name>/spec.md` replaces the converted text instead.

Size: small

## What Changes

- `sj import speckit` and `sj migrate --from speckit` exit 2, naming the source file, and write
  and remove nothing, when a feature's own file or folder is in the way of one of those paths.
  `--force` doesn't change this.

## Capabilities

### New Capabilities

### Modified Capabilities

- `import`

## Impact

`crates/sj-core/src/import/speckit.rs`, its CLI tests, README, manual and changelog. It builds on
`speckit-keep-source`, which already refuses a source `speckit-spec.txt` the same way.

Out of scope: two feature folders with the same name, such as `001-portal` and `002-portal`, also
share output paths. That collision is between features and needs its own change.
