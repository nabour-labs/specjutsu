# Tasks

## 1. Gate classification
Files: crates/sj-core/src/gate.rs, crates/sj-core/src/agent_loop/**, crates/sj-cli/tests/**
- [ ] 1.1 Waiting scenarios, classified once the branch takes them on (GATE-023, GATE-246..255, LOOP-262, LOOP-264); mark the merged scenario `[keep]` in the GATE-196 test fixture (design.md, Risks)

## 2. Local checks
Files: crates/sj-core/src/agent_loop/**, crates/sj-core/src/hook.rs, crates/sj-core/src/gate.rs, crates/sj-cli/tests/**
- [ ] 2.1 `sj task done` and the pre-edit hook require red for every waiting scenario (LOOP-034..037, LOOP-060..063, LOOP-263, ADAPT-048, ADAPT-049, ADAPT-138, ADAPT-139)

## 3. Docs
Files: README.md, site/manual.html, CHANGELOG.md
- [ ] 3.1 Describe waiting scenarios where the red-run rule is described (README: implemented and `green:linked`, `stale-test`, `sj verify` and `sj task done` with the new `fix:` line, the hook, "A test added for an old scenario"; site/manual.html: implemented, the pre-edit hook row, drift, `green-on-base`, `sj task done`), and add the changelog entry (no-scenario: docs)
