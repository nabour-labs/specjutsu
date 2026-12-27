## Why

`sj import speckit` writes the parts of `spec.md` it understands and drops the rest: prose and
`AC-` lines after `**Acceptance Scenarios**`, the continuation lines of a wrapped acceptance item,
text of a numbered item outside its Given/When/Then clauses, and text before the first `###` under
`## User Scenarios & Testing` or `## Requirements`. `sj migrate --from speckit --write` then removes
the source folders, so that text exists only in git history.

It also reads an `FR` line inside a code fence, an example, as a real requirement.

## What Changes

- `sj import speckit` and `sj migrate --from speckit` copy each feature's `spec.md`, byte for byte,
  to `speckit-spec.md.orig` in the feature's change folder. A feature that already has a file of that name
  stops the import.
- An `FR` line inside a code fence under `### Functional Requirements` is no longer imported.

## Capabilities

### Modified Capabilities

- `import`: the source spec is kept whole, and fenced `FR` lines are not requirements.

## Impact

`crates/sj-core/src/import/speckit.rs`, and the import sections of `README.md` and
`site/manual.html`, and `CHANGELOG.md`. The unmerged `speckit-list-format` change edits the same parser and takes
IMP-007..011, so this change starts at IMP-023.
