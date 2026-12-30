## Why

Spec Kit tasks name no scenario ID, so right after `sj import speckit --write` every task of an
unfinished feature fails `sj spec validate` with `task names no scenario` (4,037 failures in a
trial import of about 200 features). Issue 268 asks that imported tasks be marked as legacy, so
validate skips the rule for them while new tasks still follow it.

Size: small

## What Changes

- The import writes `legacy-tasks.txt` into each unfinished feature's change folder, one line per
  imported task that names no scenario and has no `(no-scenario: …)` marker. `tasks.md` stays a
  byte copy. `sj migrate --from speckit` does the same, as it runs the same import.
- `sj spec validate` no longer reports `task names no scenario` for a task whose text is a line of
  its change's `legacy-tasks.txt`. Any other task, a reworded imported one included, is still
  reported. So a listed task no longer stops `sj spec approve` or `sj spec archive`, and
  `sj migrate` no longer reports it.
- A source file named `legacy-tasks.txt` in an unfinished feature stops the import with exit 2.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `import`: imported tasks are listed as legacy.
- `authoring`: validate skips the task rule for listed tasks.

## Impact

`crates/sj-core/src/import/speckit.rs`, `crates/sj-core/src/authoring/validate.rs`, `README.md`,
`site/manual.html` and `CHANGELOG.md`. Only the task rule of validate changes: `sj spec check`, `sj next`
and `sj verify` treat imported tasks as before. A project already imported gets no list file
unless it is imported again.
