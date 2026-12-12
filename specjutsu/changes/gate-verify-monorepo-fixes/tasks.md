# Tasks

## 1. Base setup once per folder
Files: crates/sj-core/src/gate.rs, crates/sj-core/src/adopt.rs, crates/sj-cli/tests/**
- [x] 1.1 Run lockfile installs in the lockfile's folder, once per (folder, command); other setups per package (GATE-089)

## 2. Verify without a default branch
Files: crates/sj-core/src/agent_loop/**, crates/sj-cli/src/main.rs, crates/sj-cli/tests/**
- [x] 2.1 Fall back to HEAD with a note (LOOP-067)

## 3. Docs
Files: README.md, site/manual.html, CHANGELOG.md
- [ ] 3.1 Services and env CI example, setup folder, verify note (no-scenario: docs)
