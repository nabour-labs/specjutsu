# Tasks

## 1. Count
Files: scripts/census/**, crates/sj-cli/tests/it/census_scripts.rs, crates/sj-cli/tests/it/main.rs, crates/sj-cli/tests/fixtures/census/**
- [x] 1.1 `count.sh` counts repositories by owner, with a stub `gh` whose answers follow the real search response, under made-up repository names (DIST-010..013, DIST-024)
- [x] 1.2 `count.sh` refuses unreliable results (DIST-014..019)

## 2. Publish
Files: scripts/census/**, crates/sj-cli/tests/it/census_scripts.rs
- [x] 2.1 `publish.sh` keeps one row per day on `sj-census` (DIST-020..022)

## 3. Run and document
Files: .github/workflows/census.yml, crates/sj-cli/tests/it/census_scripts.rs, CONTRIBUTING.md
- [x] 3.1 Daily workflow (DIST-023)
- [ ] 3.2 CONTRIBUTING section: reading the count, `--list`, the two secrets, that it is a lower bound, and the first manual run (no-scenario: docs)
