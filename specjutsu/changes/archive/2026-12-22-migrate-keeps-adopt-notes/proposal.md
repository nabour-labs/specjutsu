## Why

On a project without `specjutsu.toml`, `sj migrate` detects the config as `sj adopt` does but prints
none of the notes `sj adopt` prints. When it can't use a vitest `include`, it writes the default
globs without telling the user, so a suite can cover the wrong tests unnoticed. The same goes for
every other adopt note, such as a package with no runner or a second vitest config.

**Root cause:** `migrate::plan` in `crates/sj-core/src/migrate/mod.rs` keeps only
`adopt::detect(root)?.config` and drops `Detected::notes`. `Plan` has no field for them, so
`migrate_cmd` in `crates/sj-cli/src/main.rs` has nothing to print.

**Why the tests missed it:** the adopt notes are tested through `sj adopt` and `adopt::detect` only.
No migration scenario looks at stderr, and the spec said the migration writes `specjutsu.toml`
"with `sj adopt`" without saying what happens to its notes.

Kind: bug

Size: small

## Current Behaviour

- With `apps/api/vitest.config.ts` taking its `include` from a variable,
  `sj migrate --from openspec` prints nothing on stderr, and so do `--write` and `--diff`.

## Expected Behaviour

- Each of the three prints the notes `sj adopt` prints for that project on stderr, in the same form
  (`note    …`), once each (MIG-026). `--diff` plans a second time and still prints them once.

## Unchanged Behaviour

- A project that already has `specjutsu.toml` gets no adopt notes (MIG-027).
- Stdout and the exit code stay as they are.

## Impact

`crates/sj-core/src/migrate/mod.rs`, `crates/sj-cli/src/main.rs`, tests in
`crates/sj-cli/tests/it/migrate_cmd.rs`, `README.md`, `site/manual.html` and `CHANGELOG.md`.
