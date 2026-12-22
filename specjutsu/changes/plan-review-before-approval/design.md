## Context

`sj next` prints `plan` in its `review:` line unless `[review] plan = false`. `sj-apply` acts on it
before task 1. `sj-propose` step 6 and `sj-clarify` step 5 ask for approval before that. The skill
check allows a `SKILL.md` body 6,000 bytes: `sj-propose` has 5 left, `sj-apply` 275 and
`sj-clarify` about 3,300.

## Goals / Non-Goals

**Goals:**

- The user is asked to approve scenarios a fresh reviewer has already checked.
- A plan is reviewed once, unless it changes.

**Non-Goals:**

- New `sj` commands, output or settings.
- Changing what plan mode checks.
- Changing `AGENTS.md`, `CLAUDE.md` or their blocks: `clarify → approve` stays true.
- `sj-debug` outside a batch, and `sj-onboard`, which go through neither `sj-propose` nor `sj-apply`.

## Decisions

- **One procedure, in `sj-clarify` step 5.** `sj-propose` and `sj-apply` point at it. Rejected: a copy
  in each skill, which would drift and doesn't fit; a reference file, since `sj-clarify` has room.
- **The agent running the skill dispatches the review.** It starts `sj-review` by name, or a general
  subagent where the tool has no named ones. With no subagents at all, it reviews the plan itself
  from the files and tells the user so when it asks for approval. Rejected: skipping the review
  there, which would lose the check, or hiding that it wasn't independent.
- **The record is a commit, `spec(<change>): plan reviewed`.** `sj-apply` finds it by subject and
  compares the change folder with it, so a new session can tell, a rebase of the branch keeps it,
  and the diff shows what changed. No such commit means no review. The folder is added before the
  commit, since `git commit -- <path>` alone leaves new files out. Rejected: a line in
  `proposal.md`, which would change the file it vouches for; a file of hashes, which can't show what
  changed; taking `approval` as the proof, which doesn't cover `design.md` or `tasks.md` and doesn't
  exist for small changes.
- **Some edits don't count as a change to the plan:** the `approval` file, `Files:` lines (an
  orchestrator sends a feature back for those) and IDs that `sj ids rebase` renumbered. None changes
  what the reviewer judged.
- **Small and bug changes keep the plan review.** They get it today, in `sj-apply`. They skip only the
  approval. Rejected: dropping it for them, which is a loss of checking nobody asked for.
- **No plan review once the tests have begun.** Plan mode is for a plan with no tests or code. A
  scenario fixed in the middle of `sj-apply` goes to the user and the per-task review, as today.
- **An unsettled review goes to the user.** After the last round, the user sees the open findings and
  decides, as in `sj-apply`'s fix loop. The review then counts as settled and is recorded.
- **In a batch, the review comes before the approval `QUESTION` and before `clarified`,** so the
  orchestrator holds or releases a feature whose plan is settled. A finding only the user can
  decide goes up as a `QUESTION`.
- **`sj-propose` loses three comments to make room,** about 140 bytes: those beside `sj spec validate`
  and `sj spec check` in step 6, and `# dry run: drafts and counts` beside `sj spec infer`. The
  commands' output shows the same. If the new text doesn't fit, shorten the new text, not a rule.

## Risks / Trade-offs

- [The review now runs before the user has seen the plan, so a rejected plan wastes one review] ->
  Small next to asking twice. `sj-explore` has settled the direction by then.
- [An agent on the default branch would commit there] -> The step says to create the change's branch
  first.
- [A project upgrades with an approved change that has no record] -> `sj-apply` finds none and
  reviews before task 1, as today.
