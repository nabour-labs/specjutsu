## ADDED Requirements

### Requirement: Adopt finds JS runners from test scripts and the workspace root
`sj adopt` SHALL give a JS package a vitest (or jest) suite when, besides its own dependencies and config file, the package's `scripts.test` names `vitest` (or `jest`), or the workspace root's `dependencies`/`devDependencies` list the runner and the package holds a file matching the default JS test glob (outside `node_modules`).

#### Scenario: CONF-044 Workspace packages that get vitest from the root are found
- **WHEN** `sj adopt --dry-run` runs in a pnpm workspace whose root `package.json` lists `vitest` in `devDependencies`, where `packages/a` has `"test": "vitest run"` and no dependencies, `packages/b` has no scripts but holds `src/b.test.ts`, and `packages/c` has `"test": "jest"`
- **THEN** `packages/a` and `packages/b` get a vitest suite, `packages/c` a jest suite, and no `no runner detected` note is printed

#### Scenario: CONF-045 [keep] A workspace package without tests still has no runner
- **WHEN** the workspace root lists `vitest` in `devDependencies` and `packages/ui` has no `test` script, no test files and no runner dependency
- **THEN** `sj adopt` writes `packages/ui` with no suites and prints `no runner detected: packages/ui`
