# Tasks

## 1. Adopt
Files: crates/sj-core/src/adopt.rs, crates/sj-cli/tests/it/adopt_cmd.rs
- [x] 1.1 Use the vitest config's literal `include`, or the default globs with a note (CONF-092, CONF-093, CONF-094)
- [ ] 1.2 Name the package's other vitest configs (CONF-095)

## 2. Doctor
Files: crates/sj-core/src/doctor.rs, crates/sj-cli/src/main.rs, crates/sj-cli/tests/it/doctor_cmd.rs
- [ ] 2.1 Hint at the setup command when dependencies aren't installed (CONF-096, CONF-097)
- [ ] 2.2 Look for pytest's executable instead of calling `uv`; the test's fake `uv` must be able to create `.venv` with only itself on `PATH` (CONF-098)

## 3. Closed pipe
Files: crates/sj-cli/src/main.rs, crates/sj-cli/tests/it/doctor_cmd.rs
- [ ] 3.1 End quietly with exit code 141 when the reader closes the pipe; the test checks that each full output is over 75,000 bytes (CONF-099)

## 4. Docs
Files: README.md, site/manual.html, CHANGELOG.md
- [ ] 4.1 Update the README's and the manual's `sj adopt` and `sj doctor` text and the changelog, and run each example against the built `sj` (no-scenario: docs)
