## Why

`sj import speckit` takes a feature with any unchecked task as an open change. Task boxes often
lag shipped work: a trial import of about 200 features left 102 of them open (#267). Spec Kit
specs carry a `**Status**:` header line that often says the work is done, and some projects want
the whole old folder imported as history.

## What Changes

- A spec header whose status is Complete, Completed, Done, Implemented, Shipped, Released or
  Merged makes the feature finished, even with unchecked tasks. Any other status, or none, leaves
  the task boxes to decide, as before.
- New `--history` flag on `sj import speckit` and `sj migrate --from speckit`: every feature is
  imported as current specs plus an archived change. `tasks.md` is copied unchanged.

## Capabilities

### Modified Capabilities

- `import`: what makes a feature finished, and `--history`.

## Impact

`crates/sj-core/src/import/speckit.rs`, `crates/sj-core/src/migrate/mod.rs`,
`crates/sj-cli/src/main.rs`, README, `site/manual.html`, CHANGELOG.
