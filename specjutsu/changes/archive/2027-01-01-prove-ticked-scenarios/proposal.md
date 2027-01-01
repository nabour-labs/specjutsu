## Why

PR 330 made the gate fail a scenario of an open change that no task names (`uncovered`). Its final
review found a way round it that the PR left open on purpose. An untested scenario already on the
base branch fails as `untested` only when it is "waiting for its code": an unchecked task on the
merge base must name its ID. When one branch names the ID, ticks the task and archives the change,
the scenario was never waiting, so it is only `warn    gap <ID>` and the gate passes.

This is the usual first branch after adopting `sj`: `main` holds a fresh `sj import speckit
--write` (or an OpenSpec change opened before adoption) whose tasks name no scenario, and the
branch that does the work adds the IDs, ticks the tasks and archives. The docs now tell readers
to name the IDs on the base branch first, in a pull request of their own, which nobody will do.

## What Changes

- **BREAKING** `sj gate` and `sj verify` classify a scenario as added or modified, so it must be
  proven red on base, when all of these hold:
  - on the merge base an open change adds it or really modifies it;
  - no checked task there names it, and that change's tasks aren't all checked there;
  - the branch checks a task of that change that names it, or archives that change
    (`--force` included).

  Whether a task named its ID on the merge base no longer matters for these two. Nor does whether
  it had an ID there: a scenario the branch gives its ID is matched by its text. With no test it
  fails as `untested <ID>`. A test of it that passes on base fails as `green-on-base` instead of
  passing as `green:linked`; when the behaviour already exists, mark the scenario `[keep]`.
- "Waiting for its code" keeps its meaning (an unchecked task on the merge base names the ID),
  and so do the rules built on it: the edit hooks, `sj task done`, and a new or edited test
  taking the scenario on. A new test alone doesn't take on a scenario no task named on the merge
  base: it stays `implemented`, and a test that passes on base is `green:linked`.
- What stays a `gap` warning: an untested scenario in `specs/` that no open change holds (a
  finished feature imported into `specs/`, or an older archived change), a scenario whose task was
  already checked on the merge base, and the scenarios of a change whose tasks were all checked on
  the merge base, whatever the branch does with it.
- `sj verify` follows the gate's classification for open changes, as it does for waiting
  scenarios: once the branch ticks a task naming such a scenario, verify asks for a red run and
  prints `unproven <ID> (no red run recorded)` with the `run sj gate --base <base>` fix line when
  the ledger has only passing runs. `sj task done` still accepts it before the box is ticked.
- Not changed: `sj verify` reads only open changes, so after the archive it doesn't report the
  scenario. That is already so for a waiting scenario (GATE-251), and the gate catches both.
- README, manual and both guides stop telling readers to name IDs on the base branch first.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `gate`: the requirements "A scenario merged ahead of its code waits for it" and "Implementing an
  existing scenario puts it in scope".
- `loop`: the requirement "Only added and modified scenarios need a red run".

## Impact

- `crates/sj-core/src/gate/waiting.rs` and `prepare` in `crates/sj-core/src/gate.rs`, which
  `sj gate`, `sj verify`, `sj drift`, `sj task done` and the hooks share.
- A repository whose default branch holds an open change with untested scenarios starts failing
  the gate on the branch that ticks their tasks or archives the change.
- `README.md`, `site/manual.html`, `site/guides/openspec.html`, `site/guides/spec-kit.html`,
  `CHANGELOG.md`.
