## MODIFIED Requirements

### Requirement: Import is a dry run unless asked to write
`sj import speckit` SHALL print, per feature, the counts of requirements, scenarios and gaps, and SHALL write nothing. With `--write` it SHALL perform the conversion. It SHALL exit 2 if a target path already exists, unless `--force`. With or without `--write`, its output SHALL end with a summary of the features, requirements and scenarios, the unrecognised `FR-`/`AC-` lines and the IDs defined more than once.

#### Scenario: IMP-001 Dry run writes nothing
- **WHEN** `sj import speckit` runs in a repository with `specs/001-chrome-ai-agent/` (6 requirements, 5 scenarios) and `specs/002-history/` (2 requirements, 1 scenario)
- **THEN** it prints the counts for `chrome-ai-agent`, and `git status` shows no change
- **AND** the output ends with `summary: 2 features, 8 requirements, 6 scenarios`, `unrecognised FR/AC lines: 0` and `IDs defined more than once: 0`

## ADDED Requirements

### Requirement: The per-file list is behind a flag
`sj import speckit` SHALL print where each feature's source files go only when `--files` is given. The `principles` line SHALL be printed either way, and `--files` SHALL NOT change the `--json` output.

#### Scenario: IMP-018 The per-file list is printed only with --files
- **WHEN** `sj import speckit` runs on `specs/001-chrome-ai-agent/`, once without and once with `--files`
- **THEN** only the run with `--files` prints `specs/001-chrome-ai-agent/plan.md → openspec/changes/archive/2026-09-27-chrome-ai-agent/design.md` and `→ openspec/specs/chrome-ai-agent/spec.md`
- **AND** both runs print the feature's counts, its `gap` lines, the `principles` line and the summary
- **AND** `sj import speckit --write` without `--files` prints no feature's file line and ends with the same summary
- **AND** `--json` prints the same with and without `--files`

### Requirement: Unused FR and AC lines are listed
A definition line is a line of a feature's `spec.md`, outside code fences, that starts, after any indentation, heading marks, list marker (`-`, `*`, `+` or `1.`), checkbox, table pipe or bold marks, with an ID `FR-<digits>` or `AC-<digits>` (with any lowercase suffix) that is bold, in a heading, in a table row's first cell, or followed, after an optional parenthesised note, by `:` or a spaced dash. The summary SHALL count every definition line that the import turned into neither a requirement nor a scenario, except a table row whose ID another definition line outside a table names, and SHALL list their line numbers by file, consecutive numbers joined as `<first>-<last>`.

#### Scenario: IMP-019 Unrecognised FR and AC lines are listed by file and line
- **WHEN** `specs/001-portal/spec.md` holds `### FR-001 Own leads only` on line 5, `**AC-001**: …` on line 9 and the indented `  - AC-002: …` on line 10
- **THEN** the summary says `unrecognised FR/AC lines: 3`, followed by `  specs/001-portal/spec.md:5,9-10`

#### Scenario: IMP-020 Used lines and mentions are not listed
- **WHEN** a spec holds an imported `- **FR-001**: …` under `### Functional Requirements`, an imported acceptance item naming `(FR-001)`, the lines `- FR-001 and FR-002 are out of scope` and `FR-003 applies here`, and `- **FR-009:** …` inside a code fence
- **THEN** the summary says `unrecognised FR/AC lines: 0`
- **AND** a table row `| FR-001 | US1 |` added to that spec is not listed, a table row `| FR-004 | US1 |` whose ID nothing else defines is, and `IDs defined more than once: 0` stays

### Requirement: IDs defined twice in a feature are listed
The summary SHALL count each ID that two or more definition lines of one feature's `spec.md` name, whether or not the import used them, and SHALL list it with its file and line numbers, joined the same way. A table row SHALL NOT count, and the same ID in two features SHALL NOT count.

#### Scenario: IMP-021 An ID defined twice in a feature is listed
- **WHEN** `specs/001-portal/spec.md` defines `FR-001` in `### FR-001 …` headings on lines 5 and 7, and `specs/002-other/spec.md` defines `FR-001` once
- **THEN** the summary says `IDs defined more than once: 1`, followed by `  FR-001 specs/001-portal/spec.md:5,7`

### Requirement: The JSON plan carries the findings
`sj import speckit --json` SHALL give each feature `unrecognised`, the line numbers the summary lists for it, and `duplicates`, each with `id` and `lines`.

#### Scenario: IMP-022 JSON lists unrecognised lines and duplicate IDs
- **WHEN** `sj import speckit --json` runs on a feature whose `spec.md` has the headings `### FR-001 …` on lines 5 and 7
- **THEN** that feature has `"unrecognised": [5, 7]` and `"duplicates": [{"id": "FR-001", "lines": [5, 7]}]`
