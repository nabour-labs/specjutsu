## ADDED Requirements

### Requirement: A weakened test found on CI says how to reproduce it
When a test fails as `test-weakened` and `CI` or `GITHUB_ACTIONS` is `true`, the gate's fix line
SHALL also name those that are, say that the replayed test sees them, and show the local command
that sets them.

#### Scenario: GATE-241 The fix line names the CI variable and how to set it
- **WHEN** a test of TXT-002 fails as `test-weakened` under `sj gate --base main` with `GITHUB_ACTIONS=true` and `CI` unset
- **THEN** its `fix:` line ends with ``; this run set `GITHUB_ACTIONS=true`, which the replayed test sees: if it passes on your machine, reproduce it with `GITHUB_ACTIONS=true sj gate --base <base>` ``
- **THEN** with both variables unset, the `fix:` line ends at ``commit the change as `test(TXT-002): red` ``

#### Scenario: GATE-242 Both CI variables are named
- **WHEN** the same test fails with `CI=true` and `GITHUB_ACTIONS=true`
- **THEN** its `fix:` line ends with ``; this run set `CI=true GITHUB_ACTIONS=true`, which the replayed test sees: if it passes on your machine, reproduce it with `CI=true GITHUB_ACTIONS=true sj gate --base <base>` ``

#### Scenario: GATE-243 Only a variable set to true is named
- **WHEN** the same test fails with `CI=true` and `GITHUB_ACTIONS=1`
- **THEN** its `fix:` line ends with ``; this run set `CI=true`, which the replayed test sees: if it passes on your machine, reproduce it with `CI=true sj gate --base <base>` ``
