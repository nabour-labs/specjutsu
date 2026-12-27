## Context

`parse_spec` picks sections and lines out of `spec.md`; whatever it doesn't pick is written
nowhere. The other files of a feature are already copied byte for byte into the change folder.

## Goals / Non-Goals

**Goals:** no text of `spec.md` is lost, whatever its shape; fenced `FR` examples are not imported.

**Non-Goals:** making the generated specs or `proposal.md` carry more of the text, such as wrapped
Given/When/Then clauses. Fenced numbered items under **Acceptance Scenarios** are unchanged.

## Decisions

- **Copy `spec.md` whole**, as one more copied output. Rejected: carrying each dropped kind of line
  into the generated files, which holds only for the shapes someone thought of and rewrites the
  parser the unmerged `speckit-list-format` change also edits.
- **The name `speckit-spec.txt`**, at the change folder's root. Rejected: `spec.md`, which reads as
  the change's spec beside `specs/`.
- **Fences by `fence_mask` over the whole `spec.md`**, as the unrecognised-line report does, so the
  two can't disagree on nested fences. Rejected: a mask per section body.
- **A source `speckit-spec.txt` stops the import** with exit 2. Rejected: picking another name, which
  makes the copy's place depend on the feature. `--force` doesn't bypass it. The name is compared
  ignoring ASCII case, as macOS and Windows would resolve both to one file.

## Risks / Trade-offs

- The text is stored twice, in the copy and in the generated files.
- `.txt` keeps `sj spec check`, which reads every `.md` file of a change, from counting a marker
  twice. A marker in text the conversion drops is therefore not reported. Editors don't render the
  copy as Markdown. Rejected: a `.md` copy the check skips, which changes the checker, and
  `.md.orig`, which common ignore rules (`*.orig`) keep out of git.
