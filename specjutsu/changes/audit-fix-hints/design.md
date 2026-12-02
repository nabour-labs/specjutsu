## Context

`ci::audit_hint` holds a one-line fix for each audit finding kind, but only
`render_audit_markdown` calls it. `AuditReport::render` (the `sj audit` text output) and the
gate's text output print `fail <kind> <target>` with nothing after it. The gate turns audit
findings into plain strings in `merge_audit`, so the kind and target are gone by the time it
prints.

## Goals / Non-Goals

**Goals:**
- Every failing audit finding in text output says how to fix it.
- Findings a trailer can allow come with the exact trailer, target included, so it matches.
- Machine readers (`--json`) get the same information.

**Non-Goals:**
- Hints for warnings or for gate failures that aren't audit findings.
- Linking removed tests to reworded scenarios (a possible follow-up).
- Changing which kinds can be allowed. Any kind still matches a trailer; we only suggest one
  where a reason is a legitimate fix.

## Decisions

- **Store `hint` and `allow` on `Finding`.** Text and JSON both read the same fields. The
  alternative was to compute them at render time from `kind`, but the gate has lost the kind by
  then.
- **Move `audit_hint` into `audit.rs`** and have `ci.rs` call it from there, so the markdown and
  text versions can't drift apart.
- **Gate JSON: a `fixes` map keyed by the failure line.** `failures` stays `Vec<String>`, so
  current readers don't break. Rejected: turning `failures` into objects (**breaking**).
- **Suggest trailers only for removed, skipped and weakened tests.** A focused test or a new
  test without assertions is never correct to approve, so suggesting a trailer there would invite
  misuse.
- **Reject the literal `<reason>` placeholder.** Without this, pasting the suggested line
  unchanged would silently approve the finding.

## Risks / Trade-offs

- Text output grows by one or two lines per failure. That's acceptable, since each failure
  already needs action.
- Tests that match whole-output strings may need updating. Most use `contains`.
