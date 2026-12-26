# Tasks

## 1. Config
Files: crates/sj-core/src/config.rs, crates/sj-cli/tests/it/**
- [x] 1.1 Merge the cargo suites' env and refuse conflicting values (CONF-110)

## 2. Cargo runs
Files: crates/sj-runners/src/cargo.rs, crates/sj-runners/tests/**, crates/sj-core/src/**, crates/sj-cli/tests/it/**
- [ ] 2.1 Pass that env to `sj test`, the gate's runs and the verify build check (RUN-062, GATE-244, GATE-245, LOOP-246)

## 3. Docs
Files: README.md, site/manual.html, CHANGELOG.md
- [ ] 3.1 README: the `env` sentence and the replay paragraph's "for a suite that isn't Cargo", stating that all `cargo` suites share one merged `env`, that two values for one variable exit 2 (breaking), and that the gate's `CARGO_TARGET_DIR` wins in its base and replayed runs; manual if it says otherwise; and CHANGELOG (no-scenario: docs)
