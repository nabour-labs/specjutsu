## Context

`gate::run` collects base results, reasons, messages and acceptance in maps keyed by (scenario
ID, test name). `untouched_tests` builds a set with that key, and `test_drift::check` reads the
same keys back from `run_in_checkout`. `head_other` is already keyed by (file, name).

## Goals / Non-Goals

Goal: no test's result stands for another test in the base run, the drift replay or the
untouched rule.

Non-goals: two tests with one name in one file (two `describe` blocks, or two Rust modules); the
head result of Cargo tests, which is looked up by name; naming the file in output lines.

## Decisions

- The key is (scenario ID, repository-relative file, test name), built by one helper that
  normalises the path as `test_key` does, and used by every writer and reader of these maps,
  the (ID, name, file) Cargo jobs included. Rejected: merging results per (ID, name) by picking
  the worst one, which loses a test's own result and prints the wrong reason. Rejected: adding
  the package and suite to the key, since a file belongs to one suite.
- Refusal to accept stays by (ID, name), but only among skipped suites' tests, so GATE-258 holds
  and a test of a running suite no longer refuses a skipped one. Rejected: accepting each skipped
  test on its own, which would change GATE-258.
- A failure line is printed per test, so two weakened or two green-on-base tests with one name
  give two identical lines. This is today's behaviour for `green-on-base`; the drift replay
  prints one line today and will print two. Rejected: de-duplicating, which hides how many failed.

## Risks / Trade-offs

A branch that passed only because of a shared name now fails, which is the fix. Code outside the
crate that builds `gate::Input` must use the new key; only this repository's tests do.
