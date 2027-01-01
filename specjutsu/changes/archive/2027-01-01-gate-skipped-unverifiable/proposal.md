## Why

`sj gate` keys what it knows about a test by (scenario ID, test name). Two tests of one scenario
with the same name, in different files, share that key, so one test's result stands for both. The
gate can then pass although it shouldn't (#329):

- the base results: a running suite's result overwrites the `unverifiable` record of a skipped
  suite's test;
- the test-drift replay: a passing test's replay overwrites a weakened test's;
- the untouched-test rule (GATE-081/082): a new test counts as untouched because another test
  with its name is.

The existing same-name test (GATE-258) has both suites skipped, so nothing ran to overwrite the
record.

Kind: bug

## Current Behaviour

Each case was reproduced with a real `sj gate --base main` and a fake `pnpm`.

- The Vitest suite of `apps/api` runs on base, the Playwright suite of `apps/app` is skipped
  without `allow_unverifiable`, and each has a CHAT-002 test `sends a message`. When the Vitest
  test fails on base the gate passes, `1 red:assert`, with no `unverifiable` line. When it passes
  on base the gate prints `green-on-base` twice and no `unverifiable` line.
- Two running Vitest suites each have that test, one green on base and one red: no
  `green-on-base` line.
- Two Vitest suites each have that test, committed as `test(CHAT-002): red`, and one is then
  weakened: the gate passes with no `test-weakened` line. With different names the line appears.
- A reworded AUTH-005 has an untouched test `refreshes`, a new test `refreshes` with another body
  in another suite, and a test `rejects expired` that is red on base. Both `refreshes` are green
  on base. The gate passes and reports both as `untouched`.

## Expected Behaviour

A test is identified by its scenario, file and name. Each test's base result, replay result and
untouched status are its own. So two weakened tests with one name give two `test-weakened`
lines, and when two skipped suites share a name, each `unverifiable` line carries its own suite's
reason.

## Unchanged Behaviour

Same-named tests that all fail on base still prove the scenario. A name shared by several skipped
suites is still a warning only when every one of them accepts (GATE-258). Output lines keep their
format.

## Impact

`crates/sj-core/src/gate.rs` and `gate/test_drift.rs`. The key type of the per-test maps in
`gate::Input` and `gate::Prepared::untouched` changes, so tests that build them are updated.
A change that passed only because two tests shared a name can now fail.
