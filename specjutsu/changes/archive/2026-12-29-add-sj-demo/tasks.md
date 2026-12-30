# Tasks

## 1. The demo command
Files: crates/sj-cli/src/**, crates/sj-cli/tests/**, crates/sj-core/src/git.rs
- [x] 1.1 `sj demo` and `--runner cargo`, with the cargo project in the temporary folder: the loop to a passing gate and a refused deleted test, a step with another result, a missing git, and the user's git settings and repository left alone (DEMO-001..007, DEMO-012, DEMO-013, DEMO-018, DEMO-019)
- [x] 1.2 `--dir`: an absent or empty folder, inside a cargo workspace, a folder that holds files, a file (DEMO-008..011)
- [x] 1.3 The Node project, `--runner node`, Node as the fallback when cargo is missing, and a missing runner (DEMO-014..017)

## 2. Docs
Files: README.md, site/**, CHANGELOG.md, specjutsu/principles.md
- [x] 2.1 README: the Quickstart starts with `sj demo`, the command reference lists it, and a section describes its steps, flags and exit codes (no-scenario: docs)
- [x] 2.2 Website quickstart and the manual's command reference (no-scenario: docs)
- [x] 2.3 CHANGELOG entry, and `DEMO` in the prefix list of `principles.md` (no-scenario: docs)
