---
name: sj-clarify
description: Use when a change has open questions — `[NEEDS CLARIFICATION]` markers, vague scenarios, or `sj spec check` reporting clarify lines — and they must be resolved with the user before implementation starts, or when any of its tasks is marked `no-scenario` and must be read for a hidden decision.
---

# Resolve a change's open questions

Ambiguity found now costs a question. Found during implementation, it costs a rewrite.

## 1. List the questions

```bash
sj spec check <change>
```

Each `clarify <question> (<file>:<line>)` line is one marker to resolve. Also look for vague
scenarios the markers missed: steps with no concrete value ("fast", "secure", "handles
errors"), a THEN that can't be observed, or two scenarios that contradict each other. Add a
marker for each.

Add a question for each outside contract the change relies on (an API, a file format,
another team's service): ask whether it has been confirmed against a real sample. If not,
mark the scenarios that depend on it `[assumed]`.

Read each `(no-scenario: …)` task in the change for a hidden decision: which source wins, a
default or fallback order, a branch on an environment variable or flag. Add a scenario for
each one that no scenario already describes, without an ID as in step 3 (`sj ids --write`).
Name the scenario in the task and remove the task's `(no-scenario: …)`. If the user hasn't
made the decision, put a `[NEEDS CLARIFICATION: …]` marker in its scenario and add a question
for it.

## 2. Ask, one at a time

For each question:

- Say why it matters: which scenario or decision depends on it.
- Offer two to four concrete options, with your recommendation first and its reason.
- Accept a short answer. Don't ask the next question until this one is settled.

Ask at most about five questions per round. If more remain, ask the ones that block the most
scenarios first.

## 3. Write each answer in

- Replace the marker with the decided text, in the file and at the line where it was.
- Update every scenario the answer affects, so its WHEN and THEN use concrete values.
- If an answer adds behaviour, add a scenario and name it in a task. Write it without an ID
  and run `sj ids --write`, which gives it the next free one.
- If an answer changes the approach, update design.md's Decisions.
- Keep a `## Clarifications` list in proposal.md: `- <question> → <answer>`.

## 4. Confirm

```bash
sj spec check <change>
sj spec validate <change>
```

Done when `sj spec check` has no `clarify` lines and both commands are clean.
<!-- specjutsu:generated 88e7bf422ffc9352 -->
