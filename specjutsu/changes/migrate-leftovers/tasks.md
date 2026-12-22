# Tasks

## 1. Leftovers
Files: crates/sj-core/src/migrate/**, crates/sj-cli/src/main.rs, crates/sj-cli/tests/it/migrate_cmd.rs
- [ ] 1.1 After `--write`, list the files that still name a tool given with `--from` (MIG-019, MIG-020, MIG-021, MIG-025)
- [ ] 1.2 List them in the preview too, from the planned text (MIG-024)

## 2. Baseline
Files: crates/sj-core/src/migrate/**, crates/sj-cli/src/main.rs, crates/sj-cli/tests/it/migrate_cmd.rs
- [ ] 2.1 Count the untested scenarios and point to `sj trace --write-baseline` before the rollback line (MIG-022, MIG-023)

## 3. Docs
Files: README.md, site/manual.html, CHANGELOG.md
- [ ] 3.1 Describe the `review` and `next:` lines where README.md and site/manual.html cover `sj migrate`, and add the CHANGELOG entry (no-scenario: docs)
