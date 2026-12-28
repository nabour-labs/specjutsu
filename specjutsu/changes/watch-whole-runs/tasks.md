# Tasks

## 1. Judge each run
Files: crates/sj-core/src/agent_loop/watch.rs, crates/sj-core/src/config.rs, crates/sj-core/tests/watch.rs
- [ ] 1.1 One test line per scenario per run, from `ledger::steps`, the history cleared on a shorter ledger; the stuck count stays per record until 1.2, and `watch.rs` doc comments follow (LOOP-043..049, LOOP-253..255, LOOP-258)
- [ ] 1.2 Stuck counts runs, and the doc comments in `config.rs` and `watch.rs` say so (LOOP-053, LOOP-256, LOOP-257, LOOP-259, CONF-042)

## 2. Docs
Files: README.md, site/manual.html, CHANGELOG.md
- [ ] 2.1 README and manual describe test lines and stuck by run; CHANGELOG entry. Stale text: README "per new test result" and "last `stuck_after` records", and the same in `site/manual.html`; also "until a `passed` record starts a new streak" in both and the manual's "A test line names the scenario IDs and the result"; both say renumbers aren't read (no-scenario: docs)
