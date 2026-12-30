## Why

Running `sj` v0.11.0 against a real Spec Kit project and a real OpenSpec project for the two
adoption guides turned up places where a newcomer is told the wrong thing or nothing:

- The gate only warns about an untested scenario that was already on the base branch, unless a
  ticked task names it. A project that adopts `sj` with an open change on `main` whose tasks name
  no scenario IDs (every Spec Kit import, and an OpenSpec change opened before adoption) gets
  `gate: pass` for code with no test. Both guides carry an extra step to work around it.
- `sj import speckit --write` run a second time refuses because the first import's files exist, so
  a feature written later can't be imported. `--force` converts everything again and gives the
  scenarios new IDs, which unlinks their tests. `sj migrate --from speckit --write` refuses for the
  same reason once an import has been done.
- After an import nothing says what an open change still needs before the gate enforces it.
- The `unidentified` failure has no fix line, and the `unarchived` fix line names
  `sj spec archive` to a project whose own tool is OpenSpec.

## What Changes

- **BREAKING** `sj gate --base` fails with `uncovered <ID> (<change>)` when a change open in the
  spec root has at least one task and a scenario no task names, the list `sj spec check` already
  gives. It covers changes that were already open on the base branch. It is a warning in mode
  `advisory`, or with the new setting `[gate] uncovered = "warn"`. A repository with such a change
  on its default branch starts failing the gate until the tasks name the IDs or the setting is
  added. Three things follow from using `sj spec check`'s list:
  - a scenario copied unchanged into a `## MODIFIED Requirements` block must be named in a task
    too, or marked `[keep]`. OpenSpec requires those copies, so its users meet this;
  - `legacy-tasks.txt` (Spec Kit imports) quiets `sj spec validate` only, not this rule;
  - `trace-baseline.txt` does not excuse it, so `sj trace --write-baseline`, which `sj migrate`
    points to, does not make the gate pass on its own.
- `[gate]` in `specjutsu.toml` gains the key `uncovered` (`"fail"` by default, or `"warn"`).
- `sj import speckit` skips a feature that is already imported and prints
  `skipped <name> (already imported)`. It leaves an existing `principles.md` alone. It **no longer
  exits 2 with `already exist(s); pass --force to overwrite`**: that refusal is gone, and IMP-040
  asserts it.
- A skipped feature whose Spec Kit `spec.md` changed since the import is reported as
  `skipped <name> (already imported; its spec.md changed since)`.
- `sj import speckit --force` converts imported features again, as before, but a scenario whose
  GIVEN, WHEN and THEN lines are unchanged keeps the ID it had. It still overwrites the converted
  `tasks.md`, edits included; the help text and README now say so.
- `sj migrate --from speckit` after an import still refuses and changes nothing, but its error now
  names the imported features and says what to do: remove `.specify/` and the feature folders by
  hand. It **no longer prints `the Spec Kit import would overwrite …`** for that case, and it now
  refuses in the dry run too. Migrate does not remove them itself: it can't tell which Spec Kit
  files were added or edited since the import.
- `sj import speckit --write` ends with one `hint` line when it leaves an open change.
- The gate prints a fix line under an `unidentified` failure, naming `sj ids --write`.
- When `specjutsu.toml` sets `spec_root = "openspec"` and `openspec/config.yaml` exists, the
  `unarchived` fix line of `sj gate` and `sj verify` names `openspec archive <change>` first and
  `sj spec archive <change>` second. A project without that file, such as one that ran
  `sj migrate --from openspec`, keeps today's line.
- README, manual, both guides and the changelog say the above.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `gate`: the `uncovered` rule, the `unidentified` fix line, the `unarchived` fix line in an
  OpenSpec folder.
- `config`: `[gate] uncovered`.
- `import`: skipping imported features, kept IDs with `--force`, the closing hint.
- `migration`: migrating after an import.
- `loop`: verify's `unarchived` fix line in an OpenSpec folder.

## Impact

`crates/sj-core/src/gate.rs`, `config.rs`, `authoring/mod.rs`, `agent_loop/verify.rs`,
`import/speckit.rs`, `migrate/mod.rs`, `crates/sj-cli/src/main.rs`, their tests, `README.md`,
`site/manual.html`, `site/guides/spec-kit.html`, `site/guides/openspec.html` and `CHANGELOG.md`
(an entry under Unreleased only), and the help text of `--force`. No dependency changes. The JSON
output of `sj import speckit` keeps its shape: skipped features are left out of it, and it has no
`skipped` or `hint` entry. `sj migrate` does not print the import's closing hint; its own `next:`
lines stay as they are.
