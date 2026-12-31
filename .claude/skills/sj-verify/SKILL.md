---
name: sj-verify
description: Use when about to say work is done, fixed or passing, when committing a finished task, when a subagent reports success, and before opening a PR. Runs sj verify and treats every problem line as not done.
model: claude-sonnet-5-6
effort: low
---

# Verify before claiming done

Before saying work is done, fixed, passing or ready, answer:

- **What proves it?** For a change: `sj verify`. For a bug: its scenario test. If nothing
  can, say it isn't proven.
- **Did it run after my last edit, here?** A run before your last edit or merge, or in
  another worktree, is stale. On an unchanged tree `sj verify` reuses passing runs
  (`info    cached`); `--fresh` runs everything.
- **Does the output say what I'm claiming?** Read the summary, every problem line
  and the exit code. Claim no more than it says.

## Run and judge

```bash
sj verify            # every open change; or: sj verify <change>
```

- **`verify: ok`** is the only result that means done. It covers CI's gate checks
  except red-on-base, which runs on base.
- **Any problem line means not done.** Most print a `fix:` line: follow it. For
  `stale-test`, update the test; for `code-drift`, update the scenario and its test; for
  `not-property`, write a property test; for any other line without a fix, ask the user.
- **An exemption, a `non_source` entry or a `Specjutsu-Allow:` trailer needs the user's OK**,
  even when a `fix:` line offers it. The user's approval of a MODIFIED scenario that drops
  or narrows a THEN clause is that OK for a `weakened-test` trailer on its test naming
  where the clause went, and for no other trailer.
- **`awaiting-gate <ID>`** is normal between a change's tasks: leave it until every task is
  checked, follow its `fix:` line once. `verify: awaiting gate` is not done. For
  `(red run's tree is gone)`, commit and follow it now. If the gate says `green-on-base`, fix
  the test, never the ledger.
- **`unproven` for a scenario whose behaviour didn't change** (often one reworded under
  MODIFIED) can't fail first: mark it `[keep]` (`#### Scenario: SEL-001 [keep] …`), and it
  needs a test that passes on base and head. Never fake a red run.
- **`verify: ok` is not the request met.** Check the change does what the scenarios say,
  and nothing more.

Report the summary line and every problem line quoted.

## Subagents and other sessions

A subagent's report is not evidence. "DONE, all tests pass" is a claim. Look at its diff
(`git diff <base>..HEAD`) and run `sj verify <change>` yourself before you repeat it.

## Rationalizations

| Thought | Reality |
| --- | --- |
| "It should work now." | Run it. |
| "The subagent said it passes." | Check the diff, run `sj verify`. |

## Red flags

Stop and run `sj verify` before writing "done" with no output from this turn, committing
or opening a PR with no verify since the last edit, or reporting only the lines that passed.
<!-- specjutsu:generated 75447f159eb8234c -->
