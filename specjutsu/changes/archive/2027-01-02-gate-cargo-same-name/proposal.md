## Why

At head, `sj gate` runs the Cargo tests once (`cargo test --workspace --no-fail-fast`) and keeps
the results as one flat list of libtest paths, with nothing saying which package or test target
printed each line. It then looks a linked test up by function name only and takes the first result
that is `name` or ends in `::name`. When two tests share a function name, the first one's result
stands for both, so a failing linked test can be reported as passing and the gate passes although
it shouldn't (#343).

Every reader and writer of the results that are looked up by function name (P17):

| Place | Role | Same bug? |
| --- | --- | --- |
| `cargo_test` → `parse_libtest` (`crates/sj-runners/src/cargo.rs`), called by `gate::run` for the head run | writer | it keeps no record of which binary printed a result; left as it is, and a shared name is resolved by a run of the test's own target |
| `Run::outcome` (`cargo.rs`), called by `gate::evaluate` for `failing` and `not-run` | reader | yes: first match by name in the whole workspace |
| `gate::record_proof` (`crates/sj-core/src/gate.rs`), for the ledger record's outcome and path | reader | yes: its own copy of the same first match |
| `CargoTarget::result` (`gate.rs`), called by `run_in_checkout` for the base run and the test-drift replay, one `cargo test` per test target | reader | partly: a module target's test is found by its module path (GATE-126), but a test in a file that is its own target (`tests/a.rs`) is the first match by name, so `sub::works` of its file module `tests/sub/mod.rs` stands in for its own `works` |
| `gate::evaluate`, full-suite rule (GATE-029): lists every failed result | reader | no: it reads every result and looks none up |
| `gate::evaluate`, `test suite failed to build at head` | reader | no: reads only whether there are results |

`sj test` matches results by function name too; its limits are documented in the README ("The check
can miss a lost test when a same-named test supplies its result") and are not part of this fix.

The existing head tests (GATE-005/006) use one test per name, and GATE-126 gives its two `works`
tests the same head result, so nothing showed the sharing.

Kind: bug

## Current Behaviour

Reproduced with a real `sj gate --base main` on a one-crate repository whose `add` is `a - b` on
base and `a + b` at head. The change adds AUTH-004 with test `works`, `assert_eq!(add(2, 2), 4)`,
and AUTH-005 with test `works`, `assert_eq!(add(1, 1), 3)`, which fails at head.

- The tests are in `tests/a.rs` and `tests/b.rs`: the gate exits 0 with
  `gate: pass — 2 scenarios proven (2 red:assert)`.
- The tests are in `tests/it/a.rs` and `tests/it/b.rs`, modules of one target: the same output.
- AUTH-005's `works` is in `tests/a.rs`, which has `mod sub;`, and `tests/sub/mod.rs` has a
  `works` that passes at head: the gate exits 0 with `gate: pass — 1 scenario proven (1
  red:assert)`, while `cargo test` prints `sub::works ... ok` and `works ... FAILED`.

Read from the code, the same holds for two workspace packages: one `--workspace` run holds both
packages' results in one list. And on base, a `tests/a.rs` test `works` that passes there is taken
as red when `sub::works` fails there and is listed first. Within one binary libtest lists results
as tests finish, so these two cases came out wrong in some runs and right in others; with
`RUST_TEST_THREADS=1` the order is alphabetical and they are wrong every time.

## Expected Behaviour

A Cargo test's head result is the one its own test binary printed. When a test of a scenario the
change adds, modifies or implements shares its function name with another Cargo test of the
project, or with another result of the head run, the gate runs the test's own target again by
itself and takes the result from that run, among the results of that name its own file can have
printed: the one at the file's module path and those in the file's inline modules. A test in a
child module's file never stands in. In each case above the gate fails with `failing AUTH-005
works` and reports nothing for AUTH-004. A test that run has no such result for, or whose target
Cargo refuses to run because its `required-features` are not on, is `not-run`, whatever a
same-named test did. The ledger record of a proven test carries a libtest path of its own file.

One file can hold several tests of one name, at its root and in inline modules, and the gate
knows a test by file and name only (#344). At head, when their results differ, a failed one is
the test's result, then one that did not run, so a pass never stands for a failure there.

A test in a file that no test target builds, such as a unit test in `src/` or a shared module
under `tests/`, is not part of this fix: it keeps its result from the workspace run, looked up by
name as today. Such a test is `unverifiable` on base in any case, and there is no target to run
that is known to hold it.

On base and in the test-drift replay, which already run one target at a time, a test in a file
that is its own target no longer takes the result of a module that is a file of its own. Between
the file's root and its inline modules the first match is taken, as today.

A test whose name no other test has keeps its result from the one workspace run.

## Unchanged Behaviour

Same-named tests that all pass at head still pass the gate, also two in inline modules of one
file. A failing test in an inline module still fails the gate when the file's root has a passing
test of its name. A unit test inside `src/lib.rs` still gets its head result and is still `unverifiable` on
base as an inline test, also when an integration test of its package has its name and fails, in
a package with a library and in one with only `src/main.rs`. The workspace run, what it runs and
how its output is read don't change. Output lines keep their format.

## Impact

`crates/sj-core/src/gate.rs` and the new `crates/sj-core/src/gate/own_target.rs` only: `gate::run` finds the change's target tests with a shared
name, runs their targets again and puts the results in a new map in `gate::Input`; one function
reads a Cargo test's head result for `evaluate` and `record_proof`; `CargoTarget::result` gets
the rule for a file that is its own target. No new dependency, and the Cargo runner is not
changed.

A change that passed only because two tests shared a name can now fail. Tests with a shared name
run twice at head.

Three kinds of test that get a result today become `not-run` at head, all only when the name is
shared. One is a test that exists or runs only with a Cargo feature that another workspace member
turns on, or whose target builds only with it: the workspace run unifies features across
packages, the run of its own target doesn't. The second is a test in an inline module `m` of its file when a file `m.rs` or `m/mod.rs` lies
next to it, because the result can't be told from that file module's. The third is a test in a file that a
module target mounts under another name (`#[path = "foo_bar.rs"] mod x;`), whose results are not
under the file's own path; the base run already finds nothing for such a file, so this shows only
where red-on-base is skipped. A name of its own fixes each.

Not fixed: a unit test in `src/`, or a test in a shared module under `tests/`, with a shared name
can still take a same-named test's result at head.

## Clarifications

- How is a result tied to its test binary? → Not by reading the workspace run's output, which
  three plan reviews showed can't be done safely, but by running the target of a test with a
  shared name again by itself, as the base run does.
- What about a test whose file no test target builds (a unit test in `src/`)? → Left as it is:
  looked up by name in the workspace run. Running its package again was planned and dropped,
  because that run can build a namesake without the test itself.
- Does this fix #344 (two same-named tests of one scenario in one file)? → No. The head result is
  keyed by test file and name, like the gate's other per-test maps, so several tests of one name
  in one file (at its root, in inline modules) still aren't told apart: at head a failed result
  wins among them, and on base the first match is taken as before. #344 is a separate fix.
