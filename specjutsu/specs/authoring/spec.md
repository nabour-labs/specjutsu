# authoring Specification

## Purpose
Create, check and archive spec changes from the command line, so a project needs no other spec tool to run a spec-driven workflow.

## Requirements

### Requirement: sj spec new scaffolds a change
`sj spec new <change>` SHALL create `<spec_root>/changes/<change>/` with `proposal.md`, `design.md`, `tasks.md` and an empty `specs/` directory, each from a template; with `--small` it creates no `design.md` (SPEC-103). `<change>` MUST be kebab-case. It SHALL refuse an existing change name, and print the created path and the next free ID for every prefix in use.

#### Scenario: SPEC-001 A new change is scaffolded
- **WHEN** `sj spec new add-oauth-login` runs and AUTH-001…AUTH-004 exist
- **THEN** the change folder holds the three templates and `specs/`, and the output names the folder and `next AUTH-005`

#### Scenario: SPEC-002 Bad or duplicate names are refused
- **WHEN** `sj spec new Add_OAuth` runs, or `sj spec new add-oauth-login` runs a second time
- **THEN** nothing is created and it exits 2 with the reason

### Requirement: sj spec list shows open changes
`sj spec list` SHALL print one line per open change: its name, checked and total tasks, and the number of scenarios it adds or modifies. `--json` SHALL print the same data.

#### Scenario: SPEC-003 List shows progress
- **WHEN** change `add-oauth-login` has 3 of 7 tasks checked and adds 4 scenarios
- **THEN** `sj spec list` prints `add-oauth-login  3/7 tasks  4 scenarios`

### Requirement: sj spec validate checks structure
`sj spec validate` SHALL report, with file and line: a `#### Scenario:` without an ID, a duplicate ID, a scenario with no `WHEN` or no `THEN` step, a requirement with no scenario or no `SHALL`/`MUST`, a delta file whose requirements are outside `## ADDED|MODIFIED|REMOVED|RENAMED Requirements`, a REMOVED requirement without `**Reason**` and `**Migration**`, a MODIFIED or REMOVED requirement whose name matches no requirement in `specs/`, and a task line that names no scenario ID and is not marked `(no-scenario: <reason>)`, except a task whose text after the checkbox is a line of its change's `legacy-tasks.txt`. It SHALL exit 0 when clean and 1 otherwise. `--strict` SHALL also fail on warnings.

#### Scenario: SPEC-004 A scenario without THEN is reported
- **WHEN** a delta scenario AUTH-005 has a WHEN line and no THEN line
- **THEN** validate prints `AUTH-005 has no THEN step (<file>:<line>)` and exits 1

#### Scenario: SPEC-005 MODIFIED must name an existing requirement
- **WHEN** a delta has `## MODIFIED Requirements` › `### Requirement: Login flow` and `specs/auth/spec.md` has no requirement named `Login flow`
- **THEN** validate reports `MODIFIED requirement not found: Login flow`

#### Scenario: SPEC-006 A task without a scenario ID is reported
- **WHEN** `tasks.md` has `- [ ] 2.1 Wire up the router` with no ID and no `(no-scenario: …)` marker
- **THEN** validate reports that task with its line

#### Scenario: SPEC-120 A legacy task is skipped and a new one is not
- **WHEN** a change's `legacy-tasks.txt`, with CRLF line endings, holds the line `T001 Set up`, and its `tasks.md` has `- [x] T001 Set up` and `- [ ] T002 Wire up the router`
- **THEN** validate reports `task names no scenario: T002 Wire up the router` with its line, and nothing for `T001`
- **AND** `- [ ] T001 Set up the router`, a reworded copy, is reported as `task names no scenario: T001 Set up the router`
- **AND** with `- [x] T001 Set up` as the only task, `sj spec approve <change>` records the approval

### Requirement: sj spec check finds gaps between spec and tasks
`sj spec check <change>` SHALL report every scenario the change adds or modifies that no task names, except a scenario marked `[keep]`, every task naming an ID the change and `specs/` do not define, and every `[NEEDS CLARIFICATION: <question>]` marker in the change's files. It SHALL exit 0 when there are none and 1 otherwise.

#### Scenario: SPEC-007 An uncovered scenario and an open question are reported
- **WHEN** the change adds AUTH-005 and AUTH-006, tasks name only AUTH-005, and `proposal.md` contains `[NEEDS CLARIFICATION: token lifetime?]`
- **THEN** check prints `uncovered AUTH-006` and `clarify token lifetime? (proposal.md:<line>)` and exits 1

#### Scenario: SPEC-085 A keep scenario no task names is not uncovered
- **WHEN** the change modifies AUTH-005 and marks AUTH-006 `[keep]`, and tasks name only AUTH-005
- **THEN** `sj spec check` prints no `uncovered` line, and `sj verify` prints no `uncovered AUTH-006` line

### Requirement: sj spec archive applies the delta and moves the change
`sj spec archive <change>` SHALL, in this order: refuse with exit 1 if validate's checks other than the merge (SPEC-081) fail or any task is unchecked, unless `--force`. Then apply the delta to `<spec_root>/specs/<capability>/spec.md`: ADDED requirements are appended, MODIFIED ones replace the requirement of the same name, REMOVED ones are deleted, and RENAMED ones change the name. A delta that doesn't merge SHALL stop the run with exit 2 before anything is written. A new capability's spec is created with the delta's `## Purpose`. Finally, move the change to `changes/archive/<YYYY-MM-DD>-<change>/`. Except that `[keep]` is dropped (SPEC-043, SPEC-080) and a reworded or newly identified scenario is accepted (SPEC-078, SPEC-079), the merged file SHALL be what `openspec archive` writes: LF line endings, one blank line between requirement blocks, and runs of blank lines outside fenced code collapsed to one. A spec already in that layout SHALL keep every byte outside the edited requirement blocks.

#### Scenario: SPEC-008 Archive merges all four delta kinds
- **WHEN** a change adds requirement `Refresh`, modifies `Login`, removes `Legacy token` and renames `Logout` to `Sign out` in capability `auth`
- **THEN** `specs/auth/spec.md` has `Refresh` appended, `Login` replaced, `Legacy token` gone and `Sign out` in place of `Logout`, and the change folder is under `changes/archive/` with today's date

#### Scenario: SPEC-009 Archive refuses open tasks
- **WHEN** `sj spec archive add-oauth-login` runs with 1 unchecked task
- **THEN** nothing changes and it exits 1 naming the open task

#### Scenario: SPEC-010 A new capability gets its Purpose
- **WHEN** a change adds capability `billing` whose delta starts with `## Purpose` text
- **THEN** archive creates `specs/billing/spec.md` with that Purpose and the added requirements

#### Scenario: SPEC-011 An archived OpenSpec change is readable unchanged
- **WHEN** a change created by OpenSpec (with `.openspec.yaml`) is archived by `sj spec archive`
- **THEN** the result matches what `openspec archive` produces for the same input, ignoring the metadata file

### Requirement: sj spec check keeps inline code in open questions
`sj spec check <change>` SHALL print each `clarify` question with the text of its inline-code spans intact. A marker that itself starts inside an inline-code span SHALL still be ignored.

#### Scenario: SPEC-012 Clarify questions keep their inline code
- **WHEN** `design.md` contains a clarify marker whose question is "do `PreToolUse` hooks fire for `apply_patch` file edits?"
- **THEN** check prints `clarify do PreToolUse hooks fire for apply_patch file edits? (design.md:<line>)`, with the inline code text kept (backticks may be kept)

### Requirement: Templates can be overridden per project
`sj templates` SHALL list each template (`proposal.md`, `design.md`, `tasks.md`, `spec.md`) with the path it resolves to: `<spec_root>/templates/<name>` when that file exists, otherwise `built-in:<name>`. `sj spec new` and `sj instructions` SHALL use the same resolution. `--json` SHALL print an array of objects with `name`, `path` and `source` (`project` or `built-in`).

#### Scenario: SPEC-034 Templates list built-ins by default
- **WHEN** `<spec_root>/templates/` does not exist
- **THEN** `sj templates` prints four lines, each naming a template and `built-in:<name>`

#### Scenario: SPEC-035 A project template wins and is used by sj spec new
- **WHEN** `openspec/templates/proposal.md` exists with the heading `## Problem`
- **THEN** `sj templates` lists `proposal.md  openspec/templates/proposal.md`, and `sj spec new add-x` writes a `proposal.md` starting with `## Problem`

#### Scenario: SPEC-036 JSON templates name their source
- **WHEN** only `openspec/templates/tasks.md` is overridden and `sj templates --json` runs
- **THEN** the `tasks.md` entry has `source` = `project` and the other three have `source` = `built-in`

### Requirement: sj spec show prints one spec, change or scenario
`sj spec show <item>` SHALL resolve `<item>` in this order: a scenario ID, an open change name, an archived change (by its `changes/archive/` folder name, or by its bare change name when exactly one archived change has it), a capability name. An archived change SHALL print as an open one does, with `archived <YYYY-MM-DD>` in place of the task count; a bare name matching several archived changes SHALL exit 1 and list their folder names. For a capability it SHALL print `<spec_root>/specs/<capability>/spec.md` as it is on disk. For a change it SHALL print the proposal, each delta file under a header naming its capability, and the change's checked and total tasks. For a scenario it SHALL print the capability, the requirement name and its SHALL sentence, the scenario's steps, each mapped test as `<file>:<line> <name>`, and the latest ledger result with whether red-before-green is proven. `--json` SHALL print the same data as one JSON object with a `kind` field of `capability`, `change` or `scenario`. When `<item>` matches nothing, it SHALL exit 1 and list up to 3 known names or IDs whose edit distance is lowest. Scenarios in an open change's delta SHALL be found as well as those in `specs/`.

#### Scenario: SPEC-013 Show a scenario with its evidence
- **WHEN** AUTH-003 is in `specs/auth/spec.md`, test `auth_003_rejects_expired_token` at `tests/auth.rs:12` names it, and the ledger shows a failed then a passed run
- **THEN** `sj spec show AUTH-003` prints the requirement name, the WHEN and THEN lines, `tests/auth.rs:12 auth_003_rejects_expired_token` and `latest passed, red-before-green proven`, and exits 0

#### Scenario: SPEC-014 Show a change
- **WHEN** open change `add-oauth-login` has a proposal, a delta for `auth` and 3 of 7 tasks checked
- **THEN** `sj spec show add-oauth-login` prints the proposal text, a header naming `auth` followed by that delta, and `3/7 tasks`

#### Scenario: SPEC-015 Show a capability byte for byte
- **WHEN** `specs/auth/spec.md` exists and no change or scenario ID is named `auth`
- **THEN** `sj spec show auth` prints that file's contents unchanged

#### Scenario: SPEC-016 JSON names the kind
- **WHEN** `sj spec show AUTH-003 --json` runs
- **THEN** stdout is one JSON object with `"kind": "scenario"`, `"id": "AUTH-003"`, a `tests` array and a `latest` field

#### Scenario: SPEC-017 Unknown item suggests near matches
- **WHEN** capabilities `auth` and `audit` exist and `sj spec show aut` runs
- **THEN** it exits 1 and the output names `auth` and `audit` as suggestions

#### Scenario: SPEC-018 A scenario in an open change is found
- **WHEN** AUTH-009 exists only in `changes/add-oauth-login/specs/auth/spec.md` and has no test
- **THEN** `sj spec show AUTH-009` prints its steps, names the change `add-oauth-login`, and reports `untested`

#### Scenario: SPEC-019 Show an archived change by name
- **WHEN** `changes/archive/2026-11-18-audit-checks/` exists, no open change is named `audit-checks`, and `sj spec show audit-checks` runs
- **THEN** it prints that change's proposal and deltas with `archived 2026-11-18`, and `sj spec show 2026-11-18-audit-checks` prints the same

### Requirement: sj spec archive archives several changes at once
`sj spec archive` SHALL accept one or more change names, or `--all-done` for every open change whose tasks are all checked. It SHALL validate every named change and check every precondition of the single-change archive before writing anything; if any change fails, it SHALL archive none, name each failing change with its reason, and exit 1. Changes SHALL be applied in the order given (alphabetical for `--all-done`). Two changes in one run that MODIFY, REMOVE or RENAME the same requirement in the same capability SHALL be refused, naming both changes and the requirement. `--all-done` with no finished change SHALL print `nothing to archive` and exit 0.

#### Scenario: SPEC-030 Archive several finished changes
- **WHEN** `sj spec archive add-login add-refresh` runs and both changes validate with all tasks checked
- **THEN** both deltas are merged into `specs/`, both folders move to `changes/archive/` with today's date, and it exits 0

#### Scenario: SPEC-031 One failing change archives nothing
- **WHEN** `sj spec archive add-login add-refresh` runs and `add-refresh` has 1 unchecked task
- **THEN** no file under `specs/` or `changes/` changes, the output names `add-refresh` and its open task, and it exits 1

#### Scenario: SPEC-032 Two changes editing one requirement are refused
- **WHEN** `add-login` and `add-sso` both have `## MODIFIED Requirements` › `### Requirement: Login flow` in capability `auth` and are archived in one run
- **THEN** nothing changes, the output names `add-login`, `add-sso` and `auth: Login flow`, and it exits 1

#### Scenario: SPEC-033 All-done archives only finished changes
- **WHEN** `sj spec archive --all-done` runs with 3 open changes, of which `add-login` and `add-refresh` have every task checked and `add-sso` has 2 unchecked tasks
- **THEN** `add-login` and `add-refresh` are archived, `add-sso` stays open, and the output lists the two archived changes

### Requirement: Scenario headings may carry a keep marker
The spec parser SHALL accept `[keep]` or `[assumed]` between a scenario's ID and its name,
and MUST store it on the scenario as `keep` or `assumed`. Any other bracketed word in that
position SHALL be a validation error naming the file and line.

#### Scenario: SPEC-038 [keep] A keep marker is parsed
- **WHEN** a delta spec contains `#### Scenario: PAY-012 [keep] Refunds under $100 auto-approve`
- **THEN** `sj spec show PAY-012 --json` reports `"keep": true` and the name `Refunds under $100 auto-approve`

#### Scenario: SPEC-039 [keep] An unknown marker is rejected
- **WHEN** a delta spec contains `#### Scenario: PAY-013 [maybe] Partial refunds`
- **THEN** `sj spec validate` exits 1 with `unknown scenario marker [maybe]` and the file and line

#### Scenario: SPEC-075 An assumed marker is parsed
- **WHEN** a delta spec contains `#### Scenario: MYOS-003 [assumed] Feed lists items by SKU`
- **THEN** `sj spec validate` reports no problem, and `sj spec show MYOS-003 --json` reports `"assumed": true`, `"keep": false` and the name `Feed lists items by SKU`

### Requirement: sj spec new can scaffold a bug fix
`sj spec new <name> --bug` SHALL write a proposal.md with `## Current Behaviour`,
`## Expected Behaviour` and `## Unchanged Behaviour` sections and a `Kind: bug` line. A change
is a bug change when its proposal.md has that line.

#### Scenario: SPEC-040 A bugfix change is scaffolded
- **WHEN** the user runs `sj spec new fix-refund-rounding --bug`
- **THEN** `openspec/changes/fix-refund-rounding/proposal.md` has the three behaviour sections and the line `Kind: bug`

### Requirement: Bugfix changes are checked for a reproduction and a keep scenario
For a bug change, `sj spec check` SHALL warn when it has no keep scenario and
SHALL report an error when it has no normal (non-keep) scenario to reproduce the bug.

#### Scenario: SPEC-041 A bugfix with no keep scenario is warned about
- **WHEN** a bug change has one normal scenario and no keep scenario
- **THEN** `sj spec check` prints `warn    bug change has no [keep] scenario; add one for behaviour that must not change` and exits 0

#### Scenario: SPEC-042 A bugfix with only keep scenarios is an error
- **WHEN** a bug change has keep scenarios only
- **THEN** `sj spec check` exits 1 with `fail    bug change has no reproduction scenario`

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

### Requirement: sj spec infer is a dry run unless asked to write
`sj spec infer <path>...` SHALL select the untraced tests in suite files under the given paths:
tests with no scenario ID in their name, titles, `spec:` comment or `@pytest.mark.spec` marker.
It SHALL print one line per selected test, `<ID> <heading>  (<file>:<line>)`, then a count line,
and SHALL write nothing. Paths resolve against `--root`, or are absolute.

#### Scenario: SPEC-048 A dry run lists the drafts and writes nothing
- **WHEN** `tests/refunds.rs` has untraced tests `refund_under_100_auto_approves` and `refund_over_limit_needs_review`, and `sj spec infer tests/refunds.rs --capability refunds` runs
- **THEN** it prints `REFUNDS-001 [keep] Refund under 100 auto approves  (tests/refunds.rs:<line>)`, a line for REFUNDS-002, and `2 tests drafted`, and `git status` shows no change

#### Scenario: SPEC-049 A target with no untraced test is refused
- **WHEN** every test under `tests/billing/` already carries a scenario ID, and `sj spec infer tests/billing` runs
- **THEN** it exits 2 with `no untraced tests under tests/billing` and writes nothing

### Requirement: sj spec infer --write drafts a change of keep scenarios
With `--write`, `sj spec infer` SHALL create `<spec_root>/changes/<change>/`, where `<change>` is
`--change` or `infer-<capability>`, holding `proposal.md`, `tasks.md` and
`specs/<capability>/spec.md`. The delta SHALL have one `## ADDED Requirements` requirement per
test file, named after the file's stem in words and stating that the system SHALL keep the
behaviour that file tests, and one `[keep]` scenario per selected test. When that name is empty,
or matches another requirement in the delta, in `specs/<capability>/spec.md`, or in an open
change's `specs/<capability>/spec.md`, the requirement
SHALL be named after the file's root-relative path in words, extensions included, instead; if that name is taken too,
the run SHALL stop with exit 2 before writing. When `specs/<capability>/spec.md` exists or an open
change already adds that capability, the proposal SHALL list it under Modified Capabilities,
otherwise under New Capabilities.
On any error while writing, no part of the change folder SHALL be left behind. `tasks.md` SHALL have one task per
requirement naming its scenario IDs. It SHALL refuse with exit 2 and write nothing when the change
folder already exists.

#### Scenario: SPEC-050 Writing creates a change that validates
- **WHEN** `sj spec infer tests/refunds.rs --capability refunds --write` runs on the two tests above
- **THEN** `changes/infer-refunds/specs/refunds/spec.md` has one requirement with scenarios `REFUNDS-001 [keep]` and `REFUNDS-002 [keep]`, `tasks.md` has `(REFUNDS-001..002)`, and `sj spec validate infer-refunds` exits 0

#### Scenario: SPEC-051 An existing change folder is refused
- **WHEN** `changes/infer-refunds/` exists and the same `--write` runs again
- **THEN** it exits 2 with `change infer-refunds already exists`, and no spec or test file changes

#### Scenario: SPEC-065 Test files with the same stem get distinct requirements
- **WHEN** `tests/a/refunds.rs` and `tests/b/refunds.rs` each hold an untraced test and `sj spec infer tests/a tests/b --capability dup --write` runs
- **THEN** the delta has requirements `Tests a refunds rs` and `Tests b refunds rs`, and `sj spec archive infer-dup --force` succeeds; likewise `tests/cart.test.ts` and `tests/cart.spec.ts` in one folder get `Tests cart test ts` and `Tests cart spec ts`

#### Scenario: SPEC-066 Drafts for an existing capability modify it without clashing
- **WHEN** `specs/refunds/spec.md` has `### Requirement: Refunds` with REFUNDS-001, `tests/refunds.rs` holds one untraced test, and `sj spec infer tests/refunds.rs --capability refunds --write` runs
- **THEN** the draft is REFUNDS-002 under `### Requirement: Tests refunds rs`, the proposal lists `refunds` under Modified Capabilities, and `sj spec archive infer-refunds --force` succeeds

#### Scenario: SPEC-069 A second run on the same capability does not clash with an open change
- **WHEN** `sj spec infer tests/one --capability shop --change one --write` has added `### Requirement: Cart` for `tests/one/cart.rs`, and `sj spec infer tests/two --capability shop --change two --write` runs for `tests/two/cart.rs`
- **THEN** change `two` names its requirement `Tests two cart rs` and lists `shop` under Modified Capabilities, and `sj spec archive one --force` followed by `sj spec archive two --force` both succeed

### Requirement: Inferred headings come from the test name
The scenario name SHALL be the test's name made into words: a leading `test` word dropped (`test_`,
or `test` followed by an upper-case letter, never `test` inside a longer word),
`_` and `-` turned into spaces, the first letter upper-cased. When nothing is left after the
`test` word is dropped, the heading SHALL be `Test`. A pytest `Class::func` (or
`Outer::Inner::func`) SHALL become each class name, in order, with a leading `Test` word dropped
by the same rule, followed by the function's words. A JS or TS test SHALL be named by its own
title, without the titles of the groups around it, unless another selected test in the same
file would then get the same heading; those tests SHALL keep every title, joined with a space.
In JS and TS titles, `it.each`/`test.each` placeholders SHALL become words: `%s`, `%d`, `%i`,
`%f`, `%j`, `%o`, `%O`, `%p` and `%c` become `value`, `%#` becomes `case`, `%%` becomes `%`,
and `$name` or `$a.b` becomes its key's words (`name`, `a b`).

#### Scenario: SPEC-052 Names from Rust, pytest and JS become headings
- **WHEN** the selected tests are Rust `refund_under_100_auto_approves`, pytest `TestRefunds::test_partial_refund`, JS `Refunds > auto-approves under $100`, Rust `testimony_is_recorded`, pytest `TestimonyRecords::test_saved`, pytest `TestOuter::TestInner::test_x`, and Rust `test_`
- **THEN** their headings are `Refund under 100 auto approves`, `Refunds partial refund`, `Auto-approves under $100`, `Testimony is recorded`, `TestimonyRecords saved`, `Outer Inner x` and `Test`

#### Scenario: SPEC-086 Group titles stay only to tell tests apart
- **WHEN** one JS file holds untraced tests `Cart > adds an item`, `Wishlist > adds an item`, `Cart > empties` and `Identity verification (SPEC 4.11) > T08: rejects expired`, and `sj spec infer` runs on it
- **THEN** their headings are `Cart adds an item`, `Wishlist adds an item`, `Empties` and `T08: rejects expired`

#### Scenario: SPEC-087 Each placeholders become words
- **WHEN** the selected JS tests are `NormalizeCode %s → %s`, `adds $a and $b.total` and `row %# rounds 5%%`
- **THEN** their headings are `NormalizeCode value → value`, `Adds a and b total` and `Row case rounds 5%`

### Requirement: Inferred scenario bodies ask for the behaviour
Each drafted scenario's WHEN SHALL read `the test runs` followed by the last two statements
before the test's first assertion, each as inline code, joined with `, then `. Its THEN SHALL be
the test's assertions as sentences joined with `, ` and a final `, and `; when there are more
than three, the first three joined with `, ` followed by `, and <n> more checks`: `assert_eq!(a, b)`, `self.assertEqual(a, b)` and
`assert a == b` as `` `a` equals `b` ``; `assert_ne!` and `!=` as `` `a` does not equal `b` ``;
`assert!(x)` and `assert x` as `` `x` is true ``, `assert!(!x)` and `assert not x` as
`` `x` is false ``; `expect(a).<matcher>(b)` as `` `a` <matcher words> `b` `` (`toBe` → `is`,
`toHaveLength` → `has length`, `.not.toContain` → `does not contain`); `with pytest.raises(E)` as
`` it raises `E` ``; any other assertion as its statement in inline code. A test whose body
sits on its declaration line (`it('x', () => expect(a).toBe(1))`, `fn x() { assert!(y); }`)
SHALL be read from the text after its opening brace or arrow on that line. A step with
nothing to draft from SHALL instead be
`[NEEDS CLARIFICATION: <what the test sets up | what the test checks> — see <file>:<line>]`.
Every drafted scenario SHALL end with the line
`- [NEEDS CLARIFICATION: confirm the drafted steps — see <file>:<line>]`, so `sj spec check`
reports it until a reader removes it. With `--write`, `<line>` SHALL be the test's
line after the spec comments are inserted, and the lines `--write` prints SHALL use the same lines.
The drafted `proposal.md` SHALL NOT contain the text `NEEDS CLARIFICATION`.

#### Scenario: SPEC-053 Check reports the drafted markers
- **WHEN** `sj spec check infer-refunds` runs on the change written above, whose tests each set up a value and assert on it
- **THEN** it prints one `clarify` line per scenario, each naming `tests/refunds.rs:<line>`, and exits 1

#### Scenario: SPEC-067 Markers point at the test after the comments shift it
- **WHEN** `tests/refunds.rs` declares `fn refund_under_100_auto_approves` on line 2 and `fn refund_over_limit_needs_review` on line 5, each preceded by `#[test]`, and `--write` runs
- **THEN** the markers for REFUNDS-001 and REFUNDS-002 name `tests/refunds.rs:3` and `tests/refunds.rs:7`, the lines where those `fn` declarations now are

#### Scenario: SPEC-088 A Rust test's statements and assertions become WHEN and THEN
- **WHEN** `--write` drafts a Rust test whose body is `let shop = Shop::new();`, `let r = shop.refund(50);`, `assert_eq!(r.status, Status::Approved);` and `assert!(r.notified);`
- **THEN** its steps are ``- **WHEN** the test runs `let shop = Shop::new()`, then `let r = shop.refund(50)` ``, ``- **THEN** `r.status` equals `Status::Approved`, and `r.notified` is true`` and `- [NEEDS CLARIFICATION: confirm the drafted steps — see tests/refunds.rs:<line>]`

#### Scenario: SPEC-089 JS expect chains become THEN sentences
- **WHEN** a drafted JS test has `const cart = makeCart([10, 32]);`, `expect(total(cart)).toBe(42);`, `expect(cart.items).not.toContain('x');` and `expect(cart.items).toHaveLength(2);`
- **THEN** its THEN is ``- **THEN** `total(cart)` is `42`, `cart.items` does not contain `'x'`, and `cart.items` has length `2` ``

#### Scenario: SPEC-090 Pytest asserts and raises become THEN sentences
- **WHEN** a drafted pytest test has `order = make_order(100)`, `result = refund(order, 30)`, `assert result == 70`, `assert not order.closed` and `with pytest.raises(ValueError):`
- **THEN** its WHEN is ``- **WHEN** the test runs `order = make_order(100)`, then `result = refund(order, 30)` `` and its THEN is ``- **THEN** `result` equals `70`, `order.closed` is false, and it raises `ValueError` ``

#### Scenario: SPEC-091 A step with nothing to draft from keeps its marker
- **WHEN** one drafted Rust test's body is only `check_invariants();` and another's is only `assert!(ready());`
- **THEN** the first has a drafted WHEN and THEN `[NEEDS CLARIFICATION: what the test checks — see <file>:<line>]`, the second has WHEN `[NEEDS CLARIFICATION: what the test sets up — see <file>:<line>]` and THEN `` `ready()` is true ``, and `sj spec check` prints two `clarify` lines for each

#### Scenario: SPEC-092 The drafted proposal has no open marker
- **WHEN** `sj spec infer tests/refunds.rs --capability refunds --write` runs
- **THEN** `changes/infer-refunds/proposal.md` does not contain `NEEDS CLARIFICATION`, and no `clarify` line from `sj spec check infer-refunds` names `proposal.md`

#### Scenario: SPEC-093 Long assertion lists are cut after three
- **WHEN** a drafted Rust test asserts `assert_eq!(v[0], 0);` through `assert_eq!(v[4], 4);`
- **THEN** its THEN is ``- **THEN** `v[0]` equals `0`, `v[1]` equals `1`, `v[2]` equals `2`, and 2 more checks``

#### Scenario: SPEC-094 A one-line test is drafted from its own line
- **WHEN** a drafted JS test is `it('adds', () => expect(add(1, 2)).toBe(3));`, another is `it('subtracts', () => { const r = sub(3, 1); expect(r).toBe(2); });`, and a Rust test is `fn ready_now() { assert!(ready()); }`
- **THEN** their THEN steps are `` `add(1, 2)` is `3` ``, `` `r` is `2` `` and `` `ready()` is true ``, and the second's WHEN is ``the test runs `const r = sub(3, 1)` ``

### Requirement: sj spec infer links each test with a spec comment
With `--write`, `sj spec infer` SHALL insert `// spec: <ID>` (Rust, JS, TS) or `# spec: <ID>`
(Python) on its own line directly above the test's first attribute, decorator or declaration
line, with that line's indentation. No other byte of the test file SHALL change.

#### Scenario: SPEC-054 Tests gain a spec comment and nothing else
- **WHEN** `--write` drafts REFUNDS-001 for a Rust test preceded by `#[test]` and REFUNDS-003 for a pytest test preceded by `@pytest.mark.slow`
- **THEN** `// spec: REFUNDS-001` sits above `#[test]`, `# spec: REFUNDS-003` sits above the decorator at the same indentation, the diff of each file is that one added line per test, and `sj trace` maps both IDs

### Requirement: Linked and skipped tests are left out
`sj spec infer` SHALL leave out tests that already carry a scenario ID and tests marked skip,
todo or fixme. The count line SHALL be `<N> test(s) drafted`, followed by
`, <L> linked and <S> skipped left out` with either part omitted when its count is 0.

#### Scenario: SPEC-055 A second run drafts nothing new
- **WHEN** `sj spec infer tests/refunds.rs` runs after the `--write` above
- **THEN** it exits 2 with `no untraced tests under tests/refunds.rs`

#### Scenario: SPEC-056 Skipped tests are counted, not drafted
- **WHEN** the target holds three untraced tests, one marked `#[ignore]` and one inside `describe.skip`, and one test linked to an existing scenario by a `spec:` comment
- **THEN** one scenario is drafted and the count line reads `1 test drafted, 1 linked and 2 skipped left out`

### Requirement: Inferred IDs follow the ID rules
The capability SHALL be `--capability`, or else the name of the nearest folder above the test file
that is not `tests`, `test`, `__tests__`, `spec`, `unit`, `integration`, `e2e` or `src` (compared
case-insensitively), in kebab-case. All selected tests SHALL name the same capability: tests whose
folders name different capabilities, or a test with no such folder above it, stop the run with
exit 2 and a hint to pass `--capability`. Its prefix and numbering SHALL follow the `ids` rules: a
configured `[ids.prefixes]` entry wins, then the prefix the capability's existing IDs
use, then its folder name, numbers continue after the capability's current,
open-change and archived IDs, a prefix that collides with another capability's stops the run with
exit 2, and a capability with no letters to make a prefix stops the run with exit 2 as `sj ids`
does. Numbering SHALL also continue after the highest number with that prefix in any scanned
test's name or `spec:` comment, so a drafted ID never matches an ID a test already carries. A
selected test whose name already carries an ID with the capability's prefix SHALL be drafted under
that ID when no other scanned test carries it and no current, open-change or archived scenario has
ever used it; otherwise the run SHALL stop with exit 2 before writing, naming the test and the ID
and asking for the test to be renamed. Drafts SHALL be listed in file order. A
`--capability` value that is not kebab-case SHALL stop the run with exit 2 before anything is
written.

#### Scenario: SPEC-057 An existing capability keeps its prefix and numbering
- **WHEN** `specjutsu.toml` maps `billing = "BILL"`, `specs/billing/spec.md` ends at BILL-014, an archived change used BILL-015, and `sj spec infer tests/invoices.rs --capability billing` runs
- **THEN** the first draft is `BILL-016`

#### Scenario: SPEC-058 The capability is taken from the folder
- **WHEN** `sj spec infer packages/checkout/tests/cart.test.ts` runs without `--capability`
- **THEN** the drafts use capability `checkout` and prefix `CHECKOUT`

#### Scenario: SPEC-061 Test folders are skipped and the name is kebab-cased
- **WHEN** `sj spec infer packages/CartItems/Tests/unit/cart.test.ts` runs without `--capability`
- **THEN** the capability is `cart-items` and the first draft is `CARTITEMS-001`

#### Scenario: SPEC-059 A colliding prefix stops the run
- **WHEN** `specjutsu.toml` maps `payments = "PAY"`, `specs/payments/spec.md` has PAY-001, and `sj spec infer tests/pay --capability pay` runs, whose derived prefix is also `PAY`
- **THEN** it exits 2 naming both capabilities and the prefix, and writes nothing

#### Scenario: SPEC-062 Tests in different capability folders need --capability
- **WHEN** `sj spec infer packages/cart packages/orders` runs without `--capability`, and both folders hold untraced tests
- **THEN** it exits 2 with `the tests' folders name capabilities cart, orders; pass --capability to pick one`, and writes nothing

#### Scenario: SPEC-063 A test with no capability folder needs --capability
- **WHEN** `sj spec infer tests/top.rs` runs without `--capability`
- **THEN** it exits 2 with `tests/top.rs is in no capability folder; pass --capability`, and writes nothing

#### Scenario: SPEC-068 Drafted IDs skip numbers tests already carry
- **WHEN** no `billing` spec exists, `tests/billing.rs` has `fn billing_007_named_early()` and an untraced `fn counts_invoices()`, and `sj spec infer tests/billing.rs --capability billing` runs
- **THEN** `billing_007_named_early` is drafted as `BILLING-007` and `counts_invoices` as `BILLING-008`, in that order

#### Scenario: SPEC-071 A name ID that is shared or was used before is refused
- **WHEN** `tests/billing.rs` has `fn billing_007_inside()` and `tests/other.rs` has `fn billing_007_outside()`, and `sj spec infer tests/billing.rs --capability billing` runs; or an archived change once added BILLING-015 and `tests/billing.rs` has `fn billing_015_revived()`
- **THEN** it exits 2 naming the test and the ID (`BILLING-007` or `BILLING-015`) and asking for the test to be renamed, and writes nothing

#### Scenario: SPEC-070 A capability that is not kebab-case is refused
- **WHEN** `sj spec infer tests/x.rs --capability ../../oops --write` runs, or `--capability "Billing Stuff"`
- **THEN** it exits 2 with ``capability `<value>` must be kebab-case``, and writes nothing

#### Scenario: SPEC-064 A capability with no letters is refused
- **WHEN** `sj spec infer tests/x.rs --capability 2024` runs
- **THEN** it exits 2 with ``capability `2024` has no letters to make a prefix; map it in [ids.prefixes]``, and writes nothing

#### Scenario: SPEC-083 An unmapped capability keeps the prefix its IDs use
- **WHEN** there is no `[ids.prefixes]` entry for `authoring`, `specs/authoring/spec.md` ends at SPEC-012, and `sj spec infer tests/authoring.rs --capability authoring` runs
- **THEN** the first draft is `SPEC-013`, not `AUTHORING-001`

#### Scenario: SPEC-084 An inferred capability cannot take a reused prefix
- **WHEN** every scenario in `specs/skills/spec.md` has an ID (SKILL-001), neither `skills` nor `skill` is in `[ids.prefixes]`, and `sj spec infer tests/skill.rs --capability skill` runs, whose derived prefix is `SKILL`
- **THEN** it exits 2 naming `skill`, `skills` and the prefix, and writes nothing

### Requirement: An inferred change passes the gate as keep
Once its markers are replaced, a change written by `sj spec infer` SHALL pass `sj gate` with every
scenario's evidence `green:keep`, because each test passes on base and at head and only gained a
comment.

#### Scenario: SPEC-060 The filled-in change passes the gate
- **WHEN** the markers in `infer-refunds` are replaced with WHEN/THEN text and `sj gate --base main` runs on the branch
- **THEN** the gate passes with REFUNDS-001 and REFUNDS-002 as `green:keep`

### Requirement: A FOR ALL step marks a property scenario
The spec parser SHALL accept a `- **FOR ALL** <inputs>` step in a scenario and MUST store
the scenario as a property. `sj spec show <ID>` SHALL print the FOR ALL step with the other
steps, and `sj spec show <ID> --json` SHALL report `"property": true` for a property
scenario and `"property": false` for any other.

#### Scenario: SPEC-072 A FOR ALL step is parsed
- **WHEN** a delta spec has `#### Scenario: PAY-020 Refund never exceeds the charge` with the steps `- **FOR ALL** charges and refund requests`, `- **WHEN** a refund is issued` and `- **THEN** the refunded total is at most the charge`
- **THEN** `sj spec show PAY-020 --json` reports `"property": true` and lists `FOR ALL charges and refund requests` as the first step

### Requirement: The FOR ALL step comes before WHEN
`sj spec validate` SHALL report a scenario whose FOR ALL step comes after its first WHEN
step, with the file and line, and exit 1. The FOR ALL step names the inputs the WHEN and THEN steps
range over, so it MUST come first.

#### Scenario: SPEC-073 A FOR ALL step after WHEN is reported
- **WHEN** scenario PAY-021 has `- **WHEN** a refund is issued`, then `- **FOR ALL** charges`, then a THEN step
- **THEN** `sj spec validate` prints `PAY-021 FOR ALL step must come before WHEN (<file>:<line>)` and exits 1

### Requirement: sj spec validate checks Files lines in tasks.md
`sj spec validate` SHALL report a `Files:` line in `tasks.md` that has no globs, and a `Files:` line that is not directly under a task group heading, each with its line number.

#### Scenario: SPEC-074 An empty or misplaced Files line is reported
- **WHEN** `tasks.md` has `Files:` with nothing after it under `## 2. Tokens` on line 8, and `Files: docs/**` after a task line on line 14
- **THEN** validate reports `tasks.md:8: Files line has no globs` and `tasks.md:14: Files line must be directly under a group heading`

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

### Requirement: sj spec archive accepts a reworded scenario
A MODIFIED requirement SHALL be free to change the name of a scenario that keeps its ID. A
scenario without an ID in `specs/` SHALL still be identified by its name.

#### Scenario: SPEC-078 A renamed scenario with the same ID is archived
- **WHEN** `specs/auth/spec.md` has `#### Scenario: AUTH-002 Wrong password` under `Login`, and a change's MODIFIED `Login` has `#### Scenario: AUTH-002 Password is wrong`
- **THEN** archive succeeds, and `specs/auth/spec.md` has `#### Scenario: AUTH-002 Password is wrong` and no `Wrong password`

#### Scenario: SPEC-079 A scenario that gains its ID in the change is archived
- **WHEN** `specs/staff/spec.md` has `#### Scenario: Role change is recorded` without an ID, and a change's MODIFIED copy is `#### Scenario: STAFF-057 Role change is recorded`
- **THEN** archive succeeds and `specs/staff/spec.md` has `#### Scenario: STAFF-057 Role change is recorded` once

### Requirement: sj spec archive counts only scenario headings as copies
When `sj spec archive` looks for a MODIFIED requirement's copy of a current scenario, it SHALL count
only `#### Scenario:` headings. Another `####` heading SHALL NOT stand for a scenario.

#### Scenario: SPEC-082 A plain heading with a scenario's title is not its copy
- **WHEN** `specs/auth/spec.md` has `#### Scenario: AUTH-002 Wrong password` under `Login`, and a change's MODIFIED `Login` has `#### AUTH-002 Wrong password` instead
- **THEN** archive fails with `current spec contains scenario(s) not present in the modified block: "AUTH-002 Wrong password"`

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

### Requirement: sj spec new shows a new capability's prefix
`sj spec new <change> --capability <name>` SHALL accept a capability name, more than once,
and print `next <PREFIX>-<NNN>` for each one after the lines for prefixes in use, unless a
line for that prefix is already printed. The prefix SHALL be the one `sj ids` would give
that capability: its `[ids.prefixes]` entry, else its ASCII letters uppercased. When
another capability already uses that prefix, it SHALL create nothing and exit 2 naming
both capabilities and the prefix.

#### Scenario: SPEC-100 A new capability's prefix is shown
- **WHEN** `sj spec new add-crm --capability crm-auth` runs and no capability `crm-auth` exists
- **THEN** the output ends with `next CRMAUTH-001`

#### Scenario: SPEC-101 A configured prefix wins
- **WHEN** specjutsu.toml maps `crm-auth = "CRM"` under `[ids.prefixes]` and `sj spec new add-crm --capability crm-auth` runs
- **THEN** the output ends with `next CRM-001`

#### Scenario: SPEC-102 A prefix another capability uses is refused
- **WHEN** capability `auth` has AUTH-001 and `sj spec new add-x --capability au-th` runs
- **THEN** no change folder is created and it exits 2 with a message naming `au-th`, `auth` and prefix AUTH

### Requirement: sj spec check warns when another open change edits the same requirement
`sj spec check <change>` SHALL print one warning for each requirement the change edits in place
(under `## MODIFIED Requirements`, `## REMOVED Requirements`, or as the `FROM:` name of a
`## RENAMED Requirements` entry) that another open change also edits in the same capability,
matching names case-insensitively. The warning SHALL name the other change and read
`overlap: <other> also edits <capability>: <name>; archive one first, then rebase the other's delta`.
It SHALL be a warning only: the exit code and the clean status are unchanged. Changes under
`changes/archive/` and `## ADDED Requirements` SHALL NOT count. When another open change's delta
files cannot be read, the check SHALL warn with a line naming that change and go on.

#### Scenario: SPEC-095 An overlapping open change is named
- **WHEN** `add-login` and `add-sso` both have `## MODIFIED Requirements` › `### Requirement: Login flow` in capability `auth`, and `sj spec check add-sso` runs with every scenario covered
- **THEN** the output has `overlap: add-login also edits auth: Login flow; archive one first, then rebase the other's delta` and the command exits 0

#### Scenario: SPEC-096 No overlap, no warning
- **WHEN** `add-login` edits `auth: Login flow`, `add-sso` edits `auth: Session expiry`, a change in `changes/archive/` edited `auth: Login flow`, and a third open change only ADDS `### Requirement: Login flow` under capability `billing`, and `sj spec check add-login` runs
- **THEN** the output has no line starting `overlap:`

#### Scenario: SPEC-097 Another change's unreadable delta doesn't fail the check
- **WHEN** open change `add-sso` has a `specs/auth/spec.md` that is not valid UTF-8, `add-login` is valid with every scenario covered, and `sj spec check add-login` runs
- **THEN** the output has a warning line containing `cannot check add-sso for overlapping edits` and the command exits 0

### Requirement: sj spec new can scaffold a small change
`sj spec new <change> --small` SHALL create the change folder with `proposal.md`, `tasks.md` and
an empty `specs/` directory, and no `design.md`. The `proposal.md` SHALL be the one
`sj spec new` would otherwise write, from the same template or the bug-fix scaffold, with the
line `Size: small` added.

#### Scenario: SPEC-103 A small change is scaffolded without a design
- **WHEN** `sj spec new fix-typo --small` runs and AUTH-001…AUTH-004 exist
- **THEN** `changes/fix-typo/` holds `proposal.md`, `tasks.md` and `specs/` and no `design.md`, `proposal.md` has exactly one line `Size: small`, and the output has `next AUTH-005` and it exits 0

#### Scenario: SPEC-104 A small bug fix keeps the bug scaffold
- **WHEN** `sj spec new fix-refund-rounding --small --bug` runs
- **THEN** `proposal.md` has the headings of the `--bug` scaffold, the line `Kind: bug` and the line `Size: small`, and there is no `design.md`

### Requirement: sj spec new refuses a name open in another worktree
`sj spec new <change>` SHALL refuse a change name that is open in any worktree of the repository,
print `change <change> is already open in <worktree path>` and exit 1 without creating anything.

#### Scenario: SPEC-105 A name open in another worktree is refused
- **WHEN** a linked worktree at `../app-login` has the open change `add-login` and `sj spec new add-login` runs in the main worktree
- **THEN** it prints `change add-login is already open in ../app-login`, exits 1 and creates no folder

### Requirement: sj spec approve records the scenarios the user agreed to
`sj spec approve <change>` SHALL write `<spec_root>/changes/<change>/approval`: a first line
`# specjutsu approval: written by sj spec approve, do not edit`, a line `approved <YYYY-MM-DD>`
with the UTC date, then one line `<ID> <hash>` per scenario in the change's delta specs, sorted
by ID, and one line `removed <capability>: <requirement name>` per REMOVED requirement. The hash
SHALL be the 16 lowercase hex digits of the FNV-1a 64-bit hash of the scenario's normalised text
as the gate fingerprints it (heading name and step lines, whitespace-collapsed, blank lines
dropped), so it is the same on every platform. It SHALL print
`approved <change>: <n> scenarios` and exit 0.

#### Scenario: SPEC-110 Approve writes one line per scenario
- **WHEN** change `add-oauth-login` has delta scenarios AUTH-006 and AUTH-005 in
  `specs/auth/spec.md`, passes `sj spec validate` and `sj spec check`, and the user runs
  `sj spec approve add-oauth-login` on 2026-12-19
- **THEN** `changes/add-oauth-login/approval` holds the header line, `approved 2026-12-19`,
  `AUTH-005 <16 hex digits>` and `AUTH-006 <16 hex digits>` in that order, and the command
  prints `approved add-oauth-login: 2 scenarios` and exits 0

#### Scenario: SPEC-111 A removed requirement is part of the approval
- **WHEN** change `drop-sms` has `## REMOVED Requirements` with `### Requirement: SMS login`
  in `specs/auth/spec.md` and no other scenario, and `sj spec approve drop-sms` runs
- **THEN** the approval holds the line `removed auth: SMS login` and the command prints
  `approved drop-sms: 0 scenarios`

#### Scenario: SPEC-112 Line endings and spacing do not change a scenario's hash
- **FOR ALL** scenario texts and rewrites of them that only change line endings (LF or CRLF),
  runs of spaces, or blank lines between steps
- **WHEN** the approval is computed for the original and for the rewrite
- **THEN** both give the same hash for every scenario

### Requirement: sj spec approve refuses a change that is not ready
`sj spec approve <change>` SHALL exit 1 and write nothing when the change does not exist, when
`sj spec validate` reports an error for it, or when `sj spec check` reports a `clarify` line
for it, and SHALL print `cannot approve <change>: <reason>` with the fix.

#### Scenario: SPEC-113 An open question blocks approval
- **WHEN** change `add-oauth-login` has one `[NEEDS CLARIFICATION: …]` marker in a delta spec
  and `sj spec approve add-oauth-login` runs
- **THEN** it prints `cannot approve add-oauth-login: 1 open question (resolve it with sj-clarify)`,
  exits 1, and no `approval` file exists

#### Scenario: SPEC-115 A change that fails validation cannot be approved
- **WHEN** change `drop-sms` has a REMOVED requirement `SMS login` with no `**Reason**` line,
  so `sj spec validate drop-sms` reports an error, and `sj spec approve drop-sms` runs
- **THEN** it prints a line starting `cannot approve drop-sms: ` that names the validate error
  and `sj spec validate drop-sms`, exits 1, and no `approval` file exists

#### Scenario: SPEC-116 An unknown change cannot be approved
- **WHEN** there is no open change `nope` and `sj spec approve nope` runs
- **THEN** it prints `cannot approve nope: no open change nope (sj spec list shows open changes)`
  and exits 1

### Requirement: sj spec approve finds a change archived on the branch
When no open change is named `<change>`, `sj spec approve <change>` SHALL approve the newest
folder `changes/archive/<YYYY-MM-DD>-<change>/`, the one the gate checks, writing its
`approval` file the same way, so the gate's fix line for an archived change can be followed.

#### Scenario: SPEC-117 An archived change can be approved again
- **WHEN** change `add-oauth-login` is archived as `changes/archive/2026-12-19-add-oauth-login/`
  with an approval whose AUTH-006 hash no longer matches its delta spec, and
  `sj spec approve add-oauth-login` runs
- **THEN** it prints `modified AUTH-006` and `approved add-oauth-login: 2 scenarios`, exits 0,
  and `changes/archive/2026-12-19-add-oauth-login/approval` holds AUTH-006's new hash

### Requirement: Approving again lists what changed
When the change already has an approval, `sj spec approve <change>` SHALL print, before the
`approved` line, one line per difference from the old approval as the gate classifies it:
`modified <ID>`, `added <ID>` or `removed <ID>` (then `removed <capability>: <requirement>` and
`restored <capability>: <requirement>`, as `sj verify` reports them),
modified, then added, then removed, each in ID order, then replace the file.

#### Scenario: SPEC-114 Re-approval shows the changed IDs
- **WHEN** the approval of `add-oauth-login` holds AUTH-005 and AUTH-006, AUTH-006's THEN step
  has since been edited and AUTH-007 added, and `sj spec approve add-oauth-login` runs
- **THEN** it prints `modified AUTH-006`, then `added AUTH-007`, then
  `approved add-oauth-login: 3 scenarios`, and the approval holds the new hash of AUTH-006

### Requirement: sj spec infer drafts from a test file that isn't UTF-8
`sj spec infer` SHALL draft scenarios for the untraced tests of a file that isn't valid UTF-8 as for
any other. With `--write` it SHALL change no byte of the file but the comment lines it adds. When it
can't write one of the test files, it SHALL give each file it had already written its original bytes
back.

#### Scenario: SPEC-118 A test file that isn't UTF-8 gains a spec comment and nothing else
- **WHEN** `tests/cart.rs` has a comment with the byte E9 before the untraced test `adds_an_item` and one with a U+FFFD in valid UTF-8 followed by the bytes FC and E8 after it, and `sj spec infer tests --capability cart` runs, then the same with `--write`
- **THEN** both exit 0 and draft `CART-001`, the first leaves the file as it was, and after the second the file is the same bytes plus the line `// spec: CART-001` above its `#[test]`

#### Scenario: SPEC-119 A failed write restores a file that isn't UTF-8
- **WHEN** `tests/a.rs` has a comment with the byte E9 and an untraced test, `tests/b.rs` has another untraced test and can't be written, and `sj spec infer tests --capability cart --write` runs
- **THEN** it exits 2, stderr says `cannot write` and names `tests/b.rs`, and `tests/a.rs` has the bytes it had before
