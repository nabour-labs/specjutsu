# ids Specification

## Purpose
Give every scenario a stable, never-reused ID, so existing spec folders can be traced and gated without editing thousands of headings by hand.

## Requirements

### Requirement: sj ids lists scenarios without IDs
`sj ids` SHALL print one summary line with the number of scenarios without IDs, then one line per such scenario with the ID it would receive, its file and line. It SHALL exit 0 when every scenario has an ID and 1 otherwise. It SHALL write nothing.

#### Scenario: IDS-001 Listing shows the proposed IDs
- **WHEN** `specs/user-auth/spec.md` holds `#### Scenario: Valid registration` and `#### Scenario: Password too short`, and no USERAUTH IDs exist
- **THEN** `sj ids` prints `2 scenarios without IDs`, then `USERAUTH-001 Valid registration (…:N)` and `USERAUTH-002 Password too short (…:M)`, and exits 1

### Requirement: sj ids --write assigns IDs in place
`sj ids --write` SHALL insert the ID at the start of each scenario name without an ID, and SHALL change no other byte of any file. Numbers SHALL have at least three digits.

#### Scenario: IDS-002 Writing changes only the headings
- **WHEN** `sj ids --write` runs on a spec file with two scenarios without IDs and CRLF line endings
- **THEN** the two headings become `#### Scenario: USERAUTH-001 Valid registration` and `#### Scenario: USERAUTH-002 Password too short`, and a byte diff of the file shows only those insertions

#### Scenario: IDS-003 Running twice is a no-op
- **WHEN** `sj ids --write` runs a second time
- **THEN** no file changes and it prints `0 scenarios without IDs`

### Requirement: Prefixes come from the capability, or from config
A scenario's prefix SHALL be chosen in this order: the prefix `[ids.prefixes]` in `specjutsu.toml` maps its capability to; else, when the capability's scenarios already carry IDs anywhere under the spec root (`changes/archive/` included), the prefix those IDs use, the most used one when there are several and the alphabetically first on a tie; else its capability folder's name, uppercased with non-letters removed. A scenario that already has an ID keeps it. When two capabilities produce the same prefix, `sj ids --write` SHALL write nothing and exit 2, naming both capabilities. This holds when one of them already has every scenario numbered, as long as the other still needs IDs.

#### Scenario: IDS-004 [keep] A configured prefix overrides the folder name
- **WHEN** `[ids.prefixes]` maps `user-auth = "AUTH"`
- **THEN** new IDs in `user-auth` are `AUTH-001`, `AUTH-002`, …

#### Scenario: IDS-005 [keep] Colliding prefixes stop the write
- **WHEN** capabilities `chat` and `c-hat` both produce `CHAT`
- **THEN** `sj ids --write` changes no file and exits 2 naming `chat` and `c-hat`

#### Scenario: IDS-023 A numbered capability's prefix is taken
- **WHEN** every scenario in `specs/staff/spec.md` has an ID (STAFF-001), `specs/st-aff/spec.md` has scenarios without IDs, and both capabilities produce `STAFF`
- **THEN** `sj ids --write` and `sj ids --write st-aff` each change no file and exit 2 naming `staff` and `st-aff`

#### Scenario: IDS-024 A capability keeps the prefix its IDs already use
- **WHEN** there is no `[ids.prefixes]` entry for `skills`, `specs/skills/spec.md` holds SKILL-001 to SKILL-003, and an open change's `specs/skills/spec.md` adds a scenario without an ID
- **THEN** `sj ids` lists it as `SKILL-004`, and `sj ids --write` gives it `SKILL-004`, not `SKILLS-001`

#### Scenario: IDS-025 Mixed prefixes reuse the most used one
- **WHEN** there is no `[ids.prefixes]` entry for `skills`, and `specs/skills/spec.md` holds SK-001, SKILL-001 and SKILL-002 and a scenario without an ID
- **THEN** `sj ids --write` gives it `SKILL-003`

#### Scenario: IDS-026 A reused prefix still collides
- **WHEN** `specs/skills/spec.md` holds SKILL-001 and a scenario without an ID, `specs/skill/spec.md` has scenarios without IDs, and neither is in `[ids.prefixes]`
- **THEN** `sj ids --write` changes no file and exits 2 naming `skill` and `skills`

#### Scenario: IDS-027 A fully numbered capability's reused prefix is taken
- **WHEN** every scenario in `specs/skills/spec.md` has an ID (SKILL-001), `specs/skill/spec.md` has scenarios without IDs, and neither is in `[ids.prefixes]`
- **THEN** `sj ids --write` changes no file and exits 2 naming `skill` and `skills`

#### Scenario: IDS-028 A tie between prefixes picks the alphabetically first
- **WHEN** there is no `[ids.prefixes]` entry for `skills`, and `specs/skills/spec.md` holds SKILL-001 and SK-001 and a scenario without an ID
- **THEN** `sj ids --write` gives it `SK-002`

### Requirement: An ID is never reused
A new ID's number SHALL be one more than the highest number used with that prefix anywhere under the spec root, including `changes/archive/`.

#### Scenario: IDS-006 Numbers continue after archived IDs
- **WHEN** `specs/auth/spec.md` holds AUTH-001 and AUTH-002, and an archived change once held AUTH-007
- **THEN** the next new AUTH scenario gets AUTH-008

### Requirement: Delta copies share their spec's ID
A scenario without an ID in an open change's delta SHALL get the ID of the `specs/` scenario of the same capability with the same requirement name and scenario name, when one exists. A requirement renamed in the same change (`## RENAMED Requirements`) SHALL match by its old name.

#### Scenario: IDS-007 [keep] A MODIFIED copy gets the original's ID
- **WHEN** `specs/auth/spec.md` has `### Requirement: Login` › `Valid login` and a change's `## MODIFIED Requirements` repeats `### Requirement: Login` › `Valid login` with a reworded THEN line, and both lack IDs
- **THEN** `sj ids --write` gives both the same ID

#### Scenario: IDS-022 A copy under a renamed requirement gets the original's ID
- **WHEN** a change renames `Role changes are audited` to `Role changes are logged`, has a MODIFIED copy `Role change is recorded` without an ID under the new name, `specs/staff/spec.md` has `Role change is recorded` without an ID under the old name, and the highest STAFF number in use is STAFF-099
- **THEN** `sj ids --write staff` gives both STAFF-100

### Requirement: sj ids prefixes suggests a short prefix for every capability
`sj ids prefixes` SHALL print an `[ids.prefixes]` TOML table with one line per capability folder, sorted, and write nothing. The prefix it gives is chosen in this order:
1. A prefix mapped in `[ids.prefixes]` is kept.
2. A capability whose scenarios already carry IDs keeps the prefix those IDs use.
3. Otherwise the suggestion is the capability's letters, uppercased. Names of six letters or fewer are kept whole, and longer ones are cut to their first four letters.

When two suggestions are equal, or a suggestion equals a prefix already kept, the suggestions SHALL be lengthened together, one letter at a time, until every prefix is distinct. When a clash remains after every name has run out of letters, `sj ids prefixes` SHALL exit 2 naming the clashing capabilities and their prefix, and `--write` SHALL write nothing.

#### Scenario: IDS-008 Long capability names get four-letter prefixes
- **WHEN** capability folders `distribution`, `gate` and `payment-methods` exist, none of their scenarios has an ID, there is no `[ids.prefixes]`, and `sj ids prefixes` runs
- **THEN** it prints `distribution = "DIST"`, `gate = "GATE"` and `payment-methods = "PAYM"` under `[ids.prefixes]`, exits 0, and no file changes

#### Scenario: IDS-009 Prefixes already in use are pinned
- **WHEN** `user-auth` scenarios carry `USERAUTH-001` and `USERAUTH-002`, `[ids.prefixes]` maps `billing = "BILL"`, and `sj ids prefixes` runs
- **THEN** it prints `billing = "BILL"` and `user-auth = "USERAUTH"`

#### Scenario: IDS-010 Clashing suggestions lengthen until distinct
- **WHEN** capability folders `transfers` and `transactions` have no IDs and no mapping, and `sj ids prefixes` runs
- **THEN** it prints `transactions = "TRANSA"` and `transfers = "TRANSF"`

#### Scenario: IDS-013 An unresolvable clash is refused
- **WHEN** `[ids.prefixes]` maps `billing = "BILL"`, capability folders `bill` and `billing` exist with no IDs, and `sj ids prefixes --write` runs
- **THEN** it exits 2 naming `bill` and `billing` and the prefix `BILL`, and `specjutsu.toml` is unchanged

### Requirement: sj ids prefixes --write adds the table to specjutsu.toml
With `--write`, `sj ids prefixes` SHALL add every capability missing from `[ids.prefixes]` to that table in `specjutsu.toml`, creating the table at the end of the file if it is absent. It SHALL leave every other byte unchanged. Running it twice SHALL change nothing the second time.

#### Scenario: IDS-011 Writing keeps the rest of the file
- **WHEN** `specjutsu.toml` holds a comment line, `mode = "strict"` and `[ids.prefixes]` with `billing = "BILL"`, capability `distribution` has no mapping, and `sj ids prefixes --write` runs twice
- **THEN** after the first run the file is the same apart from one added line `distribution = "DIST"` under `[ids.prefixes]`, and the second run leaves it unchanged

### Requirement: sj ids hints when a derived prefix is long
When `sj ids` would assign a prefix derived from a folder name longer than six letters, its listing SHALL end with a hint naming the capability, the long prefix and the suggested one.

#### Scenario: IDS-012 A long derived prefix gets a hint
- **WHEN** capability `distribution` has a scenario without an ID, has no mapping, and `sj ids` runs
- **THEN** the listing ends with `hint: distribution would use DISTRIBUTION; sj ids prefixes --write maps it to DIST`

### Requirement: sj ids can be limited to some capabilities
`sj ids [--write] [<target>...]` SHALL accept capability names and paths to spec files or
folders. A path SHALL select the capability of every open spec file under it, in `specs/` or in
an open change. The command SHALL list and write only the scenarios of the selected
capabilities: their `specs/` files and their delta copies in open changes. It selects whole
capabilities so that a MODIFIED copy and its original always get the same ID.

The prefix checks (IDS-005) SHALL cover every capability whose prefix a selected capability
uses, anywhere under the spec root, and numbering SHALL still cover the whole spec root; a
collision between two capabilities that aren't selected and don't share a selected prefix SHALL
NOT stop the run. A new
number SHALL continue from the highest one used with the prefix anywhere under the spec root.
A target that selects no capability SHALL exit 2, list the known capabilities, and write
nothing.

#### Scenario: IDS-014 Writing one capability leaves the others alone
- **WHEN** capabilities `staff` and `billing` both have scenarios without IDs, and `sj ids --write staff` runs
- **THEN** only the headings in `specs/staff/spec.md` change, `specs/billing/spec.md` is byte-identical, and the summary counts only `staff` scenarios

#### Scenario: IDS-015 A spec path limits the listing the same way
- **WHEN** `sj ids openspec/specs/staff/spec.md` runs in a project whose spec root is `openspec`
- **THEN** it lists only the scenarios without IDs in that file, and writes nothing

#### Scenario: IDS-016 An unknown target is refused
- **WHEN** `sj ids --write staf` runs and no capability or path is named `staf`
- **THEN** it exits 2, names `staf`, lists the known capabilities, and changes no file

#### Scenario: IDS-017 A target still stops on colliding prefixes
- **WHEN** capabilities `staff` and `st-aff` both produce `STAFF` and have scenarios without IDs, and `sj ids --write staff` runs
- **THEN** it changes no file and exits 2 naming `staff` and `st-aff`

#### Scenario: IDS-021 An unrelated collision does not stop a target
- **WHEN** capabilities `billing` and `bill-ing` both produce `BILLING`, `staff` has scenarios without IDs, and `sj ids --write staff` runs
- **THEN** it writes IDs in `specs/staff/spec.md` and exits 0

### Requirement: An original takes the ID its MODIFIED copy already has
When a `specs/` scenario without an ID has a copy in an open change's MODIFIED requirement, and
that copy already has an ID, `sj ids --write` SHALL give the original that ID, not a new number.
A copy matches when it has the same capability, requirement name and scenario name, ignoring IDs
and `[keep]`. A requirement renamed in the same change (`## RENAMED Requirements`) SHALL match
by its old name.

The original SHALL get a new number instead, and `sj ids` SHALL print a note line naming the
scenarios involved, in two cases:
- another scenario already uses that ID;
- copies in two open changes carry different IDs.

The note SHALL end by saying to give the delta copies the original's new ID.

`--json` SHALL carry the same note.

#### Scenario: IDS-018 The original takes the delta's ID
- **WHEN** a change's `## MODIFIED Requirements` › `### Requirement: Role changes are audited` has `#### Scenario: STAFF-057 Role change is recorded`, `specs/staff/spec.md` has `#### Scenario: Role change is recorded` without an ID, and the highest STAFF number in use is STAFF-099
- **THEN** `sj ids --write staff` changes that heading in `specs/staff/spec.md` to `#### Scenario: STAFF-057 Role change is recorded`, and the delta is unchanged

#### Scenario: IDS-019 Copies that disagree get a new number and a note
- **WHEN** open changes `c1` and `c2` both have a MODIFIED copy of `Role change is recorded`, one as STAFF-057 and one as STAFF-058, the original has no ID, and the highest STAFF number in use is STAFF-099
- **THEN** `sj ids --write staff` gives the original STAFF-100 and prints a note naming both copies, and neither delta changes

#### Scenario: IDS-020 A renamed requirement matches by its old name
- **WHEN** a change renames `Role changes are audited` to `Role changes are logged`, has a MODIFIED copy `STAFF-057 Role change is recorded` under the new name, and `specs/staff/spec.md` has `Role change is recorded` without an ID under the old name
- **THEN** `sj ids --write staff` gives the original STAFF-057

### Requirement: sj ids rebase renumbers the branch's clashing IDs
`sj ids rebase --base <ref>` SHALL find the scenario IDs that clash with `<ref>` by the gate's
rules: an ID the branch adds that the tip of `<ref>` uses for a scenario with other text
(`id-taken`), and an ID defined twice at head (`duplicate-id`). A scenario with the same text on
both sides SHALL NOT be a clash. For each clash it SHALL renumber the branch's scenario, the one
whose text the tip of `<ref>` doesn't have, and never the other one. A MODIFIED copy, a
scenario under `## MODIFIED Requirements` whose requirement and scenario name match a scenario
in `specs/` at head or at the tip of `<ref>`, SHALL keep its original's ID; every other scenario of an open
change, under `## ADDED Requirements` or new under a MODIFIED requirement, is the branch's own. For a duplicate,
the copy whose text the tip of `<ref>` doesn't have SHALL be renumbered, whichever the gate
names first; when both copies are the branch's, only the second one, as the gate names them. The new ID SHALL be the
next free one, counted as the gate counts it (GATE-103), and several clashes SHALL get distinct
numbers, in the order of their old IDs. It SHALL write the new ID in the scenario's heading in
its open change's delta spec, in that change's `tasks.md`, and in the tests linked to the
branch's scenario. It SHALL print one line per renumber,
`renumbered <OLD> to <NEW> (<scenario name>)`, followed by an indented line per changed file,
and exit 0. A linked test whose link it can't rewrite, or whose link is a line that a test the tip
of `<ref>` links to the old ID also reads, SHALL be left unchanged and named on an indented
`not renumbered: <file>:<line> <test>` line. With no clash it SHALL print `0 clashes`, change no file and exit 0.

#### Scenario: IDS-029 An ID the base branch took after the fork is renumbered
- **WHEN** `main` and branch `feature` fork with `MATH-001` in `specs/math/spec.md`, `main` then
  adds `MATH-002 Subtracts`, `feature` adds `MATH-002 Multiplies` in open change `mult`, and
  `sj ids rebase --base main` runs on `feature`
- **THEN** the heading in `changes/mult/specs/math/spec.md` reads
  `#### Scenario: MATH-003 Multiplies`, it prints `renumbered MATH-002 to MATH-003 (Multiplies)`
  and exits 0
- **AND** `sj gate --base main` then reports no `id-taken` failure

#### Scenario: IDS-030 Task lines follow the new ID
- **WHEN** the IDS-029 change's `tasks.md` holds `- [ ] 1.1 Multiply (MATH-002)` and
  `- [ ] 1.2 Edge cases (MATH-002..004)`, where `MATH-003` and `MATH-004` are the change's own
  and do not clash, and the rebase gives `MATH-002` the number `MATH-005`
- **THEN** the lines read `- [ ] 1.1 Multiply (MATH-005)` and
  `- [ ] 1.2 Edge cases (MATH-005, MATH-003..004)`, and no other byte of `tasks.md` changes

#### Scenario: IDS-031 Tests linked to the branch's scenario follow the new ID
- **WHEN** after the IDS-029 setup `feature` has `fn math_002_multiplies()` and a test under
  `// spec: MATH-002`, `main` has `fn math_002_subtracts()`, `feature` has merged `main`, and
  `sj ids rebase --base main` runs
- **THEN** `feature`'s tests read `fn math_003_multiplies()` and `// spec: MATH-003`, and
  `fn math_002_subtracts()` is unchanged

#### Scenario: IDS-040 A test linked through its group follows the new ID
- **WHEN** after the IDS-029 setup `feature` has `tests/mult.test.ts` with
  `describe("MATH-002 Multiplies", () => { it("by one", ...) })` and `tests/test_mult.py` with
  `@pytest.mark.spec("MATH-002")` on `class TestMult` holding `def test_by_one(self)`, and
  `sj ids rebase --base main` runs
- **THEN** the title reads `describe("MATH-003 Multiplies"`, the marker reads
  `@pytest.mark.spec("MATH-003")`, and no other byte of either file changes

#### Scenario: IDS-041 A spec comment above a doc block follows the new ID
- **WHEN** after the IDS-029 setup `feature` has `tests/mult.test.ts` with `// spec: MATH-002`, then
  `/** Multiplies by one. */`, then `it("multiplies", ...)`, and `sj ids rebase --base main` runs
- **THEN** the comment reads `// spec: MATH-003`, and no other byte of the file changes

#### Scenario: IDS-042 A link shared with the base's test is left and named
- **WHEN** `main` has `tests/math.test.ts` with `describe("MATH-002", () => { it("subtracts", ...) })`
  after the fork, `feature` merges `main`, adds `it("multiplies", ...)` inside that `describe`
  for its own `MATH-002 Multiplies`, and `sj ids rebase --base main` runs
- **THEN** `tests/math.test.ts` is byte-identical, and under
  `renumbered MATH-002 to MATH-003 (Multiplies)` it prints the indented line
  `not renumbered: tests/math.test.ts:<line> MATH-002 > multiplies`, and exits 0

#### Scenario: IDS-032 A duplicate after merging the base renumbers the change's copy
- **WHEN** `feature` adds `MATH-002 Multiplies` in open change `mult`, merges `main`, which has
  `MATH-002 Subtracts` in `specs/math/spec.md`, and `sj ids rebase --base main` runs
- **THEN** `changes/mult/specs/math/spec.md` reads `MATH-003 Multiplies`, and
  `specs/math/spec.md` is byte-identical

#### Scenario: IDS-045 A duplicate with a base open change renumbers the branch's copy
- **WHEN** `main` adds open change `sub` with `MATH-002 Subtracts` after the fork, `feature` adds
  open change `mult` with `MATH-002 Multiplies`, `feature` merges `main`, and
  `sj ids rebase --base main` runs
- **THEN** `changes/mult/specs/math/spec.md` reads `MATH-003 Multiplies`, `changes/sub/specs/math/spec.md`
  is byte-identical, and `sj gate --base main` then reports no `duplicate-id` failure

#### Scenario: IDS-033 Several clashes get distinct numbers
- **WHEN** `main` has `MATH-001` to `MATH-003` after the fork, `feature` adds `MATH-002 Multiplies`
  and `MATH-003 Divides` with other text, and `sj ids rebase --base main` runs
- **THEN** it prints `renumbered MATH-002 to MATH-004 (Multiplies)` then
  `renumbered MATH-003 to MATH-005 (Divides)`

#### Scenario: IDS-034 The same scenario on both sides is left alone
- **WHEN** `feature` adds `MATH-002 Subtracts` with the same steps that `main` added after the
  fork, and `sj ids rebase --base main` runs
- **THEN** it prints `0 clashes`, exits 0 and no file changes

#### Scenario: IDS-038 A duplicate inside the branch renumbers only the second copy
- **WHEN** the base tip has no `MATH-005`, open changes `add` and `mult` on `feature` both ADD a
  `MATH-005` scenario with other text, and `sj ids rebase --base main` runs
- **THEN** only the copy that `sj gate`'s `duplicate-id MATH-005` line names second is renumbered,
  to `MATH-006`, and the other copy keeps `MATH-005`

#### Scenario: IDS-039 A MODIFIED copy is never renumbered
- **WHEN** an open change on `feature` has a MODIFIED copy of `MATH-002 Subtracts` with reworded
  steps, so the base tip has `MATH-002` with other text, and `sj ids rebase --base main` runs
- **THEN** it prints `0 clashes`, and the MODIFIED copy still reads `MATH-002`

#### Scenario: IDS-043 A new scenario under a MODIFIED requirement is renumbered
- **WHEN** an open change on `feature` has `## MODIFIED Requirements` › `### Requirement: Math`
  holding a copy of `MATH-001 Adds` and a new `MATH-002 Multiplies`, `main` added `MATH-002
  Subtracts` after the fork, and `sj ids rebase --base main` runs
- **THEN** it prints `renumbered MATH-002 to MATH-003 (Multiplies)`, and the copy still reads
  `MATH-001 Adds`

### Requirement: sj ids rebase --dry-run writes nothing
With `--dry-run`, `sj ids rebase` SHALL print the same lines with `would renumber` in place of
`renumbered`, change no file and write nothing to the ledger, and SHALL exit 1 when there is a
clash and 0 when there is none.

#### Scenario: IDS-035 A dry run lists the renumbers
- **WHEN** `sj ids rebase --base main --dry-run` runs in the IDS-029 setup
- **THEN** it prints `would renumber MATH-002 to MATH-003 (Multiplies)`, exits 1, and no file
  under the project or `.specjutsu/ledger/` changes

### Requirement: sj ids rebase refuses what it can't renumber safely
`sj ids rebase` SHALL exit 2 and change no file when `<ref>` names no commit, when a git
merge, rebase, cherry-pick, revert or `git am` is in progress (its scenarios would look like the branch's own), or when the
branch's side of a clash is not in an open change, such as a scenario already archived into
`specs/`. The message SHALL name the ID and its file, and say to renumber it by hand. An operation in
progress SHALL be named as git names it: `git am` stopping on a patch is not called a rebase.

#### Scenario: IDS-036 An unknown base is refused
- **WHEN** `sj ids rebase --base no-such-branch` runs
- **THEN** it exits 2 naming `no-such-branch`, and no file changes

#### Scenario: IDS-037 A clash outside an open change is refused
- **WHEN** `feature` has archived its change, so `MATH-002 Multiplies` is in
  `specs/math/spec.md`, `main` has `MATH-002 Subtracts`, and `sj ids rebase --base main` runs
- **THEN** it exits 2 naming `MATH-002` and `specs/math/spec.md` and saying to renumber it by
  hand, and no file changes

#### Scenario: IDS-044 A merge in progress is refused
- **WHEN** `feature` runs `git merge main` and stops on a conflict, so the merge is not committed,
  and `sj ids rebase --base main` runs
- **THEN** it exits 2 saying a merge is in progress and to commit or abort it first, and no file
  changes

#### Scenario: IDS-046 A rebase in progress is refused
- **WHEN** `feature` runs `git rebase main` and stops on a conflict, and `sj ids rebase --base main`
  runs
- **THEN** it exits 2 saying a rebase is in progress and to commit or abort it first, and no file
  changes

#### Scenario: IDS-058 A cherry-pick in progress is refused
- **WHEN** `feature` runs `git cherry-pick` of `main`'s commit that took `MATH-002 Subtracts` and
  stops on a conflict, and `sj ids rebase --base main` runs
- **THEN** it exits 2 saying a cherry-pick is in progress and to commit or abort it first, and no
  file changes

#### Scenario: IDS-059 A revert in progress is refused
- **WHEN** `feature` runs `git revert` of a commit and stops on a conflict, so `REVERT_HEAD` exists,
  and `sj ids rebase --base main` runs
- **THEN** it exits 2 saying a revert is in progress and to commit or abort it first, and no file
  changes

#### Scenario: IDS-060 A git am in progress is named as such
- **WHEN** `feature` runs `git am` of a patch made from `main`'s commit and it stops on a conflict,
  and `sj ids rebase --base main` runs
- **THEN** it exits 2 saying a `git am` is in progress and to commit or abort it first, does not
  call it a rebase, and no file changes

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

### Requirement: Reservations are released when a change is done
`sj ids release <change>` SHALL drop every reservation of `<change>` and print
`released <n> reserved IDs for <change>`. `sj spec archive <change>` SHALL do the same. IDs already
written into specs stay used. When the release fails after an archive, the archive SHALL still
succeed, with a warning naming the change and the `sj ids release` command to run.

#### Scenario: IDS-055 Release drops a change's reservations
- **WHEN** `add-login` holds AUTH-005..007 and `sj ids release add-login` runs
- **THEN** it prints `released 3 reserved IDs for add-login` and the next free AUTH number is 5 again when no spec uses 5..7

#### Scenario: IDS-056 Archiving releases the unused reservations
- **WHEN** `add-login` holds AUTH-005..007, its specs use AUTH-005..006, and `sj spec archive add-login` runs
- **THEN** `.specjutsu/ids.json` holds nothing for `add-login` and the next free AUTH number is 7

#### Scenario: IDS-048 A failed release doesn't fail the archive
- **WHEN** `.specjutsu/ids.json` is not valid JSON and `sj spec archive add-login` runs on a change whose tasks are all done
- **THEN** it exits 0, the change is in `changes/archive/`, and stderr has `could not release reserved IDs for add-login` and `sj ids release add-login`

### Requirement: The local folder is never committed
The first time sj writes to `.specjutsu/` of a repository it SHALL create `.specjutsu/.gitignore`
holding `*`, and it SHALL leave an existing `.specjutsu/.gitignore` as it is.

#### Scenario: IDS-057 The local folder ignores itself
- **WHEN** a repository has no `.specjutsu/` folder and `sj ids reserve add-login AUTH 1` runs
- **THEN** `.specjutsu/.gitignore` holds `*` and `git status --porcelain` prints nothing for `.specjutsu/`

### Requirement: sj ids rebase names the mentions it leaves
For each renumber, `sj ids rebase` SHALL print an indented line `still names <OLD>: <file>:<line>`
for every line that names the old ID as a whole word once its edits are made, in the project's UTF-8
text files that git tracks or would track (untracked and not ignored), ordered by file, then line. It
SHALL NOT list a line that the same file holds at the tip of `<ref>`, which is the base's own
mention, nor any line of specjutsu's own files, `.specjutsu/ledger/` and the coverage map, which
name old IDs by design. It SHALL leave the listed lines unchanged, and they SHALL NOT change the
exit code.

#### Scenario: IDS-061 A source comment that still names the old ID is listed
- **WHEN** after the IDS-029 setup `main` has `src/sub.rs` whose line 1 is `// Subtracts (MATH-002).`,
  `feature` has merged `main` and has `src/mult.rs` whose line 1 is `// Multiplies (MATH-002).` and
  line 2 is `// Not MATH-0021.`, git doesn't ignore `.specjutsu/ledger/old.jsonl`, whose line 1 names
  `MATH-002`, and `sj ids rebase --base main` runs
- **THEN** under `renumbered MATH-002 to MATH-003 (Multiplies)` it prints the indented line
  `still names MATH-002: src/mult.rs:1`, prints no other `still names` line, leaves all three
  files byte-identical and exits 0

### Requirement: sj ids rebase carries an approval over a renumber
When `sj ids rebase` renumbers a scenario of a change that has an `approval` file, it SHALL
rename that scenario's line in the approval to the new ID, keeping its hash and the
`approved` date, so the renumber alone does not make the change `spec-changed`. `--dry-run`
SHALL leave the approval untouched.

#### Scenario: IDS-062 A renumbered scenario stays approved
- **WHEN** change `mult` on `feature` is approved with `MATH-002 <hash>`, `main` took
  `MATH-002` after the fork, and `sj ids rebase --base main` renumbers it to `MATH-003`
- **THEN** the approval of `mult` holds `MATH-003 <the same hash>` and no `MATH-002` line,
  it lists `changes/mult/approval` among the changed files, and `sj verify` prints no
  `spec-changed` line for `mult`

### Requirement: sj ids rebase keeps the bytes of a test file that isn't UTF-8
When a test linked to a renumbered ID is in a file that isn't valid UTF-8, `sj ids rebase` SHALL
rewrite the link there as in any other test file, and change no other byte of the file.

#### Scenario: IDS-063 A test in a file that isn't UTF-8 follows its new ID
- **WHEN** after the IDS-029 setup `feature`'s test of `MATH-002 Multiplies` is in `tests/mult.rs`, which has a comment with the byte E9 before the test `math_002_multiplies`, a comment `// Not MATH-002's sum.` that is no link, and one with a U+FFFD in valid UTF-8 followed by the bytes FC and E8 after it, and `sj ids rebase --base main` runs
- **THEN** it exits 0 and lists `tests/mult.rs` under the renumber, and the file differs from before only in `math_002_multiplies` being `math_003_multiplies`, and no `still names` line lists it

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
