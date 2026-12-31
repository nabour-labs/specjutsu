# Tasks

## 1. Cargo suites honour skip
Files: crates/sj-core/src/gate.rs, crates/sj-core/src/config.rs, crates/sj-core/tests/**
- [x] 1.1 Leave a skipped cargo suite's tests off the base run and report them unverifiable; reword the `allow_unverifiable` refusal (GATE-276, CONF-113; unchanged: GATE-034, GATE-061, CONF-111, CONF-112, CONF-114)

## 2. Docs
Files: README.md, site/manual.html, CHANGELOG.md
- [x] 2.1 Say that `skip` holds for cargo suites too, and add a CHANGELOG entry (no-scenario: docs)
