# Contributing to specjutsu

Thanks for helping. specjutsu is built spec-first and test-first, and we hold
contributions to the same rule the tool enforces.

## Workflow

specjutsu is built with itself. Install a released `sj` (or `cargo install --path
crates/sj-cli`) so it's on your `PATH`; the agent hooks call it.

The repository is set up for Claude Code, Cursor and Antigravity:

| Agent | Instructions | Skills | Pre-edit hook |
| --- | --- | --- | --- |
| Claude Code | `CLAUDE.md` | `.claude/skills/` | `.claude/settings.json` |
| Cursor | `AGENTS.md` | none; the block names the `sj` commands | `.cursor/hooks.json` |
| Antigravity | `AGENTS.md` | `.agents/skills/` | `.agents/hooks.json` |

These files are generated. Don't edit them; after changing a skill or adapter, regenerate
them with the sj built from this checkout, `cargo run -q --bin sj -- update` (a released
`sj` would write its own, older copies), and run `sj doctor` to check they're in place. CI's
`adapters` job fails while they differ from what the source generates. To use another agent, run
`sj init --agents <name>` (see the README's agent table) and commit what it writes.

1. **Spec it.** Behaviour changes start as a change: `sj spec new <change>` creates
   `specjutsu/changes/<change>/` and prints the next free ID per prefix. Every
   scenario starts with a stable ID: `#### Scenario: TRACE-007 Short name`. One
   prefix per capability (TRACE, GATE, LEDGER, RUN, CONF, IDS, SPEC, IMP, LOOP,
   ADAPT, SKILL, MIG). Never reuse an ID. Each task names its scenario IDs;
   `sj spec validate` and `sj spec check` must be clean. Rules live in
   `specjutsu/principles.md`.
2. **Red.** Write the failing test, with the ID in its name
   (`fn trace_007_short_name()`), run `sj test TRACE-007`, and commit it:
   `test(TRACE-007): red`.
3. **Green.** Implement, tick the task with `sj task done <change> <task>`, then
   commit: `feat(TRACE-007): green`. Name only IDs with an earlier `test(<ID>): red` commit,
   never a `[keep]` one, and commit work on a `[keep]` scenario alone as
   `refactor(<ID>): …`. `sj verify` reports a slip while the commit is unpushed.
4. Run `cargo fmt --all`, `cargo clippy --all-targets -- -D warnings`,
   `cargo test --workspace` and `sj verify`, then archive the change with
   `sj spec archive <change>` in the same PR, before opening it.

Refactors, docs, config and chores don't need scenarios; say which in the PR.

After editing anything in `skills/` or `adapters/claude/`, run
`./scripts/sync-adapter-assets.sh`: the `sj-adapters` crate embeds a copy so it can be
published, and `cargo test` fails while the copy is stale. Then run
`cargo run -q --bin sj -- update` so the repository's own installed copies follow.

The tests for `scripts/install.ps1` run it with `pwsh`, which every GitHub-hosted runner
has. To run them locally, install PowerShell 7 (`brew install powershell` on macOS);
without it those two tests fail with `pwsh not found`.

## Issues and pull requests

Anyone can [open an issue](https://github.com/nabour-labs/specjutsu/issues/new/choose):
bug reports, feature requests and questions are all welcome. Report security
problems privately, as described in [SECURITY.md](SECURITY.md).

To contribute code, fork the repository, push a branch to your fork and open a pull
request against `main`. CI runs on your PR once a maintainer approves the first run
for new contributors. `main` only changes through pull requests, and only the
maintainer can merge them (see [GOVERNANCE.md](GOVERNANCE.md)). The `gate` check must
pass first. You don't need to keep your branch up to date by hand: merge `main` in only
when the PR has a conflict or `gate` asks for it.

A PR runs the tests on Linux only. Every push to `main` runs them on Linux, macOS and
Windows, so a platform-only break is caught there and fixed in a follow-up PR.

A PR that changes no code, such as a config or docs change, can skip the tests: add the
`skip-tests` label, and CI runs again without them. A PR
that touches `crates/`, tests, `Cargo.toml` or `Cargo.lock` needs the tests. Lint,
`adapters`, `trace` and `gate` still run, and every push to `main` runs the full test
suite. Remove the label once the PR touches code.

## Adoption count

The `census` workflow counts the public GitHub repositories that have a specjutsu
`specjutsu.toml`, once a day. It adds a row (`date,total,own,external`) to `census.csv` on the
`sj-census` branch. `own` counts the repositories of this repository's owner and of the accounts
listed in `CENSUS_OWN_OWNERS`; `external` counts everyone else's.

The count is a lower bound: it leaves out private repositories and anything GitHub code search
hasn't indexed. A run records nothing when a request fails or the result can't be trusted.

To see which repositories are counted, run this from the repository root with `gh` logged in:

```bash
scripts/census/count.sh --list
```

A maintainer sets these up as repository secrets:

- `CENSUS_TOKEN` (required): a fine-grained personal access token limited to public
  repositories, read-only, with no other permissions. Replace it before it expires.
- `CENSUS_OWN_OWNERS` (optional): other accounts to count as our own, separated by spaces.

After setting up or replacing the token, run the workflow by hand with
`gh workflow run census.yml` and check that its counts match a local run. A local run needs the
same `CENSUS_OWN_OWNERS` value to split them the same way. GitHub turns off schedules in a
public repository after 60 days without activity; turn it back on from the Actions tab.

## Good first PRs

- A test-runner adapter (`runner-adapter` label).
- An agent adapter (`agent-adapter` label).

## Conduct

This project follows the [Code of Conduct](CODE_OF_CONDUCT.md).
