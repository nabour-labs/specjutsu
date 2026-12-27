## Why

`sj import speckit` names `specs/193-some-feature/` just `some-feature`. Documents, decision
records and commit messages often cite specs by number, so those references stop resolving
(issue #269).

## What Changes

- **BREAKING:** `sj import speckit` and `sj migrate --from speckit` name a feature by its whole
  folder name, `193-some-feature`: its capability, its open or archived change and the `name` in
  `--json`. `sj spec show 193-some-feature` then finds it.
- **BREAKING:** an `[ids.prefixes]` entry for an imported feature is keyed by that name. An entry
  keyed `some-feature` no longer applies.
- Two features with one name and different numbers, such as `001-portal` and `007-portal`, no
  longer stop the import. Each is its own capability; they share the ID prefix `PORTAL` and one
  run of numbers.
- Scenario IDs don't change: the prefix is derived from letters only.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `import`
- `migration`

## Impact

`crates/sj-core/src/import/speckit.rs`, the import and migration tests, README.md,
site/manual.html, CHANGELOG.md.
