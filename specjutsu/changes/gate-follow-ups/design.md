## Context

PR 338 (`prove-ticked-scenarios`) recorded three follow-ups. Each was reproduced on `main` at
ebfc1b6a with a throwaway test in `crates/sj-cli/tests/it/gate_waiting.rs`, using that file's
fixtures:

- **Text match.** `waiting::on_base` credits every ID in `given_texts` with a matching text to
  every open change that holds that text without an ID. With `add-math` and `more-math` holding
  the same scenario, archiving `add-math` printed `fail    untested MATH-003`, the ID of
  `more-math`'s copy.
- **Verify after an archive.** `verify` takes its IDs from `authoring::open_changes`, or from
  `find_change` for a named one. After `sj spec archive add-math` it printed `verify: ok` while
  the gate printed `fail    untested MATH-001`, and `sj verify add-math` exited 2 with
  `no open change`.
- **Fix line.** The gate printed `fail    green-on-base MATH-002 math_002_muls` with nothing
  under it. `sj verify`'s `unproven` line already names `[keep]`.

The five `[keep]` scenarios were run the same way on ebfc1b6a and already give their THEN:

- GATE-311 fails `untested MATH-003` and not MATH-001, beside two `unarchived` failures in the
  default config.
- GATE-313 fails `untested MATH-001`.
- LOOP-280 prints `verify: ok`.
- LOOP-282 exits 2 with `no open change`.
- LOOP-283 prints `verify: ok`, and the gate passes it as `green:keep`.

LOOP-284 and LOOP-285 print `verify: ok` there while the gate fails `untested MATH-001`.

## Goals / Non-Goals

**Goals:**

- An archive of one change doesn't take on another open change's scenario.
- After an archive, `sj verify` reports what the gate will fail for that change's added and
  modified scenarios.
- A `green-on-base` failure says what to do.

**Non-Goals:**

- Checking an archived change's approval, tasks or `sj spec check` problems in `sj verify`. The
  gate already checks the approval of a change archived on the branch; the other two belong to an
  open change.
- Checking the unchanged or implemented scenarios of an archived change. See decision 3.
- Checking a shared scenario that only a task of an archived change names. For an open change
  verify adds the owned shared IDs its tasks name (LOOP-245); after the archive the gate still
  fails such a scenario with no test and verify doesn't report it. Shared specs are read from
  another repository's checkout, and carrying task names over from an archived `tasks.md` is
  a rule of its own. Task 3.1 says so where the docs describe verify after an archive.
- Changing the skills. `sj-finish` runs `sj verify` after the archive already; it now checks more.
- Re-recording guide or demo output.

## Decisions

1. **Only the archive path narrows, and by one test: the ID must be in `specs/` at head.** The
   defect is in `Head::taken_on`: an archive of change X takes on every ID that `on_base`
   credited to X by text, including the ID of another open change's copy. A tick never spills
   over, because it takes on only the ID the checked task names (GATE-311). `sj spec archive`
   merges X's scenarios into `specs/`, so an ID that is X's is there at head, and the other
   change's ID is only in its own folder. `on_base`, the `given_texts` filter for IDs that had
   the text on the merge base (GATE-249), the `[keep]` handling and the tick path don't change.
   Rejected: resolving each text to the ID of the change's own copy, open or archived. Three
   plan reviews found branches it would let through that the gate catches today: a change
   archived before `sj ids --write` gave the scenario its ID (GATE-313), an ID renumbered by
   hand after the archive (IDS-037), a change archived and reopened under the same name, a
   hand-written ID in `specs/` with the copy left alone, and two copies of one text in one
   change. The narrow rule leaves all of them as they are. One more branch changes with
   GATE-310, and rightly: two changes hold the same text, the branch archives one with
   `--force` while its copy still has no ID, and gives only the other's copy an ID in an
   unchecked task. Today that ID fails `untested`; with the rule it is a warning, since nobody
   claimed it. When the other change's ID is already in `specs/` (a MODIFIED scenario), the
   test still credits it, and the gate classifies that ID as modified with no archive at all.
2. **Two changes archived in one branch still take on each other's ID.** Both IDs are in
   `specs/`, and both changes were archived, so both scenarios are claimed anyway.
3. **Verify checks only the added and modified scenarios of an archived change.** For an open
   change verify reports every scenario with no test as `untested`. Doing that for an archived
   one would fail the branch that only tidies up a change finished on the merge base (GATE-285,
   LOOP-280), where the gate prints a `gap` warning. Rejected: checking every scenario, for that
   reason. Rejected: checking none and printing a warning that tells the reader to run the gate,
   which leaves the two checks disagreeing.
4. **"Archived by the branch" means the archive folder is not on the merge base.** This is the
   test `waiting::Head::taken_on` uses, and `gate::archived_on_branch` already lists those
   changes for the approval check; verify uses that function, so there is one definition. When
   verify has no default branch and compares with `HEAD`, a committed archive doesn't qualify,
   and an uncommitted one does: verify then reports it, as `sj gate --base HEAD` does.
5. **`sj verify <change>` looks for an open change first, then one the branch archived.** The
   error for any other name keeps its text and exit code (LOOP-282), since scripts and
   `sj watch` read it.
6. **The fix line is one fixed sentence with the ID.** It names both ways out, because the gate
   can't tell a test that misses the new behaviour from behaviour that already exists. It goes in
   `report.fixes`, so `--json` carries it. The Markdown report takes a scenario row's hint from
   `ci::hint`, not from `report.fixes`, so that function returns the same sentence for
   `green-on-base` and CI-002 changes with it: one text in the terminal and in the PR
   comment. Rejected: printing it only for a scenario taken on from the merge base; a
   scenario the branch adds itself with `[keep]` left off has the same two answers.
7. **An archived change's `[keep]` marker counts in verify.** `sj spec archive` drops the marker
   from `specs/`, and verify's keep set reads only `specs/` and open changes, so a kept scenario
   of an archived change would be `unproven` with a fix line that can't be followed. The gate
   already recovers the marker from the archive folder (GATE-079, `prep.keep`); verify uses that
   set for these scenarios (LOOP-283). The gate recovers the marker by ID, so a `[keep]`
   scenario archived before it had an ID is not kept there: the gate fails its passing test as
   `green-on-base`, and verify reports it `unproven`, which is the same answer. LOOP-283 passes today only because verify never reads
   the archived change, so for P12 task 2.1's review checks that its test fails when verify
   uses its current keep set (`verify.rs:506`) in place of `prep.keep`.
8. **Verify finds an archived change's scenarios in `specs/`, by ID or by text.** The scenarios
   in `specs/` at head with an ID of the change's delta, or with the name and steps of one of
   its scenarios, ignoring the ID and `[keep]` (`sj spec archive` drops the marker from
   `specs/`). Reading only the delta's IDs would miss LOOP-285 and a hand renumber, where the
   gate fails and verify would still print `verify: ok`. A text match can add a scenario of
   another archived change with the same text; it is then checked only if the gate classifies
   it as added or modified, which is what the gate itself would fail.

## Risks / Trade-offs

- [A branch that archived a change with `--force` past an unproven scenario now fails
  `sj verify` until the scenario is proven or marked `[keep]`] → The gate already fails that
  branch (GATE-254), so verify only says it earlier. The changelog marks it **BREAKING**.
- [`sj verify` after an archive runs the archived change's tests again] → A run on a tree that
  differs only in spec Markdown is reused (LOOP-130), and an archive moves only Markdown.

## Principles

No deviation. For P6, the search for text the rules make wrong found:

- `README.md` "Scenarios merged ahead of their code": "`sj verify` reads only open changes, so
  once the branch archives a change, it no longer reports that change's scenarios." Task 3.1.
- `README.md` "Scenarios merged ahead of their code": "They apply too when the scenario had no
  ID there and your branch gives it one: it is matched by its name and steps, which must be
  unchanged and not in `specs/`." It gains the archive's limit. Task 3.1.
- `site/manual.html`, the `#waiting` item: "They count too when the scenario had no ID there
  …". The same. Task 3.1.
- `README.md`, the `sj verify` classification paragraph: "`sj verify` reads only open changes, so
  it doesn't report the scenarios of a change the branch has archived; the gate does." Task 3.1.
- `site/manual.html`, the `sj verify` classification paragraph: "Verify reads only open changes
  …". Task 3.1.
- `site/manual.html`, the `green-on-base` row of the failure table, and `README.md`'s lines on
  `green-on-base` under the gate: they gain the fix line. Task 3.1.
- `specjutsu/specs/ci/spec.md` CI-002 and `crates/sj-core/src/ci.rs` `hint` fix the PR comment's
  `green-on-base` hint: modified in the `ci` delta, task 1.2.
- `crates/sj-cli/src/main.rs`, the `sj verify --help` text "Only this change (default: every
  open change)": task 2.1. The argument descriptions of `sj verify` in `README.md` and
  `site/manual.html`: task 3.1.
- `site/index.html` shows one `green-on-base` line in a shortened sample of gate output. Task 3.1
  decides whether the sample shows fix lines for its other failures and follows that.
- `specjutsu/specs/gate/spec.md`, "A scenario merged ahead of its code waits for it": its second
  paragraph says such a scenario is unfinished "under the ID it has at head", and its third that
  an archive takes it on. The new requirement is an explicit exception to the third, for a
  text-matched ID that `specs/` lacks at head, and names GATE-286; the older requirement is not
  modified, so its fifteen scenarios keep their approval.
- `specjutsu/specs/loop/spec.md`, "sj verify is the local check before a PR", speaks of "the
  change's added and modified scenarios" and stays true. No scenario there asserts `verify: ok`
  after an archive of an unproven scenario.
- `.claude/skills/sj-verify/SKILL.md` and `sj-apply/SKILL.md` say what to do on `green-on-base`
  and don't quote the gate's output: they stay.
- `crates/sj-adapters/assets/skills/sj-verify/SKILL.md` and its generated copies have the
  comment `sj verify            # every open change; or: sj verify <change>`. It says what the
  agent types, and that is unchanged: plain `sj verify` covers the archived changes with no
  argument. It stays, so no skill text changes.
- `site/guides/*.html` quote v0.11.0 output and are dated: they stay.

For P15, the fixtures of the `[keep]` scenarios were run on ebfc1b6a, as Context says.
