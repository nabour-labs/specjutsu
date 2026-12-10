# Tasks

## 1. Claude hook
Files: crates/sj-cli/src/main.rs, crates/sj-core/src/hook.rs, crates/sj-cli/tests/**
- [ ] 1.1 Emit additionalContext JSON for warnings (ADAPT-054, ADAPT-055)
- [ ] 1.2 Leave blocks and clean allows unchanged (ADAPT-056)
- [ ] 1.3 Cap the context at 10,000 characters (ADAPT-057)

## 2. Other adapters
Files: specjutsu/changes/claude-hook-additional-context/**
- [ ] 2.1 Check each other adapter's host docs for whether exit-0 warnings reach the model and record it in design.md (no-scenario: investigation, results go in design.md)

## 3. Docs
Files: site/manual.html, CHANGELOG.md
- [ ] 3.1 Update the `sj hook claude pre-edit` row in site/manual.html (it says plain stdout) and add a CHANGELOG entry (no-scenario: docs)
