---
name: sj-review
description: Use when a change needs reviewing — before asking for a PR review, when reviewing someone else's change, or when responding to review comments. Checks the diff against its scenarios and the project's principles.
model: claude-opus-5-6
effort: medium
---

# Review a change against its spec

A review answers three questions: does the code do what the scenarios say, only that, and
does it hold to the principles?

## 1. Gather the evidence, not the folders

```bash
sj status <change>     # tasks and scenario evidence
sj verify <change>     # what CI would fail on, minus red-on-base
git diff <base>...HEAD --stat
```

Read the change's proposal.md, its design.md if it has one (a small change doesn't), the
scenarios it adds or modifies (`sj next` shows them per task), and the diff. If `<spec_root>/principles.md` exists, read it.

## 2. Check

- **Scenarios:** each added or modified scenario has a test that asserts its THEN with its
  values, not just that the code runs. A test that would pass without the change is a finding.
- **Scope:** code that no scenario or task explains, or a task marked done without its
  scenario tested.
- **Principles:** each principle in principles.md holds for this diff. A deviation is
  acceptable only if it's recorded under `## Principles` in the change's design.md with a
  reason. An unrecorded deviation is a finding: either fix the code or record the deviation
  and its reason in design.md.
- **Correctness:** error paths, edge values from the scenarios, concurrency, security
  boundaries.
- **Checklist:** if the change or project has a checklist (a `checklists/` folder or a
  `## Checklist` in design.md), go through each item and mark it.

Delegate, only in the main session: reading a large diff file by file can go to subagents, one
per area, each returning findings with file and line. Inside the `sj-review` subagent, which
can't start subagents, read the diff yourself.

## 3. Report

One line per finding: severity (blocking, should-fix, nit), `file:line`, what's wrong, and
the fix. Lead with blocking findings. Say plainly when there are none.

## Plan mode

Before any test or code exists, review the plan instead of a diff. This runs when the `review:`
line of `sj next` lists `plan`. `sj-propose` and `sj-clarify` run it before the user approves.
`sj-apply` runs it before task 1, only when the plan has no review on record or changed since. Read
proposal.md, design.md (if any), the delta specs and tasks.md, and `sj spec check <change>`. Check:

- **Scenarios:** each is concrete and testable, with values in its WHEN and THEN, and says
  one thing. Vague or overlapping scenarios are findings.
- **Coverage:** every requirement has a scenario, every scenario a task, and no task builds
  behaviour no scenario describes.
- **Task order:** a task comes after the ones it depends on; `[P]` tasks share no test
  file; `(no-scenario: …)` tasks hide no decision.
- **Principles:** the design holds to principles.md, or records the deviation.

Answer `APPROVED` or `CHANGES_REQUESTED` with one line per finding naming the file and
scenario ID. Fixes go through `sj-propose`.

## Final mode

After the last task (`sj-apply` runs this when `sj next` prints `final` in its `review:`
line). If `review:` does not list `per-task`, tasks were not reviewed one by one: do a full review,
steps 1 to 3. Otherwise each task was reviewed on its own, so look for what crosses tasks:

- **Shared names:** types, functions, flags, config keys and messages that one task adds and
  another uses, or that two tasks define differently.
- **Docs against behaviour:** what the docs, help text and skills say matches what the whole
  diff does.
- **Spec deltas:** the change's deltas agree with each other and with `specs/`.

Report as in step 3.

## Receiving a review

For each comment:

1. Check it against the code and the scenarios before agreeing. Reviewers can be wrong.
2. If it's right, fix it. If behaviour changes, update the scenario first, then follow
   `sj-apply`'s red–green steps for it.
3. If it's wrong, reply with the evidence: the scenario, the test, the line.
4. Don't make changes nobody asked for while addressing a comment. Other cases of the same
   mistake are part of the fix.

Run `sj verify <change>` after the fixes.
<!-- specjutsu:generated 696e46d3d429ea53 -->
