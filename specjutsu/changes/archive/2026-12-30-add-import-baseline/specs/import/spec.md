## ADDED Requirements

### Requirement: The import can write the trace baseline
`sj import speckit --write --baseline` SHALL, after converting, add to `<spec_root>/trace-baseline.txt` a `gap <ID>` line for each scenario of the finished features it imported that has no linked test, and an `orphan` line for each orphan `sj trace` lists. It SHALL keep every line already there, stale ones included, and write the file as `sj trace --write-baseline` does, sorted. It SHALL NOT add a gap of an unfinished feature or of a spec it did not import. Before the summary it SHALL print how many entries it added and how many the file holds, then the `Specjutsu-Exempt: config` trailer to commit them with. With nothing to add it SHALL print `baseline: nothing to add` and no trailer, and SHALL NOT create or change the file.

#### Scenario: IMP-045 The baseline covers finished features and orphans
- **WHEN** `sj import speckit --write --baseline` runs on a finished `specs/001-portal/` with two acceptance items and an unfinished `specs/002-history/` with one, in a cargo project with `openspec/specs/auth/spec.md` holding an untested `AUTH-001` and `tests/portal.rs` holding `portal_001_signs_in` and `portal_009_old`
- **THEN** `openspec/trace-baseline.txt` holds exactly `gap PORTAL-002` and `orphan PORTAL-009 tests/portal.rs portal_009_old`, in that order
- **AND** the output holds `baseline: 2 entries added, 2 in total → openspec/trace-baseline.txt`, then `commit with the trailer: Specjutsu-Exempt: config — adopt trace baseline`, both before `summary:`
- **AND** `sj trace` then lists the gaps `AUTH-001` and `HISTORY-001` only

#### Scenario: IMP-046 Lines already in the baseline are kept
- **WHEN** `openspec/trace-baseline.txt` holds `gap OLD-001`, which is stale, then `gap AUTH-001`, and `sj import speckit --write --baseline` runs on a finished `specs/001-portal/` with one untested scenario
- **THEN** the file holds `gap AUTH-001`, `gap OLD-001` and `gap PORTAL-001`, in that order, and the output holds `baseline: 1 entry added, 3 in total → openspec/trace-baseline.txt`

#### Scenario: IMP-049 With nothing to add the file is left alone
- **WHEN** `sj import speckit --write --baseline` runs on a finished `specs/001-portal/` whose one scenario `tests/portal.rs` covers with `portal_001_signs_in`, once where `openspec/trace-baseline.txt` holds `gap OLD-002` then `gap OLD-001`, and once where there is no baseline file
- **THEN** each prints `baseline: nothing to add` and no trailer line, the first leaves the file byte-identical and the second creates none

### Requirement: A baseline that can't be written stops the import first
`sj import speckit --baseline` without `--write` SHALL exit 2. With `--write --baseline` it SHALL exit 2 and write nothing when `trace-baseline.txt` can't be parsed, naming the file and the line, or when a test file or the `[shared]` specs can't be read.

#### Scenario: IMP-047 A refused baseline writes nothing
- **WHEN** `sj import speckit --baseline` runs without `--write`; `--write --baseline` runs where `openspec/trace-baseline.txt` holds the line `bogus`; where `specjutsu.toml` has a `[shared]` table naming a missing folder; and, on Unix, where a test file has no read permission
- **THEN** the first exits 2 saying `--write` is required, the second exits 2 naming `trace-baseline.txt` and `line 1`, the others exit 2 naming the folder and the test file, and `git status` shows no change after any of them

### Requirement: A baseline is not written over a re-import
Re-importing a feature gives its scenarios new IDs, so tests linked before would be accepted as orphans. `sj import speckit --write --baseline` SHALL exit 2 and write nothing, with or without `--force`, when an imported feature already has `<spec_root>/specs/<name>/spec.md` or `<spec_root>/changes/<name>/specs/<name>/spec.md`, naming that file. A `--force` import that overwrites only other files SHALL NOT be refused.

#### Scenario: IMP-050 A re-import is refused
- **WHEN** `--write --force --baseline` runs in three repositories, each holding one feature imported before with `--write`: a finished `specs/001-portal/`, an unfinished `specs/002-history/`, and a `specs/002-history/` imported while unfinished whose tasks have since all been checked
- **THEN** each exits 2 and changes no file, naming `openspec/specs/001-portal/spec.md` in the first and `openspec/changes/002-history/specs/002-history/spec.md` in the other two
- **AND** `--write --force --baseline` on a `specs/001-portal/` with one untested scenario whose only existing target is `openspec/principles.md` succeeds, and the baseline holds `gap PORTAL-001`

### Requirement: The JSON plan reports the baseline
With `--baseline`, `sj import speckit --json` SHALL hold `baseline`, with `added`, the number of entries added, and `entries`, the number the file then holds, 0 when there is none. Without `--baseline` it SHALL NOT hold `baseline`.

#### Scenario: IMP-048 JSON carries the baseline counts
- **WHEN** `sj import speckit --write --baseline --json` runs on a finished feature with one untested scenario and no baseline, and the same import runs with `--write --force --json` in another copy of the repository without `--baseline`
- **THEN** the first holds `"baseline": {"added": 1, "entries": 1}` and the second holds no `baseline` key
- **AND** `--write --baseline --json` on a finished feature whose scenario has a test, with no baseline file, holds `"baseline": {"added": 0, "entries": 0}`
