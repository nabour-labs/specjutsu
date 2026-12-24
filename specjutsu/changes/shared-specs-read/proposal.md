## Why

Several code repos can implement one shared contract, each proving its own part. Today `sj` reads
specs from one folder inside the repo. Mounting a shared spec repo there as a git submodule doesn't
work: the gate reads base specs from the parent's tree, which holds only the submodule's commit, so
it treats every scenario as new and fails each pull request with `green-on-base`.

This is the first of three changes. A later one lets a single scenario override which repos own it,
and another archives a shared change once every owner has proven it.

## What Changes

- A new `[shared]` table in `specjutsu.toml` names a git submodule that holds shared specs, and the
  capabilities this repo implements. The repo's own specs stay where they are.
- `sj` reads the owned shared scenarios together with the local ones: trace, the gate, verify and
  the task commands all see them.
- The gate reads base shared specs from the submodule commit that the merge base records, so only
  what a new pin adds or rewords needs a red run.
- `sj` never writes into the shared folder, and IDs are unique across both.

## Capabilities

### New Capabilities

### Modified Capabilities

- `config`: the `[shared]` table.
- `trace`: owned shared scenarios.
- `gate`: base shared specs, pin moves and adoption.
- `ids`: IDs across both folders.
- `loop`: tasks that name shared scenarios.

## Impact

`crates/sj-core`: `config.rs`, `spec.rs`, `git.rs`, `trace.rs`, `testscan`, `gate.rs`,
`drift.rs`, `ids.rs`, `ids/**`, `run/**`, `hook.rs`, `agent_loop/**`, `authoring/**`. README and CHANGELOG. No new
dependency, and no network access: `sj` only reads what git already has on disk.
