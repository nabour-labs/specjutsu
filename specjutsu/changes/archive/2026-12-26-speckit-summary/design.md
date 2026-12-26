## Context

`parse_spec` reads `FR` items only under `### Functional Requirements`, and scenarios only from a
user story's numbered acceptance items. Everything else is copied to `proposal.md` or dropped,
and nothing says which. The unmerged change `speckit-list-format` would teach the parser the
list forms; the user chose to build the summary independently of it.

## Goals / Non-Goals

**Goals:** say what was read and what was not; keep the default output short.

**Non-Goals:** reading new formats (`speckit-list-format`); changing `sj migrate`'s output;
moving the per-feature `gap` lines behind a flag; reporting IDs shared between features (the
user's choice: Spec Kit restarts `FR-001` in every feature).

## Decisions

- **Unrecognised is "defined but not used".** The parser notes which lines it turned into a
  requirement or scenario; a separate scan finds definition lines; the difference is reported.
  A parser that later reads more forms shrinks the list with no change here, and the scenarios
  use forms that `speckit-list-format` doesn't read, so it breaks none of them. Rejected: a second
  regex for the unsupported forms, which would drift from the parser.
- **A definition, not a mention.** The ID must start the line and be bold, a heading, a first
  table cell or followed by `:` or a spaced dash. Rejected: every line containing `FR-`, which
  lists each scenario that cites a requirement.
- **A table row is a citation when something else defines its ID.** Traceability tables repeat
  IDs on purpose, so a row never counts as a duplicate, and is listed as unrecognised only when
  no line outside a table defines its ID. Rejected: listing every row, which keeps any spec with
  such a table from ever reaching 0.
- **The `principles` line stays.** It is one line about the project, not the per-file list.
- **One line per file, with ranges** (`spec.md:12-27,31`). Rejected: one line per finding,
  which is thousands of lines for the repository in the issue.
- **`--files`** names the flag for the per-file list. Rejected: `--verbose`, which says nothing
  about what it adds. `--json` is unchanged by it and keeps `outputs`.
- **`--write` prints the same report**, so both runs of the command read alike.

## Risks / Trade-offs

- A line such as a bold `**FR-001 to FR-003** are deferred` is listed although it defines nothing.
  It costs one number in the list.
- Scripts that read the file list from the text output need `--files`.
