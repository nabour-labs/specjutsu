---
name: sj-propose
description: Use when a direction is agreed and needs to become a change — a proposal, delta specs with scenario IDs, a design and tasks — or when an open change's plan must be revised. Replaces writing plans, specify, plan, tasks and analyze steps.
model: claude-opus-5-6
effort: high
---

# Turn a direction into a change

## 1. Scaffold

```bash
sj spec new <change-name>  # kebab-case, e.g. add-oauth-login
```

It prints `next <PREFIX>-<NNN>` per prefix: use those for new scenarios, never reuse an ID.
To revise an open change, skip this step.

A small change (one scenario, one task, no new flag, config key or public API, no principle
deviation) uses `sj spec new --small <name>` and skips design.md. Once any of that is false,
delete `Size: small` from proposal.md and write design.md.

## 2. proposal.md

- **Why:** the problem, in 1–2 paragraphs.
- **What Changes:** one bullet per change. Mark breaking ones **BREAKING**.
- **Capabilities:** new and modified capability folders.
- **Impact:** code, APIs and dependencies touched.
- **Exemptions:** a change with no behaviour to test says so on its own line:
  `Exempt: refactor — <reason>`. Kinds are refactor (pure), docs, config, chore and spike.

## 3. Delta specs

One file per capability: `changes/<change>/specs/<capability>/spec.md`, using only these sections:

- `## ADDED Requirements`
- `## MODIFIED Requirements`: copy the whole current requirement, then edit it. Keep every
  scenario ID; titles may be reworded. Copy a scenario whose behaviour doesn't change word
  for word: it needs only a passing test. Reworded with the same behaviour, mark it `[keep]`
  (`#### Scenario: SEL-001 [keep] …`): its tests must pass on base and head. Leave `[keep]`
  off one that changes, even partly, and add a test that fails on base. Its untouched
  tests may still pass there (a rename is fine); a test you edit or newly link must fail.
- `## REMOVED Requirements`: each with `**Reason**` and `**Migration**`.
- `## RENAMED Requirements`: `FROM:` and `TO:` lines.

Each requirement is `### Requirement: <name>`, a sentence using SHALL or MUST, then at
least one scenario:

```markdown
#### Scenario: AUTH-005 Refresh an expiring token
- **WHEN** the client calls POST /refresh with a token that expires in 5 minutes
- **THEN** the response is 200 with a new token valid for 24 hours
```

A scenario is one observable behaviour one test can prove, with concrete values,
not "works correctly". Write questions you can't answer as `[NEEDS CLARIFICATION: …]`.

When a behaviour must hold for every input, put a FOR ALL step before WHEN; its tests need a property test:

```markdown
#### Scenario: PAY-020 Refund never exceeds the charge
- **FOR ALL** charges and refund requests
- **WHEN** a refund is issued
- **THEN** the refunded total is at most the charge
```

When a behaviour relies on an outside contract (an API, a file format) not yet checked
against a real sample, mark the scenario `[assumed]`:

```markdown
#### Scenario: PAY-021 [assumed] Refunds arrive as JSON
```

`sj verify` warns on each but still passes. To confirm one, test it against a real sample
saved as a fixture, then copy its requirement under `## MODIFIED Requirements` without
`[assumed]`, steps unchanged; it needs no red run. A heading holds one marker, so don't
make it `[keep]` until then.

## 4. design.md

Context, Goals / Non-Goals, Decisions (each with the rejected alternative), and
Risks / Trade-offs.

**Principles:** if `<spec_root>/principles.md` exists, check the design against each
principle. Record every deviation under `## Principles` in design.md: which principle, what
the design does instead, and why. No deviation means no section.

## 5. tasks.md

Numbered groups of checkbox tasks, each small enough for one red–green cycle:

```markdown
## 2. Tokens
Files: src/auth/**, tests/auth/**
- [ ] 2.1 Refresh endpoint (AUTH-005, AUTH-006)
- [ ] 2.2 [P] Revocation list (AUTH-007)
- [ ] 2.3 README section (no-scenario: docs)
```

- Every task names the scenario IDs it proves (ranges like `AUTH-005..007` work), or says
  `(no-scenario: <reason>)`.
- A task that makes a decision is never `(no-scenario: …)`: which source wins, a default or
  fallback order, a branch on an environment variable or flag. Give it a scenario, e.g. `the
  dev server prefers the export when both are set`. Plain docs, manifests and pure moves need none.
- Every added or modified scenario is named by some task.
- Give each group a `Files:` line: comma-separated globs its tasks may touch; the change
  folder and linked tests are always in scope. `sj next` shows it, and `sj watch` prints
  `⚠ out of scope` for other edits.
- Mark `[P]` on tasks that can run beside neighbours.
  `sj next --parallel` confirms their tests don't share files.
- Order tasks so each builds on done work.

A cheaper model or subagent can draft tasks.md from the scenarios.

## 6. Check it

```bash
sj spec validate <change>
sj spec check <change>
```

Fix what they report until both are clean, except `clarify` lines: those go to `sj-clarify`
with the user, which goes on to the plan review and the approval. With none, run the plan
review, step 5 of `sj-clarify`. Then show the user the proposal and scenarios
(`sj status <change>`), not the folder, and ask them to approve. On their yes, run
`sj spec approve <change>`, never on your own judgment. Small and bug changes skip the approval,
not the review.

## From existing tests

```bash
sj spec infer <paths> [--capability <name>]
sj spec infer <paths> [--capability <name>] --write
```

- Run without `--write` first. Narrow the paths to one area a reviewer can judge.
- `--write` creates `changes/infer-<capability>/` (or `--change <name>`) and adds a
  `spec:` comment above each test.
- Each scenario has a WHEN and THEN drafted from its test and a `[NEEDS CLARIFICATION:
  confirm the drafted steps — see <file>:<line>]` line. Check the draft against the
  test, reword it with its values, then remove the line. Replace
  any step left as a marker. Rename weak headings.
- Run `sj spec check <change>` until no `clarify` lines remain, answering from the
  test, not with sj-clarify. The scenarios are `[keep]`: don't change the test bodies.
  Then `sj task done <change> all` closes every task.
<!-- specjutsu:generated 42290ec465153849 -->
