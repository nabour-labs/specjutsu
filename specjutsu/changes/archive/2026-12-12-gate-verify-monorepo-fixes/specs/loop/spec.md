## ADDED Requirements

### Requirement: sj verify runs without a default branch
When `sj verify` gets no `--base` and none of `origin/HEAD`, `origin/main`, `origin/master`, `main` and `master` resolves, it SHALL check against HEAD instead of exiting with an error, and SHALL print `note: no default branch found, so changes already committed on this branch weren't checked for scenarios; pass --base <ref>` on stderr. Every added scenario still needs a red run in the ledger.

#### Scenario: LOOP-067 Verify before the first push
- **WHEN** a repository has only a local branch `feature` (no remote, no `main` or `master`), and an open change adds AUTH-005 with a test proven red-before-green
- **THEN** `sj verify` prints the `note: no default branch found` line on stderr, `verify: ok` on stdout, and exits 0
