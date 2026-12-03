## Context

Strict mode refuses `sj task done` for a scenario with no red-before-green record, and the gate fails a scenario with no test as `untested`. Both are correct for infra scenarios too. specjutsu already has the pieces infra tests need: any runner's suite can test synthesized templates, and a suite with `red_on_base = "skip"` and a `reason` covers tests that can't run against base code (README, "end-to-end tests against a deployed API"). Nothing in the skills points agents at either.

## Goals / Non-Goals

**Goals:**

- An implementer given an infra scenario writes a test that can go red before green.
- Behaviour that only exists after a deploy has a documented home.

**Non-Goals:**

- A deploy-time scenario class or marker that strict mode accepts without a red run.
- Running deployments from `sj`.
- Changing `sj-propose`.

## Decisions

- **Guidance, not a new scenario class.** Rejected for now: a `[deploy]` marker that `sj verify` and `sj task done` accept with a warning. It opens a gap in strict mode that is easy to misuse, and most infra scenarios describe the stack's shape, which a template assertion proves. Revisit when users show scenarios it can't prove.
- **In `writing-good-tests.md`, not `sj-propose`.** The implementer reads it when writing the test, which is where the question comes up. `sj-propose` is at its 6,000-byte limit, and the unmerged `hidden-decisions` change also edits it.
- **Property assertions over snapshots.** A whole-template snapshot goes red on any unrelated change and proves nothing about the scenario's THEN; `hasResourceProperties` asserts only what the scenario names.
- **IDs start at SKILL-029.** `sj spec new` suggests SKILL-026, but the open `hidden-decisions` branch already uses SKILL-026..028.

## Risks / Trade-offs

- A deploy-only scenario still needs the deployment reachable from wherever `sj test` runs to be proven in strict mode → stated in the guidance, so the user decides knowingly.
- Examples name CDK and Terraform only → other tools follow the same pattern (synthesize, then assert); the section says so.
