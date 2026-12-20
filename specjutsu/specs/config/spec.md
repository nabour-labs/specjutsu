# config Specification

## Purpose
Describe a project to specjutsu in one file: where its specs live, which packages it has, and how each package's tests are found and run.

## Requirements

### Requirement: The project file describes specs, packages and runners
The system SHALL read `specjutsu.toml` from the repository root. It SHALL hold `schema` (integer), `spec_root` (path), `mode` (`advisory`, `guided` or `strict`) and zero or more `[[package]]` tables. Each package has a `path`, `sources` (globs) and one or more suites, each with a `runner` and `tests` (globs), so one package can hold unit and end-to-end suites. Paths and globs are relative to the repository root and use forward slashes on every OS. When `spec_root` is not set, the spec root SHALL be `specjutsu`, except that a repository with an `openspec/` folder and no `specjutsu/` folder SHALL keep `openspec` as its spec root.

#### Scenario: CONF-001 A valid project file is loaded
- **WHEN** `specjutsu.toml` declares `spec_root = "openspec"`, `mode = "guided"` and packages `apps/api` (one `vitest` suite) and `python/worker` (one `pytest` suite)
- **THEN** every command uses `openspec` as the spec root, and the packages with their suites and globs

#### Scenario: CONF-002 Missing project file falls back to defaults
- **WHEN** a repository has no `specjutsu.toml` and no `openspec/` folder
- **THEN** commands use spec root `specjutsu`, mode `guided`, and one package at the root with a `cargo` suite when a root `Cargo.toml` exists, and no packages otherwise

#### Scenario: CONF-003 An invalid project file is an environment error
- **WHEN** `specjutsu.toml` has an unknown runner `jestt` in package `apps/web`
- **THEN** every command exits 2 with an error naming the file, the package and the list of known runners

#### Scenario: CONF-004 Unknown keys are rejected
- **WHEN** `specjutsu.toml` contains `spec_rot = "specs"`
- **THEN** the command exits 2 and names `spec_rot` as an unknown key

#### Scenario: CONF-032 An openspec folder is used until a specjutsu folder exists
- **WHEN** `specjutsu.toml` does not set `spec_root`, the repository has an open change `openspec/changes/old-change/`, and then `specjutsu/changes/new-change/` is added
- **THEN** `sj spec list` lists `old-change` before the addition, and `new-change` but not `old-change` after it

### Requirement: Packages own files by longest path
Every repository file SHALL belong to the package whose `path` is the longest prefix of the file's path, or to no package. Rules that depend on a file's package (suites, test globs, source globs) SHALL use that package.

#### Scenario: CONF-005 Nested packages resolve to the deepest one
- **WHEN** packages `apps` and `apps/api` are both declared
- **THEN** `apps/api/src/x.ts` belongs to `apps/api`, and `apps/admin/src/y.ts` belongs to `apps`

### Requirement: sj init creates a new project
`sj init` SHALL write `specjutsu.toml` and create `<spec_root>/specs/` and `<spec_root>/changes/` when they are missing. It SHALL refuse to overwrite an existing `specjutsu.toml` unless given `--force`.

#### Scenario: CONF-006 Init in an empty repository
- **WHEN** `sj init` runs in a git repository with no `specjutsu.toml`
- **THEN** it writes `specjutsu.toml` with `schema = 1`, `spec_root = "specjutsu"` and `mode = "guided"`, creates `specjutsu/specs/` and `specjutsu/changes/`, and exits 0

#### Scenario: CONF-007 Init never overwrites silently
- **WHEN** `sj init` runs where `specjutsu.toml` already exists
- **THEN** it leaves the file unchanged and exits 2, suggesting `--force`

### Requirement: sj adopt detects an existing project's packages
`sj adopt` SHALL detect packages and runners and write them to `specjutsu.toml`. It SHALL detect Cargo workspaces, pnpm, npm and yarn workspaces, `pyproject.toml` projects, and the runners `cargo`, `vitest`, `jest`, `pytest` and `playwright` from each package's manifest and config files. It SHALL detect an existing `openspec/` folder and use it as the spec root, and use `specjutsu` otherwise. `--dry-run` SHALL print the config without writing it.

#### Scenario: CONF-008 Adopt a pnpm monorepo with a Python service
- **WHEN** `sj adopt --dry-run` runs in a repository with `pnpm-workspace.yaml` listing `apps/*` and `packages/*`, where `apps/api` and `apps/app` depend on `vitest`, `apps/app` also has `playwright.config.ts`, and `python/worker/pyproject.toml` lists `pytest`
- **THEN** it prints a config with packages `apps/api` (vitest suite), `apps/app` (a vitest suite and a playwright suite with tests `e2e/**`) and `python/worker` (pytest suite), and writes nothing

#### Scenario: CONF-009 Adopt keeps the OpenSpec folder
- **WHEN** `sj adopt` runs in a repository that has `openspec/specs/`
- **THEN** the written config has `spec_root = "openspec"`

#### Scenario: CONF-010 A package with no detectable runner is reported
- **WHEN** `sj adopt` finds package `packages/ui` with no test runner
- **THEN** it writes the package with no suites and prints `no runner detected: packages/ui`

#### Scenario: CONF-033 Adopt without an openspec folder uses specjutsu
- **WHEN** `sj adopt` runs in a repository with a root `Cargo.toml` and no `openspec/` folder
- **THEN** the written config has `spec_root = "specjutsu"`

### Requirement: sj doctor checks the setup
`sj doctor` SHALL report, one line each: config errors, packages without a runner, runners whose executable is not installed, `junit` suites whose `command` or `report` is still adopt's placeholder, and spec-root folders that are missing. It SHALL exit 0 when it finds nothing and 1 otherwise.

#### Scenario: CONF-011 Doctor reports a missing runner executable
- **WHEN** package `python/worker` uses runner `pytest` and `pytest` cannot be run (neither directly nor through `uv run`)
- **THEN** `sj doctor` prints `missing runner pytest (python/worker)` and exits 1

#### Scenario: CONF-069 Doctor flags a placeholder junit suite
- **WHEN** package `go/sdk` has a junit suite whose `command` is `TODO: a command that writes a JUnit report`
- **THEN** `sj doctor` prints `placeholder junit suite: go/sdk (set command and report)` and exits 1

### Requirement: The project can set a spec language
`specjutsu.toml` MAY set `language` to a BCP-47 tag (for example `fr`, `pt-BR`). When it is not set, the `language` of an unmigrated `<spec_root>/config.yaml` SHALL be used, read-only, and an invalid tag there SHALL be a warning naming the file; otherwise it SHALL default to none, meaning English. An invalid tag SHALL make every command exit 2 naming the key. Structural keywords (`### Requirement:`, `#### Scenario:`, `WHEN`, `THEN`, `SHALL`, `MUST`, `## Purpose`, `## ADDED|MODIFIED|REMOVED|RENAMED Requirements`) SHALL stay English in every language. `sj spec validate` SHALL warn, with file and line, on a heading that looks like a translated structural keyword.

#### Scenario: CONF-012 A language tag is accepted
- **WHEN** `specjutsu.toml` sets `language = "pt-BR"`
- **THEN** `sj doctor` reports no config problem and `sj instructions --json` prints `"language": "pt-BR"`

#### Scenario: CONF-013 An invalid language is an environment error
- **WHEN** `specjutsu.toml` sets `language = "french!"`
- **THEN** every command exits 2 with an error naming `language` and the value

#### Scenario: CONF-029 Language falls back to OpenSpec's config.yaml
- **WHEN** `specjutsu.toml` sets no `language` and `openspec/config.yaml` has `language: fr`
- **THEN** `sj instructions --json` prints `"language": "fr"`, and after adding `language = "de"` to `specjutsu.toml` it prints `"language": "de"`

#### Scenario: CONF-017 A translated keyword is flagged
- **WHEN** a spec with `language = "fr"` has the heading `#### Scénario: AUTH-007 Jeton expiré`
- **THEN** `sj spec validate` warns at that line that the keyword must stay `#### Scenario:`, and `sj spec validate --strict` exits 1

### Requirement: Project context and rules are read live
The system SHALL read project context from `<spec_root>/principles.md` on every run, with no cache: its text before `## Rules` is the context, and each `### <artifact>` section under `## Rules` holds the rules for that artifact. When `<spec_root>/config.yaml` exists (OpenSpec's project config), its `context` string and `rules.<artifact>` lists SHALL also be read, never written, and appended after `principles.md`'s context and rules, each labelled with its source file.

#### Scenario: CONF-014 An edit to principles.md shows on the next run
- **WHEN** a line `Use British spelling.` is added to the context of `principles.md`
- **THEN** the next `sj instructions add-x proposal` includes `Use British spelling.` with no other command run in between

#### Scenario: CONF-015 An unmigrated OpenSpec config is read in place
- **WHEN** `openspec/config.yaml` has `context: "Tech stack: Django"` and `rules: { proposal: ["Name the ticket"] }` and there is no `principles.md`
- **THEN** `sj instructions add-x proposal` includes `Tech stack: Django` and `Name the ticket`, labelled `openspec/config.yaml`, and `config.yaml` is byte-identical afterwards

#### Scenario: CONF-016 Both sources are combined in a fixed order
- **WHEN** both `principles.md` (context `Rust CLI`) and `config.yaml` (context `Tech stack: Django`) exist
- **THEN** the context lists `Rust CLI` first, then `Tech stack: Django`, each under its source file name

### Requirement: sj completions prints a shell completion script
`sj completions <shell>` SHALL print a completion script for `bash`, `zsh`, `fish`, `powershell` or `elvish` to stdout and exit 0. The script SHALL be generated from the CLI definition, so it covers every subcommand and flag of the running binary. Any other shell name SHALL exit 2 listing the supported shells. The command SHALL need no `specjutsu.toml` and SHALL write no file.

#### Scenario: CONF-023 Completion script for zsh
- **WHEN** `sj completions zsh` runs in an empty directory
- **THEN** it exits 0, stdout starts with `#compdef sj`, contains the subcommands `trace`, `gate` and `spec`, and no file is created

#### Scenario: CONF-024 Every supported shell gets a script
- **WHEN** `sj completions` runs once each for `bash`, `zsh`, `fish`, `powershell` and `elvish`
- **THEN** each exits 0 with non-empty stdout that names the `verify` subcommand

#### Scenario: CONF-025 Unknown shell is rejected
- **WHEN** `sj completions tcsh` runs
- **THEN** it exits 2 and stderr lists `bash, zsh, fish, powershell, elvish`

### Requirement: sj --version names the build
`sj --version` SHALL print `sj <version> (<commit>)` when the binary was built from a git checkout, where `<commit>` is that checkout's `git rev-parse --short HEAD` at build time. A build with no git checkout SHALL print `sj <version>`.

#### Scenario: CONF-030 A build from a checkout shows its commit
- **WHEN** `sj` is built from a checkout whose `git rev-parse --short HEAD` is `f62a48b` and the package version is `0.4.0`
- **THEN** `sj --version` prints `sj 0.4.0 (f62a48b)`

### Requirement: sj adopt creates the spec folders
When `sj adopt` writes `specjutsu.toml`, it SHALL also create `<spec_root>/specs/` and `<spec_root>/changes/` when they are missing, and leave existing ones untouched. `sj adopt --dry-run` SHALL create no folder.

#### Scenario: CONF-034 Adopt creates the spec folders
- **WHEN** `sj adopt` runs in a repository with a root `Cargo.toml` and no spec folders, and `sj doctor` runs after it
- **THEN** `specjutsu/specs/` and `specjutsu/changes/` exist and `sj doctor` reports no `missing spec root` line; and `sj adopt --dry-run` in the same kind of repository creates neither folder

### Requirement: Adopt declares each suite's base setup from its lockfile
`sj adopt` SHALL give each vitest, Jest, Playwright and pytest suite a `setup` command chosen
from the first lockfile found in the package's folder or its nearest parent up to the
repository root. For JS suites: `pnpm-lock.yaml` → `pnpm install --frozen-lockfile`,
`package-lock.json` → `npm ci`, `yarn.lock` → `yarn install --frozen-lockfile`, `bun.lock` or
`bun.lockb` → `bun install --frozen-lockfile`. For pytest suites: `uv.lock` →
`uv sync --frozen`. A suite with no matching lockfile SHALL get no `setup`, and adopt SHALL
print `no lockfile: declare setup for <package>:<runner>`.

#### Scenario: CONF-035 A pnpm workspace package gets the workspace install
- **WHEN** the root has `pnpm-lock.yaml` and `pnpm-workspace.yaml`, and `apps/api` has a `package.json` with a `vitest` dev dependency
- **THEN** the `apps/api` vitest suite has `setup = "pnpm install --frozen-lockfile"`

#### Scenario: CONF-036 Each lockfile picks its install command
- **WHEN** four separate packages have, in their own folders, `package-lock.json`, `yarn.lock` and `bun.lock` (each with vitest), and `uv.lock` (with pytest)
- **THEN** their suites' `setup` is `npm ci`, `yarn install --frozen-lockfile`, `bun install --frozen-lockfile` and `uv sync --frozen`

#### Scenario: CONF-037 A suite without a lockfile is reported
- **WHEN** `web` has a `package.json` with vitest and no lockfile exists in `web` or the root
- **THEN** its vitest suite has no `setup` and adopt prints `no lockfile: declare setup for web:vitest`

### Requirement: Starting a project ignores the run ledger
`sj init` and `sj adopt` SHALL add a `.specjutsu/ledger/` line to the root `.gitignore`,
creating the file if needed, unless a line there already reads `.specjutsu/ledger/`,
`.specjutsu/ledger`, `.specjutsu/` or `.specjutsu`. Existing lines SHALL be kept.

#### Scenario: CONF-038 Adopt adds the ledger to .gitignore once
- **WHEN** `.gitignore` holds `node_modules/` and `sj adopt` runs, then `sj adopt --force` runs again
- **THEN** `.gitignore` holds `node_modules/` and exactly one `.specjutsu/ledger/` line

### Requirement: Adopt declares test helper folders as support
`sj adopt` SHALL give each non-Cargo suite a `support` glob, `<folder>/**`, for every helper
folder inside its package that its `tests` globs do not already cover, sorted by path. Helper
folders are the ones the gate checks for missing helpers (GATE-056). A suite with no such
folder SHALL get no `support` key. Folders under a `tests/` directory are left out, since the
gate always overlays them. Support files are not source and are overlaid on base, so adopt
SHALL print one line per glob it adds, saying so.

#### Scenario: CONF-039 Helper folders become support globs
- **WHEN** `sj adopt --dry-run` runs where `apps/api` has a vitest suite, `apps/api/src/testing/admin.ts` and `apps/api/src/__fixtures__/user.json`
- **THEN** the `apps/api` vitest suite has `support = ["apps/api/src/__fixtures__/**", "apps/api/src/testing/**"]`

#### Scenario: CONF-040 [keep] A package without helper folders gets no support key
- **WHEN** `sj adopt --dry-run` runs where `web` has a vitest suite and no helper folder
- **THEN** the `web` vitest suite has no `support` key

#### Scenario: CONF-041 Adopt names each support glob it adds
- **WHEN** `sj adopt --dry-run` runs where `apps/api` has a vitest suite and `apps/api/src/testing/admin.ts`
- **THEN** it prints `support: apps/api/src/testing/** (not source; overlaid on base; remove it if this folder holds product code)`

### Requirement: The watch table sets when a scenario counts as stuck
`specjutsu.toml` MAY have a `[watch]` table with `stuck_after`, a whole number of at least 2 (default 5): the number of failing records in a row after which `sj watch` reports a scenario as stuck. Any other value SHALL be a config error naming the key.

#### Scenario: CONF-042 stuck_after changes the stuck count and rejects bad values
- **WHEN** `specjutsu.toml` has `[watch] stuck_after = 3`, and in a second project `stuck_after = 1`
- **THEN** the first project's config has a stuck count of 3, and loading the second fails with `watch.stuck_after must be a whole number, at least 2`

### Requirement: The test table sets the slow threshold
`specjutsu.toml` MAY have a `[test]` table with `slow_after`, a whole number of seconds, at
least 1 (default 5): a test that takes at least this long is slow. Any other value SHALL be a
config error naming the key.

#### Scenario: CONF-043 slow_after sets the threshold and rejects bad values
- **WHEN** `specjutsu.toml` has `[test] slow_after = 10`, a second project has `slow_after = 0`, and a third has no `[test]` table
- **THEN** the first project's slow threshold is 10 seconds, loading the second fails with `test.slow_after must be a whole number of seconds, at least 1`, and the third's threshold is 5 seconds

### Requirement: Adopt finds JS runners from test scripts and the workspace root
`sj adopt` SHALL give a JS package a vitest (or jest) suite when, besides its own dependencies and config file, the package's `scripts.test` names `vitest` (or `jest`), or the workspace root's `dependencies`/`devDependencies` list the runner and the package holds a file matching the default JS test glob (outside `node_modules`).

#### Scenario: CONF-044 Workspace packages that get vitest from the root are found
- **WHEN** `sj adopt --dry-run` runs in a pnpm workspace whose root `package.json` lists `vitest` in `devDependencies`, where `packages/a` has `"test": "vitest run"` and no dependencies, `packages/b` has no scripts but holds `src/b.test.ts`, and `packages/c` has `"test": "jest"`
- **THEN** `packages/a` and `packages/b` get a vitest suite, `packages/c` a jest suite, and no `no runner detected` note is printed

#### Scenario: CONF-045 A workspace package without tests still has no runner
- **WHEN** the workspace root lists `vitest` in `devDependencies` and `packages/ui` has no `test` script, no test files and no runner dependency
- **THEN** `sj adopt` writes `packages/ui` with no suites and prints `no runner detected: packages/ui`

### Requirement: Adopt declares infrastructure and build tooling as non_source
`sj adopt` SHALL detect infrastructure and build tools from their files, anywhere in the
repository outside ignored folders, and write a fixed set of `non_source` globs for each
tool it detects:

- SST, detected by a file named `sst.config.ts`: `**/sst.config.ts`, `**/sst-env.d.ts`.
- Terraform, detected by a file ending in `.tf`: `**/*.tf`, `**/.terraform.lock.hcl`.
- AWS CDK, detected by a file named `cdk.json`: `**/cdk.json`, `**/cdk.context.json`.
- Docker, detected by a file named `Dockerfile`, `Dockerfile.<suffix>`,
  `docker-compose*.yml`, `docker-compose*.yaml`, `compose.yml` or `compose.yaml`:
  `**/Dockerfile`, `**/Dockerfile.*`, `**/.dockerignore`, `**/docker-compose*.yml`,
  `**/docker-compose*.yaml`, `**/compose.yml`, `**/compose.yaml`.

Globs SHALL be written in the tool order above, each glob once. With no tool detected,
the config SHALL have no `non_source` key. Detection SHALL skip files ignored by
`.gitignore` in a git repository, hidden files and folders (such as `.devcontainer/`), and
files under `node_modules`, `.venv`, `venv`, `target`, `.git`,
`.terraform`, `cdk.out` and `.sst`. The CDK app's own code SHALL stay source. For each
detected tool adopt SHALL print one note on stderr, in both `--dry-run` and write mode,
naming the tool and its globs.

#### Scenario: CONF-051 SST config and its generated types become non_source
- **WHEN** `sj adopt --dry-run` runs in a repository with a root `package.json` depending on `vitest`, a root `sst.config.ts` and `packages/web/sst-env.d.ts`
- **THEN** the printed config has `non_source = ["**/sst.config.ts", "**/sst-env.d.ts"]`, and the gate's classifier built from it treats `sst.config.ts` and `packages/web/sst-env.d.ts` as non-implementation files

#### Scenario: CONF-052 Terraform files become non_source
- **WHEN** `sj adopt --dry-run` runs in a repository with a root `Cargo.toml` and `infra/main.tf`
- **THEN** the printed config has `non_source = ["**/*.tf", "**/.terraform.lock.hcl"]`

#### Scenario: CONF-053 CDK config is non_source and its app stays source
- **WHEN** `sj adopt --dry-run` runs in a repository with a root `package.json` depending on `vitest`, `infra/cdk.json`, `infra/bin/app.ts` and `infra/lib/api-stack.ts`
- **THEN** the printed config has `non_source = ["**/cdk.json", "**/cdk.context.json"]`, the classifier built from it treats `infra/lib/api-stack.ts` as an implementation file, and adopt prints `note    non_source: CDK app code in infra stays source; add its folders to non_source if it will have no scenarios`

#### Scenario: CONF-054 Docker files become non_source
- **WHEN** `sj adopt --dry-run` runs in a repository with a root `Cargo.toml`, a root `Dockerfile` and `services/api/docker-compose.dev.yml`
- **THEN** the printed config has `non_source = ["**/Dockerfile", "**/Dockerfile.*", "**/.dockerignore", "**/docker-compose*.yml", "**/docker-compose*.yaml", "**/compose.yml", "**/compose.yaml"]`

#### Scenario: CONF-055 Several tools combine in a fixed order and none means no key
- **WHEN** `sj adopt --dry-run` runs in a repository with a root `Cargo.toml`, `compose.yaml`, `infra/b/main.tf`, `infra/a/main.tf` and `sst.config.ts`, and again in a repository with only a root `Cargo.toml`
- **THEN** the first config's `non_source` lists the two SST globs, then the two Terraform globs, then the seven Docker globs, each once; and the second config has no `non_source` key

#### Scenario: CONF-056 Adopt names each tool's globs in a note
- **WHEN** `sj adopt` runs, without `--dry-run`, in a repository with a root `Cargo.toml` and `infra/main.tf`
- **THEN** the written `specjutsu.toml` has `non_source = ["**/*.tf", "**/.terraform.lock.hcl"]` and stderr has the line `note    non_source: Terraform detected: **/*.tf, **/.terraform.lock.hcl (need no scenario; remove any you want specified)`

#### Scenario: CONF-057 Ignored, vendored and tool-output folders do not trigger detection
- **WHEN** `sj adopt --dry-run` runs in a git repository with a root `Cargo.toml`, `infra/main.tf`, a `.gitignore` listing `build/`, and the files `build/Dockerfile`, `node_modules/pkg/sst.config.ts`, `.terraform/modules/vpc/main.tf` and `cdk.out/asset.abc123/Dockerfile`
- **THEN** the printed config has `non_source = ["**/*.tf", "**/.terraform.lock.hcl"]`, with no SST or Docker glob

### Requirement: [models] sets the model and effort per stage
`specjutsu.toml` MAY have a `[models]` table with entries for the stages `explore`, `tests`,
`review`, `implement` and `finish`, each an inline table with an optional `model` and an
optional `effort`. A stage left out SHALL inherit the session's model. An unknown stage or key
SHALL be a config error. `effort` SHALL be one of `low`, `medium`, `high`, `xhigh` or `max`.
`model` SHALL start with a letter or digit and hold only letters, digits, `.`, `_`, `:`, `-`,
`[` and `]`.

#### Scenario: CONF-058 Stage models are read
- **WHEN** `specjutsu.toml` has `[models]` with `tests = { model = "opus", effort = "medium" }` and `finish = { effort = "low" }`
- **THEN** the loaded config gives stage `tests` model `opus` and effort `medium`, stage `finish` no model and effort `low`, and stage `implement` neither

#### Scenario: CONF-059 An unknown stage is an error
- **WHEN** `specjutsu.toml` has `[models]` with `plan = { model = "opus" }`
- **THEN** loading it fails with `specjutsu.toml: models: unknown stage `plan` (known: explore, tests, review, implement, finish)`

#### Scenario: CONF-060 An unknown effort is an error
- **WHEN** `specjutsu.toml` has `[models]` with `tests = { effort = "huge" }`
- **THEN** loading it fails with `specjutsu.toml: models.tests: unknown effort `huge` (known: low, medium, high, xhigh, max)`

#### Scenario: CONF-061 A model name that is not a name is an error
- **WHEN** `specjutsu.toml` has `[models]` with `review = { model = "opus 5" }`
- **THEN** loading it fails with an error that starts `specjutsu.toml: models.review: model `opus 5``

### Requirement: [review] sets when changes are reviewed
`specjutsu.toml` MAY have a `[review]` table with `plan` (default true), `per_task` (default
true), `final` (default true) and `max_rounds` (a whole number from 1 to 10, default 3).
`per_task = false` together with `final = false` SHALL be a config error, so some review always
runs.

#### Scenario: CONF-062 No review at all is refused
- **WHEN** `specjutsu.toml` has `[review]` with `per_task = false` and `final = false`
- **THEN** loading it fails with `specjutsu.toml: [review] per_task and final cannot both be false; some review must run`

#### Scenario: CONF-063 max_rounds must be between 1 and 10
- **WHEN** `specjutsu.toml` has `[review]` with `max_rounds = 0`
- **THEN** loading it fails with `specjutsu.toml: review.max_rounds must be a whole number from 1 to 10, got 0`

### Requirement: A junit suite can set its test-name pattern
A `junit` suite SHALL accept `test_pattern`, a regular expression with exactly one capture
group, which the generic test reader uses to find tests and their names. Loading the config
SHALL fail when the pattern does not compile, has a capture-group count other than one, or is
set on a suite whose runner is not `junit`.

#### Scenario: CONF-064 A test_pattern without one capture group is rejected
- **WHEN** package `go/sdk` has a junit suite with `test_pattern = 'func Test\w+'`
- **THEN** `sj doctor` prints an error naming `go/sdk` and saying `test_pattern` needs exactly one capture group, and exits 1

#### Scenario: CONF-065 test_pattern is only for junit suites
- **WHEN** package `apps/api` has a vitest suite with `test_pattern = '^it\("(.+)"'`
- **THEN** `sj doctor` prints an error naming `apps/api` and saying `test_pattern` is only for the junit runner, and exits 1

#### Scenario: CONF-066 test_pattern round-trips through the config file
- **WHEN** a config with a junit suite holding `test_pattern = '^\s*it\s+"([^"]+)"'` is loaded and written back
- **THEN** the written file holds the same `test_pattern` line

### Requirement: Adopt writes a placeholder junit suite for packages with no built-in runner
`sj adopt` SHALL treat a directory holding `go.mod`, `Gemfile`, `pom.xml`, `build.gradle` or
`build.gradle.kts` as a package and give it a `junit` suite with
`command = "TODO: a command that writes a JUnit report"` and `report = "TODO-junit.xml"`, and
the test globs for its language under the package: Go `**/*_test.go`; Ruby
`spec/**/*_spec.rb` and `test/**/*_test.rb`; Maven and Gradle `src/test/**/*.java` and
`src/test/**/*.kt`. It SHALL print `placeholder: set command and report for <path>:junit`
for each such suite. For a `pom.xml` or Gradle package it SHALL also print
`java: set test_pattern for <path>:junit to find Java tests`, since the default pattern finds
no Java method.

#### Scenario: CONF-067 Adopt a Go module
- **WHEN** `sj adopt --dry-run` runs in a repository with a root `Cargo.toml` and `go/sdk/go.mod`
- **THEN** the printed config has package `go/sdk` with sources `go/sdk/**` and a junit suite with tests `go/sdk/**/*_test.go`, `command = "TODO: a command that writes a JUnit report"` and `report = "TODO-junit.xml"`, and it prints `placeholder: set command and report for go/sdk:junit`

#### Scenario: CONF-068 Adopt a Ruby and a Gradle package
- **WHEN** `sj adopt --dry-run` runs in a repository with `apps/web/Gemfile` and `services/billing/build.gradle.kts`
- **THEN** package `apps/web` has a junit suite with tests `apps/web/spec/**/*_spec.rb` and `apps/web/test/**/*_test.rb`, and package `services/billing` has a junit suite with tests `services/billing/src/test/**/*.java` and `services/billing/src/test/**/*.kt`

#### Scenario: CONF-070 Adopt says Java tests need a pattern
- **WHEN** `sj adopt --dry-run` runs in a repository with `services/billing/pom.xml` and `apps/web/Gemfile`
- **THEN** it prints `java: set test_pattern for services/billing:junit to find Java tests` and no such line for `apps/web`

### Requirement: init and adopt suggest the recommended stage models
`sj init` and `sj adopt` (also its `--dry-run` output) SHALL write, after the settings of
`specjutsu.toml`, the recommended `[models]` set commented out: a `# [models]` line, then one line
per stage in the order explore, tests, review, implement, finish, each `# <stage> = { model =
"<model>", effort = "<effort>" }` with explore `claude-fable-5-2`/`high`, tests
`claude-opus-5-5`/`medium`, review `claude-opus-5-5`/`high`, implement
`claude-sonnet-5-5`/`medium` and finish `claude-sonnet-5-5`/`low`. The commented lines SHALL leave
every stage inheriting the session's model, and removing their leading `# ` SHALL give a valid
`[models]` table.

#### Scenario: CONF-071 Init writes the recommended models commented out
- **WHEN** `sj init` runs in a git repository with no `specjutsu.toml`
- **THEN** `specjutsu.toml` contains the lines `# [models]` and `# explore = { model = "claude-fable-5-2", effort = "high" }` through `# finish = { model = "claude-sonnet-5-5", effort = "low" }` in stage order, and loading it gives no stage a model or an effort

#### Scenario: CONF-072 Adopt writes the same commented models
- **WHEN** `sj adopt --dry-run` and then `sj adopt` run in a repository with a root `Cargo.toml`
- **THEN** both the printed config and the written `specjutsu.toml` contain `# [models]` and `# review = { model = "claude-opus-5-5", effort = "high" }`

#### Scenario: CONF-073 The uncommented suggestion is a valid [models] table
- **WHEN** `sj init` runs and the leading `# ` is removed from the `# [models]` line and the five stage lines after it
- **THEN** loading `specjutsu.toml` gives explore `claude-fable-5-2`/`high`, tests `claude-opus-5-5`/`medium`, review `claude-opus-5-5`/`high`, implement `claude-sonnet-5-5`/`medium` and finish `claude-sonnet-5-5`/`low`

### Requirement: The project file sets the apply pairing
`specjutsu.toml` SHALL accept an `[apply]` table with one key, `pairing`, whose value is
`split`, `single` or `auto`. Any other value, or any other key in the table, SHALL be a config
error that names what it got and what it knows.

#### Scenario: CONF-074 A bad pairing is refused
- **WHEN** `specjutsu.toml` has `[apply]` with `pairing = "both"` and `sj next` runs, and then again with `pairng = "single"` in its place
- **THEN** the first exits 2 naming `both`, `split`, `single` and `auto`, and the second exits 2 naming the unknown key `pairng`

### Requirement: [orchestrate] sets how sj-orchestrate runs
`specjutsu.toml` MAY have an `[orchestrate]` table with `usage` (true or false, default false),
`token_budget` (a whole number of tokens per feature, at least 1, allowed only with `usage = true`),
`backlog` (a path relative to the repository root), `issue_label` (a non-empty GitHub label),
`model` and `effort` (the model and effort of the orchestrator's own session) and `feature_model`
and `feature_effort` (those of the feature sessions it starts). A model SHALL be a model name or
alias, checked as in `[models]`; an effort SHALL be `low`, `medium`, `high`, `xhigh` or `max`.
Each of the four is unset by default. Any other key SHALL be a config error naming it.

#### Scenario: CONF-075 Usage is off when the table is absent
- **WHEN** `specjutsu.toml` has no `[orchestrate]` table
- **THEN** the loaded settings have `usage` false and no `token_budget`, `backlog` or `issue_label`

#### Scenario: CONF-076 usage must be true or false
- **WHEN** `specjutsu.toml` has `[orchestrate]` with `usage = "yes"`
- **THEN** loading it fails with `specjutsu.toml: orchestrate.usage must be true or false, got "yes"`

#### Scenario: CONF-077 A token budget needs usage
- **WHEN** `specjutsu.toml` has `[orchestrate]` with `token_budget = 2000000` and no `usage`
- **THEN** loading it fails with `specjutsu.toml: orchestrate.token_budget needs usage = true`

#### Scenario: CONF-078 A token budget is a positive whole number
- **WHEN** `specjutsu.toml` has `[orchestrate]` with `usage = true` and `token_budget = 0`
- **THEN** loading it fails with `specjutsu.toml: orchestrate.token_budget must be a whole number of at least 1, got 0`

#### Scenario: CONF-079 An empty issue label is an error
- **WHEN** `specjutsu.toml` has `[orchestrate]` with `issue_label = ""`
- **THEN** loading it fails with `specjutsu.toml: orchestrate.issue_label must not be empty`

#### Scenario: CONF-080 An unknown key is an error
- **WHEN** `specjutsu.toml` has `[orchestrate]` with `parallel = 2`
- **THEN** the command exits 2 and names `orchestrate.parallel` as an unknown key

#### Scenario: CONF-081 The orchestrator's and the features' model and effort are read
- **WHEN** `specjutsu.toml` has `[orchestrate]` with `model = "claude-opus-5-5"`, `effort = "medium"`, `feature_model = "claude-fable-5-2"` and `feature_effort = "high"`, and then has no `[orchestrate]` table
- **THEN** the first loads with model `claude-opus-5-5`, effort `medium`, feature model `claude-fable-5-2` and feature effort `high`, and the second with none of the four set

#### Scenario: CONF-082 A model that is not a model name is an error
- **WHEN** `specjutsu.toml` has `[orchestrate]` with `model = "opus 5"`, and then with `feature_model = 5` in its place
- **THEN** the first fails with `specjutsu.toml: orchestrate.model must be a model name or alias, got "opus 5"` and the second with `specjutsu.toml: orchestrate.feature_model must be a model name or alias, got 5`

#### Scenario: CONF-083 An unknown effort is an error
- **WHEN** `specjutsu.toml` has `[orchestrate]` with `effort = "extreme"`, and then with `feature_effort = "extreme"` in its place
- **THEN** the first fails with `specjutsu.toml: orchestrate.effort must be low, medium, high, xhigh or max, got "extreme"` and the second with `specjutsu.toml: orchestrate.feature_effort must be low, medium, high, xhigh or max, got "extreme"`

### Requirement: init and adopt suggest the orchestrator's settings
`sj init` and `sj adopt` (also its `--dry-run` output) SHALL end `specjutsu.toml` with the
recommended `[orchestrate]` settings commented out, after the commented `[models]` set: the lines
`# [orchestrate]`, `# usage = true`, `# model = "claude-opus-5-5"`, `# effort = "medium"`,
`# feature_model = "claude-fable-5-2"` and `# feature_effort = "high"`, in that order. The
commented lines SHALL leave `[orchestrate]` unset, and removing their leading `# ` SHALL give a
valid `[orchestrate]` table.

#### Scenario: CONF-084 Init writes the orchestrator's settings commented out
- **WHEN** `sj init` runs in a git repository with no `specjutsu.toml`
- **THEN** `specjutsu.toml` has, after the `# finish = { model = "claude-sonnet-5-5", effort = "low" }` line, the consecutive lines `# [orchestrate]`, `# usage = true`, `# model = "claude-opus-5-5"`, `# effort = "medium"`, `# feature_model = "claude-fable-5-2"` and `# feature_effort = "high"`, and loading it gives `usage` false and no model or effort for the orchestrator or the features

#### Scenario: CONF-085 Adopt writes the same commented orchestrator settings
- **WHEN** `sj adopt --dry-run` and then `sj adopt` run in a repository with a root `Cargo.toml`
- **THEN** both the printed config and the written `specjutsu.toml` contain the lines `# [orchestrate]` and `# feature_model = "claude-fable-5-2"`

#### Scenario: CONF-086 The uncommented orchestrator suggestion is a valid [orchestrate] table
- **WHEN** `sj init` runs and the leading `# ` is removed from the `# [orchestrate]` line and the five lines after it
- **THEN** loading `specjutsu.toml` gives `usage` true, model `claude-opus-5-5`, effort `medium`, feature model `claude-fable-5-2` and feature effort `high`

### Requirement: [overlap] lists the files parallel changes may share
`specjutsu.toml` MAY have an `[overlap]` table whose only key is `shared`, a list of globs relative
to the repository root, empty by default. A value that isn't a list of strings, an invalid glob or
an unknown key SHALL be an error naming it.

#### Scenario: CONF-087 The shared files list is read and checked
- **WHEN** `specjutsu.toml` is loaded with `[overlap] shared = ["CHANGELOG.md", "docs/*.md"]`, without the table, with `shared = ["docs/[x"]`, with `shared = "CHANGELOG.md"` and with `append_only = []`
- **THEN** the first gives those two globs and the second none; the others fail with an error naming `overlap.shared` and `docs/[x`, `overlap.shared`, and `overlap.append_only`
