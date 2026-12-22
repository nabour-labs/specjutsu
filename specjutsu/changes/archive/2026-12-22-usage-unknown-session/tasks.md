# Tasks

## 1. An unknown --session is an error
Files: crates/sj-core/src/usage/**, crates/sj-cli/src/main.rs, crates/sj-cli/tests/it/usage_cmd.rs, README.md, site/manual.html, CHANGELOG.md, specjutsu/**
- [x] 1.1 Record the sessions the source read in `Loaded`, and make `sj usage` fail before it prints a report when a `--session` id is not one of them; document it in the `sj usage` parts of README.md and site/manual.html and under Unreleased in CHANGELOG.md (LOOP-231; unchanged: LOOP-232)
