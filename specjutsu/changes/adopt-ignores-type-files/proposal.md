## Why

`sj adopt` prints `note    vitest: vitest.config.smoke.d.ts is not a suite; add one by hand if its
tests prove scenarios` for a TypeScript declaration file. Such a file holds types, not a config, so
the advice can't be followed.

**Root cause:** `is_other_vitest_config` in `crates/sj-core/src/adopt.rs` leaves out only the exact
name `vitest.config.d.<ts ext>`. It takes `smoke.d` in `vitest.config.smoke.d.ts` for a config's name.

**Why the tests missed it:** CONF-095 has `vitest.config.d.ts` only.

Kind: bug

Size: small

## Current Behaviour

`vitest.config.smoke.d.ts`, `.d.mts` and `.d.cts` each get the note.

## Expected Behaviour

None of them gets a note (CONF-100).

## Unchanged Behaviour

`vitest.config.smoke.ts` and `vitest.deployed.config.ts` still get theirs, and `vitest.config.d.ts`
still gets none (CONF-095).

## Impact

`crates/sj-core/src/adopt.rs`, `crates/sj-cli/tests/it/adopt_cmd.rs`, `README.md`, `site/manual.html` and
`CHANGELOG.md`.
