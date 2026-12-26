## Context

`speckit::plan` joins `<root>/specs` itself, and `migrate::plan` calls it, then removes
`.specify/` and every imported feature folder. `migrate::diff` plans again on a copy of the
project's non-ignored files.

## Goals / Non-Goals

**Goals:** read features from a folder the user names, in both commands.

**Non-Goals:** searching for feature folders, more than one folder, a config key, and changes to
how a feature is converted (`speckit-list-format` covers that separately).

## Decisions

- **`--specs <dir>` on both commands.** The user chose it over `--from <dir>` on import only, and
  `--from speckit=<dir>`: `migrate --from` already names the source tool.
- **Relative to `--root`, or absolute**, as `sj ids` paths are. Rejected: relative to the current
  folder, which would differ from where the default `specs/` is found.
- **A missing or featureless chosen folder exits 2.** Rejected: `0 features`, which hides a typo,
  and under `migrate` would remove `.specify/` while leaving the specs behind. Without `--specs`
  the output stays as it is.
- **Inside `--root` for `migrate` only.** The import only reads, so it may read anywhere. The
  migration removes folders, and `--undo` covers the project alone. Both paths are canonicalized
  for the check, and the folder is kept relative to `--root` after it, so plan lines, the undo
  manifest and the `--diff` copy get the same paths. Rejected: comparing the text of the paths,
  which `..` and symlinks get past.
- **Feature folders under `.specify/` aren't removed twice**: `.specify/` goes whole.
- **`--diff` copies the chosen folder even when ignored**, so planning on the copy finds it.
  Rejected: letting the copy report that the folder holds no features.
- **Existing `plan` functions keep their signatures**; the folder comes in through new variants,
  so callers and the other open change don't move.

## Risks / Trade-offs

- `skills/specjutsu/SKILL.md` offers `sj migrate --from ...` without `--specs`. It stays: a wrong
  folder now shows in the preview the skill asks for.
- `CHANGELOG.md` entries of released versions, `docs/migration-readiness.md` and the kickoff design
  document name `specs/NNN-*` or `.specify/specs/`. They stay, as history.
- The symlink case of IMP-015 is tested on Unix only, since Windows needs a privilege to create
  one. Tests assert the refusal's message: base already exits 2 for an unknown `--specs`.

## Principles

- **P2 (Windows file behaviour has a scenario):** no scenario names one. The change adds no file
  operation: the existing removal code gets other folders, and a file another process holds open
  fails it as it does under `specs/` today. A Windows scenario would test that code, not this
  change.
