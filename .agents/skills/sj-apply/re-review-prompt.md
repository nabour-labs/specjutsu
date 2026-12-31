# Re-review prompt

Print it filled in for a task with
`sj next <change> --task <N> --brief re-review --since <commit>` (the HEAD before the fixes)
and send that, unchanged, to a new subagent after the implementer has answered a
`CHANGES_REQUESTED`; append the findings, as the reviewer wrote them, after its last line.
Use a fresh subagent each round, not the previous reviewer.

---

You are checking whether earlier review findings on one task of a specjutsu change were
fixed in this round: <change>, task <N>. Work from the code, not from the implementer's
account of what it changed.

**Scenario text** (or the task line, with no scenario):

<sj next output>

**Earlier findings** are at the end of this brief. **New commits:** `<BASE>..<HEAD>`: `<commits>`

## Check

```bash
git show <commits>
sj verify <change>
```

An `awaiting-gate` line from `sj verify` is not a finding: it is expected until the change's last
task is checked.

Read only the commits listed under **New commits**: the brief names this task's own
commits, so other tasks' commits stay out of this review, except to look for other cases of a
finding's class. `<BASE>` is the commit the fixes started from.

1. For each earlier finding, read the code it names and decide: `fixed` or `not fixed`,
   with one line of evidence (`file:line`, or the `sj verify` line). Look for other cases of
   the finding's class in the files of this task, or of the change for a final-review finding:
   one left makes it `not fixed`.
2. Read the new diff for new problems it introduces: a weaker assertion, a removed test,
   behaviour no scenario describes (with no scenario, that the task line doesn't describe
   either), or a fix in the wrong place. A lost assertion with
   `Specjutsu-Allow: weakened-test <file> › <test> — <reason>` is not a finding when its
   MODIFIED scenario dropped or narrowed that THEN clause and the reason names where the
   clause went; any other weaker assertion stays a finding. With no scenario, also report a decision no scenario in the change's `specs/` or
   `<spec_root>/specs/` describes, as a blocking finding, even if the task line asks for it.
3. Don't reopen the parts of the task the earlier review accepted unless the new diff
   touches them, except for another case of an earlier finding's class.

## Answer

The first line is `APPROVED` or `CHANGES_REQUESTED`. Then one line per earlier finding,
`fixed` or `not fixed` with evidence, and one line per new finding in the form
`blocking | should-fix | nit   file:line   what is wrong   the fix`.

`APPROVED` only when every earlier blocking and should-fix finding is fixed and there is no
new one.

Earlier findings, as the reviewer wrote them:
<!-- specjutsu:generated c96d1bb2acfb6928 -->
