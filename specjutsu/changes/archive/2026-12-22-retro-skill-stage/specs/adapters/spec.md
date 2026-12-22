## MODIFIED Requirements

### Requirement: Claude Code skills carry their stage's model
The Claude Code copy of a skill SHALL have `model:` and `effort:` frontmatter lines, after
`description`, for each one its stage has, a stage left out of `[models]` having its balanced
model and effort, except that `model = "inherit"` SHALL write no `model:` line while an effort
set beside it is still written: explore for `sj-explore`, `sj-propose` and
`sj-clarify`; review for `sj-review` and, as ADAPT-126 says, `sj-retro`; finish for `sj-verify`
and `sj-finish`. The copy under `.agents/skills/` SHALL have neither. `sj update` SHALL rewrite
unedited skills and agents when `[models]` changes, and an invalid `specjutsu.toml` SHALL stop it
before anything is written.

#### Scenario: ADAPT-083 [keep] The explore model goes on the planning skills
- **WHEN** `specjutsu.toml` has `[models]` with `explore = { model = "opus", effort = "high" }`, and `sj init --agents claude,codex` runs
- **THEN** `.claude/skills/sj-explore/SKILL.md`, `.claude/skills/sj-propose/SKILL.md` and `.claude/skills/sj-clarify/SKILL.md` have the lines `model: opus` and `effort: high`, `.claude/skills/sj-apply/SKILL.md` has neither, and `.agents/skills/sj-explore/SKILL.md` has neither

#### Scenario: ADAPT-084 [keep] sj update follows a model change
- **WHEN** after ADAPT-083 the `explore` model is changed to `sonnet` and `sj update` runs twice
- **THEN** the first run prints `updated .claude/skills/sj-explore/SKILL.md` and the file has `model: sonnet`, and the second prints `adapters up to date`

#### Scenario: ADAPT-085 [keep] An invalid config stops sj update
- **WHEN** the Claude adapter is installed and `specjutsu.toml` gets `[review]` with `per_task = false` and `final = false`, and `sj update` runs
- **THEN** it exits non-zero, prints `[review] per_task and final cannot both be false`, and no file under `.claude/` changes

#### Scenario: ADAPT-128 [keep] A stage left out puts its balanced model on its skills
- **WHEN** `specjutsu.toml` has no `[models]` table and `sj init --agents claude` runs
- **THEN** `.claude/skills/sj-explore/SKILL.md` has the frontmatter lines `model: claude-opus-5-6` and `effort: high`, and `.claude/skills/sj-verify/SKILL.md` has `model: claude-sonnet-5-6` and `effort: low`

#### Scenario: ADAPT-129 [keep] A stage set to inherit writes no skill model line
- **WHEN** `specjutsu.toml` has `[models]` with `explore = { model = "inherit", effort = "high" }` and `review = { model = "inherit" }`, and `sj init --agents claude` runs
- **THEN** `.claude/skills/sj-explore/SKILL.md` has the frontmatter line `effort: high` and no `model:` line, and `.claude/skills/sj-review/SKILL.md` has no `model:` or `effort:` line
