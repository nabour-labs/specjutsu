## Context

`(no-scenario: <reason>)` takes any text (`authoring/validate.rs`). The gate's unspecified-change rule works on the whole change. `sj-apply` reviews a no-scenario task only "if it changes behaviour or files other than its stated kind", which leaves the call to the controller.

## Goals / Non-Goals

**Goals:**

- The agent writing tasks.md asks whether a wiring task makes a decision.
- A later step catches one that slipped through.

**Non-Goals:**

- New checks, warnings or output in `sj`.
- Scenarios verified at deploy time.
- Any change to the gate's exemptions.

## Decisions

- **Skill text, not a check.** Rejected: `sj spec validate` warning about unrecognised reasons. A label can't show whether a task makes a decision, and `wiring` can be relabelled `config`. In this project's archive 2 of 42 reasons would warn and neither hides a decision. Also rejected: a no-scenario count in `sj status`, since 37 of those 42 are plain docs.
- **Three places.** `sj-propose` is where the label is chosen, `sj-clarify` is a second reading of the plan, and the `sj-apply` reviewer sees the code itself.
- **The reviewer gets the task line.** Its prompt works from scenario text, which such a task lacks.
- **Trim `sj-propose` to make room.** Its body is 5,996 of 6,000 bytes. Cut words, not rules: every rule and every phrase an existing test reads stays.

## Risks / Trade-offs

- An agent can ignore the text → the fresh reviewer is the backstop.
- Agents may write scenarios for trivial wiring → the rule names concrete kinds of decision, and docs, manifests and pure moves stay exempt.
