## Why

A new user can't see specjutsu work without setting it up first. On a fresh project `sj status`,
`sj view` and `sj trace` print empty results, and the only walkthrough, the `sj-onboard` skill,
needs an agent, an installed adapter and a committed setup. The README shows a recorded terminal
session, but nothing a visitor can run.

One command that shows the loop on a real project, in a few seconds, gives the Quickstart a first
step with a visible result.

## What Changes

- New command `sj demo`. It writes a small project with one change of two scenarios into a new
  folder, then runs the loop on it with the installed binary and prints each command with its own
  output: approve, status, a failing `sj test`, a passing `sj test`, `sj task done`, `sj verify`,
  `sj spec archive` and a passing `sj gate`.
- It then deletes one test on a new branch and runs `sj gate` again, so the user sees the gate
  refuse it.
- The project uses a real test runner: cargo when it is installed, otherwise Node 22 or later.
  `--runner cargo|node` picks one. With neither, `sj demo` exits 2 and says what it needs.
- The project is left in place, in a new folder under the system's temporary folder or in
  `--dir <path>`, and the last lines print where it is. Nothing is written to the current folder.
- README, website and manual: the Quickstart starts with `sj demo`, and the command is documented.

## Capabilities

### New Capabilities

- `demo`: the `sj demo` command (prefix `DEMO`).

### Modified Capabilities

None.

## Impact

- `crates/sj-cli`: a new subcommand and a module holding the demo's project files. It starts the
  running binary again for each step.
- `crates/sj-core/src/git.rs`: the lists of git variables that name a repository become public,
  so the demo can clear them. No behaviour changes there.
- No new dependency. `sj demo` needs `git`, and `cargo` or Node 22 or later, on the `PATH`. It
  uses no network.
- `README.md`, `site/index.html`, `site/manual.html`, `CHANGELOG.md`.
- `specjutsu/principles.md` lists one prefix per capability; `DEMO` joins that list.
