## Context

`gate::history` reads the subjects of `<since>..HEAD` in `git log --reverse` order, collects the IDs
of `test(<IDs>): red` subjects, and fails each ID of a `feat(<IDs>)` subject that isn't among them
yet. Only `sj gate --since` runs it. On this repository's whole history it takes 0.06 s.

## Goals / Non-Goals

**Goals:** the author learns of the commit on their own machine while it can still be reworded;
nothing already pushed starts to fail; for an unpushed commit the answer is the one
`sj gate --since <root commit>` gives, ticket numbers aside.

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
The whole history is read only when an unpushed `feat` subject names such an ID.

**Only IDs with a prefix that the project's scenarios use are judged**, as the commit-msg hook does
(ADAPT-093, ADAPT-094). Ticket scopes such as `feat(JIRA-123): …` look like scenario IDs. `sj gate
--since` counts them, but it is run by choice; `sj verify` is run by everyone. A mistyped ID with a
known prefix is still reported.

**One line per commit**, naming all its IDs without a red commit, since one reword fixes them all. The JSON
problem has kind `no-red-commit` and the IDs in `ids`. In `advisory` mode it goes to a new
list, `history_warnings`: `approval_warnings` is about approvals, and prints no fix line.

**A shallow clone gets a note, not a problem.** When an ID has no red commit in reach and the clone is
shallow, the red commit may be below the cut. A red commit within reach still counts.

**A `[keep]` scenario's commit is `refactor(<ID>): …`.** The history check reads only `test` and `feat`
subjects, and `sj next --brief review` finds a task's commits by the ID in the subject, so the
reviewer still gets the commit. The commit-msg hook judges that subject by the active task's
scenarios, not by its own ID, so it can refuse one made while the active task has no red run. That is
accepted: the hook is opt-in, tests come before code in every task, and teaching it a third commit type
is a change of its own.

**`sj-finish` runs `sj verify` before it merges the default branch and again right before the push.** A
bad commit under a merge can't be amended, and commits can follow the first run. The first run is written
as plain `sj verify`: SKILL-066 and SKILL-092 keep `sj verify <change>` for the run after the merge, and
the check covers every unpushed commit, whatever change is named. SKILL-092 now says which run it means.

**Text that stays.** The commit-msg hook's rules and README's table of them (ADAPT-089..100): the hook
doesn't change. The `sj verify` comment in `sj-review` ("what CI would fail on, minus red-on-base"),
which becomes truer. `docs/migration-readiness.md` and the kickoff design, which describe past work.
The pull request template and AGENTS.md, which name the commit pair without saying what it may name.

## Risks / Trade-offs

- A project that squashes red and green into one local `feat(<ID>)` commit, and never runs
  `sj gate --since`, sees a new problem line. -> The fix line says what to do, `advisory` only
  warns, and the changelog names it.
- **A bad commit that is pushed before `sj verify` runs is not reported**, on that branch or later, and
  CI is the first to say so. -> The prompts stop it being written, and the skills run `sj verify` before
  a push. Only a hook would catch it at the commit itself.
- Without a remote, commits made directly on the local default branch are never judged, as they are on
  the base. -> They aren't pushed anywhere either.
- A commit pushed by a tool that doesn't update the remote-tracking branch still counts as unpushed. ->
  `git fetch` settles it.
