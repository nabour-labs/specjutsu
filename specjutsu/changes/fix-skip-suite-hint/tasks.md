# Tasks

<!--
One checkbox line per task, grouped under numbered headings. Each task names the scenario
IDs it covers in parentheses, for example (AUTH-005) or (AUTH-005..007). A task that covers
no scenario says why: (no-scenario: docs). A group may have a `Files:` line of
comma-separated globs directly under its heading; `sj watch` flags edits outside them.

A task that edits a shipped skill under crates/sj-adapters/assets/skills/<skill>/ also lists
skills/<skill>/**, .claude/skills/<skill>/** and .agents/skills/<skill>/** in `Files:`: this
repo checks in its own installed copies, and CI fails when `sj update --dry-run` would change
them. Run `cargo build -p specjutsu` before `sj update` so it sees the new text.
-->

## 1. Fix hint

Files: crates/sj-core/src/agent_loop/**, crates/sj-cli/tests/it/**

- [ ] 1.1 Send a scenario the gate can't prove for a skipped suite to `sj test` (LOOP-060..063, LOOP-270..272)

## 2. Docs

- [ ] 2.1 Describe the hint in the README and add a CHANGELOG entry (no-scenario: docs)
