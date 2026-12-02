## Why

When `sj gate` or `sj audit` fails on an audit finding, the terminal prints only
`fail removed-test <file> › <name>`. The fix hint, including the `Specjutsu-Allow:` trailer that
approves an intended removal, appears only in the markdown PR comment (`--format markdown`).
Agents and people running the gate locally never see the comment. In one case an agent deleted
tests for a requirement that was reversed. It saw no way to approve the removal and proposed
opening the PR with the gate still failing.

## What Changes

- Under each failing audit finding, `sj audit` and `sj gate` print its fix hint, indented on the
  next line.
- For findings a trailer can allow (`removed-test`, `skipped-test`, `weakened-test`), they also
  print a ready-to-paste `Specjutsu-Allow: <kind> <target> — <reason>` line.
- `sj audit --json` gives each finding `hint` and `allow` fields. `sj gate --json` gives a
  `fixes` map from each audit failure line to its hint and trailer.
- A trailer whose reason is still the `<reason>` placeholder counts as `allow without reason`,
  so pasting the line unchanged doesn't approve anything.

## Capabilities

### New Capabilities

### Modified Capabilities

- audit: failing findings show their fix in text and JSON output, and a placeholder reason is
  rejected.

## Impact

- `crates/sj-core/src/audit.rs` (Finding, render, apply_allows), `crates/sj-core/src/ci.rs`
  (hint text moves next to the finding), `crates/sj-core/src/gate.rs` (merge_audit, GateReport),
  `crates/sj-cli/src/main.rs` (gate text output).
- JSON output gains fields; existing fields are unchanged.
- README audit section.
