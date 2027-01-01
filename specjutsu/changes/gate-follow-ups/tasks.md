## 1. Gate
Files: crates/sj-core/src/gate.rs, crates/sj-core/src/gate/**, crates/sj-core/src/ci.rs, crates/sj-cli/src/main.rs, crates/sj-cli/tests/it/**
- [x] 1.1 Credit a text-matched ID to its own change (GATE-310, GATE-311, GATE-313)
- [x] 1.2 Fix line under green-on-base, in the gate's output and the PR comment (GATE-312, CI-001..003)

## 2. Verify
Files: crates/sj-core/src/agent_loop/**, crates/sj-core/src/authoring/**, crates/sj-core/src/gate.rs, crates/sj-cli/src/main.rs, crates/sj-cli/tests/it/**
- [x] 2.1 Check the changes the branch archived (LOOP-278..285), and the `sj verify --help` text for `<change>`

## 3. Docs
Files: README.md, site/manual.html, site/index.html, CHANGELOG.md
- [ ] 3.1 README, manual and changelog (no-scenario: docs)
