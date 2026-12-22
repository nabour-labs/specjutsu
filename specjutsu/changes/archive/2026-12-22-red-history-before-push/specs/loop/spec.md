## ADDED Requirements

### Requirement: sj verify reports a feat commit without a red commit before it is pushed
`sj verify` SHALL read the subject of each unpushed commit: one reachable from HEAD, but not from the
base or any remote-tracking branch. For each subject that starts with `feat(<IDs>)` it SHALL look, in
HEAD's whole history, for an earlier commit with the subject `test(<IDs>): red` for every ID whose
prefix a scenario of the specs or open changes uses, reading IDs, ranges and order as
`sj gate --since` does. When any ID has none it SHALL report
`no-red-commit <IDs> (<short hash> <subject>)`, those IDs joined by `, `, followed by this fix line:
`        fix: before you push, reword it to name only IDs with an earlier test(<ID>): red commit, or as refactor(<ID>): … for [keep] scenarios alone`.
In mode `guided` and `strict` it SHALL be a problem; in `advisory` a warning. `sj verify --json` SHALL
give it kind `no-red-commit` and the IDs under `ids`, among `problems` or, in `advisory`, under
`history_warnings`, a key it SHALL omit when empty. In a shallow clone an ID with no red commit in
reach SHALL NOT be reported; `sj verify` SHALL print one note naming those IDs instead.

#### Scenario: LOOP-233 An unpushed feat commit that names a scenario with no red commit fails verify
- **WHEN** the unpushed commits are `test(AUTH-005): red` and then `feat(AUTH-005, AUTH-006): green`
  with short hash `1a2b3c4`, AUTH-006 is marked `[keep]`, every other check passes, and `sj verify`
  and `sj verify --json` run in mode `guided` and in mode `advisory`
- **THEN** in `guided` it prints `no-red-commit AUTH-006 (1a2b3c4 feat(AUTH-005, AUTH-006): green)`,
  then `        fix: before you push, reword it to name only IDs with an earlier test(<ID>): red commit, or as refactor(<ID>): … for [keep] scenarios alone`,
  and exits 1, and the JSON problem has kind `no-red-commit` and `ids` `["AUTH-006"]`
- **AND** in `advisory` it prints the same line after `warn    `, the same fix line and `verify: ok`,
  and exits 0, and the JSON has the entry under `history_warnings`
- **AND** once the commit is amended to `feat(AUTH-005): green`, `guided` prints `verify: ok`

#### Scenario: LOOP-234 Only unpushed commits that name a scenario prefix are judged
- **WHEN** no commit has a `test(…): red` subject, `feat(AUTH-005): green` is on `origin/main`,
  `feat(AUTH-006): green` is on `origin/spec/login` only, and HEAD adds the unpushed commits
  `fix(AUTH-005): trim`, `feat(JIRA-123): banner`, `feat(AUTH-007): green` and `feat(AUTH-999): green`
  on top of both, where no scenario has the prefix JIRA and none is AUTH-999
- **THEN** `sj verify` prints exactly two lines containing `no-red-commit`, one naming AUTH-007 only and
  one naming AUTH-999 only

#### Scenario: LOOP-235 A red commit counts wherever it comes earlier in the history
- **WHEN** `test(AUTH-005..006): red` is pushed to `origin/spec/login`, and the unpushed commits on
  top of it are `feat(AUTH-005): green`, `feat(AUTH-006..007): green` and then `test(AUTH-007): red`
- **THEN** `sj verify` prints exactly one line containing `no-red-commit`, and it names AUTH-007 only

#### Scenario: LOOP-236 A shallow clone gets a note instead
- **WHEN** a clone made with `--depth 1` holds none of the `test(…): red` commits of its origin, its
  unpushed commits are `feat(AUTH-005): green`, `test(AUTH-006): red` and `feat(AUTH-006): green`, every
  other check passes, and `sj verify` runs
- **THEN** it prints `note: shallow clone: no red commit in reach for AUTH-005; run git fetch --unshallow to check it`
  on stderr, no line containing `no-red-commit`, and `verify: ok`, and exits 0
