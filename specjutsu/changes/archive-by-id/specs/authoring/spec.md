## ADDED Requirements

### Requirement: sj spec archive accepts a reworded scenario
A MODIFIED requirement SHALL be free to change the name of a scenario that keeps its ID. A
scenario without an ID in `specs/` SHALL still be identified by its name.

#### Scenario: SPEC-078 A renamed scenario with the same ID is archived
- **WHEN** `specs/auth/spec.md` has `#### Scenario: AUTH-002 Wrong password` under `Login`, and a change's MODIFIED `Login` has `#### Scenario: AUTH-002 Password is wrong`
- **THEN** archive succeeds, and `specs/auth/spec.md` has `#### Scenario: AUTH-002 Password is wrong` and no `Wrong password`

#### Scenario: SPEC-079 A scenario that gains its ID in the change is archived
- **WHEN** `specs/staff/spec.md` has `#### Scenario: Role change is recorded` without an ID, and a change's MODIFIED copy is `#### Scenario: STAFF-057 Role change is recorded`
- **THEN** archive succeeds and `specs/staff/spec.md` has `#### Scenario: STAFF-057 Role change is recorded` once

### Requirement: sj spec archive removes the keep marker from added scenarios
`sj spec archive` SHALL write an ADDED requirement's scenario headings without `[keep]`. It SHALL
leave headings inside fenced code as they are.

#### Scenario: SPEC-080 An added keep scenario is archived without its marker
- **WHEN** a change adds `#### Scenario: PAY-013 [keep] Refunds over $100 need approval`, followed by a fenced example holding the same heading, and is archived
- **THEN** `specs/pay/spec.md` has `#### Scenario: PAY-013 Refunds over $100 need approval`, and the fenced example still has `[keep]`

### Requirement: sj spec validate reports what archive would refuse
For each delta file in scope with no other error, `sj spec validate` SHALL run archive's merge
against `specs/` without writing, and report a refusal as an error with the delta's path.

#### Scenario: SPEC-081 A merge that archive would refuse fails validate
- **WHEN** `specs/auth/spec.md` has AUTH-001 and AUTH-002 under `Login`, a change's MODIFIED `Login` has only AUTH-001, and `sj spec validate` runs
- **THEN** it prints an error with the delta's path containing `current spec contains scenario(s) not present in the modified block: "AUTH-002 Wrong password"`, exits 1, and changes no file

## MODIFIED Requirements

### Requirement: sj spec archive matches MODIFIED scenarios without the keep marker
When `sj spec archive` checks that a MODIFIED requirement keeps every scenario of the current
spec, it SHALL match a scenario that has an ID by that ID alone, whatever its name or marker. A
current scenario without an ID SHALL match by name, ignoring the ID and marker of the change's
copy. The merged spec SHALL contain the MODIFIED block as the delta writes it, except that
`[keep]` SHALL be removed from its scenario headings.

#### Scenario: SPEC-043 A keep marker in a MODIFIED block matches the unmarked scenario
- **WHEN** `specs/auth/spec.md` has `#### Scenario: AUTH-002 Wrong password` under `Login`, and a change's `## MODIFIED Requirements` › `### Requirement: Login` has `#### Scenario: AUTH-002 [keep] Wrong password`
- **THEN** archive succeeds and `specs/auth/spec.md` has `#### Scenario: AUTH-002 Wrong password` under `Login`, with no `[keep]`

#### Scenario: SPEC-044 [keep] A MODIFIED block that drops a scenario is still refused
- **WHEN** a change's `## MODIFIED Requirements` › `### Requirement: Login` has `AUTH-001 Valid login` but not `AUTH-002 Wrong password`
- **THEN** archive fails with `current spec contains scenario(s) not present in the modified block: "AUTH-002 Wrong password"`

### Requirement: sj spec validate points MODIFIED scenarios at sj ids
When a scenario in a MODIFIED requirement matches, by name without its ID and `[keep]` marker,
a scenario without an ID in the same requirement in `specs/`, `sj spec validate` SHALL say to
run `sj ids --write <capability>` first, so both specs use the same name. When the delta
scenario has an ID this SHALL be a warning; when it has none, the hint SHALL be appended to the
missing-ID error. When the delta scenario and an original with the same name both have IDs
and the IDs differ, `sj spec validate` SHALL warn that the names differ for tools that match
by full name, and say to give the delta the original's ID. Archive would drop the original, so
validate SHALL also report that refusal as an error (SPEC-081).

#### Scenario: SPEC-045 An ID the original lacks is a warning with the fix
- **WHEN** a delta's `## MODIFIED Requirements` › `### Requirement: Role changes are audited` has `#### Scenario: STAFF-057 Role change is recorded`, and `specs/staff/spec.md` has that requirement with `#### Scenario: Role change is recorded`
- **THEN** validate warns `STAFF-057 Role change is recorded: specs/staff/spec.md has this scenario without an ID; run sj ids --write staff first (<file>:<line>)`, exits 0, and exits 1 with `--strict`

#### Scenario: SPEC-046 A missing ID in a MODIFIED copy names the same fix
- **WHEN** the same delta scenario is `#### Scenario: Role change is recorded`, without an ID
- **THEN** validate's missing-ID error for it ends with `; run sj ids --write staff first`, and it exits 1

#### Scenario: SPEC-047 Different IDs on a copy and its original are a warning
- **WHEN** a delta's MODIFIED copy is `#### Scenario: STAFF-057 Role change is recorded` and `specs/staff/spec.md` has `#### Scenario: STAFF-100 Role change is recorded` in the same requirement
- **THEN** validate warns `STAFF-057 Role change is recorded: specs/staff/spec.md has this scenario as STAFF-100; give the delta copy STAFF-100 (<file>:<line>)`, reports an error containing `not present in the modified block: "STAFF-100 Role change is recorded"`, and exits 1

### Requirement: sj spec archive keeps or drops the assumed marker
`sj spec archive` SHALL write an ADDED scenario's `[assumed]` marker into the capability spec
unchanged. A MODIFIED requirement SHALL match a scenario ignoring a `[keep]` or `[assumed]` marker
on either copy, and the archived heading SHALL carry `[assumed]` only when the change's copy does.

#### Scenario: SPEC-076 An archived assumed scenario keeps its marker
- **WHEN** change `add-myos-feed` adds `#### Scenario: MYOS-003 [assumed] Feed lists items by SKU` and is archived
- **THEN** `specs/myos/spec.md` contains `#### Scenario: MYOS-003 [assumed] Feed lists items by SKU`

#### Scenario: SPEC-077 A MODIFIED copy without the marker confirms the scenario
- **WHEN** `specs/myos/spec.md` has `MYOS-003 [assumed] Feed lists items by SKU` and a change's MODIFIED requirement copies it as `MYOS-003 Feed lists items by SKU`, then the change is archived
- **THEN** `specs/myos/spec.md` contains `#### Scenario: MYOS-003 Feed lists items by SKU` with no `[assumed]`, and the archive reports no unmatched scenario
