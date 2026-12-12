## Why

Two teams adopting specjutsu on existing repositories hit the same walls with
`sj spec infer`. Every drafted scenario came out as two clarification markers (one team
needed three subagents to fill 109 of them), JS/TS headings carried the whole `describe`
chain and copied `it.each` placeholders like `%s` literally, and the generated proposal
itself contained the marker text, so a grep for open markers always matched it. Archiving
the inferred change then took one `sj task done` per test file (16 calls for one change)
for tasks that only record behaviour the tests already prove.

## What Changes

- `sj spec infer --write` drafts each scenario's WHEN from the test's statements before its
  first assertion and its THEN from its assertions (`assert_eq!`, `expect(x).toBe(y)`,
  `assert x == y`, `pytest.raises`, …), and adds one review marker line per scenario so
  `sj spec check` still reports it. A step it cannot draft keeps today's marker.
- JS/TS headings drop the enclosing `describe` titles unless two tests in one file would
  then share a heading, and `it.each`/`test.each` placeholders (`%s`, `%d`, `%#`, `$name`)
  become words.
- The generated `proposal.md` no longer contains the marker text.
- `sj task done` takes several task numbers, ranges (`1.1-1.7`) and `all`, checking each
  through the same gate.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `authoring`
- `loop`

## Impact

`crates/sj-core/src/authoring/infer.rs`, `crates/sj-core/src/agent_loop/task.rs`,
`crates/sj-cli/src/main.rs`, their tests, README, and the sj-propose skill text.
