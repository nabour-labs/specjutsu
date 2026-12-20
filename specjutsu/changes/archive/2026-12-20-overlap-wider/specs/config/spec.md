## ADDED Requirements

### Requirement: [overlap] lists the files parallel changes may share
`specjutsu.toml` MAY have an `[overlap]` table whose only key is `shared`, a list of globs relative
to the repository root, empty by default. A value that isn't a list of strings, an invalid glob or
an unknown key SHALL be an error naming it.

#### Scenario: CONF-087 The shared files list is read and checked
- **WHEN** `specjutsu.toml` is loaded with `[overlap] shared = ["CHANGELOG.md", "docs/*.md"]`, without the table, with `shared = ["docs/[x"]`, with `shared = "CHANGELOG.md"` and with `append_only = []`
- **THEN** the first gives those two globs and the second none; the others fail with an error naming `overlap.shared` and `docs/[x`, `overlap.shared`, and `overlap.append_only`
