## ADDED Requirements

### Requirement: Imported tasks are marked as legacy
For each unfinished feature, `sj import speckit` and `sj migrate --from speckit` SHALL write `legacy-tasks.txt` into the feature's change folder, holding, one per line and in file order, the text after the checkbox of every `tasks.md` task that names no scenario ID and holds no `(no-scenario:` marker. `tasks.md` SHALL still be copied unchanged. No list SHALL be generated for a finished feature or one without such a task. An unfinished feature folder that already holds a root file named `legacy-tasks.txt`, ignoring ASCII case, SHALL exit 2, naming it, with or without `--write` or `--force`, and nothing SHALL be written or removed.

#### Scenario: IMP-038 Imported tasks don't fail validate
- **WHEN** `sj import speckit --write` runs on an unfinished `specs/002-history/` whose `tasks.md`, with CRLF line endings and a BOM, starts with `- [x] T001 Set up` and also holds `- [ ] T002 [US1] Ship it`, `- [ ] T003 Cover HISTORY-001` and `- [ ] T004 Notes (no-scenario: docs)`, and on a finished `specs/001-chrome-ai-agent/`
- **THEN** `openspec/changes/002-history/legacy-tasks.txt` holds the lines `T001 Set up` and `T002 [US1] Ship it` only, and `tasks.md` there is byte-identical to its source
- **AND** `sj spec validate` prints no `task names no scenario`
- **AND** no other folder under `openspec/changes/`, archived ones included, holds a `legacy-tasks.txt`
- **AND** an unfinished feature whose only open task names a scenario gets no `legacy-tasks.txt`
- **AND** `sj migrate --from speckit --write` on the same two features writes the same `legacy-tasks.txt`

#### Scenario: IMP-039 A source file in the way of the task list stops the import
- **WHEN** `sj import speckit`, with no flag and with `--write --force`, runs on an unfinished `specs/002-history/` that holds `Legacy-Tasks.txt`
- **THEN** each exits 2 naming `specs/002-history/Legacy-Tasks.txt`, and `git status` shows no change
- **AND** `sj migrate --from speckit --write` on the same folder also exits 2 naming it, and `git status` shows no change
- **AND** a finished feature holding `legacy-tasks.txt` is imported, with that file byte-identical in its archived change folder
