## Context

`gate::history` reads the subjects of `<since>..HEAD` in `git log --reverse` order, collects the IDs
of `test(<IDs>): red` subjects, and fails each ID of a `feat(<IDs>)` subject that isn't among them
yet. Only `sj gate --since` runs it. On this repository's whole history it takes 0.06 s.

## Goals / Non-Goals

**Goals:** the author learns of the commit on their own machine while it can still be reworded;
nothing already pushed starts to fail; the answer is the one `sj gate --since <root commit>` gives.

**Non-Goals:** changing `sj gate --since`, `sj gate --base`, `sj task done` or the commit-msg hook;
rewording commits for the user; a setting to turn the check off.

## Decisions

**`sj verify` carries the check.** Every flow runs it before "done", before a task is closed and
before the push, in every project and with nothing to install.
- *The commit-msg hook* would be earliest, but it is opt-in, this repository doesn't have it
  installed, husky and similar setups bypass it, and ADAPT-096 lets a `[keep]` ID through.
- *`sj task done`* misses commits made after the last task, such as fixes from the final review.
- *`sj gate --base`* also runs in CI, after the push, when it is too late.

**A problem in `guided` and `strict`, a warning in `advisory`.** That is how `spec-changed` works. A
warning everywhere was rejected: agents act on `verify: ok`, and PR 244's commit would have gone out.

**Unpushed means reachable from HEAD, but not from the base or any remote-tracking branch**
(`git log HEAD --not <base> --remotes`). This leaves out commits merged in from the base and commits
already pushed, which only a history rewrite could fix.

**The red commit may be anywhere earlier in HEAD's history**, pushed or not, in the same order the
gate reads it. Verify and the gate share one function for reading subjects, so they can't disagree.
The whole history is read only when an unpushed `feat` subject names a scenario.

**Only IDs that a scenario in the specs or an open change has are judged.** Ticket scopes such as
`feat(JIRA-123): …` look like scenario IDs. `sj gate --since` would count them, but it is run by
choice; `sj verify` is run by everyone.

**One line per commit**, naming all its IDs without a red commit, since one reword fixes them all. The JSON
problem has kind `no-red-commit` and the IDs in `ids`. In `advisory` mode it goes to the list that
already holds the mode's other warnings, `approval_warnings`.

**A shallow clone gets a note, not a problem.** When an ID has no red commit in reach and the clone is
shallow, the red commit may be below the cut. A red commit within reach still counts.

**A `[keep]` scenario's commit is `refactor(<ID>): …`.** The history check reads only `test` and `feat`
subjects, and `sj next --brief review` finds a task's commits by the ID in the subject, so the
reviewer still gets the commit.

## Risks / Trade-offs

- A project that squashes red and green into one local `feat(<ID>)` commit, and never runs
  `sj gate --since`, sees a new problem line. -> The fix line says what to do, `advisory` only
  warns, and the changelog names it.
- A commit pushed by a tool that doesn't update the remote-tracking branch still counts as unpushed. ->
  `git fetch` settles it.
