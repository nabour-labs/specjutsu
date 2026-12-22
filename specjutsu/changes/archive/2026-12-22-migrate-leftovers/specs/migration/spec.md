## ADDED Requirements

### Requirement: Migration lists the files that still name a replaced tool
After the lines for its steps, `sj migrate` SHALL print `review <file>:<line> (<n> lines name <tools>)`
for each project file that still names a tool given with `--from`, where `<line>` is the first
matching line, `<n>` counts the matching lines and `<tools>` lists the tools found in that file, joined
by `or`. It SHALL print them in the preview and after `--write`, sorted by path. It SHALL match the
tool's commands, generated skill names, package and removed folders, not a path under the spec root or
the tool's bare name in prose. It SHALL leave out files git ignores, the spec root's `specs/` and
`changes/` folders, and files already listed as `(kept)`. It SHALL NOT edit a listed file or change
the exit code because of one.

#### Scenario: MIG-019 Files that still name the replaced tools are listed
- **WHEN** `AGENTS.md` names `/opsx:propose` on line 12 and `superpowers:test-driven-development` on line 20, `.github/workflows/ci.yml` runs `npm install -g @fission-ai/openspec@1.14.0` on line 8, and `sj migrate --from openspec --from superpowers --write` runs
- **THEN** it prints `review .github/workflows/ci.yml:8 (1 line names OpenSpec)` and `review AGENTS.md:12 (2 lines name OpenSpec or Superpowers)`, exits 0, leaves `ci.yml` unchanged and changes `AGENTS.md` only by adding the specjutsu block

#### Scenario: MIG-020 Guidance files in the spec root are checked
- **WHEN** `openspec/config.yaml` has the rule `Follow superpowers:test-driven-development for every task`, `openspec/AGENTS.md` says `Run openspec validate --strict` on line 3, and `sj migrate --from openspec --from superpowers --write` runs
- **THEN** one `review` line names `openspec/principles.md` and Superpowers, and another is `review openspec/AGENTS.md:3 (1 line names OpenSpec)`

#### Scenario: MIG-021 [keep] Spec paths, specs and archived changes are not leftovers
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

#### Scenario: MIG-023 [keep] A project with no new gaps gets no baseline line
- **WHEN** every scenario either has a test that names its ID or is listed in `openspec/trace-baseline.txt`, and `sj migrate --from openspec --write` runs
- **THEN** no line names `--write-baseline`, and the last line is `rollback: sj migrate --undo`
