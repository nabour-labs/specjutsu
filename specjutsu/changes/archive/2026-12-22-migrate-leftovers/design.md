## Context

`migrate::plan` computes every step and its preview line, `migrate::apply` carries the plan out, and
`migrate::finish` runs the checks that `migrate_cmd` prints before `rollback: sj migrate --undo`.
Files under `docs/superpowers/` are already listed as `review <file> (kept)`.

The migration removes only what the old tool generated. Text the project wrote itself, such as
`AGENTS.md`, CI workflows and the guidance moved to `principles.md`, stays and can name commands and
skills that no longer exist.

## Goals / Non-Goals

**Goals:**

- Someone who migrates sees which files to fix by hand, before and after the write.
- Someone with untested scenarios learns about the baseline at the moment they need it.

**Non-Goals:**

- Editing those files, or failing because of them.
- Finding every sentence about the old tool.

## Decisions

### Match commands, skills, packages and removed folders, not product names

- OpenSpec: `/opsx`; `@fission-ai/openspec`; the skills OpenSpec generates: `openspec-` followed by
  `explore`, `propose`, `onboard`, `sync-specs`, or `new`, `continue`, `apply`, `ff`, `update`,
  `verify`, `archive` or `bulk-archive` with `-change`; and `openspec` followed by `init`, `update`,
  `list`, `view`, `validate`, `show`, `archive`, `status`, `instructions`, `templates`, `schemas`,
  `new`, `config`, `completion`, `feedback`, `--version`, `-V`, `--help` or `-h`. The noun commands
  `change`, `spec` and `schema` are left out, because prose such as "an openspec change" would match.
- Superpowers: `superpowers:` followed by a name, `superpowers@` and `docs/superpowers`.
- Spec Kit: `/speckit`; `speckit-` or `speckit.` followed by `constitution`, `specify`, `clarify`,
  `plan`, `tasks`, `analyze`, `implement`, `checklist`, `taskstoissues` or `git-`; `.specify/`;
  `specify init`; `specify check`; `specify-cli`; and `github/spec-kit`.

These are what breaks after the migration. A path such as `openspec/specs` doesn't match, because the
spec root stays.

Rejected: matching the bare names. "Superpowers" is an ordinary word, and a sentence about history
isn't an instruction; plain `spec-kit` is the product name too. Also rejected: any `openspec-<word>`
or `speckit-<word>`, because a project's own `openspec-notes` skill isn't OpenSpec's.

### Only the tools given with `--from`

A project that migrates only OpenSpec still uses Superpowers, so its `superpowers:` lines are right.

### Read the files git tracks or would track, once each

`Git::files` lists them, so ignored folders such as `node_modules/` are skipped and the just-created
`principles.md` is included. Without a git repository the preview falls back to `project_files`.
Skipped: files gone from disk, symbolic links (a `CLAUDE.md` linked to `AGENTS.md` would be listed
twice) and files that aren't UTF-8 text.

Left out of the list: everything in `specs/` and `changes/` under the spec root, since specs and
history aren't instructions, and `docs/superpowers/` files already listed as kept. Other files
directly in the spec root are checked: `principles.md`, and an old `openspec/AGENTS.md` that is full of
`openspec` commands.

### The preview reads the planned text

For `principles.md` and `.claude/settings.json` the preview uses the text the plan would write, and it
skips files the plan removes. The planned principles text is `Plan.principles` when the OpenSpec step
sets it, otherwise the constitution the Spec Kit import would copy (`Plan.import`'s `principles`).
`principles.md` may not exist on disk yet, so planned files are added to the list. After `--write` the files on disk are read. Both print in the same place,
after the steps' lines, and before the diff of `--diff`.

Rejected: running the migration on a copy, as `--diff` does. It copies the whole project.

### Count gaps as `sj trace` does

`finish` counts the gaps `sj trace` would report that `trace-baseline.txt` doesn't list. The line tells
the user to commit first, because the gate wants the first baseline in a commit of its own with a
`config` exemption. One scenario reads `next: 1 scenario has no test; …`. If the count can't be made,
no line is printed: `sj doctor` and `sj spec validate`, printed just above, report a broken config or
spec.

## Risks / Trade-offs

- [A long list in a large repository] → one line per file, with a count.
- [A changelog that mentions an old command is listed] → the line says `review`, and nothing fails.
- [A malformed `trace-baseline.txt` hides the `next:` line without a reason] → only a project that
  already has a baseline can hit it, and its next `sj trace` names the bad line.
- [Prose such as "the openspec archive" is listed] → one extra line to review.
- [An adapter step that rewrites a file above a leftover can move it by some lines between preview and
  write] → only the line number differs; a new block is appended at the end of the file.
