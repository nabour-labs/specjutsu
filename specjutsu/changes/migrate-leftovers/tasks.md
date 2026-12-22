# Tasks

## 1. Leftovers
Files: crates/sj-core/src/migrate/**, crates/sj-cli/src/main.rs, crates/sj-cli/tests/it/migrate_cmd.rs
- [ ] 1.1 After `--write`, list the files that still name a tool given with `--from` (MIG-019, MIG-020, MIG-021, MIG-025)
- [ ] 1.2 List them in the preview too, from the planned text, with a second MIG-024 test where the constitution of a `--from speckit` migration names `/speckit.plan` (MIG-024)

## 2. Baseline
Files: crates/sj-core/src/migrate/**, crates/sj-cli/src/main.rs, crates/sj-cli/tests/it/migrate_cmd.rs
- [ ] 2.1 Count the untested scenarios and point to `sj trace --write-baseline` before the rollback line (MIG-022, MIG-023)

## 3. Docs
Files: README.md, site/manual.html, CHANGELOG.md
- [ ] 3.1 Describe the `review` and `next:` lines and add the CHANGELOG entry. Update what they make incomplete: in README.md's "Migrating from OpenSpec, Spec Kit or Superpowers", the "Every run then" list, "The preview prints one line per file" and the sample after "ends with the counts"; in site/manual.html's `#migrating`, the first paragraph, "Preview, apply, undo" and the `--write` sample. Run each example against the built `sj` (no-scenario: docs)
