## ADDED Requirements

### Requirement: sj verify reports a feat commit without a red commit before it is pushed
`sj verify` SHALL read the subject of each unpushed commit: one reachable from HEAD, but not from the
base or any remote-tracking branch. For each that starts with `feat(<IDs>)` and names scenarios of the
specs or open changes for which no earlier commit in HEAD's history has the subject
`test(<IDs>): red`, reading IDs, ranges and order as `sj gate --since` does, it SHALL report
`no-red-commit <IDs> (<short hash> <subject>)`, the IDs without a red commit joined by `, `, with the
fix line `        fix: before you push, reword it so its feat(…) names only IDs with an earlier
test(<ID>): red commit` on one line. In mode `guided` and `strict` it SHALL be a problem; in `advisory` a warning.
`sj verify --json` SHALL give it kind `no-red-commit` and the IDs under `ids`. In a shallow clone an ID
with no red commit in reach SHALL NOT be reported; `sj verify` SHALL print one note naming those IDs
instead.

#### Scenario: LOOP-233 An unpushed feat commit that names a scenario with no red commit fails verify
- **WHEN** mode is `guided`, the unpushed commits are `test(AUTH-005): red` and then
  `feat(AUTH-005, AUTH-006): green` with short hash `1a2b3c4`, AUTH-006 is marked `[keep]`, every other
  check passes, and `sj verify` and `sj verify --json` run
- **THEN** `sj verify` prints `no-red-commit AUTH-006 (1a2b3c4 feat(AUTH-005, AUTH-006): green)`,
  then `        fix: before you push, reword it so its feat(…) names only IDs with an earlier test(<ID>): red commit`,
  and exits 1; the JSON problem has kind `no-red-commit` and `ids` `["AUTH-006"]`
- **AND** once the commit is amended to `feat(AUTH-005): green`, `sj verify` prints `verify: ok`

#### Scenario: LOOP-234 Only unpushed commits that name a scenario are judged
- **WHEN** no commit has a `test(…): red` subject, `feat(AUTH-005): green` is on `origin/main`,
  `feat(AUTH-006): green` is on `origin/spec/login` only, and HEAD adds the unpushed commits
  `feat(JIRA-123): banner`, where no scenario is JIRA-123, `fix(AUTH-005): trim` and
  `feat(AUTH-007): green` on top of both
- **THEN** `sj verify` prints exactly one line containing `no-red-commit`, and it names AUTH-007

#### Scenario: LOOP-235 Advisory mode only warns about a missing red commit
- **WHEN** mode is `advisory` and `sj verify` runs on the commits of LOOP-233, before the amend
- **THEN** it prints `warn    no-red-commit AUTH-006 (1a2b3c4 feat(AUTH-005, AUTH-006): green)`,
  the same fix line and `verify: ok`, and exits 0

#### Scenario: LOOP-236 A shallow clone gets a note instead
- **WHEN** a clone made with `--depth 1` holds none of the `test(…): red` commits of its origin, its
  unpushed commits are `feat(AUTH-005): green`, `test(AUTH-006): red` and `feat(AUTH-006): green`, every
  other check passes, and `sj verify` runs
- **THEN** it prints `note: shallow clone: no red commit in reach for AUTH-005; run git fetch --unshallow to check it`
  on stderr, no line containing `no-red-commit`, and `verify: ok`, and exits 0
