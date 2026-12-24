## ADDED Requirements

### Requirement: IDs are unique across local and shared specs
A local scenario SHALL NOT reuse a shared ID, whether or not this repo owns that capability, and
the gate SHALL fail when one does, whether the branch or a moved pin brought the clash. `sj ids`,
`sj ids rebase` and `sj ids reserve` SHALL number after the shared IDs, and none of them SHALL write
to the shared folder. The next free ID that `sj spec new` and `sj instructions` print, and the IDs
that `sj spec infer` drafts, SHALL also come after the shared IDs.

#### Scenario: IDS-064 A local scenario that reuses a shared ID fails the gate
- **WHEN** the shared specs have `BILL-001` under a capability the repo doesn't own, a branch adds a local `BILL-001`, and `sj gate --base main` runs
- **THEN** it fails with `duplicate-id BILL-001` naming both files

#### Scenario: IDS-065 Numbering skips shared IDs and leaves their files alone
- **WHEN** the shared specs have `AUTH-007` and a shared scenario without an ID, a local `auth` scenario has none, and `sj ids --write` runs
- **THEN** the local scenario gets `AUTH-008` and no file under `contract` changes

#### Scenario: IDS-066 A moved pin that takes a local ID fails
- **WHEN** `main` has a local `AUTH-002`, a branch moves the pin to a commit that adds a shared `AUTH-002`, and `sj gate --base main` runs
- **THEN** it fails with `duplicate-id AUTH-002` and a fix line telling to give the local scenario another ID

#### Scenario: IDS-067 Rebase renumbers the local copy past shared IDs
- **WHEN** a branch adds a local `AUTH-002`, the shared specs have `AUTH-002` and `AUTH-003`, and `sj ids rebase --base main` runs
- **THEN** the local scenario and its test become `AUTH-004` and no file under `contract` changes

#### Scenario: IDS-068 Reserve skips shared IDs
- **WHEN** the shared specs have `AUTH-007`, the local specs have no `AUTH` scenario, and `sj ids reserve new-change AUTH 2` runs
- **THEN** it reserves `AUTH-008` and `AUTH-009`

#### Scenario: IDS-069 The next free ID comes after the shared ones
- **WHEN** the shared specs have `AUTH-007`, the local specs have `AUTH-001`, and `sj spec new x` and `sj instructions` run
- **THEN** both give `AUTH-008` as the next `AUTH` ID

#### Scenario: IDS-070 Drafts from tests skip shared IDs
- **WHEN** the shared specs have `AUTH-007`, and `sj spec infer` drafts a scenario for an untraced test in capability `auth`
- **THEN** the draft is `AUTH-008`
