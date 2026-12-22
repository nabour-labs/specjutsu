## Why

CONF-011 says `sj doctor` reports pytest as missing when it runs "neither directly nor through
`uv run`". Doctor no longer runs `uv run` (CONF-098): it looks for pytest's executable. The README and
the manual also leave out that `sj migrate`'s list of files left to review skips a file that isn't
UTF-8, so a reader can take the list for complete.

## What Changes

- CONF-011's WHEN says where doctor looks. Nothing changes in the code.
- The README's "Files left to review" and the manual's text on `review` lines name the files that
  aren't UTF-8 among those left out.
- The manual's `[models]` example says that `sj-retro` runs on the `review` stage too (ADAPT-126), as
  the README does.

Size: small

## Capabilities

### Modified Capabilities

- `config`
- `migration`: the requirement's list of files left out; no scenario changes

## Impact

`specjutsu/specs/config/spec.md`, `specjutsu/specs/migration/spec.md`,
`crates/sj-cli/tests/it/doctor_cmd.rs`, `README.md`, `site/manual.html` and `CHANGELOG.md`.
