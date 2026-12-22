## ADDED Requirements

### Requirement: sj usage refuses a session it can't find
`sj usage` SHALL exit 1, with one error line on stderr per unknown id and nothing on stdout, when a
`--session` id has no transcript, main or subagent, among the repository's transcripts, with and
without `--json` and whatever the other `--session` and `--branch` values match. A session with a
transcript SHALL be known even when none of its calls are counted.

#### Scenario: LOOP-231 An unknown session is an error
- **WHEN** the repository's transcripts hold session `s1` with a call on branch `a` and no session `ghost`, and the user runs `sj usage --session ghost`, `sj usage --session s1 --session ghost` or `sj usage --session ghost --branch a`, each with and without `--json`; or `sj usage --session ghost --session ghoul`
- **THEN** each prints `error   no Claude Code session ghost in this repository's transcripts; check --session` on stderr, prints nothing on stdout and exits 1, and the last also prints that line for `ghoul`

#### Scenario: LOOP-232 [keep] A known session with no call since the given time is not an error
- **WHEN** all of session `s1`'s calls are at 2026-12-01T10:00:00Z and the user runs `sj usage --session s1 --since 2026-12-01T11:00:00Z`
- **THEN** it prints `no usage recorded for the selected work` and exits 0, and with `--json` it prints a report with `total.calls` 0 and exits 0
