## Why

A trial of `sj migrate` 0.8.0 on a large OpenSpec and Superpowers repository worked, but the project
wasn't ready to use afterwards. `AGENTS.md`, CI and the new `principles.md` still told agents to run
`/opsx:` commands and use `superpowers:` skills, and nothing listed those files. Every scenario was a
gap, and nothing pointed to `sj trace --write-baseline`, the command that records old gaps.

## What Changes

- `sj migrate` prints one `review <file>:<line> (…)` line per project file that still names the tool it
  replaces, in the preview and after `--write`. It never edits those files.
- `sj migrate --write` prints how many scenarios have no test and names `sj trace --write-baseline`,
  just before the rollback line. It prints nothing about it when no scenario needs it.
- Neither changes the exit code.

Out of scope: editing the project's own docs, scripts or CI; matching the bare names "OpenSpec",
"Spec Kit" and "Superpowers" in prose; writing the baseline.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `migration`

## Impact

`crates/sj-core/src/migrate/`, `migrate_cmd` in `crates/sj-cli/src/main.rs`, their tests, `README.md`,
`site/manual.html` and `CHANGELOG.md`. No new flag, config key or dependency. Scripts that read the
output of `sj migrate` may see the new lines; the last line is unchanged.
