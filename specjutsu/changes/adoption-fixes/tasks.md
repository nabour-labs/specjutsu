# Tasks

## 1. The uncovered rule
Files: crates/sj-core/src/gate.rs, crates/sj-core/src/config.rs, crates/sj-core/src/authoring/**, crates/sj-cli/src/main.rs, crates/sj-cli/tests/**, crates/sj-core/tests/**
- [ ] 1.1 Read `[gate] uncovered` from the config (CONF-090, CONF-091, CONF-115, CONF-116)
- [ ] 1.2 Report uncovered scenarios of open changes in the gate (GATE-265..267, GATE-270)

## 2. Fix lines
Files: crates/sj-core/src/gate.rs, crates/sj-core/src/config.rs, crates/sj-core/src/authoring/**, crates/sj-core/src/agent_loop/**, crates/sj-cli/src/main.rs, crates/sj-cli/tests/**, crates/sj-core/tests/**
- [ ] 2.1 Fix line under an unidentified failure (GATE-268)
- [ ] 2.2 OpenSpec wording of the unarchived fix line in gate and verify (GATE-194..197, GATE-269, LOOP-226..230, LOOP-267)

## 3. Importing again
Files: crates/sj-core/src/import/**, crates/sj-cli/src/main.rs, crates/sj-cli/tests/**, crates/sj-core/tests/**
- [ ] 3.1 Skip features that are already imported, and rewrite the old refusal test and the `--force` help text (IMP-001, IMP-040..042, IMP-045)
- [ ] 3.2 Keep scenario IDs with --force (IMP-043)
- [ ] 3.3 Closing hint after a write that leaves an open change (IMP-044)

## 4. Migrating after an import
Files: crates/sj-core/src/migrate/**, crates/sj-core/src/import/**, crates/sj-cli/src/main.rs, crates/sj-cli/tests/**, crates/sj-core/tests/**
- [ ] 4.1 Migrate skips imported features and removes their sources (MIG-004, MIG-005, MIG-029)
- [ ] 4.2 Refuse a changed source, and name an unconverted constitution (MIG-030, MIG-031)

## 5. Docs
Files: README.md, site/manual.html, site/guides/**, CHANGELOG.md
- [ ] 5.1 README, manual and changelog: the uncovered rule and setting, the import and migrate behaviour, the fix lines (no-scenario: docs)
- [ ] 5.2 A note in both guides on what the next release changes (no-scenario: docs)
