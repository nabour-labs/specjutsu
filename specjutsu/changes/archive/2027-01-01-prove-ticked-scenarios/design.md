## Context

`gate::prepare` classifies each scenario by comparing the merge base with head. A scenario that
was already on the merge base in an open change is `unchanged` there, so it is in scope only
through one of two doors:

- GATE-023: it gains its first linked test and becomes `implemented`. With no test it is a `gap`
  warning.
- GATE-246: it is **waiting for its code** on the merge base and the branch takes it on. Then it
  is `added` or `modified`, and with no test it is `untested`.

Waiting is computed by `waiting::on_base` (`crates/sj-core/src/gate/waiting.rs`): an open change
on the merge base adds or really modifies the scenario, an unchecked task there names its ID, and
no checked one does. `Head::taken_on` then looks at head: a checked task of that change names it,
the branch archived that change, or a linked test is new or edited.

The gap: a scenario no task named on the merge base is never waiting, so a branch that names it,
ticks the task and archives leaves it a `gap` warning. Reproduced on `main` at 1521c807: the gate
prints `gate: pass` with `warn    gap MATH-002 Subtracts`.

Why the on-base condition exists, and what each part protects:

- **An open change must hold the scenario on the merge base.** A scenario that is only in `specs/`
  belongs to no branch's work. A finished feature that `sj import speckit` writes into `specs/`
  with no tests, or a change archived before the project had tests, must stay a warning, or every
  pull request in an adopted repository would fail. This part stays.
- **No checked task on the merge base names it** (GATE-252). The work was closed by an earlier
  branch, so a later branch that adds a test links existing behaviour. This part stays.
- **The change really adds or modifies it** (GATE-253, GATE-255). An unchanged copy, or a copy
  that only gains an ID, describes behaviour `specs/` already has. This part stays.
- **An unchecked task on the merge base names it.** This says the code isn't there yet, before
  the branch has done anything. Three other rules rely on it: the edit hooks ask for a red run at
  once (ADAPT-048's requirement, ADAPT-140), `sj task done` judges it as added before the box is
  ticked (LOOP-194's paragraph), and a new test of it must fail on base (GATE-247). For ticking a
  task and for archiving, it isn't needed: the branch itself says the work is done. This is the
  part the change drops, for those two only.

## Goals / Non-Goals

**Goals:**

- A branch that ticks a task naming a scenario already on the merge base, or archives the change
  that holds it, has that scenario proven, or fails `untested`, whether or not a task named the ID
  on the merge base.
- "Waiting for its code" and the rules built on it don't change.
- The docs no longer tell readers to name IDs on the base branch first.

**Non-Goals:**

- Failing an untested scenario whose task is still open. Work in progress stays a warning.
- Failing an untested scenario in `specs/` that no open change holds.
- Making the edit hooks or `sj task done` ask for a red run for a scenario no task named on the
  merge base. They judge it `implemented` until the task is ticked; the gate then runs its test on
  the base code itself. See Risks.
- Making `sj verify` report the scenarios of a change the branch archived. `verify.rs` reads its
  scenarios from the open changes only, so after the archive it prints `verify: ok` for an
  untested scenario the gate fails. That is already so for a waiting scenario (the branch of
  GATE-251), it needs its own decision on what `sj verify <change>` does for an archived change,
  and the gate is the check that blocks the merge. It is a follow-up.
- Re-recording the two guides. Their note changes, their v0.11.0 output stays.

## Decisions

1. **Two tiers: "unfinished" and "waiting for its code".** A scenario is unfinished on the merge
   base when an open change there adds or really modifies it, no checked task there names it, and
   the change isn't finished there. It is also waiting when an unchecked task there names it. A
   ticked task or an archive takes on any unfinished scenario; a new or edited test takes on only
   a waiting one. Rejected: widening "waiting" itself. The hooks, `sj task done`, `sj next` and
   the LOOP-263 fix line read that set, and each would change behaviour for scenarios no task
   names yet.
2. **A taken-on unfinished scenario is `added` or `modified`, like a waiting one.** So its test
   must fail on base, and one that passes there is `green-on-base`. Rejected: classifying it
   `implemented`, which would fail `untested` but accept a passing test as `green:linked`. That
   keeps two outcomes for the same branch depending on whether the ID was named on the base
   first, which is the confusion the docs have now, and it lets a modified scenario through with
   its old test (GATE-283). When the behaviour is already on the base, `[keep]` says so, as the
   README already tells OpenSpec adopters.
3. **A test alone doesn't take on a scenario no task named** (GATE-284). Rejected: any new test
   takes on any unfinished scenario. A project that adopts `sj` with half-built changes links
   tests to behaviour that exists, and those must stay `green:linked` until someone claims the
   work by ticking the task.
4. **A change finished on the merge base holds nothing unfinished** (GATE-285). Every task was
   checked there, so the branch that archives it is tidying up, not doing the work. Rejected:
   taking its scenarios on. A repository that ticked Spec Kit tasks before adopting `sj` could
   then never archive without writing every missing test first. "Finished" is the existing
   meaning: at least one task, all checked (`authoring::is_finished`).
5. **A change with no `tasks.md` on the merge base counts** (GATE-282). `on_base` iterates the
   changes that have a `tasks.md` today; it has to iterate every open change that has a delta.
6. **`Prepared.waiting` and `Prepared.untaken` keep the waiting set.** `waiting::Waiting` records
   which changes hold the scenario unfinished and which of them name it in an unchecked task.
   `claimable` and the `waiting`/`untaken` fields filter to the second. `taken_on` applies the
   test trigger to the second only. Taken-on scenarios of either tier go into `changes`.

7. **A scenario with no ID on the merge base is matched by its text** (GATE-286). An OpenSpec
   change opened before adoption has no IDs, and the branch that does the work adds them. GATE-036
   then reads the scenario as unchanged, so it would slip through the same way. `on_base` also
   records the texts of an unfinished change's scenarios that have no ID and that `specs/` lacks;
   `prepare` resolves each to the ID that text has at head. No task can name it on the merge base,
   so it is never waiting. GATE-036 and GATE-255 stay: a commit that only adds IDs ticks nothing
   (GATE-287), and text already in `specs/` is never unfinished. Rejected: leaving it out and
   telling readers to merge `sj ids --write` first, which is the same advice in another place.

## Risks / Trade-offs

- [A repository with an open change on its default branch and passing tests for behaviour that
  already exists gets `green-on-base` where it had `green:linked`, once the branch ticks the
  task] → The README, the manual and the changelog entry name `[keep]` as the answer, and so does
  `sj verify`'s `unproven` fix line. The gate's own `green-on-base` line has no fix line; adding
  one is new behaviour with its own scenario, a follow-up.
- [`sj task done` accepts a scenario no task named on the merge base with only a passing run
  (LOOP-269). Once the box is ticked the scenario is `added`, so `sj verify` prints
  `unproven <ID> (no red run recorded)` (LOOP-268) where it accepted an `implemented` scenario
  before] → Its fix line says to run `sj gate --base <base>`. The gate runs the test on the base
  code and records the red run, which verify accepts. Only behaviour that was already on the base
  then fails, as `green-on-base`, and `[keep]` is the answer. `sj task done` can't ask for the red
  run itself: before the box is ticked the gate wouldn't take the scenario on, so the fix line
  would lead nowhere.
- [The change of an open pull request in this repository is added by its own branch, so the rule
  can't be seen on this change's own gate run] → The integration tests build the base and the
  branch in temporary repositories.
- [Known limit: two open changes on the merge base each hold a scenario with no ID and the same
  name and steps, and one branch gives both their IDs but ticks or archives only one change. The
  text match credits both IDs to the change that was taken on, so the other change's scenario
  fails `untested` too. The final review found it in its last round] → It needs identical
  scenarios in two open changes and errs towards asking for a test, never towards letting one
  through. Telling the copies apart means reading each change's own delta at head, archived
  folder included; it is a follow-up.

## Principles

No deviation. For P6, the search for text the rule makes wrong found:

- `README.md`, all in task 2.1: "Scenarios merged ahead of their code"; "Scenarios no task
  names"; the definition of `implemented` under the gate, which ends with the waiting exception;
  the `stale-test` line of `sj drift`; the `sj verify` classification paragraph; the "Name
  scenario IDs in the tasks" and "Behaviour that already existed" bullets of the OpenSpec section.
- `site/manual.html`, all in task 2.1: the `implemented` item and the `#waiting` item, the
  `#uncovered` and `green-on-base` rows, the `sj verify` classification, and the FAQ answer that
  ends "unless the scenario is still waiting for its code".
- `site/guides/openspec.html` and `site/guides/spec-kit.html`, the Dec 30 note: task 2.2.
- `specjutsu/specs/gate/spec.md` "Implementing an existing scenario puts it in scope", and
  `specjutsu/specs/loop/spec.md` "Only added and modified scenarios need a red run", whose
  paragraph on waiting scenarios said when verify judges one as added: both in the deltas.
- `specjutsu/specs/loop/spec.md` (the LOOP-263 fix line) and `specjutsu/specs/adapters/spec.md`
  (the pre-edit hook, ADAPT-140) speak of waiting scenarios only, whose meaning doesn't change:
  they stay.
- `README.md`'s "Name scenario IDs in the tasks" bullet also says a scenario with no ID on the
  base branch "is only a warning": task 2.1 (decision 7).
- `README.md`'s `sj ids` section says a test added with an ID commit makes the scenario
  `implemented`; it needs the exception for an unfinished scenario the branch takes on: task 2.1.
- The skills and agent files don't describe the rule.
- Nothing in `README.md` or `site/` says what `sj verify` reports after an archive.
