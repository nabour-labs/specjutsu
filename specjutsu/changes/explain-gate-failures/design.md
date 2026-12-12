## Context

The gate already keeps a `fixes` map (failure line → hint) for audit findings, and
`sj gate` prints `        fix: <hint>` under such failures. `sj verify` problems carry an
optional `hint` printed the same way. The action's `comment.sh` writes the markdown body to
the job summary and the PR comment but nothing to stdout.

## Goals / Non-Goals

**Goals:** the Actions log names each failure and its fix; the fix for an unspecified change
names the exemption syntax and kinds; the kinds are listed from the CLI.

**Non-Goals:** new exemption kinds; changing how exemptions are parsed.

## Decisions

- **Hint beside the failure, not inside it.** `unspecified change: <files>` stays one line and
  the hint goes in `fixes` / the verify problem's `hint`. Rejected: appending the hint to the
  failure string, which would break anything matching the line (tests, `other_failures`'
  one-line list items, scripts parsing `fail    …`).
- **`--annotations <file>` on gate and audit.** The action needs both the markdown body and
  the failure list from one run; the gate runs the base suite, so running it twice is too
  slow. Rejected: parsing the failures out of the markdown (couples the script to the table
  layout), and printing `::error::` lines automatically under `GITHUB_ACTIONS` (hidden
  behaviour that would also fire for people running `sj gate` in their own workflows).
- **Kinds in `sj gate --help`** (an `after_help` section) rather than a new `sj exempt`
  command: the gate is where exemptions are checked, and help is where people look first.
- **`unknown exemption \`x\` (kinds: …)`** keeps the existing prefix.

## Risks / Trade-offs

- The hint is long for a log line → it sits on its own `fix:` line, so the failure line stays
  short.
