## Why

A user's `add-site-rebuild` change has two infrastructure scenarios, INFRA-012 and INFRA-013, with no tests. In strict mode `sj task done` refuses them and the gate fails them as `untested`, so the change can't finish. The likely outcome, as the user predicted, is that infra scenarios get waived every time.

The refusal is right: a scenario with no test is unproven. What's missing is guidance. `writing-good-tests.md` never mentions infrastructure, so agents don't know that most infra scenarios ("the stack has a queue with a 14-day retention") can be proven red-before-green by asserting the synthesized template, or where a behaviour that only exists after a deploy should go.

## What Changes

- `writing-good-tests.md` (read by every `sj-apply` implementer) gets a section on infrastructure: assert the synthesized template (CDK `Template.fromStack` with `hasResourceProperties`, or `terraform show -json` of a plan), prefer property assertions to whole-template snapshots, and put a behaviour that needs a live deployment in a suite with `red_on_base = "skip"` and a `reason`.
- The README's red-on-base section and the manual get the same advice, next to the existing `red_on_base = "skip"` example.

No command, flag or output changes. A deploy-time scenario class that strict mode would accept without a red run is out of scope until users show infra scenarios a template assertion can't prove.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `skills`: `writing-good-tests.md` covers infrastructure scenarios.

## Impact

`crates/sj-adapters/assets/skills/sj-apply/writing-good-tests.md`, its copies in `skills/`, `.claude/skills/` and `.agents/skills/`, the skills tests, README, the manual if it covers testing advice, and CHANGELOG. Projects get the text with `sj update`.
