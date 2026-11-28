# Tasks

## 1. Files line
Files: crates/sj-core/src/authoring/**, crates/sj-core/src/spec.rs, crates/sj-core/src/agent_loop/next.rs, crates/sj-core/src/agent_loop/task.rs, crates/sj-core/tests/**

- [x] 1.1 Parse `Files:` under a task group; validate empty and misplaced lines; the tasks.md template comment mentions `Files:` (SPEC-074)
- [x] 1.2 `sj next` prints `files: <globs>` (LOOP-054)

## 2. Config
Files: crates/sj-core/src/config.rs, crates/sj-core/src/adopt.rs, crates/sj-core/tests/**

- [x] 2.1 `[watch] stuck_after`, default 5, at least 2 (CONF-042)

## 3. Watch core
Files: crates/sj-core/src/agent_loop/**, crates/sj-core/src/ledger.rs, crates/sj-core/src/git.rs, crates/sj-core/src/lib.rs, crates/sj-core/tests/**

- [x] 3.1 `WatchState::poll`: test lines with result change, task lines with counts (LOOP-043, LOOP-044)
- [x] 3.2 Edit lines from content hashes; first poll is a baseline (LOOP-045)
- [x] 3.3 Out-of-scope check with the change folder and linked tests in scope (LOOP-050, LOOP-051, LOOP-052)
- [x] 3.4 Stuck streaks, once per streak (LOOP-053)

## 4. Watch command
Files: crates/sj-cli/**, crates/sj-core/src/agent_loop/**, crates/sj-core/tests/**, Cargo.lock

- [x] 4.1 `sj watch [<change>] [--interval]`: several open changes, none open, zero interval (LOOP-046, LOOP-047, LOOP-049)
- [x] 4.2 Watch runs no tests and writes no records (LOOP-048)

## 5. Skill and docs
Files: skills/**, crates/sj-adapters/**, README.md, site/**, CHANGELOG.md, docs/**, .claude/skills/**, .agents/skills/**

- [x] 5.1 sj-propose shows a `Files:` line and names `sj watch` (SKILL-023)
- [x] 5.2 README, site manual (`sj watch`, `Files:` lines, `[watch]`), CHANGELOG (no-scenario: docs)
