---
name: sj-propose
description: Use when a direction is agreed and needs to become a change — a proposal, delta specs with scenario IDs, a design and tasks — or when an open change's plan must be revised. Replaces writing plans, specify, plan, tasks and analyze steps.
---

# Turn a direction into a change

Everything lands in one change folder.

## 1. Scaffold

```bash
sj spec new <change-name>      # kebab-case, e.g. add-oauth-login
```

It prints `next <PREFIX>-<NNN>` for every prefix in use. Use those for new scenarios
and never reuse an ID. To revise an open change, skip this step and edit its files.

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

A good scenario is one observable behaviour that one test can prove, with concrete values,
not "works correctly". Write questions you can't answer as `[NEEDS CLARIFICATION: …]`.

When a behaviour must hold for every input, not just one example, put a FOR ALL step before
WHEN. Its tests must include a property test:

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
Risks / Trade-offs. Keep it to what a reviewer needs to judge the approach.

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
- Give each group a `Files:` line of comma-separated globs its tasks may touch. The change
  folder and linked tests are always in scope. `sj watch` prints
  `⚠ out of scope` for other edits, and `sj next` shows the line to the agent.
- Mark `[P]` on tasks that can run in parallel with neighbours.
  `sj next --parallel` confirms their tests don't share files.
- Order tasks so each builds on finished work.

Delegate: once the scenarios are written, a cheaper model or subagent can draft tasks.md.

## 6. Check it

```bash
sj spec validate <change>      # format, IDs, WHEN/THEN, SHALL, deltas, tasks
sj spec check <change>         # uncovered scenarios, unknown IDs, open questions
```

Fix everything they report. Both must be clean before you hand the change back, except
`clarify` lines, which go to `sj-clarify` with the user. Then show the user the proposal and
scenario list (`sj status <change>`), not the whole folder.

## From existing tests

When a project has tests without scenarios, draft the scenarios from them.

```bash
sj spec infer <paths> [--capability <name>]  # dry run: drafts and counts
sj spec infer <paths> [--capability <name>] --write
```

- Run without `--write` first. Narrow the paths to one area a reviewer can judge.
- `--write` creates `changes/infer-<capability>/` (or `--change <name>`) and adds a
  `spec:` comment above each test.
- Each scenario comes with a WHEN and THEN drafted from the test's statements and
  assertions, and a `[NEEDS CLARIFICATION: confirm the drafted steps — see <file>:<line>]`
  line under them. Open the test at that line, check the draft says what the test
  proves, rewrite it in the domain's words with the test's own values, then remove the
  line. A step `sj` could not draft is itself a marker: replace it the same way. Rename
  headings or merge requirements if the drafted names are weak.
- Run `sj spec check <change>` until no `clarify` lines remain, then go on as for any
  change. Answer them from the test, not with sj-clarify. The scenarios
  are `[keep]`, so their tests must pass on base and head: don't change the test bodies.
  Once they pass, `sj task done <change> all` closes every task in one call.
<!-- specjutsu:generated 94df1e862001cdd9 -->
