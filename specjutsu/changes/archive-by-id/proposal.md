## Why

A user's change passed `sj spec validate`, `sj spec check`, `sj verify` and `sj gate`, its PR
merged, and only then did `sj spec archive` refuse it. They had reworded a scenario's title in
a MODIFIED block, and archive matches scenarios by their full heading. Nothing before archive
runs archive's own merge, so the refusal came after the last point where it was cheap to fix.

The same user found `[keep]` in their main specs. The marker says what one change must not
alter, so it means nothing once that change is archived, but archive writes it out (SPEC-043
asks for that). This repository's own specs carry it too.

## What Changes

- `sj spec archive` matches the scenarios of a MODIFIED requirement by ID. A scenario without
  an ID in `specs/` still matches by name, so a copy that gains its ID matches too.
- `sj spec validate` runs archive's merge without writing and reports a refusal as an error.
  `sj verify` reports it as an `archive` problem.
- `sj spec archive` writes ADDED and MODIFIED scenarios without `[keep]`.
- The gate still proves a `[keep]` scenario whose change is archived in the same pull request,
  and treats the marker's removal from an otherwise unedited scenario as unchanged.
- **BREAKING**: a MODIFIED copy that gives a scenario a different ID (SPEC-047) was a validate
  warning that archive then refused. It is now a validate error as well.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `authoring`: archive matching, archive output and validate.
- `gate`: `[keep]` after archive.
- `loop`: the `archive` problem in `sj verify`.

## Impact

- `crates/sj-core/src/authoring/archive.rs`, `authoring/validate.rs`, `gate.rs`, `spec.rs`,
  `agent_loop/verify.rs`.
- README.md, site/manual.html, CHANGELOG.md, and the sj-propose and sj-finish skills.
- No new dependencies.
