## Context

A subagent gets its brief, which `sj next --brief <stage>` prints from a prompt file, and in Claude
Code also its agent file (`.claude/agents/sj-*.md`). The agent files of `sj-tests`, `sj-implement`,
`sj-single` and `sj-review` say never to wait with `sleep`, but to run a command in the foreground,
or "in the background and wait for it to finish". The controller reads only `sj-apply/SKILL.md`, whose body is 5,998 of the 6,000 bytes the skill check allows.

In Claude Code, a subagent that ends its turn with a background run going is woken by the run's
completion notice. The controller's notification for that turn says the agent "is waiting on its own
background work", whether or not it has reported.

## Goals / Non-Goals

**Goals:**

- Give subagents one way to wait that starts nothing.
- Have the controller catch a report sent too early.

**Non-Goals:**

- Removing `Monitor` from the subagents' tools (possible follow-up).
- Changing the reviewer's prompts. The controller check covers reviewers' reports too.
- Changing any rule for tasks with no scenario.
- Changing `sj-finish.md`. It has no line on waiting for a run, and ADAPT-130 doesn't cover it.

## Decisions

- **Say how to wait, not only what to avoid.** Subagents told only what to avoid used something
  else: PR 240's was told to start no `sleep` timers and started `pgrep` monitors. Rejected: only
  adding more names to the forbidden list.
- **Foreground when the tool sends no notice.** The prompts also ship to tools other than Claude
  Code, where ending the turn could end the subagent. Rejected: ending the turn in every case.
- **The agent files get the rule too.** A subagent reads its agent file and its brief, so a vague line
  in one undercuts a precise one in the other. It also gives `sj-review` a rule of its own.
  Rejected: leaving them, since the brief alone would do for the writers only.
- **The controller trusts the app, not the report.** The rule is worded as "doesn't count while the
  app shows …", so it changes nothing in a tool that shows no background work. Rejected: asking the
  subagent, since PR 239's and PR 242's answers were wrong.
- **The controller has leftover timers stopped.** A loop that matches its own command never ends, so
  only waiting for the next notice could wait for ever.
- **Move the no-scenario rules, word for word.** They matter only for a `(no-scenario: …)` task.
  Rejected: trimming other rules, which weakened three of them in PR 242.
- **The always-review rule stays in `SKILL.md`** and is in the moved text too, so SKILL-028 holds as
  written and the reference file reads on its own.

## Risks / Trade-offs

- [The controller doesn't open the reference file] -> `SKILL.md` says to read it before such a task,
  and keeps the always-review rule.
- [Wording may fail again] -> the controller check doesn't depend on the subagent. Count `Monitor`
  calls after this merges, and remove the tool if timers go on.
