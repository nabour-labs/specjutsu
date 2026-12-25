# Tasks

## 1. Config and loading
Files: crates/sj-core/src/config.rs, crates/sj-core/src/spec.rs, crates/sj-core/src/trace.rs, crates/sj-core/src/drift.rs, crates/sj-core/src/testscan/**, crates/sj-core/src/lib.rs, crates/sj-cli/src/**, crates/sj-cli/tests/**, README.md, CHANGELOG.md, site/**
- [x] 1.1 The `[shared]` table and its errors (CONF-101, CONF-102, CONF-104)
- [x] 1.2 Load and trace the owned shared scenarios (CONF-103, CONF-105, TRACE-046..049)
- [ ] 1.3 Refuse a spec root that overlaps the shared folder, and say so where the docs list the `[shared]` errors (`README.md`, `site/manual.html`, `CHANGELOG.md`) and describe `--spec-root` as an override (CONF-106..109)

## 2. Gate
Files: crates/sj-core/src/gate.rs, crates/sj-core/src/gate/**, crates/sj-core/src/git.rs, crates/sj-core/src/spec.rs, crates/sj-cli/tests/**
- [x] 2.1 Base shared specs from the recorded commit (GATE-228, GATE-233, GATE-234, GATE-238, GATE-209..215, GATE-013, GATE-014, GATE-027, GATE-028)
- [x] 2.2 What a moved pin must prove (GATE-229..232, GATE-235, GATE-239, GATE-240)
- [x] 2.3 The base run and the replay see the shared folder (GATE-236, GATE-237)

## 3. IDs and tasks
Files: crates/sj-core/src/ids.rs, crates/sj-core/src/ids/**, crates/sj-core/src/run/**, crates/sj-core/src/hook.rs, crates/sj-core/src/agent_loop/**, crates/sj-core/src/authoring/**, crates/sj-core/src/gate.rs, crates/sj-cli/tests/**
- [x] 3.1 IDs across both folders (IDS-064..070)
- [x] 3.2 Tasks that name shared scenarios (LOOP-238..245)

## 4. Docs
Files: README.md, CHANGELOG.md, site/**, docs/competitive-analysis.md
- [x] 4.1 A shared specs section with its own CI example using `submodules: true`, and the changelog. Correct what the change makes wrong, in `README.md` and `site/manual.html`: the sentences saying a submodule counts as absent or isn't replayed, the lists of files that aren't source (add the shared pin and `.gitmodules`), and the next-free-ID rule. Say that spec stores ship and worksets stay planned in the v0.10 roadmap rows (`README.md`, `site/index.html`), the README paragraph on OpenSpec parity and `docs/competitive-analysis.md` (no-scenario: docs)
