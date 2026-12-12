# Design

## Context

`run_on_base` runs a suite's `setup` in `package_dir(wt, pkg)` and dedupes on
(package path, command). `sj adopt` writes the lockfile install of the nearest lockfile, which in
a workspace is at the root. `sj verify` bails when `default_base` finds nothing.

## Goals / Non-Goals

- Goal: one workspace install per base run; no change for setups that differ by package.
- Goal: `sj verify` gives a result before the first push.
- Non-goal: a repository with no commits at all (HEAD doesn't resolve); verify still errors there.
- Non-goal: a new config key for the setup folder.

## Decisions

- **Run lockfile installs at the workspace root.** When the nearest lockfile for the command sits
  in a declared workspace root (`pnpm-workspace.yaml`, `package.json` `workspaces`, uv
  `[tool.uv.workspace]`), an install there is the whole-workspace install every member's setup
  meant, so the gate runs it there and dedupes on (folder, command). Without a workspace marker the
  folder stays the package folder (today's GATE-031 behaviour): a root lockfile without a
  workspace doesn't make a root install cover the package. Packages with their own lockfiles get
  their own folders and still each install. Rejected: running in the first member's folder and
  skipping the rest (npm treats a member folder as `--workspace=<member>`, a partial install).
  Rejected: dedupe on the command alone (would merge `./prepare.sh` run in different packages);
  a `setup_dir` config key (makes every monorepo user learn a key for what can be inferred).
- **The lockfile table is shared with adopt.** The command→lockfile mapping comes from the same
  table adopt uses, so the two can't drift.
- **Verify falls back to HEAD.** With HEAD as the base the merge-base is HEAD: the scenario runs,
  ledger proof (every scenario then needs a red run, as on the default branch), spec check and
  archive checks all still apply; only the committed-changes checks (unspecified change,
  exemptions) see nothing. The note says so. Rejected: the root commit, which would make every
  file in the history a change and flood `unspecified change` lines.

## Risks / Trade-offs

- A lockfile install declared with extra flags (e.g. `pnpm install --frozen-lockfile --filter x`)
  doesn't match exactly, so it keeps the package-folder behaviour. That is the safe side.
