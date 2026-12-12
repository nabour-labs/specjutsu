# Tasks

## 1. Install
Files: crates/sj-adapters/src/**, crates/sj-cli/src/main.rs, crates/sj-cli/tests/**
- [ ] 1.1 `sj init --agents git` creates or appends the marked pre-commit block (ADAPT-065, ADAPT-066)
- [ ] 1.2 `core.hooksPath` prints the line instead of writing (ADAPT-067)
- [ ] 1.3 `auto` leaves `git` out (ADAPT-068)

## 2. Check
Files: crates/sj-cli/src/main.rs, crates/sj-core/src/hook.rs, crates/sj-cli/tests/**
- [ ] 2.1 `sj hook git pre-commit` blocks staged source files before red (ADAPT-069, ADAPT-070)
- [ ] 2.2 Advisory mode warns and exits 0 (ADAPT-071)
- [ ] 2.3 Merges, rebases and cherry-picks are skipped (ADAPT-072)
- [ ] 2.4 A broken config or missing `sj` lets the commit through (ADAPT-073)

## 3. Doctor
Files: crates/sj-adapters/src/enforcement.rs, crates/sj-cli/src/main.rs, crates/sj-cli/tests/**
- [ ] 3.1 `git: hook` line and the hint when agent hooks lack it (ADAPT-074)

## 4. Docs
Files: site/manual.html, CHANGELOG.md, README.md
- [ ] 4.1 Document the git adapter and `--no-verify` in site/manual.html, README and CHANGELOG (no-scenario: docs)
