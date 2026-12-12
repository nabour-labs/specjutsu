## ADDED Requirements

### Requirement: Exemption failures say how to exempt
The `unspecified change` failure SHALL carry a fix hint that says to add or change a scenario
for the files, or to exempt the change with the commit trailer `Specjutsu-Exempt: <kind> — <why>`
or an `Exempt:` line in the change's `proposal.md`, and SHALL list the valid kinds. The failure
line itself SHALL stay `unspecified change: <files>`. An unknown exemption kind SHALL be
reported with the valid kinds, and `sj gate --help` SHALL list them.

#### Scenario: GATE-090 An unspecified change shows how to exempt it
- **WHEN** the change edits `src/auth.rs`, adds or modifies no scenario and declares no exemption, and `sj gate --base main` runs
- **THEN** the output has the line `fail    unspecified change: src/auth.rs` followed by a `fix:` line containing `Specjutsu-Exempt: <kind> — <why>` and `kinds: refactor, docs, config, chore, spike`

#### Scenario: GATE-091 An unknown exemption kind lists the valid kinds
- **WHEN** a commit carries the trailer `Specjutsu-Exempt: hotfix — urgent`
- **THEN** the gate fails with reason ``unknown exemption `hotfix` (kinds: refactor, docs, config, chore, spike)``

#### Scenario: GATE-092 The gate's help lists the exemption kinds
- **WHEN** `sj gate --help` runs
- **THEN** the output lists `refactor`, `docs`, `config`, `chore` and `spike` and shows `Specjutsu-Exempt: <kind> — <reason>`
