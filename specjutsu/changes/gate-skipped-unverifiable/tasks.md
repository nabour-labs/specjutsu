# Tasks

## 1. One result per test
Files: crates/sj-core/src/gate.rs, crates/sj-core/src/gate/**, crates/sj-core/tests/gate*.rs, crates/sj-cli/tests/it/gate_polyglot.rs, crates/sj-cli/tests/it/gate_suite_drift.rs, CHANGELOG.md
- [x] 1.1 Key the base results, drift replay results and untouched set by scenario, test file and name, through one helper used by every writer and reader in `crates/sj-core/src/gate.rs` (`run`, `run_in_checkout`, `untouched_tests`, `evaluate`, `proving_test`, `counterexample_of`, `record_proof`) and `gate/test_drift.rs`; keep the shared-name refusal among `unverifiable` tests; add a CHANGELOG entry (GATE-304..309)
