# Tasks

## 1. Only the unknown session goes without usage
Files: skills/sj-orchestrate/usage.md, crates/sj-adapters/assets/skills/sj-orchestrate/**, .claude/skills/sj-orchestrate/**, crates/sj-adapters/tests/orchestrate.rs, README.md, CHANGELOG.md
- [ ] 1.1 Say in `usage.md`'s "Without usage" that an unknown session turns usage off for that session only, regenerate the copies with `scripts/sync-adapter-assets.sh` and the built `sj update`, and amend the README's orchestrator settings and the Unreleased `sj-orchestrate` entry of CHANGELOG.md to match (SKILL-166; unchanged: SKILL-143, SKILL-144)
