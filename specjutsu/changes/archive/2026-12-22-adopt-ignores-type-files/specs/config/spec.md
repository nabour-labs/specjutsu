## MODIFIED Requirements

### Requirement: Adopt names a package's other vitest configs
`sj adopt` SHALL print one note for each file in a JS package's own folder named
`vitest.<name>.config.<ext>` or `vitest.config.<name>.<ext>`, except a type declaration
(`.d.ts`, `.d.mts` or `.d.cts`), and SHALL NOT add a suite for it or take globs from it.

#### Scenario: CONF-095 Other vitest configs are named, not adopted
- **WHEN** `apps/api` depends on vitest and has `vitest.config.ts` with `include: ["src/**/*.test.ts"]`, `vitest.deployed.config.ts` with `include: ["test/**/*.test.ts"]`, `vitest.config.smoke.ts` and `vitest.config.d.ts`, `apps/web` has only `vitest.deployed.config.ts` and no other sign of vitest, and `sj adopt --dry-run` runs
- **THEN** `apps/api` has one vitest suite with `tests = ["apps/api/src/**/*.test.ts"]`, `apps/web` has no suite, and stderr has `note    vitest: apps/api/vitest.deployed.config.ts is not a suite; add one by hand if its tests prove scenarios` and the same line for `apps/api/vitest.config.smoke.ts` and `apps/web/vitest.deployed.config.ts`, once each, and none for `vitest.config.d.ts`

#### Scenario: CONF-100 A type declaration is not a vitest config
- **WHEN** `apps/api` depends on vitest and has `vitest.config.ts`, `vitest.config.smoke.ts`, `vitest.config.smoke.d.ts`, `vitest.config.smoke.d.mts` and `vitest.config.smoke.d.cts`, and `sj adopt --dry-run` runs
- **THEN** the only `is not a suite` note on stderr is the one for `apps/api/vitest.config.smoke.ts`
