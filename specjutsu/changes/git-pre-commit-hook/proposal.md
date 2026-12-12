## Why

Red-first is enforced locally only by agent pre-edit hooks, which load only when the agent
session starts inside the repository. A session started elsewhere ran a whole feature with no
check. `edit-hook-silence-notice` makes that visible; this change adds a backstop that does not
depend on the agent tool at all: git itself.

## What Changes

- `git` becomes an adapter name: `sj init --agents git` installs a marked block in the
  repository's `pre-commit` hook that runs `sj hook git pre-commit`; `sj init --remove-agents git`
  removes it byte for byte. It is opt-in: `--agents auto` never installs it.
- `sj hook git pre-commit` makes the pre-edit decision for every staged path (added, copied,
  modified, renamed or deleted). Guided and strict modes exit 1 on a blocked file, naming the
  file, the reason and `git commit --no-verify`; advisory mode prints warnings and exits 0.
- It does nothing during a merge, rebase or cherry-pick, and any internal error, or `sj` missing
  from `PATH`, allows the commit with a warning.
- When `core.hooksPath` is set (husky, lefthook, the pre-commit framework), init writes nothing
  for `git` and prints the line to add to that tool's pre-commit.
- `sj doctor` prints `git: hook` once installed, and a hint naming `sj init --agents git` when
  agent hooks are installed and the git hook is not.

## Capabilities

### Modified Capabilities

- `adapters`: ADDED requirements for the git pre-commit adapter and its doctor lines.

## Impact

- New `crates/sj-adapters/src/git.rs`; `agents.rs` (name, not in `auto`); `enforcement.rs`.
- `crates/sj-cli/src/main.rs` (`sj hook git pre-commit`, doctor hint).
- `crates/sj-core/src/hook.rs` reused as is through `decide`.
- `site/manual.html`, `CHANGELOG.md`.
