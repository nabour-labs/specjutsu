## ADDED Requirements

### Requirement: The source spec is kept whole
The import SHALL copy each feature's `spec.md`, byte for byte, to `speckit-spec.md.orig` in the feature's change folder: `<spec_root>/changes/archive/<created-date>-<name>/` for a finished feature, `<spec_root>/changes/<name>/` for an unfinished one. A feature folder that already holds a root file named `speckit-spec.md.orig`, ignoring ASCII case, SHALL exit 2, naming it, and nothing SHALL be written or removed.

#### Scenario: IMP-023 Text the conversion drops survives in a copy of spec.md
- **WHEN** `sj migrate --from speckit --write` runs on a finished and an unfinished feature whose `spec.md` each hold text before the first `###` of `## User Scenarios & Testing` and of `## Requirements`, a `---` line, an acceptance item wrapped onto a second line with words before its **Given**, a numbered item with no clauses, and a note after the acceptance items, one of the two with a BOM and CRLF line endings
- **THEN** each feature's change folder holds `speckit-spec.md.orig` byte-identical to the `spec.md` it was imported from, and the source folders are removed
- **AND** `sj spec check` on the unfinished one lists a `[NEEDS CLARIFICATION: …]` marker of its acceptance item once, for `specs/<name>/spec.md`

#### Scenario: IMP-025 A source file that would overwrite the copy stops the import
- **WHEN** `sj migrate --from speckit --write` runs on `specs/001-portal/` holding `spec.md` and `SPECKIT-SPEC.md.orig`
- **THEN** it exits 2 naming `specs/001-portal/SPECKIT-SPEC.md.orig`, and `git status` shows no change

## MODIFIED Requirements

### Requirement: Functional requirements are kept and their gaps listed
Each `**FR-NNN**: <text>` line outside a code fence SHALL become `### Requirement: FR-NNN <first clause>` with the full text as its description. An FR with no scenario SHALL be listed as `gap FR-NNN (no scenario)` in the import output and marked `[NEEDS CLARIFICATION: add a scenario for FR-NNN]` in the spec.

#### Scenario: IMP-005 An FR without a scenario is flagged
- **WHEN** the feature has `**FR-007**: System MUST store keys encrypted at rest` and no acceptance scenario covers it
- **THEN** the output lists `gap FR-007 (no scenario)`, and `sj spec check` on the result reports the clarification marker

#### Scenario: IMP-024 A fenced FR line is not a requirement
- **WHEN** `### Functional Requirements` holds `- **FR-001**: System MUST sign in.` and, inside a code fence, `- **FR-999**: An example.`
- **THEN** the spec has a requirement for `FR-001` and none for `FR-999`, and the output lists no `gap FR-999`
