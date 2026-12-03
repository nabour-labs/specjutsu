## Context

JUnit reports, which every non-Cargo suite writes, give each `<testcase>` a `time` in seconds. The parser (`sj-runners/src/junit.rs`) drops it. Stable libtest's text output has no per-test time (`--report-time` is nightly-only), so Cargo tests can't be timed one by one. The ledger record has no timing field. `sj verify` already prints non-failing `warn` lines (`assumed`), and `[watch] stuck_after` shows the config pattern for a small numeric setting.

## Goals / Non-Goals

**Goals:**

- Show which scenarios' tests are slow, where agents look: `sj test` and `sj verify`.
- Stop new slow tests at the point they're written.

**Non-Goals:**

- Timing Cargo tests one by one, or timing the whole run.
- Failing `sj verify` or the gate on slow tests.
- Trend reports or averages across runs.

## Decisions

- **Time from the runner, not measured by `sj`.** `sj` runs a suite as one process, so it can't time tests itself; the JUnit `time` is the only per-test figure. Rejected: timing the whole run, which can't say which scenario is slow.
- **Optional `ms` field, same ledger format version.** Old records load, and readers that don't know `ms` ignore it. Rejected: bumping the format version, which would need a migration for no gain.
- **A parametrised test's time is the sum of its cases.** Several JUnit cases that join into one traced test (`.each`, parametrize) add their times: the cost the user pays on every run is the whole test's, so 100 cases of 60 ms is as slow as one case of 6 s. Rejected: the slowest case, which hides that cost.
- **Latest record only, in `sj verify`.** A test made fast should stop warning at once, and only tests this verify run ran for the scenario count, so a renamed or deleted test stops warning too. Rejected: an average, which keeps warning after the fix.
- **A warning, never a problem.** Slow is a cost, not a wrong result; failing on it would push agents to raise thresholds instead of fixing tests.
- **Default 5 seconds.** Long enough that ordinary integration tests stay quiet, short enough that a 30-second wait shows.
- **Guidance in `writing-good-tests.md`.** Every implementer reads it before writing a test. The fuller waiting techniques stay in `sj-debug/condition-based-waiting.md`.

## Risks / Trade-offs

- Cargo projects get no slow warnings → said in the README and manual, so nobody reads silence as fast.
- A runner's `time` may include setup → it's still the figure the user's own CI shows.
- Noisy machines can push a borderline test over the threshold once → only the latest record counts, so the next fast run clears it.
