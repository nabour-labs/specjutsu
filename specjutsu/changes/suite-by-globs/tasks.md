# Tasks

## 1. The gate follows the matched suite
Files: crates/sj-core/src/**, crates/sj-core/tests/**, crates/sj-cli/tests/**
- [x] 1.1 The scan records each test's suite and the gate uses it (GATE-288..294, GATE-297)

## 2. sj test and coverage map
Files: crates/sj-core/src/**, crates/sj-core/tests/**, crates/sj-cli/tests/**
- [x] 2.1 Scenario and suite scopes use the owning suites (RUN-016, RUN-017, RUN-093..097)
- [x] 2.2 Coverage map uses the owning suite (DRIFT-015)

## 3. allow_unverifiable per suite
Files: crates/sj-core/src/**, crates/sj-core/tests/**, crates/sj-cli/tests/**
- [x] 3.1 Accept it on any skipped suite, and refuse moved test files (CONF-111..114, GATE-256..264, GATE-295, GATE-296, GATE-298)

## 4. Docs
Files: README.md, CHANGELOG.md, site/**
- [x] 4.1 Describe per-suite routing and fix README.md (`allow_unverifiable` refusal and honouring rules, the `# one suite` example), site/manual.html (both rules, the `allow-unverifiable-added` row, "or one suite"), the unreleased #273 changelog entry, and add a changelog entry (no-scenario: docs)

## 5. Cached results
Files: crates/sj-core/src/**, crates/sj-core/tests/**, crates/sj-cli/tests/**
- [ ] 5.1 sj verify reuses only records that carry the scenario ID (LOOP-277)
