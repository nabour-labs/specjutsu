## Context

`gate::run` runs `cargo test --workspace --no-fail-fast` once at head and keeps a
`sj_runners::cargo::Run`: Cargo's exit status and a flat list of (libtest path, outcome) read
from stdout. `evaluate` and `record_proof` each look a test up in it by function name. The base
run and the drift replay instead run one `cargo test --test <t>` per target, in the crate's
folder, and look up through `CargoTarget::result`, which knows a module target's module path.
`gate::run` also has the source scan of the test functions in the packages `specjutsu.toml`
lists, with file and name; the workspace run also runs members the config doesn't list.

Three ways to tie each line of the one workspace run to its binary were planned and dropped in
plan review. Cargo names each binary on stderr and prints results on stdout. Pairing the two by
position is wrong when a `harness = false` target prints no block or doctests print two. Reading
both streams from one file in written order lets a child process's stderr text change a result
line, so a failing test can read as passed and a failure can vanish from the full-suite rule.

## Goals / Non-Goals

Goal: at head, on base and in the drift replay, no Cargo test's result stands for a same-named
test in another package, test target or module file.

Non-goals: two tests with one name in one file (#344); the head result of a test in a file no
test target builds, such as a unit test in `src/`, which stays a lookup by name; `sj test`'s own matching by name; naming
the file in output lines; changing how the workspace run is run or parsed.

## Decisions

- **The workspace run is untouched; a test with a shared name is run again in its own target.** A
  target test is a Cargo test linked to a scenario the change adds, modifies or implements: the
  tests `evaluate` and `record_proof` read a head result for. A target test's name is shared when
  the scan has another Cargo test function of that name (in any file it covers), when the project's
  Rust files declare `fn <name>` twice or more (the test's own file and members `specjutsu.toml`
  doesn't list included), or when more than one result of the workspace run matches it. A test whose name isn't shared keeps its
  result from the workspace run, as today: the only result of that name can only be its own. For
  a test whose name is shared, `gate::run` runs its own target by itself: `cargo test
  --no-fail-fast --manifest-path <crate>/Cargo.toml --test <target> -- <names>`, run in the
  project root with the suite's `env`, once per target, filtered to the shared names of that
  target's target tests. Run from the project root, it builds in the same folder as the workspace
  run whatever `CARGO_TARGET_DIR` is, in the suite's `env` or the process's. The test's result is
  what the head lookup below finds in that run. That run holds one binary, so nothing has to be
  attributed. Rejected: attributing the workspace run's lines (see Context). Rejected: running
  every linked test's target again, which doubles the head time of every change to close a gap
  only shared names have. Rejected: replacing the workspace run by per-target runs, which changes
  what runs at head and how features are resolved for every user.
- **The head lookup in the own-target run.** The candidates are the results of the name that the
  test's own file can have printed: the one named exactly `<module path>::<name>` (`<name>` in
  the target's root file), and each `<module path>::…::<name>` on whose way no module is a file
  of its own (`<dir>/<m>.rs`, `<dir>/<m>/mod.rs`, checked for every module on the way), that is,
  the results of the file's inline modules. The scan knows a test by file and name only, so it
  can't say which candidate is the linked test (#344). One candidate is the result. Among
  several, a failed one wins, then one that did not run, then a pass, whether they are at the
  file's root or in inline modules. With no candidate the test is `not-run`: a child module's
  file is another file, and its test never stands in. The base run and the replay don't use this
  lookup; they keep `CargoTarget::result`.
- **A file no test target builds is left as it is.** `crate::run::file_target` says which target
  the manifest builds a file into. When it names none (a unit test in `src/`, a shared module
  such as `tests/common/mod.rs`, a `[[test]]` rooted outside `tests/`), the test keeps its result
  from the workspace run, looked up by name as today, whether or not its name is shared.
  Rejected: running its package again (`--lib --bins`, `--test '*'`). Four plan reviews each
  found a case where that run doesn't build the linked test but does build a namesake, so a pass
  replaced the workspace run's failure; there is no target to name that is known to hold the
  test. These tests are `unverifiable` on base in any case (`inline test; move it to tests/`),
  so the gate already fails for them unless the user accepts unverifiable tests.
- **A target Cargo refuses to run.** When the own-target run has no result for the test because
  Cargo refuses the target (its `required-features` are not on in that run), the test is
  `not-run`.
- **One reader.** `gate::run` puts each re-run test's result into `Input::head_own:
  BTreeMap<(file, name), Option<TestResult>>`, keyed like `head_other`; `None` is a test its own
  run didn't report. One function, `head_result(input, test)`, returns a Cargo test's head
  result: its `head_own` entry when it has one, otherwise the workspace run's result of that
  name. `evaluate` and `record_proof` both call it, and `record_proof`'s own copy of the lookup
  is removed, so the ledger record carries the same result's libtest path. `evaluate` stays free
  of file access and process runs.
- **`CargoTarget::result` skips a file module's results in a file that is its own target.** For
  such a file it takes the first result of the name whose first module is not a file of its own
  beside the file (`tests/sub.rs`, `tests/sub/mod.rs`), and when none remains the first match, as
  today. It doesn't prefer the exact name: a test at the file's root and one in an inline module
  stay the first match of the two, as today, because preferring the root would make an inline
  module's green-on-base test read the root's red (shown in plan review). It never returns
  nothing where it returns a result today, so no test loses its base or replay result: there a
  missing result in a failed run counts as red. Both the base run and the drift replay go through
  `run_in_checkout`, whose one call of this function is the only place they look a Cargo result
  up, so GATE-320's base clause covers the replay's lookup as well. Rejected: fixing head only,
  which would leave the file module's stand-in on base.

## Risks / Trade-offs

- A branch that passed only because of a shared name now fails, which is the fix.
- Tests with a shared name run twice at head, and the gate starts Cargo once more per target
  that holds one. A test that is not safe to run twice in a row can fail its second run.
- The own-target run resolves features for its package alone, as the base run does, while the
  workspace run unifies them across packages. A shared-name test that exists, runs or compiles
  only with a feature another workspace member turns on (a `required-features` target, a
  `#[cfg(feature = …)]` test, a target that doesn't build without the feature) ran in the
  workspace run and is `not-run` in its own. The fix for
  the user is a name of its own or a feature the package enables itself.
- Namesakes the scan doesn't cover are found by searching every Rust file under the project root,
  but build output (a folder holding `CACHEDIR.TAG`, or `target` at the root), `.git` and linked
  worktrees below the root (a `.git` file whose `gitdir:` folder holds a `commondir` file;
  submodules and nested clones are searched), for `fn <name>` anywhere on a line, strings and
  comments blanked. Any function of the name counts, a test or not, so a helper function with a
  test's name makes that test's target run again. A test a macro generates, or a member outside
  the project root, is still not seen.
- A test function the scan doesn't see (one a macro generates) is not known as a namesake. If
  Cargo also doesn't run the linked test's own target, that namesake's single result is still
  taken. Two results of one name in the run are always caught.
- A test that fails in the workspace run and passes when its target runs alone (a flaky test, or
  one that depends on how the workspace unifies features) is taken as passed when its name is
  shared. A test whose name isn't shared keeps the workspace run's failure.
- A target with `test = false` is skipped by the workspace run but runs when named, so a
  shared-name test in one gets a result where one with its own name is `not-run`.
- At head, a shared-name test in an inline module `m` of its file, next to a file `m.rs` or
  `m/mod.rs`, has no candidate and becomes `not-run`: the gate can't tell the inline module's
  result from the file module's.
- At head, a shared-name test in a file that a module target mounts under another name
  (`#[path = "foo_bar.rs"] mod x;`) has no candidate and becomes `not-run`: its results are under
  `x::`, and the lookup expects the file's own path. The base lookup already finds nothing for
  such a file, so this shows only where red-on-base is skipped, as under a `refactor` exemption.
- A unit test in `src/`, or a test in a shared module under `tests/`, with a shared name can
  still take a same-named test's result at head. It is `unverifiable` on base.
- On base and in the replay, a test in an inline module whose name a file module of the same
  target also has is still the first match of the two.
- Within one binary libtest prints results as tests finish, so which same-named result came
  first varied from run to run. The tests of GATE-314's module clause, GATE-319 and GATE-320 set
  `RUST_TEST_THREADS=1`, which makes the order alphabetical, so their red runs don't depend on
  timing (P10).
