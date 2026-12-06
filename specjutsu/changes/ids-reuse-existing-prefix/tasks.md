# Tasks

## 1. Prefix resolution
Files: crates/sj-core/src/ids.rs, crates/sj-core/src/authoring/infer.rs, crates/sj-cli/tests/ids_cmd.rs, crates/sj-cli/tests/spec_infer.rs
- [x] 1.1 sj ids reuses a capability's existing prefix, most used on a mix (IDS-004, IDS-005, IDS-023..026)
- [x] 1.2 sj spec infer uses the same prefix (SPEC-057, SPEC-058, SPEC-059, SPEC-061..064, SPEC-068, SPEC-070, SPEC-071, SPEC-083)
- [x] 1.3 A reused prefix collides even when fully numbered, ties pick the first (IDS-027, IDS-028, SPEC-084)

## 2. Docs
Files: README.md, site/manual.html
- [x] 2.1 README and manual describe the prefix order (no-scenario: docs)
