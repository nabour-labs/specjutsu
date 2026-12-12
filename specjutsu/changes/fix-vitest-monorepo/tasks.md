# Tasks

## 1. Adopt finds JS runners from scripts and the workspace root
Files: crates/sj-core/src/adopt.rs, crates/sj-core/tests/**
- [ ] 1.1 Detect vitest/jest from `scripts.test` and root dependencies plus test files (CONF-044, CONF-045)

## 2. Empty JS suites pass
Files: crates/sj-core/src/run/**, crates/sj-core/tests/**, crates/sj-cli/tests/**
- [ ] 2.1 Pass `--passWithNoTests` to vitest and jest (RUN-024)

## 3. Load errors are red in any run
Files: crates/sj-core/src/run/**, crates/sj-cli/tests/**
- [ ] 3.1 Record file-level load errors as build failures without a scenario scope (RUN-025)

## 4. Docs
Files: README.md, site/**, CHANGELOG.md, docs/**
- [ ] 4.1 Adopt detection, empty suites, load errors as red (no-scenario: docs)
