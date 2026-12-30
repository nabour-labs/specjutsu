# Tasks

## 1. Baseline on import
Files: crates/sj-cli/**, crates/sj-core/**
- [x] 1.1 `sj import speckit --write --baseline` writes, merges, refuses and reports the baseline (IMP-045..050)

## 2. Docs
Files: README.md, site/**, CHANGELOG.md
- [ ] 2.1 Add `--baseline` to the import's flag lists (README near lines 613 and 3926, the `<dl>` near `site/manual.html:1098`); correct "the first baseline lands in its own commit" (README and manual, "Adopting a baseline"); say to run `sj adopt` first, that the gate still fails `untested` for finished features, and that a re-import is refused; add the CHANGELOG entry (no-scenario: docs)
