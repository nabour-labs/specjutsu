## MODIFIED Requirements

### Requirement: sj ids reserve holds scenario numbers for a change
`sj ids reserve <change> <PREFIX> <n>` SHALL give `<change>` `n` numbers of `<PREFIX>` that it holds
and that no scenario in any worktree's specs or open changes uses. It SHALL take the lowest such
numbers the change already holds first and reserve only the shortfall, in `.specjutsu/ids.json` of
the main worktree (the first entry of `git worktree list`). A new number MUST be above every number
that a scenario in any worktree's specs or open changes uses, that a task line of an open change in
any worktree names, or that a reservation holds. It SHALL print
`reserved <PREFIX>-<first>..<last> for <change>` for each run of consecutive numbers. Concurrent
runs for different changes MUST NOT hand out the same number, and concurrent runs for one change
MUST NOT each reserve their own numbers. `n` MUST be between 1 and 100.

#### Scenario: IDS-049 Reserve the next numbers
- **WHEN** specs hold AUTH-001..AUTH-004, no reservation exists, and `sj ids reserve add-login AUTH 3` runs
- **THEN** it prints `reserved AUTH-005..007 for add-login`, exits 0, and `.specjutsu/ids.json` holds AUTH 5..7 for `add-login`

#### Scenario: IDS-050 A second reservation continues after the first
- **WHEN** `add-login` holds AUTH-005..007 and `sj ids reserve add-logout AUTH 2` runs
- **THEN** it prints `reserved AUTH-008..009 for add-logout`

#### Scenario: IDS-051 Reservations are shared by every worktree
- **WHEN** `add-login` reserved AUTH-005..007 from the main worktree and `sj ids reserve add-logout AUTH 1` runs in a linked worktree
- **THEN** it prints `reserved AUTH-008..008 for add-logout`, and the reservation is written to the main worktree's `.specjutsu/ids.json`, not the linked worktree's

#### Scenario: IDS-052 Parallel reservations never share a number
- **FOR ALL** sets of 2 to 8 `sj ids reserve` runs for different changes started at the same time
- **WHEN** they all finish
- **THEN** no number is reserved twice and every run that exits 0 printed the range it holds

#### Scenario: IDS-075 A repeated reserve prints the numbers already held
- **WHEN** `add-login` holds AUTH-005..007, no scenario uses them, its `tasks.md` names them as
  `(AUTH-005..007)`, and `sj ids reserve add-login AUTH 3` runs again
- **THEN** it prints `reserved AUTH-005..007 for add-login`, exits 0, and `.specjutsu/ids.json`
  still holds only AUTH 5..7
- **AND** `sj ids reserve add-login AUTH 2` prints `reserved AUTH-005..006 for add-login`

#### Scenario: IDS-076 Only the shortfall is newly reserved
- **WHEN** `add-login` holds AUTH-005..007, `add-logout` holds AUTH-008..009, `add-login`'s delta
  spec in a linked worktree uses AUTH-005..006, and `sj ids reserve add-login AUTH 3` runs
- **THEN** it prints `reserved AUTH-007..007 for add-login` then
  `reserved AUTH-010..011 for add-login`

#### Scenario: IDS-077 Parallel reservations for one change share its numbers
- **FOR ALL** sets of 2 to 8 `sj ids reserve add-login AUTH 3` runs started at the same time
- **WHEN** they all finish
- **THEN** every run that exits 0 printed the same range, and `.specjutsu/ids.json` holds 3 numbers
  for `add-login`

#### Scenario: IDS-078 Numbers from two reservations print as one range
- **WHEN** `add-login` holds AUTH-005..007, no scenario uses them, nothing holds a higher number,
  and `sj ids reserve add-login AUTH 5` runs
- **THEN** it prints only `reserved AUTH-005..009 for add-login`

### Requirement: Next IDs count every worktree and every reservation
The next free ID that `sj spec new` and `sj instructions` print for a prefix SHALL be one more than
the highest number used by a scenario in any worktree's specs or open changes, named by a task line
of an open change in any worktree, or held by any reservation. A task line alone MUST NOT add a
prefix to the printed list. For a change that holds a reservation, `sj spec new` and
`sj instructions` SHALL offer its lowest unused reserved number instead, marked `(reserved)`.

#### Scenario: IDS-053 Another worktree's open change moves the next ID
- **WHEN** the main worktree's specs hold AUTH-001..004 and a linked worktree's open change `add-login` holds AUTH-005..006
- **THEN** `sj spec new add-logout` in the main worktree prints `next AUTH-007`

#### Scenario: IDS-054 A change's own reservation is offered first
- **WHEN** `add-login` holds AUTH-005..007, its delta spec already uses AUTH-005, and `add-logout` holds AUTH-008..009
- **THEN** `sj instructions add-login specs` prints `next AUTH-006 (reserved)`, and `sj instructions add-other specs` prints `next AUTH-010`

#### Scenario: IDS-047 A change reserved before it exists is offered its own IDs
- **WHEN** the specs hold AUTH-001..004, `add-login` holds AUTH-005..007 and no change folder `add-login` exists yet
- **THEN** `sj spec new add-login` prints `next AUTH-005 (reserved)`

#### Scenario: IDS-071 Reserve skips numbers that only a task line names
- **WHEN** specs hold UI-001..004, open change `redesign`'s `tasks.md` holds
  `- [ ] 1.1 Header (UI-238..246)`, no scenario uses those, and `sj ids reserve add-menu UI 5` runs
- **THEN** it prints `reserved UI-247..251 for add-menu`

#### Scenario: IDS-072 Another worktree's task line moves the next ID
- **WHEN** the main worktree's specs hold AUTH-001..004 and a linked worktree's open change
  `add-login` has a `tasks.md` line naming AUTH-009, with no scenario for it
- **THEN** `sj spec new add-logout` in the main worktree prints `next AUTH-010`
- **AND** an archived change's `tasks.md` line naming AUTH-020 doesn't change that

#### Scenario: IDS-073 A task line adds no prefix to the list
- **WHEN** specs hold AUTH-001, an open change's `tasks.md` holds
  `- [ ] 1.1 Read UTF-8 names (AUTH-009)` and no scenario or reservation has a UTF ID, and
  `sj spec new add-logout` runs
- **THEN** it prints `next AUTH-010` and no `next UTF-` line

#### Scenario: IDS-074 A new capability's prefix is numbered after task lines
- **WHEN** no scenario has a UI ID, an open change's `tasks.md` names UI-246, and
  `sj spec new add-menu --capability ui` runs
- **THEN** it prints `next UI-247`, not `next UI-001`
