## ADDED Requirements

### Requirement: Adopt takes a vitest suite's tests from the config's literal include
When a package's `vitest.config.*` sets `test.include` to an array of plain string literals,
`sj adopt` SHALL write those globs, under the package path, as the vitest suite's `tests`. It SHALL
write the default globs and print a note naming the config when `test.include` is anything else, holds
a glob that specjutsu can't match the way vitest does or that leaves the package, or is resolved
against another folder by `root`, `test.root` or `test.dir`, and when the config sets `test.projects`
or `test.workspace`. A config with none of these SHALL get the default globs and no note. Adopt SHALL
read the text of that one file and never run it, so it doesn't see an `include` that a merge, a spread
or an import brings in.

#### Scenario: CONF-092 A literal include becomes the suite's tests
- **WHEN** `apps/api/vitest.config.ts` starts with a statement that writes `ran.txt` and has a `test` object with `include: ["src/**/*.test.ts", './unit/**/*.spec.ts']` and `coverage: { include: ["lib/**"] }`, `apps/api/test/smoke/health.test.ts` exists, and `sj adopt --dry-run` runs
- **THEN** the `apps/api` vitest suite has `tests = ["apps/api/src/**/*.test.ts", "apps/api/unit/**/*.spec.ts"]`, no note names `vitest.config.ts`, and there is no `ran.txt`

#### Scenario: CONF-093 An include adopt can't use falls back to the default globs
- **WHEN** `sj adopt --dry-run` runs on packages whose `vitest.config.ts` has, one each: `include: testGlobs`; `include: [...shared, "src/**/*.test.ts"]`; an `include` of `["src/**/*.test.?(c|m)ts"]`, `["src/**/*.(test|spec).ts"]`, `["src/shard{1..3}/*.test.ts"]`, `["../shared/**/*.test.ts"]`, `["/srv/**/*.test.ts"]` or `["!src/**/*.test.ts"]`; `include: ["**/*.test.ts"]` with a top-level `root: "src"`, with `test.root: "src"` or with `test.dir: "src"`; `test.projects: ["unit"]`; and `test.workspace: "./vitest.workspace.ts"`
- **THEN** each vitest suite has the default globs `<package>/**/*.{test,spec}.{ts,tsx,js,jsx,mts,cts}`, and stderr has one line per package like `note    vitest: could not use include from apps/api/vitest.config.ts; check the tests of apps/api:vitest`

#### Scenario: CONF-094 [keep] A vitest config without a test include keeps the default globs
- **WHEN** `apps/api/vitest.config.ts` sets `test: { coverage: { include: ["src/**"] } }` and `sj adopt --dry-run` runs
- **THEN** the `apps/api` vitest suite has `tests = ["apps/api/**/*.{test,spec}.{ts,tsx,js,jsx,mts,cts}"]`, and no note names `vitest.config.ts`

### Requirement: Adopt names a package's other vitest configs
`sj adopt` SHALL print one note for each file in a JS package's own folder named
`vitest.<name>.config.<ext>` or `vitest.config.<name>.<ext>`, except the type declaration
`vitest.config.d.ts`, and SHALL NOT add a suite for it or take globs from it.

#### Scenario: CONF-095 Other vitest configs are named, not adopted
- **WHEN** `apps/api` depends on vitest and has `vitest.config.ts` with `include: ["src/**/*.test.ts"]`, `vitest.deployed.config.ts` with `include: ["test/**/*.test.ts"]`, `vitest.config.smoke.ts` and `vitest.config.d.ts`, `apps/web` has only `vitest.deployed.config.ts` and no other sign of vitest, and `sj adopt --dry-run` runs
- **THEN** `apps/api` has one vitest suite with `tests = ["apps/api/src/**/*.test.ts"]`, `apps/web` has no suite, and stderr has `note    vitest: apps/api/vitest.deployed.config.ts is not a suite; add one by hand if its tests prove scenarios` and the same line for `apps/api/vitest.config.smoke.ts` and `apps/web/vitest.deployed.config.ts`, once each, and none for `vitest.config.d.ts`

### Requirement: Doctor says when dependencies are not installed
When a suite's runner is missing, the suite has a `setup`, and its install folder (`node_modules` for
vitest, Jest and Playwright, `.venv` for pytest) exists neither in its package folder nor in a parent
up to the project root, `sj doctor` SHALL print a hint with the `setup` command and the number of such
suites, once per distinct command. The `missing runner` lines, the problem count and the exit code
SHALL stay as they are. Looking for pytest SHALL NOT create a virtual environment.

#### Scenario: CONF-096 A fresh clone gets one install hint per setup command
- **WHEN** three packages have a vitest suite with `setup = "pnpm install --frozen-lockfile"`, a fourth has a Playwright suite with `setup = "npm ci"`, a fifth has a vitest suite with no `setup`, there is no `node_modules`, and `sj doctor` runs
- **THEN** it prints `doctor: 5 problems`, the five `missing runner` lines, `hint    dependencies are not installed: run pnpm install --frozen-lockfile (3 suites)` once and `hint    dependencies are not installed: run npm ci (1 suite)` once, and exits 1

#### Scenario: CONF-097 [keep] Installed dependencies without the runner get no hint
- **WHEN** a package has a vitest suite with `setup = "npm ci"`, the project root has a `node_modules` folder without `vitest`, and `sj doctor` runs
- **THEN** it prints the `missing runner vitest` line and no `dependencies are not installed` line, and exits 1

#### Scenario: CONF-098 Looking for pytest leaves no virtual environment behind
- **WHEN** a package has a pytest suite with `setup = "uv sync --frozen"` and no `.venv`, the project root has a `.venv` in one case and none in another, `uv` is on `PATH` and creates `.venv` when it runs, `pytest` is not installed anywhere, and `sj doctor` runs twice
- **THEN** every run prints the `missing runner pytest` line, the package never gets a `.venv`, and in the case with no root `.venv` both runs print `hint    dependencies are not installed: run uv sync --frozen (1 suite)`

### Requirement: A closed output pipe ends sj quietly
When the reader of its standard output closes early, every `sj` command that is still printing SHALL
stop, print nothing on standard error about it, and exit 141 in place of the exit code its own
requirement gives, on Linux, macOS and Windows. The `--help` and `--version` texts are not covered:
they already end quietly with 0.

#### Scenario: CONF-099 A reader that leaves early ends sj without a panic, on Windows too
- **WHEN** on Linux, macOS or Windows, `sj doctor` in a project with 3,000 problems, and `sj completions bash`, each write more than a pipe holds, and the reader takes one line and closes the pipe
- **THEN** on all three systems, Windows included, standard error is empty and the exit code is 141
