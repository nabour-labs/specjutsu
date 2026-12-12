## Context

`sj spec infer` already knows each test's first and last line (`TestFn::line`,
`end_line`), so the test body is available without a parser.

## Goals / Non-Goals

- Goals: drafts a reviewer can confirm instead of write; readable headings; one command to
  close an inferred change's tasks.
- Non-Goals: understanding test semantics, calling a model, closing tasks implicitly.

## Decisions

- **Line-based drafting.** WHEN is the last two statements before the first assertion, THEN
  the first three assertions rendered as sentences (`` `a` equals `b` ``), then `and N more
  checks`. A full parser per language was rejected: three grammars for a first draft that a
  reviewer reads anyway.
- **One review marker line per scenario** (`- [NEEDS CLARIFICATION: confirm the drafted
  steps — see <file>:<line>]`), chosen with the user over a new `[draft]` heading marker,
  which would need new handling in check, clarify and archive.
- **Leaf JS titles, describe text only to disambiguate.** Dropping describe text everywhere
  would give duplicate scenario names in one requirement.
- **Placeholders become words** (`%s` → `value`, `%#` → `case`, `$a.b` → `a b`). Reading the
  `.each` table to substitute the first row was rejected: the heading names every row.
- **`sj task done` ranges, chosen with the user** over tasks closing themselves at archive
  (hidden edits to tasks.md) and `infer --write --archive` (skips review). A refused task in
  a batch doesn't stop the others; the exit code is 1 if any was refused. An unknown task
  number refuses the whole call before any box is checked.

## Risks / Trade-offs

- Drafted text can misread a test (e.g. a helper that asserts). The review marker keeps
  `sj spec check` failing until a reader confirms each scenario.
