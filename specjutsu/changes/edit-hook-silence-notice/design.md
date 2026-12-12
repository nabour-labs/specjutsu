## Context

The pre-edit decision lives in `sj_core::hook::decide`, which every agent's hook and
`sj hook check-edit` call. It resolves the git work tree that holds the target (ADAPT-040) and
judges by that tree's config, active task and ledger. Nothing it does leaves a trace, so a hook
that never loads is indistinguishable from one that allowed every edit. `sj doctor` reports which
hooks are installed (`enforcement::levels`) but not whether they run.

## Goals / Non-Goals

**Goals:**
- Make a silent hook visible through commands the agent runs anyway, whatever folder it started in.
- Never block and never fail `sj verify` because of this: it is information, not enforcement.

**Non-Goals:**
- Enforcing anything. The opt-in git pre-commit (`git-pre-commit-hook`) is the enforcing backstop.
- Telling a human's hand edits from an agent's. Both show as "changed without the edit hook".
- Reporting in `sj doctor`, the session-start hook or `sj task done`.

## Decisions

- **Record per file in `decide`, not per session.** A session-start marker would show that the
  agent started in the repository once, not that each edit was checked. Recording in `decide`
  covers every agent and `check-edit` with one change. Rejected: recording in each adapter's CLI
  entry point (eight places to keep in step).
- **Trace in the git directory, `<git-dir>/specjutsu/edits`.** It never shows in `git status`,
  needs no `.gitignore` line (existing projects only ignore `.specjutsu/ledger/`), and is per
  work tree for free. Rejected: `.specjutsu/edits` (needs a new ignore line, and an untracked file
  would itself look like a change to the gate); a file inside `.specjutsu/ledger/` (the ledger
  loader would read it and warn on every line).
- **Plain appended lines, read as a set.** Appending a short line is cheap enough for every edit;
  duplicates are harmless. Rejected: JSON records with time and agent, which nothing here reads.
- **Compare against changes since the merge-base, in the project root's frame.** The notice builds
  its own list (`git diff --relative` plus untracked files under the root) and strips the root's
  folder from trace lines, so a project in a subfolder of its repository compares like one at the
  top. `Git::changed_files`, shared with the gate and audit, is left unchanged. Deleted files are
  dropped: no hook sees a deletion. Rejected: file mtimes, which checkouts and rebases reset.
- **Only when a pre-edit hook is installed.** Without one there is nothing that could have run,
  and `sj doctor` already says `instructions`.
- **"Never run" as one line.** A missing trace is the exact failure reported (the hook never
  loaded); one line says it better than listing every file.

## Risks / Trade-offs

- [The trace is never cleared, so a path checked on an earlier branch in the same work tree hides a
  later unchecked edit to it] -> accepted: the trace answers "did the hook ever run here", the
  question that matters; the CI gate still checks the result.

- [The first branch after upgrading reports files changed before the trace existed] -> one-time:
  the "never run" line names the cause until the first checked edit creates the trace; after that,
  files changed earlier show per file. The notice never fails anything.
- [The trace grows without limit per work tree] -> one short line per checked edit, read once per
  `sj verify`, `sj status` or `sj next`; cheap enough not to rotate.
- [Hand edits show as unchecked] -> intended: they were not test-first checked either. Worded as
  "changed without the edit hook", not as an error.
- [Agents ignore non-failing lines] -> the line also reaches the user in `sj status`; the
  enforcing answer is the git pre-commit change.
