---
name: sj-clarify
description: Use when a change has open questions — `[NEEDS CLARIFICATION]` markers, vague scenarios, or `sj spec check` reporting clarify lines — and they must be resolved with the user before implementation starts, or when any of its tasks is marked `no-scenario` and must be read for a hidden decision.
model: claude-opus-5-6
effort: high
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

A small change (`Size: small` in proposal.md) needs no design.md, but its `(no-scenario: …)`
tasks are still read for hidden decisions. If an answer makes it no longer small, delete
`Size: small` and write design.md, as `sj-propose` describes.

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
- If an answer changes the approach, update design.md's Decisions, if the change has one.
- Keep a `## Clarifications` list in proposal.md: `- <question> → <answer>`.

## 4. Confirm

```bash
sj spec check <change>
sj spec validate <change>
```

Done when `sj spec check` has no `clarify` lines and both commands are clean.

## 5. Review the plan

`sj-propose` and `sj-apply` also send you to this step. Then, wherever it says to go on, and when
it ends, go back to that skill instead of on to step 6.

Small and bug changes get this step as well. Skip it once a task is closed or a
`test(<ID>): red` commit exists for the change, and go on to step 6.

First check whether the plan is already reviewed:

```bash
git log -1 --format=%H --fixed-strings --grep="spec(<change>): plan reviewed"
git diff <that commit> -- <spec_root>/changes/<change>
git status --short -- <spec_root>/changes/<change>
```

If the first command prints nothing, the plan has not been reviewed, so run the review as item 1
says. Otherwise, go on to the approval step when only the `approval` file, `Files:` lines or IDs
renumbered by `sj ids rebase` changed since that commit. Any other change needs a new review.

1. Start `sj-review` in plan mode when the `review:` line lists `plan`, for small and bug changes
   too. `sj next <change>` prints that line. When it doesn't list `plan`, go on to step 6. Give the
   reviewer the change's name and none of your reasoning. Use a general subagent when the tool has
   no named ones. With no subagents at all, review the plan yourself from the files in plan mode,
   and tell the user so when you ask for approval, or right away if you won't be asking for it.
2. The first review is round 1, and `APPROVED` settles it. Fix findings with `sj-propose`. Come
   back here after the fixes instead of asking for approval there. Ask the user about a finding
   only the user can decide. Then start a fresh reviewer after the fixes, for at most the rounds in
   the `review:` line. If the last round is still `CHANGES_REQUESTED`, tell the user the open
   findings and each side's view, and let the user decide. Make any edit they ask for. Their
   decision settles the review.
3. Record it after the review is settled. Commit on the change's branch, never the default branch.
   If you are on the default branch, first run `git switch -c spec/<change>`.

   ```bash
   git add <spec_root>/changes/<change>
   git commit --allow-empty -m "spec(<change>): plan reviewed" -- <spec_root>/changes/<change>
   ```

## 6. Approve

Once `sj spec check` is clean and the plan review is settled, ask the user to approve the change.
If the user asks for a change, make it, then repeat the plan review step before asking again.

On their yes, run `sj spec approve <change>`, never on your own judgment. Small and bug
changes skip approval.
<!-- specjutsu:generated 57f58f177c2d9ab9 -->
