## ADDED Requirements

### Requirement: Migration prints adopt's notes when it creates the config
When `specjutsu.toml` is missing, `sj migrate` SHALL print on stderr every note `sj adopt` prints for
the same project, in the same form and order and once each, in the preview, with `--diff` and with
`--write`. When `specjutsu.toml` exists it SHALL print none of them. The notes SHALL NOT change stdout
or the exit code.

#### Scenario: MIG-026 A migration that creates the config prints adopt's notes
- **WHEN** a project has no `specjutsu.toml`, `apps/api/vitest.config.ts` takes its `test.include` from a variable, `apps/api/vitest.deployed.config.ts` exists, `apps/web` has no runner, and `sj migrate --from openspec` runs without a flag, with `--diff` and with `--write`
- **THEN** each run's stderr has the same `note    …` lines as `sj adopt --dry-run`, once each, among them `note    vitest: could not use include from apps/api/vitest.config.ts; check the tests of apps/api:vitest`, `note    vitest: apps/api/vitest.deployed.config.ts is not a suite; add one by hand if its tests prove scenarios` and `note    no runner detected: apps/web`, and no `note` line is on stdout

#### Scenario: MIG-027 [keep] A project with a config gets no adopt notes
- **WHEN** the same project already has a committed `specjutsu.toml`, and `sj migrate --from openspec` runs without a flag, with `--diff` and with `--write`
- **THEN** no run prints a `note` line on stdout or stderr
