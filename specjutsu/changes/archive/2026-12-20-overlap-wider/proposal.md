## Why

`sj status --worktrees` tells `sj-orchestrate` which features must not run together, but it only
compares the `Files:` globs of open changes. That leaves four gaps:

- Two changes that modify the same requirement aren't named. Each holds a full copy of it, so the
  one archived second silently undoes the first one's edit.
- A file a branch changed without listing it in `Files:` isn't seen.
- A change archived in its own PR is no longer open, so it drops out of the comparison while its
  branch is still unmerged, which is when a new feature may start.
- Files every change edits a little, such as `CHANGELOG.md`, give an `overlap` line for nearly
  every pair. Real overlaps get lost among them, and features are held for nothing.

The orchestrator also compares a new feature's expected files by eye, because sj can only compare
changes that already exist.

## What Changes

- `sj status --worktrees` names two more overlaps: `overlap a b: requirement <capability>: <name>`
  and `overlap a b: changed <paths>`. Both also cover a change archived on an unmerged branch.
  A worktree that can't be compared is named.
- New `[overlap] shared` in `specjutsu.toml` lists files that parallel changes may both edit. A
  pair that meets only on them prints `shared a b: …` instead of `overlap`.
- New `--planned <glob>` checks files for a feature that has no change yet, and prints only that.
- The JSON gives each overlap a `kind`, and lists shared pairs and what wasn't compared.
- `sj-orchestrate` runs the planned check before it starts a feature.
- README, `site/manual.html`, `docs/skill-evals.md` and CHANGELOG describe it.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `loop`: more overlap kinds, shared files and the planned check.
- `config`: `[overlap] shared`.
- `skills`: how `sj-orchestrate` checks a feature before starting it.

## Impact

- `crates/sj-core/src/agent_loop/status.rs`, `crates/sj-core/src/config.rs`,
  `crates/sj-cli/src/main.rs`.
- `skills/sj-orchestrate/SKILL.md` and its copies. Its body has 33 bytes free, so it needs trims.
- With no `[overlap]` table, every `overlap` line printed today is still printed.
- An older `sj` refuses a `specjutsu.toml` that has `[overlap]`, as it does any unknown key, so
  this repository's own file gets it commented out.
- No new dependency.
