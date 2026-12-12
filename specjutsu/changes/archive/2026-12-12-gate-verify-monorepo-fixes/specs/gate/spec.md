## ADDED Requirements

### Requirement: A workspace install runs once per base run
When a non-Cargo suite's `setup` is a lockfile install (`pnpm install --frozen-lockfile`, `npm ci`, `yarn install --frozen-lockfile`, `bun install --frozen-lockfile` or `uv sync --frozen`), and the nearest folder holding that command's lockfile, from the package folder up to the root, is a workspace root (it has `pnpm-workspace.yaml`, a `package.json` declaring `workspaces`, or a `pyproject.toml` with `[tool.uv.workspace]`), the gate SHALL run the setup in that folder of the base worktree. The gate SHALL run each (folder, command) pair at most once per base run. Any other `setup` SHALL run in the package folder, once per (package, command), as before.

#### Scenario: GATE-089 Workspace packages share one install
- **WHEN** the root has `pnpm-lock.yaml` and `pnpm-workspace.yaml`; the vitest suites of `packages/a` and `packages/b` declare `setup = "pnpm install --frozen-lockfile"`, those of `packages/c` and `packages/d` declare `setup = "./prepare.sh"`, and each holds a target test
- **THEN** the gate runs the install once, in the base worktree's root folder, runs `./prepare.sh` once in `packages/c` and once in `packages/d`, and runs all four targets' tests
