## 1. Import
Files: crates/sj-core/src/import/**, crates/sj-cli/src/**, crates/sj-cli/tests/**, crates/sj-core/tests/**
- [x] 1.1 `sj import speckit --specs` reads the chosen folder and refuses one without features (IMP-012, IMP-013, IMP-006)

## 2. Migrate
Files: crates/sj-core/src/**, crates/sj-cli/src/**, crates/sj-cli/tests/**, crates/sj-core/tests/**
- [x] 2.1 `sj migrate --specs` imports, previews and removes from the chosen folder, and refuses one it cannot use (IMP-014, IMP-015, IMP-016, IMP-017, MIG-004, MIG-005)

## 3. Docs
Files: README.md, site/**, CHANGELOG.md, crates/sj-cli/src/**
- [x] 3.1 Document `--specs`: `README.md` (the command list, Importing Spec Kit, its "never modifies" sentence, Migrating, the `--diff` note on gitignored files), `site/manual.html` (`sj import speckit`, the `sj migrate` options and its `speckit` row, Preview, apply, undo), the two subcommands' help and `CHANGELOG.md` (no-scenario: docs)
