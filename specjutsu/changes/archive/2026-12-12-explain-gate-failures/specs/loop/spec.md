## ADDED Requirements

### Requirement: sj verify shows how to exempt an unspecified change
`sj verify` SHALL print the gate's fix hint under an `unspecified change` problem.

#### Scenario: LOOP-090 Verify shows the exemption hint
- **WHEN** the branch edits `src/lib.rs` with no changed scenario and no exemption, and `sj verify` runs
- **THEN** the line `unspecified change: src/lib.rs` is followed by a `        fix:` line containing `Specjutsu-Exempt: <kind> — <why>` and `kinds: refactor, docs, config, chore, spike`
