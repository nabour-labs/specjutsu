# migration Specification

## Purpose
Move a project off OpenSpec, Spec Kit and Superpowers onto specjutsu in one previewable command, keeping all spec content and every project-owned setting.

## Requirements

### Requirement: Migration previews by default and needs a clean tree to write
`sj migrate --from <tool>…` SHALL print every file it would create, change or remove, and SHALL write nothing. With `--write` it SHALL refuse, exiting 2, when the working tree has uncommitted changes. When it finishes it SHALL print `git diff --stat`-style counts and the rollback command `sj migrate --undo`.

#### Scenario: MIG-001 [keep] Preview changes nothing
- **WHEN** `sj migrate --from openspec --from superpowers` runs without `--write`
- **THEN** it lists the planned changes, and `git status --porcelain` is empty afterwards

#### Scenario: MIG-002 [keep] A dirty tree blocks the write
- **WHEN** `sj migrate --from openspec --write` runs with an unstaged edit to `README.md`
- **THEN** nothing changes and it exits 2 asking to commit or stash first

### Requirement: Migrating from OpenSpec keeps all specs and history
With `--from openspec`, the migration SHALL keep `openspec/` (specs, open changes and archive) as the spec root and assign IDs with `sj ids --write`. It SHALL move `openspec/config.yaml`'s `context`, `rules` and `operations` guidance to `<spec_root>/principles.md`, and remove OpenSpec's generated agent files (skills and commands whose metadata names OpenSpec as generator). Other files under `.claude/` SHALL be kept.

#### Scenario: MIG-003 OpenSpec agent files are removed, spec content kept
- **WHEN** a project has `openspec/specs/` with 3,242 scenarios, `.claude/skills/openspec-*/` (6 skills), `.claude/commands/opsx/` and a project skill `.claude/skills/deploy/`
- **THEN** after `--write`, every scenario has an ID and its text is otherwise unchanged, the 6 skills and `opsx` commands are gone, and `.claude/skills/deploy/` is unchanged

### Requirement: Migrating from Spec Kit imports, then removes Spec Kit files
With `--from speckit`, the migration SHALL run the Spec Kit import, and only after it succeeds remove `.specify/`, each `NNN-*/` feature folder it imported from `specs/` or from the folder `--specs` names, and Spec Kit's agent command files. A failed import SHALL remove nothing. When a feature is already imported, as `sj import speckit` decides it, the migration SHALL exit 2 and change nothing, with or without `--write`, with the error `already imported: <names>; sj migrate converts and removes Spec Kit in one step, so after sj import speckit remove .specify/ and the feature folders yourself`, the names separated by `, `.

#### Scenario: MIG-004 Spec Kit files go only after a good import
- **WHEN** `sj migrate --from speckit --write` runs in `chrome-agent`
- **THEN** `openspec/specs/001-chrome-ai-agent/spec.md` and its archived change exist, `.specify/` and `specs/001-chrome-ai-agent/` are removed, and `sj spec validate` reports no errors other than listed import gaps

#### Scenario: MIG-005 A failed import removes nothing
- **WHEN** the import fails because a target path exists
- **THEN** `.specify/` and `specs/` are unchanged and the command exits 2

#### Scenario: MIG-029 Migrating after an import says what to do
- **WHEN** `sj import speckit --write` has converted `specs/001-token-expiry/` and `specs/002-refresh/` into `specjutsu/`, the result is committed, and `sj migrate --from speckit --write` and `sj migrate --from speckit` each run
- **THEN** each exits 2 with `already imported: 001-token-expiry, 002-refresh; sj migrate converts and removes Spec Kit in one step, so after sj import speckit remove .specify/ and the feature folders yourself`, no line of the output contains `would overwrite`, and `git status` shows no change

### Requirement: Migrating from Superpowers keeps project settings
With `--from superpowers`, the migration SHALL remove from `.claude/settings.json` the `superpowers@…` entry in `enabledPlugins`, the Superpowers marketplace in `extraKnownMarketplaces`, and permission rules naming `superpowers:` skills or `docs/superpowers/`. Every other key, hook and permission SHALL be kept in order. Files under `docs/superpowers/` SHALL be kept and listed for the user to review.

#### Scenario: MIG-006 Project hooks survive Superpowers removal
- **WHEN** `.claude/settings.json` enables Superpowers, denies three `Skill(superpowers:…)` rules and `Edit(/docs/superpowers/**)`, and runs `require-worktree.mjs` and `clean-merged-branches.mjs` hooks
- **THEN** after `--write` the plugin, marketplace and four deny rules are gone, both hooks are unchanged, and the specjutsu hooks are added

### Requirement: Every migration ends installed and checked
After the tool-specific steps, the migration SHALL write `specjutsu.toml` with `sj adopt` when it is missing, install the Claude adapter, and run `sj doctor` and `sj spec validate`, printing their results. It SHALL exit 0 when both are clean and 1 otherwise, keeping the changes for the user to fix or revert.

#### Scenario: MIG-007 A migrated project is ready to work
- **WHEN** `sj migrate --from openspec --from superpowers --write` completes in `FridgeSense`
- **THEN** `specjutsu.toml` lists the `backend` pytest suite and the `pwa` vitest suite, the adapter is installed, `sj doctor` and `sj spec validate` print no problems, and `sj gate --base main` on the migration commit passes

### Requirement: Migrating from OpenSpec removes its Antigravity workflows
With `--from openspec`, the migration SHALL also remove each Antigravity workflow OpenSpec generated: `<agent>/workflows/opsx-<name>.md` whose frontmatter holds only a `description` and whose body runs the `openspec` CLI. Every other workflow, including an `opsx-*` file that never runs `openspec`, SHALL be kept.

#### Scenario: MIG-008 OpenSpec's Antigravity workflows are removed
- **WHEN** a project has `.agents/workflows/opsx-propose.md` and `.agents/workflows/opsx-apply.md`, each with only a `description` in its frontmatter and a body that runs `openspec status`, a project workflow `.agents/workflows/deploy.md`, and `.agents/workflows/opsx-notes.md` with only a `description` and a body that never runs the `openspec` CLI, and `sj migrate --from openspec --write` runs
- **THEN** the preview lists `remove .agents/workflows/opsx-propose.md (OpenSpec workflow)` and the same for `opsx-apply.md`, both files are gone afterwards, and `deploy.md` and `opsx-notes.md` are unchanged and not listed

### Requirement: Migration installs adapters for the agents a project already uses
Besides the Claude adapter, the migration SHALL install every adapter `sj init --agents auto` would install for the agent files the project has, and the preview SHALL list each of their files.

#### Scenario: MIG-010 Detected agents get their adapters
- **WHEN** a project has `AGENTS.md` and `.cursor/` but no `.claude/`, and `sj migrate --from openspec --write` runs
- **THEN** the preview lists `change AGENTS.md (adapter)` and the Cursor hook file with `(adapter)`, and afterwards `AGENTS.md` holds the specjutsu block, the Cursor pre-edit hook is installed, and the Claude adapter is installed

### Requirement: A migration commit passes the gate
`sj migrate --write` SHALL add `.specjutsu/ledger/` to `.gitignore` as `sj adopt` does, its
preview SHALL list `change .gitignore (ignore the ledger)`, or `create .gitignore (ignore the
ledger)` when there is none, whenever it will, and the commit of its changes SHALL pass
`sj gate` without an exemption.

#### Scenario: MIG-011 The migration commit passes the gate
- **WHEN** an OpenSpec project with a root `pnpm-lock.yaml`, a vitest package, `.claude/settings.json` and a `.gitignore` without the ledger runs `sj migrate --from openspec --write`, and the result is committed
- **THEN** the preview listed `change .gitignore (ignore the ledger)`, `.gitignore` holds `.specjutsu/ledger/`, the vitest suite has `setup = "pnpm install --frozen-lockfile"`, and `sj gate --base <the commit before>` exits 0

### Requirement: Migrating from OpenSpec pins short prefixes before assigning IDs
With `--from openspec`, the migration SHALL map each capability that has no IDs and no mapping to the prefix `sj ids prefixes` suggests. It SHALL write that mapping into the `[ids.prefixes]` table of `specjutsu.toml` before assigning IDs.

#### Scenario: MIG-012 OpenSpec capabilities get short prefixes
- **WHEN** an OpenSpec project has capability `distribution` whose scenarios have no IDs, and `sj migrate --from openspec --write` runs
- **THEN** `specjutsu.toml` maps `distribution = "DIST"`, and the first scenario in `distribution` is headed `#### Scenario: DIST-001 …`

### Requirement: The preview can show each file's diff, and says hooks are merged
With `--diff`, the preview SHALL print a unified diff (`--- a/<path>`, `+++ b/<path>`, `@@` hunks) for every file it would create or change. A file it would create is diffed against nothing. The preview line for `.claude/settings.json` SHALL state how many existing hook entries it keeps.

#### Scenario: MIG-013 --diff shows the settings.json change and writes nothing
- **WHEN** `.claude/settings.json` holds a Superpowers `enabledPlugins` entry and one project PreToolUse hook running `npm run lint`, and `sj migrate --from superpowers --diff` runs
- **THEN** the output holds a diff for `.claude/settings.json` in which every `-` line is part of the Superpowers entry or only JSON punctuation (brackets, braces and commas), every `+` line is part of a specjutsu hook entry or only JSON punctuation, no `-` or `+` line contains `npm run lint`, and `git status --porcelain` is empty afterwards

#### Scenario: MIG-014 The preview says existing hooks are kept
- **WHEN** `.claude/settings.json` holds one project PreToolUse hook, and `sj migrate --from superpowers` runs
- **THEN** the line for `.claude/settings.json` ends with `(merged: 1 existing hook kept)`

### Requirement: sj migrate --undo puts back only what migrate touched
`sj migrate --write` SHALL record the commit it started from and every file it created, changed or removed, with each file's content hash after the write and its content before the write, in `sj-migrate-undo.json` inside the git directory (`git rev-parse --git-dir`), so it is never committed. `sj migrate --undo` SHALL:
- restore every changed or removed file to its content before the write, including files git ignores;
- delete every file migrate created;
- delete the manifest;
- touch no other file.

It SHALL refuse, exiting 2 and changing nothing, when any recorded file differs from its recorded hash, naming each such file. With no manifest it SHALL exit 2 and say there is nothing to undo.

#### Scenario: MIG-017 A write ends with the undo rollback line
- **WHEN** `sj migrate --from openspec --write` finishes
- **THEN** its last line is `rollback: sj migrate --undo`, and no line mentions `git clean`

#### Scenario: MIG-015 Undo restores migrate's files and keeps new ones
- **WHEN** `sj migrate --from openspec --write` ran, the user then created the untracked file `notes.txt`, and `sj migrate --undo` runs
- **THEN** every file migrate changed or removed has its pre-migration content, the files it created are gone, `notes.txt` still exists, and the undo manifest is gone

#### Scenario: MIG-016 Undo refuses when a migrated file was edited since
- **WHEN** `sj migrate --from superpowers --write` ran, `.claude/settings.json` was then edited by hand, and `sj migrate --undo` runs
- **THEN** it exits 2 naming `.claude/settings.json`, and no file changes

#### Scenario: MIG-018 Undo restores a gitignored file migrate changed
- **WHEN** `.claude/settings.json` is gitignored and holds one project hook, `sj migrate --from superpowers --write` runs, and then `sj migrate --undo` runs
- **THEN** `.claude/settings.json` has exactly its pre-migration content

### Requirement: Migration lists the files that still name a replaced tool
After the lines for its steps, `sj migrate` SHALL print `review <file>:<line> (<n> lines name <tools>)`
for each project file that still names a tool given with `--from`, where `<line>` is the first
matching line, `<n>` counts the matching lines and `<tools>` lists the tools found in that file, joined
by `or`. It SHALL print them in the preview and after `--write`, sorted by path. It SHALL match the
tool's commands, generated skill names, package and removed folders, not a path under the spec root or
the tool's bare name in prose. It SHALL leave out files git ignores, the spec root's `specs/` and
`changes/` folders, symbolic links, files that aren't UTF-8, and files already listed as `(kept)`. It SHALL NOT edit a listed file or change
the exit code because of one.

#### Scenario: MIG-019 Files that still name the replaced tools are listed
- **WHEN** `AGENTS.md` names `/opsx:propose` on line 12 and `superpowers:test-driven-development` on line 20, `.github/workflows/ci.yml` runs `npm install -g @fission-ai/openspec@1.14.0` on line 8, and `sj migrate --from openspec --from superpowers --write` runs
- **THEN** it prints `review .github/workflows/ci.yml:8 (1 line names OpenSpec)` and `review AGENTS.md:12 (2 lines name OpenSpec or Superpowers)`, exits 0, leaves `ci.yml` unchanged and changes `AGENTS.md` only by adding the specjutsu block

#### Scenario: MIG-020 Guidance files in the spec root are checked
- **WHEN** `openspec/config.yaml` has the rule `Follow superpowers:test-driven-development for every task`, `openspec/AGENTS.md` says `Run openspec validate --strict` on line 3, and `sj migrate --from openspec --from superpowers --write` runs
- **THEN** one `review` line names `openspec/principles.md` and Superpowers, and another is `review openspec/AGENTS.md:3 (1 line names OpenSpec)`

#### Scenario: MIG-021 Spec paths, specs and archived changes are not leftovers
- **WHEN** `astro.config.ts` reads `../../openspec/specs`, an archived change's `tasks.md` and `openspec/specs/math/spec.md` name `/opsx:apply`, and `sj migrate --from openspec --write` runs
- **THEN** no `review` line names any of the three files

#### Scenario: MIG-024 The preview lists the same files as the write
- **WHEN** `AGENTS.md` names `/opsx:propose` on line 12, `openspec/config.yaml` has the rule `Follow superpowers:test-driven-development for every task`, `.claude/skills/openspec-propose/SKILL.md` is a skill OpenSpec generated, and `sj migrate --from openspec --from superpowers` runs without `--write`
- **THEN** its `review` lines are `openspec/principles.md` and `AGENTS.md:12`, the same lines a later `--write` prints, none names the generated skill, and `git status --porcelain` is empty

#### Scenario: MIG-025 Only the tools being replaced are looked for
- **WHEN** `CONTRIBUTING.md` names `/speckit.plan` on line 4 and `superpowers:brainstorming` on line 6, and `sj migrate --from speckit --write` runs
- **THEN** it prints `review CONTRIBUTING.md:4 (1 line names Spec Kit)`

### Requirement: Migration points to the trace baseline
When the migrated project has scenarios without a test that `trace-baseline.txt` doesn't list,
`sj migrate --write` SHALL print their count and `sj trace --write-baseline` on the line before the
rollback line, and SHALL NOT change the exit code because of them. Otherwise it SHALL NOT mention the
baseline.

#### Scenario: MIG-022 A project with untested scenarios is told about the baseline
- **WHEN** a project has 40 scenarios, no test names their IDs, and `sj migrate --from openspec --write` runs
- **THEN** its last two lines are `next: 40 scenarios have no test; commit the migration, then run sj trace --write-baseline` and `rollback: sj migrate --undo`, and it exits 0

#### Scenario: MIG-023 A project with no new gaps gets no baseline line
- **WHEN** every scenario either has a test that names its ID or is listed in `openspec/trace-baseline.txt`, and `sj migrate --from openspec --write` runs
- **THEN** no line names `--write-baseline`, and the last line is `rollback: sj migrate --undo`

### Requirement: Migration prints adopt's notes when it creates the config
When `specjutsu.toml` is missing, `sj migrate` SHALL print on stderr every note `sj adopt` prints for
the same project, in the same form and order and once each, in the preview, with `--diff` and with
`--write`. When `specjutsu.toml` exists it SHALL print none of them. The notes SHALL NOT change stdout
or the exit code.

#### Scenario: MIG-026 A migration that creates the config prints adopt's notes
- **WHEN** a project has no `specjutsu.toml`, `apps/api/vitest.config.ts` takes its `test.include` from a variable, `apps/api/vitest.deployed.config.ts` exists, `apps/web` has no runner, and `sj migrate --from openspec` runs without a flag, with `--diff` and with `--write`
- **THEN** each run's stderr has the same `note    …` lines as `sj adopt --dry-run`, once each, among them `note    vitest: could not use include from apps/api/vitest.config.ts; check the tests of apps/api:vitest`, `note    vitest: apps/api/vitest.deployed.config.ts is not a suite; add one by hand if its tests prove scenarios` and `note    no runner detected: apps/web`, and no `note` line is on stdout

#### Scenario: MIG-027 A project with a config gets no adopt notes
- **WHEN** the same project already has a committed `specjutsu.toml`, and `sj migrate --from openspec` runs without a flag, with `--diff` and with `--write`
- **THEN** no run prints a `note` line on stdout or stderr

### Requirement: A migration says when it couldn't count the scenarios with no test
When `sj migrate --write` has written the migration but can't scan the project's tests, it SHALL print
the reason as a warning on stderr in place of the `next:` line that counts scenarios with no test, and
SHALL keep the exit code it would have had.

#### Scenario: MIG-028 An unreadable test file is named after a migration
- **WHEN** an OpenSpec project with one scenario has a test file `tests/a.rs` that can't be read, as in TRACE-043, git sees no uncommitted change, `sj doctor` would find no problem in the migrated project, and `sj migrate --from openspec --write` runs
- **THEN** it migrates the project and exits 0, stderr has a warning that says `cannot read tests/a.rs`, stdout has no `next:` line, and its last line is the `rollback:` line
