## Context

Scenario headings already take one marker after the ID: `[keep]`, parsed by
`spec::split_marker` and stored as `Scenario.keep`. Any other word is a validation error
(SPEC-039). The gate compares scenarios by a normalised text that includes `[keep]`
(`spec::scenario_texts`), so adding or dropping `[keep]` modifies a scenario. `sj verify`
prints `warn    …` lines for non-blocking findings and `verify: ok` when nothing is a problem.

The gap: a scenario proven red-before-green is shown the same whether its contract came from
a real system or from a guess. Users read `verify: ok` as "this works".

## Goals / Non-Goals

**Goals:**

- Let an author mark a scenario as resting on an unconfirmed outside contract.
- Keep that visible in the two outputs people trust, `sj verify` and `sj status`, until it is removed.
- Make confirming cheap: dropping the marker is a one-word edit that needs no new red run.

**Non-Goals:**

- Blocking `sj verify`, `sj task done`, archive or the gate on assumed scenarios.
- Checking that a fixture really came from the outside system. A reviewer judges that in the diff.
- A registry of outside systems or contracts.
- Combining `[keep]` and `[assumed]` on one heading. A heading still carries at most one marker.

## Decisions

- **A scenario marker, not a contracts list.** It reuses the parser and points at the
  scenarios at risk. Rejected: a contracts section in design.md, which isn't tied to the
  scenarios and is lost at archive.
- **Warn, never block, in every mode.** The user chose this. A blocking marker would be
  removed to get to green, which loses the signal. Rejected: blocking in strict mode or at archive.
- **Warn about the whole project, not only the change.** The risk lasts after archive, which
  is when the MyOS case bit. Rejected: change-only warnings, which go silent once the change
  lands.
- **Leave `[assumed]` out of the gate's text.** Confirming a contract doesn't change the
  behaviour the scenario describes, so it mustn't call for a fresh red run (LOOP-058).
  `[keep]` stays in the text because it changes how the gate proves a scenario. Rejected:
  treating the marker like `[keep]`, which would turn every confirmation into a modified
  scenario with no red test to write.
- **Archive matches by ID and name, ignoring the marker**, as it already does for `[keep]` (SPEC-043),
  and takes the change's copy of the heading.

## Risks / Trade-offs

- [Warnings become noise and get ignored] → one line per assumed ID, sorted, and the
  count in `sj status` shows whether the number is going down.
- [Marker dropped without a real check] → specjutsu can't stop this. The skills say what
  confirming means, and the change shows up as a one-word diff a reviewer can question.
- [Authors never add the marker] → `sj-clarify` asks about outside contracts during
  planning, when the assumption is easiest to spot.

## Principles

- **Commit red, then green** (`### tasks`): the work was done during the project's
  no-commit hours, so it was kept uncommitted and lands as one commit per task, not a
  `test(ID): red` commit followed by a `feat(ID): green` commit. The ledger
  (`.specjutsu/ledger/runs.jsonl`) still records a failing run before the passing one for
  every added scenario except `[keep]` ones, and the CI gate checks red-on-base again.

## Error handling

- `sj status` reads every spec to find assumed scenarios. If a spec can't be read, it
  leaves out the `assumed:` line, prints a `warn` line to stderr and still succeeds,
  because a summary command shouldn't fail on a file `sj verify` reports anyway.
  `sj status --json` never reads specs. A regression test without a scenario ID
  (`status_survives_a_spec_that_is_not_utf8`) guards this. It is error handling, not
  user-facing behaviour, so it has no scenario.
