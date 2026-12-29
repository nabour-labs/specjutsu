# Tasks

## 1. Pick the branch's change
Files: crates/sj-core/src/agent_loop/**, crates/sj-core/src/hook.rs, crates/sj-core/src/git.rs, crates/sj-core/tests/**, crates/sj-cli/src/**, crates/sj-cli/tests/**

- [x] 1.1 The edit hooks take the branch's change, warn without one, and name it in a refusal (ADAPT-133..137)
- [ ] 1.2 `sj next` and session-start take the branch's change first, and `sj next --help` and the doc comments on the pick say so (LOOP-261)

## 2. Docs
Files: README.md, CHANGELOG.md, site/**

- [ ] 2.1 README (hook, git hook and `sj next` text, and "Watching the agent" for `Files:`), `site/manual.html` and `site/index.html` wherever they say which task gates an edit or what a `Files:` line does, and the changelog entry (no-scenario: docs)
