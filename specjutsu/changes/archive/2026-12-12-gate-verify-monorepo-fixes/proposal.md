# Gate and verify fixes for monorepos and new repositories

## Why

A pnpm monorepo with six vitest packages, each with `setup = "pnpm install --frozen-lockfile"`
(as `sj adopt` writes it from the root lockfile), made the gate's base run do the same workspace
install six times: setup runs once per (package, command), in each package folder. A pnpm, npm,
yarn, bun or uv install from a workspace member installs the whole workspace, so five of the six
runs were wasted minutes.

Locally, `sj verify` refused to run with `no default branch found` before the branch's first push
in a repository without `main`, `master` or a remote. The user had to pass `--base` by hand to get
any result. And the README's GitHub Action example doesn't show tests that need services and
environment (Postgres, env vars), so the user worked out on their own that the gate step must run
in the same job as the tests.

## What Changes

- A lockfile install setup (the five commands `sj adopt` writes) runs in the folder of the nearest
  lockfile, and the gate runs each (folder, command) once per base run. Other setup commands still
  run in the package folder, once per (package, command).
- `sj verify` with no `--base` and no default branch checks against HEAD and prints a note saying
  the branch-change checks were skipped, instead of exiting with an error.
- README and manual: a GitHub Action example with `services:` and `env:` in the gate's job.

## Capabilities

- gate (modified): base setup.
- loop (modified): verify's base fallback.

## Impact

- `crates/sj-core/src/gate.rs` (`run_on_base`, `run_setup`), `crates/sj-core/src/adopt.rs`
  (lockfile table shared), `crates/sj-core/src/agent_loop/verify.rs`, `crates/sj-cli/src/main.rs`
  (prints the note).
- README.md, site/manual.html, CHANGELOG.md.
