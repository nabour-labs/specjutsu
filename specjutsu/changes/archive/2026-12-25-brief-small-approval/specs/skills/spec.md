## MODIFIED Requirements

### Requirement: A feature session asks once for the user's approval of its scenarios
The feature brief SHALL tell the session to ask for approval once, at the end of `sj-clarify` and
before it sends `clarified`, leaving `sj-propose`'s own approval step for then. It SHALL have the
session settle the plan review before that request, sending a finding only the user can decide as a
`QUESTION`; a fix SHALL settle it before it sends `clarified`. The request SHALL
be a `QUESTION` with a short summary of the proposal and each scenario's ID, name, WHEN and THEN.
The session SHALL run `sj spec approve <change>` only when the answer quotes the user's yes. If
the scenarios change after approval, it SHALL ask again, marking what changed. A small change (`Size: small` in
proposal.md), feature or fix, SHALL skip approval but not the plan review, and a session that
reviewed such a plan itself SHALL say so in a `STATUS <feature> note: …`. A change that stops being
small, at any step, SHALL drop that line, write design.md, settle the plan review again as
`sj-clarify` step 5 says and ask for approval before it goes on. After the yes it SHALL carry on from
the step it was at, first sending `clarified` again and waiting for go if it had not sent it or its
`Files:` lines changed.

#### Scenario: SKILL-124 The brief asks for approval once, with the full scenarios
- **WHEN** the installed `sj-orchestrate/feature-brief.md` is read
- **THEN** it says to ask once, at the end of `sj-clarify` and before `clarified` and not in `sj-propose`, with a `QUESTION` giving a summary and each scenario's ID, name, WHEN and THEN; to run `sj spec approve <change>` only on the user's quoted yes; to ask again, marking what changed, if the scenarios change; that a small change (`Size: small`), feature or fix, skips the approval, "not the plan review", and that a plan the session reviewed itself then goes in a `STATUS <feature> note: …`; and that a change which stops being small at any step drops `Size: small`, writes design.md, settles the plan review again as `sj-clarify` step 5 says and asks before it goes on, and after the yes carries on from the step it was at, first sending `clarified` again and waiting for go if it had not sent it or its `Files:` lines changed

#### Scenario: SKILL-156 A feature session settles the plan review before its approval question
- **WHEN** the installed `sj-orchestrate/feature-brief.md` is read
- **THEN** step 2 of its chain says the plan review and the approval wait for step 3, and step 3 names
  settling the open questions, then the plan review, then the one approval question, then
  `STATUS <feature> clarified`, in that order, and says a finding only the user can decide goes as a
  `QUESTION`
- **AND** its fix path says to run the plan review before `clarified`, and that a one-scenario fix
  skips the approval, "not the plan review"
