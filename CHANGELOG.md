# Changelog

All notable changes are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses
[SemVer](https://semver.org/).

## [Unreleased]

### Added
- `[gate] uncovered` in `specjutsu.toml`: `"fail"` (default) or `"warn"`. An older `sj` refuses a
  file that has it, so upgrade CI first.
- `sj import speckit --write` that leaves an open change ends with a `hint` line saying what that
  change still needs before the gate enforces it.
- `sj gate` prints a `fix:` line under an `unidentified` failure.
- `sj gate` prints a `fix:` line under each `green-on-base` failure, and the PR comment shows the
  same sentence as that row's hint.
- `sj verify <change>` accepts the name of a change the branch archived. It exited 2 with
  `no open change` before.
- A suite with `red_on_base = "skip"` can set `allow_unverifiable = true`: `sj gate` then lists
  its new tests' `unverifiable` lines as warnings instead of failing. Their head run is still
  required. The setting covers the tests of the suite that has it, and is refused on a `cargo`
  suite. `sj gate` honours it for a package's suites of a runner only when the change adds no
  test glob to them, every test glob of an accepting suite is a test glob of an accepting one
  at the merge base, and every test file it puts in an accepting suite is in an accepting one
  by the merge base's `specjutsu.toml` too, or when the change declares a `config` exemption;
  otherwise it reports `allow-unverifiable-added <package>:<runner>`, and `sj verify` reports
  the same line. A suite without `tests` has its runner's default glob, Playwright's from
  `testDir` in `playwright.config`, read on each side from its own, so changing `testDir` adds a
  glob. Older `sj` releases refuse a `specjutsu.toml` with the key (#273).
- `sj import speckit --write --baseline` adds the untested scenarios of the finished features it
  imported, and every orphan test, to `trace-baseline.txt`, keeping the lines already there. It
  exits 2 without `--write`, or, with or without `--force`, when a feature already has a spec
  from an earlier import, as a re-import can give an edited scenario a new ID: use it for a
  first import, and record later debt with `sj trace --write-baseline`. The gate still fails
  `untested` for those scenarios on the pull request that imports them (#271).

### Changed
- **BREAKING:** `sj verify` also checks the added and modified scenarios of each change the
  branch archived. A branch that printed `verify: ok` after an archive can now report `untested`,
  a failing test or `unproven`. Other scenarios of an archived change are still not checked, nor
  is a shared scenario that only a task of an archived change names. `sj gate` still checks that
  one, and fails it when it has no test.
- **BREAKING:** a branch that ticks a task naming a scenario of an open change on the merge base,
  or archives that change (`--force` included), now has to prove it: `sj gate` and `sj verify`
  classify it as added or modified, unless a checked task there already named it or the change was
  finished there. This holds whether or not a task on the merge base named the scenario, or it had
  an ID there (it is then matched by its name and steps), so names, work and ticks can be in one
  branch. With no test it fails as `untested`, where it was a `gap` warning, and a test that
  passes on base fails as `green-on-base`, where it was `green:linked`; mark the scenario `[keep]`
  when the behaviour already exists. Once the box is ticked, `sj verify` reports `unproven` when
  the ledger has only passing runs, until `sj gate --base <base>` records the red run. A new test
  alone still takes on only a scenario waiting for its code.
- **BREAKING:** where a package has several suites of one runner, each test now follows the
  suite whose `tests` globs matched its file, not the first suite listed: `sj test`, `sj gate`
  and `sj coverage map` use its `command`, `env` and `coverage`, and `sj gate` its
  `red_on_base`, `reason` and `setup`. Repeat any of `command`, `env`, `setup`, `coverage` and
  `red_on_base` (with its `reason`) that the second suite relied on the first for. This applies
  to `cargo` suites' `red_on_base` and `coverage` too: repeat `coverage` on a second `cargo`
  suite, or its tests are left out of the coverage map. `sj test <package>:<runner>` runs every
  suite of that runner, and where a command reports the whole package, a sibling suite's tests
  in that report carry no scenario ID, so `sj verify` never reuses them as a scenario's passing
  run (#324).
- `sj coverage map` gives a `cargo` suite's `coverage` command the `env` of every `cargo` suite,
  as `sj test`, `sj gate` and `sj verify` do for their Cargo runs. A variable another `cargo`
  suite sets now reaches that command, over the one `sj` inherited. Suites of other runners
  still get only their own `env`.
- **BREAKING:** `sj gate` fails with `uncovered <ID> (<change>)` when a change open in the spec
  root has at least one task and a scenario no task names, including changes already on the base
  branch. Name the ID in a task, or set `[gate] uncovered = "warn"`; mode `advisory` only warns.
  A scenario copied unchanged into a MODIFIED requirement needs naming too, unless it is
  `[keep]`. `legacy-tasks.txt` and the trace baseline don't excuse it.
- `sj import speckit` skips features already imported and prints
  `skipped <name> (already imported)`, adding `its spec.md changed since` when it did, and keeps
  an existing `principles.md`. Without `--baseline`, it no longer exits 2 with `already exist(s)`, and `--json` lists
  only the features not skipped.
- `sj migrate --from speckit` after `sj import speckit` still changes nothing, but now says which
  features are imported and to remove Spec Kit by hand, in the dry run too.
- When `specjutsu.toml` sets `spec_root = "openspec"` and `openspec/config.yaml` exists, the
  `unarchived` fix line of `sj gate` and `sj verify` names `openspec archive <change>` first.

### Fixed
- `sj gate` no longer takes a same-named test's result at head for a linked Cargo test in a file
  a test target builds: one whose function name another function shares has its own test target
  run again, so such tests run twice. A branch that passed only because of a shared name now
  fails. Other linked tests, such as a unit test in `src/` or a test in a shared module under
  `tests/`, are still looked up by name.
- A test with a shared name can now be `not-run` although `cargo test --workspace` shows it
  passing: when it needs a feature that another workspace member turns on, when it is in an inline
  module `m` next to `m.rs` or `m/mod.rs`, or when its file is mounted with `#[path]`. Give it a
  name of its own.
- On base, and when `sj gate` replays a scenario's tests as its last `test(<ID>)` commit left
  them, a file module's test no longer stands in for the test of the same name in the target's
  own file. A branch that passed only because of it can now fail, for example as `green-on-base`.
- When a branch archives a change, `sj gate`, `sj verify` and `sj drift` take on a scenario it
  held without an ID only under an ID that `specs/` has at head. Another open change's scenario
  with the same name and steps is no longer taken on with it; before, it was, and the gate
  failed it as `untested`.
- `sj gate` keeps each test's base result apart by its file, so same-named tests of one scenario
  in different files no longer stand for each other: a skipped test's `unverifiable` line or a
  green-on-base or weakened test is no longer hidden by another's result, and a new test isn't
  counted as untouched because a same-named one is. A branch that passed only because of a
  shared name now fails.
- **Behaviour change:** `sj test <package path>` and `sj test <package>:cargo` run only the
  Cargo workspace members in that package, so they run less than before. They used to run the
  whole workspace, or fail to build for a subfolder path. A package with a `cargo` suite and no
  member in it now exits 2, as does an unknown `<package>:<runner>` in a Cargo-only project.
- `sj test` runs Cargo once, however many `cargo` suites `specjutsu.toml` has. In a project that
  also had another runner's suite, an unscoped or package run with two `cargo` suites, a
  scenario with tests in two packages and `--affected` ran each test once per suite and counted
  it again. The run is now listed as one `<package>:cargo` suite, named after the first package
  the scope selects, so the other packages' entries are gone from `--json` `suites` and
  `not_run`.
- `sj verify` and `sj task done` no longer tell you to run `sj gate` for a scenario the gate
  can't prove because of a `red_on_base = "skip"` suite: the `fix:` line says to record red with
  `sj test <ID>` where the suite can run.
- `sj gate` no longer reports a scenario as `green:keep` or `green:linked` when one of its tests
  was accepted as unverifiable and so never ran on base. With no test red on base, the scenario
  isn't listed in `proven`, the PR comment shows `unverifiable`, and the pass line counts it, as
  in `gate: pass — no scenario proven; 1 unverifiable`. Pass or fail is unchanged (#321).
- `sj gate` now honours `red_on_base = "skip"` on a `cargo` suite: it no longer runs that suite's
  tests on base, and reports each added, modified or implemented scenario tested there as
  `unverifiable <ID> <test> (<reason>)`. A project with the setting that passed before now fails on
  such a scenario unless the gate runs with `--allow-unverifiable`. `allow_unverifiable` is still
  refused on a `cargo` suite, with a new message (#323).
- `sj import speckit --force` keeps the ID of a scenario whose GIVEN, WHEN and THEN lines are
  unchanged, so its tests stay linked. It still overwrites the converted files, edits included.
- In a linked worktree, a git hook that runs `sj` at the top of the work tree no longer judges
  the wrong files with `--root` for a subfolder, or in the installed block for a project in a
  subfolder, and reads that project's shared specs without `unset GIT_DIR`. A hook that changes
  folder before it runs `sj` still needs `unset GIT_DIR`, which isn't enough when git also set
  `GIT_WORK_TREE`: use `--root` instead of changing folder.
- A git hook run at the top of the work tree with a relative `GIT_WORK_TREE`, as from
  `git --work-tree=. commit`, no longer lets an unproven commit through, or judges files outside
  the project as its own, with `--root` for a subfolder. `sj` now reads a relative `GIT_DIR` and
  `GIT_WORK_TREE` from the folder it starts in, but only when git finds that git directory there
  by itself, so a work tree with no `.git` whose git directory is named with `--git-dir` is not
  covered.
- `sj spec validate` no longer fails with `task names no scenario` on every task of an unfinished
  feature right after a Spec Kit import. `sj import speckit` and `sj migrate --from speckit` list
  those tasks in the change's `legacy-tasks.txt`, and validate skips a task whose text is a line of
  it, so they no longer stop `sj spec approve` or `sj spec archive`. New or reworded tasks are still
  reported. An unfinished feature that holds its own `legacy-tasks.txt` stops the import with
  exit 2. A project imported earlier gets no list unless it is imported again with `--force`
  (#268).

## [0.11.0] - 2026-12-30

### Added
- `sj demo` writes a small project with one change of two scenarios into a new temporary
  folder, or into `--dir`, and runs the loop on it with the installed binary: a failing test,
  the code that passes it, a passing gate, then a gate that refuses a deleted test. It uses
  cargo, or Node 22 or later without it (`--runner cargo|node` picks one), needs git, and
  leaves the project in place.

### Changed
- **Breaking:** `sj ids reserve <change> <PREFIX> <n>` now gives the change `n` numbers that no
  scenario uses yet. It prints the unused numbers the change already holds and reserves only the
  shortfall, so a second run, for example from another session, no longer holds `n` more. It can
  print several `reserved` lines.
- **Breaking:** the edit hooks judge an edit by the branch's own open change, the one whose folder
  differs from the merge-base, instead of the first by name. Among several, a matching `Files:`
  line decides. When the branch's changes have no open task, or it has commits and no open change
  is its own, the edit is allowed with a `no active task` warning. `sj next` and the
  session-start line take the branch's change first. With two or more open changes, a refusal
  asking for a red run of the active task ends `, for change <name>`.
- **Breaking:** on a branch with commits of its own where no folder under `changes/` differs, an
  open change holds the files of each group whose `Files:` line names them while an open task of
  that group names a scenario waiting for its code, not `[keep]`. The edit hooks then refuse the
  edit without a red run, where the rule above would warn. The refusal ends `, for change <name>,
  whose Files: line covers this file; other work needs its own change (sj spec new)`.
- **Breaking:** a scenario merged to the default branch ahead of its code, in an open change whose
  task for it is unchecked, is now waiting for that code. The edit hooks and `sj task done` require
  a red run for it, so an edit or a task that passed before can be refused.
- **Breaking:** `sj gate` and `sj verify` classify a waiting scenario as added or modified once the
  branch takes it on: it checks a task naming it, archives its change (even with `--force`), or
  adds or edits a test for it. Its tests must then fail on base; one that passes there is
  `green-on-base`, no longer `green:linked`, except an old test of a modified one that the change
  left untouched, when another of its tests is red on base. `sj drift` reports a taken-on modified
  one whose tests didn't change as `stale-test`.
- **Breaking:** a task left unchecked when its code merged can no longer just be checked in a
  later pull request: that takes the scenario on. Mark the scenario `[keep]`, and approve the
  change again if it was approved.

### Fixed
- A change whose specs were merged before its code no longer lets source be edited with no failing
  test, or a task close on a test written after the code.
- Another open change on the default branch no longer makes the edit hook ask for its test,
  unless it is waiting for its code and its `Files:` line covers the edited file. Nor
  does it let a branch with commits edit source with no red run of its own change.
- `sj ids reserve`, `sj spec new` and `sj instructions` now number after the IDs that task lines
  in open changes' `tasks.md` name, so numbers planned for scenarios that haven't reached this
  checkout aren't handed to another change.
- A file name in a Vitest, Jest, Playwright or `junit` report, or the module a pytest classname
  starts with, is now read against all the test files of its suite, so a result or load error of
  another file with the same name is no longer recorded for a traced test, by `sj test`,
  `sj verify` or `sj gate`; nor is another file's hook failure by `sj test` or `sj verify`. A
  name longer than a suite file no longer joins it when it is another file on disk. When nothing
  else in the report or the run tells several files apart, the one nearest the package folder
  takes the name, and files equally near each take it. So if a runner is rooted below the package
  and the suite's `tests` globs also take a same-named file it never runs, an unscoped run may
  record no result for the test it did run: narrow the globs.

## [0.10.0] - 2026-12-29

### Added
- Shared specs: `[shared]` in `specjutsu.toml` names a git submodule of specs (`path`) and the
  `capabilities` this repository implements. Their scenarios are traced, tested, checked and
  gated like local ones, and a local task can name them. A moved pin needs proof for each owned
  scenario it adds or rewords, a local scenario can't reuse a shared ID, and new IDs are numbered
  after the shared ones. `sj` writes nothing in the shared folder. CI has to check out the
  submodule (`submodules: true`). A spec root that overlaps the shared folder, from `spec_root`,
  the default or `--spec-root`, exits 2. `sj status`, `sj drift`, `sj badge`, `sj view`, `sj watch` and
  `sj migrate` still read local specs only. A project in a subfolder needs `unset GIT_DIR` to read
  its shared specs in a git hook of a linked worktree.
- `sj import speckit` and `sj migrate --from speckit` take `--specs <dir>` to read Spec Kit
  features from a folder other than `specs/`. The migration removes only the feature folders it
  imported from there, though a folder inside `.specify/` goes whole with `.specify/` (#266).
- `sj import speckit` and `sj migrate --from speckit` copy each feature's `spec.md` byte for byte
  to `speckit-spec.txt` in its change folder, so text the conversion drops isn't lost when the
  migration removes the sources. A feature that holds its own `speckit-spec.txt`, in any casing,
  stops both with exit 2.
- `sj import speckit` and `sj migrate --from speckit` take `--history` to import every feature
  as current specs plus an archived change, whatever its tasks and status say (#267).

### Changed
- `sj import speckit` and `sj migrate --from speckit` take a feature as finished, even with
  unchecked tasks, when its header's `**Status**:` or `**Status:**` is Complete, Completed,
  Done, Implemented, Shipped, Released or Merged. They also read the archive date from
  `**Created:**`, not only `**Created**:` (#267).
- **Breaking:** `sj import speckit` and `sj migrate --from speckit` name a feature by its whole
  folder name, `193-some-feature` rather than `some-feature`, so references by number still
  resolve: its capability, its change and the `name` in `--json`. An `[ids.prefixes]` entry for an
  imported feature is keyed by that name; one keyed `some-feature` no longer applies. ID prefixes
  don't change. If an earlier version imported a repository that still has `specs/`,
  don't import it again: that writes numbered copies, with new IDs, beside the bare ones. It exits
  2 only when an imported constitution's `principles.md` is in the way, and `--force` then
  overwrites that file too (#269).
- **Breaking:** `sj import speckit` prints where each feature's source files go (`source → target`)
  only with `--files`. With or without `--write`, its text output now ends with a summary of the
  features, requirements and scenarios, the `FR-`/`AC-` lines it didn't use and the IDs a feature
  defines more than once, and `--json` carries `unrecognised` and `duplicates` per feature (#270).
- **Breaking:** `sj watch` judges each test run as a whole. It prints one test line per scenario
  of a run, not one per ledger record, with the scenario's latest result as `sj status` gives it,
  and `[watch] stuck_after` counts runs that leave a scenario not passed, not records. A run with a
  failing and a passing test of one scenario no longer prints `passed (was failed)` or ends its red
  streak. Tests with no scenario ID print no line, and renumbers from `sj ids rebase` still aren't read.
- **Breaking:** `specjutsu.toml` is refused (exit 2) when two `cargo` suites give one `env`
  variable different values.
- The `test-weakened` fix line names `CI` and `GITHUB_ACTIONS` when the run has them set to
  `true`, and shows how to reproduce the failure locally. The README covers this and the empty
  `test(<ID>)` commit that accepts an already-committed harness fix (#262).
- `sj-propose` says to keep a success case and the failure case the same code path handles in one
  task, so both can go red together (#263).
- In an `sj-orchestrate` batch, a small change, feature or fix, skips the spec approval but not
  the plan review. A change that stops being small asks for approval after all (#274).
- **Breaking:** `sj test <ID>` exits 1 when a suite it ran for the scenario reports none of the
  mapped tests there as passed or failed, such as a scenario whose only test is skipped or is
  built on another platform only (`#[cfg(unix)]`), or a test file the runner's config excludes.
  It prints `no test of <ID> ran in <suite>`, and `--json` lists the suites under `not_run`.
  `sj verify` prints `not-run <ID>` with its `fix:` line for such a scenario, instead of relying
  on older ledger records.

### Fixed
- A scenario run no longer passes, or records nothing, when a JUnit runner fails before any test,
  as when a setup or global setup throws: the mapped tests are recorded as `build-failed` and the
  runner's last lines are shown. A runner that only says it found no test records nothing, and
  the run fails as one that ran none of its tests.
- A hook that throws, in Vitest a `beforeAll` or `afterAll` and in Jest an `afterAll`, now records
  `build-failed` for the traced tests in its file or block, in any run, and fails a scenario run.
- `sj test <ID>` on a Cargo suite no longer passes when a selected test's binary stops before the
  test reports, as on `std::process::abort`, `std::process::exit(0)` or a segfault. The run fails
  with a `lost` line per test (`lost` in `--json`), the ledger records each as `failed`, and
  `sj verify` reports a `lost <name>  <ID>` problem with its `fix:` line. A package, `--affected`
  or unscoped run still misses a `std::process::exit(0)`. A lost test in a module is recorded by
  its function name, so only a whole run of the scenario, such as `sj test <ID>`, clears it.
- `sj status`, `sj ledger`, `sj spec show` and `sj task done` no longer report a scenario as passed
  when one of its tests failed. Its latest result was whatever record was written last; it is now
  the worst result across its tests, and a run with a failing test no longer counts as the green of
  red-before-green. A test's failure stays until it runs again or a passing whole run (`sj test`,
  `sj test <ID>`, `sj verify`, `sj gate`) replaces it, so a package, suite or `--affected` run can't
  hide it. `sj verify` doesn't reuse a run while the ledger holds the scenario red. Ledger records
  gain an optional `whole` field.
- The JS/TS test scan no longer loses tests after a JSX closing tag (`</div>`), an apostrophe in
  JSX text (`don't`), or a quote, backtick or `/` with no closer. A string continued with `\` over
  a CRLF line break is read as one string. A regex after an `if (…)`, `while (…)`, `for (…)` or
  `with (…)` condition, or first on its line after a block's `}`, is read as a regex. `sj audit`
  no longer lets a JSX helper without a semicolon take the next test's assertion.
- `sj import speckit` and `sj migrate --from speckit` no longer lose or overwrite a file when a
  feature holds its own `proposal.md`, `design.md` next to `plan.md`, or, while unfinished,
  `specs/<folder>/spec.md`. Both now exit 2, naming the file, and write nothing.
- `sj import speckit` and `sj migrate --from speckit` no longer let one feature overwrite another,
  as `specs/001-portal/` and `specs/002-portal/` did when both were unfinished, or both finished;
  each now keeps its number and is imported. Two features that would write one path, their folder
  names differing only in casing, exit 2, naming both folders, and write nothing.
- `sj import speckit` and `sj migrate --from speckit` no longer import an `FR-` line that sits
  inside a code fence as a requirement.
- A `cargo` suite's `env` now reaches `sj test`, the gate's head, red-on-base and replayed runs
  and the `sj verify` build check. Only the `sj drift` coverage command got it before. All
  `cargo` suites share the merged `env`.
- `sj gate`, `sj verify` and `sj ids rebase` no longer exit 2 when a git submodule's path matches a
  suite's `tests` glob, as in
  `reading <commit>:tests/vendor failed: git cat-file answered <id> missing`. A submodule counts as
  absent, as it already did in `sj audit`; only `sj gate` and `sj verify` read the specs of a
  `[shared]` one, from the recorded commit. The test-drift check doesn't take a moved submodule for
  an edited test.
- `sj gate` in a git hook of a linked worktree or a submodule no longer writes the tests it replays
  into your index, or your work tree. It replays them in its temporary checkout.
- `sj audit` and `sj gate` compare a branch's test file that has bytes that aren't UTF-8, such as a
  Latin-1 `é` in a comment, as they already did the base's. They took it for a deleted file and
  reported each of its tests as `removed-test`. `sj audit --registry` also checks the dependencies a
  branch adds to such a manifest, which it skipped without a word.
- `sj trace`, `sj test`, `sj gate` and every other command that looks for tests find those in a file
  with bytes that aren't UTF-8, such as a Latin-1 `é` in a comment. They skipped the file, so its
  scenarios looked untested, and in a Cargo project `sj test` exited 2 with `stream did not contain
  valid UTF-8`. `sj spec infer --write` and `sj ids rebase` change such a file without touching its
  other bytes.
- A test file that is there but can't be read stops these commands and `sj audit` with exit 2 and
  `cannot read <file>: …`. They took it for a file with no tests, and the audit for a deleted one.
  `sj migrate --write` prints it as a warning, and the pre-edit and git hooks name the file when they
  hold a change back.
- `sj gate` no longer exits 2 with `overlaying <file> on base: Is a directory` or `File exists` when a
  branch replaces a git submodule or a folder with a test file, or a file with a folder of test files.
  Where the base has a symbolic link at such a path, the base run no longer writes through it to a
  file outside its temporary checkout.

## [0.9.0] - 2026-12-22

### Added
- `sj verify` warns `unarchived <change> (<n>/<n> tasks done)` for each finished open change, with a
  fix line naming `sj spec archive <change>`, and lists them under `unarchived` in `--json`. It
  still ends with `verify: ok`.
- `[gate] unarchived = "warn"` in `specjutsu.toml` makes the gate's new `unarchived` failure a
  warning. The default is `"fail"`.
- `sj migrate` lists the project's files that still name a tool given with `--from`, in the preview
  and after `--write`: `review AGENTS.md:12 (2 lines name OpenSpec or Superpowers)`. It never edits
  them, and they don't change the exit code. A file that isn't UTF-8 isn't listed.
- `sj migrate --write` prints how many scenarios have no test and points to
  `sj trace --write-baseline`, on the line before the rollback line. Without new gaps it prints
  nothing about it.
- `sj adopt` takes a vitest suite's `tests` from a literal `test.include` in the package's
  `vitest.config.*`, without running it. When it can't use the `include`, it writes the default globs,
  as before, and prints `note    vitest: could not use include from <file>; check the tests of
  <package>:vitest`.
- `sj adopt` names each other vitest config in a package's folder, such as
  `vitest.deployed.config.ts`, in a note. It adds no suite for it. A `.d.ts`, `.d.mts` or `.d.cts`
  file is a type declaration, not a config, and gets no note.
- `sj doctor` prints `hint    dependencies are not installed: run <setup> (<n> suites)`, once per
  setup command, when runners are missing and there is no `node_modules` (for pytest, no `.venv`). The
  `missing runner` lines and the exit code don't change.
- `sj verify` reports each unpushed `feat(<IDs>)` commit that names an ID with no earlier
  `test(<ID>): red` commit, as `no-red-commit <IDs> (<commit> <subject>)` with a fix line. It is a
  problem in `guided` and `strict` mode and a warning, listed under `history_warnings` in `--json`,
  in `advisory`. A project that squashes red and green into one local `feat` commit sees this new
  line, even if it never runs `sj gate --since`. Commits already pushed aren't reported.
- The skills and agents that commit code say to name only IDs with a red commit in a `feat`
  subject, and to commit work on a `[keep]` scenario alone as `refactor(<ID>): …`. `sj-finish` runs
  `sj verify` before it merges the default branch and again right before the push.

### Changed
- **BREAKING** `sj gate --base` fails when the branch checks a change's last task and leaves the
  change under `changes/`: `unarchived <change> (<n>/<n> tasks done)`, with a fix line naming
  `sj spec archive <change>`. In `advisory` mode it is a warning. A change already finished on the
  merge base isn't reported. If your team archives after the merge or in a separate pull request,
  set `[gate] unarchived = "warn"` when you upgrade, or those pull requests fail.
- The text output of `sj gate` prints a warning's `fix:` line under it, as it does for a failure.
- The `sj-apply` skill says that an `unarchived` failure is expected at its gate run, before the
  final review.
- The `sj-apply` skill's rules for `(no-scenario: …)` tasks moved, word for word, to a reference file,
  `no-scenario-tasks.md`, which the skill says to read before such a task.
- The `sj-finish` skill tells a project that archives after the merge to set
  `[gate] unarchived = "warn"`.
- You are asked to approve a change's scenarios once, after the plan review: `sj-propose` and
  `sj-clarify` now have a fresh `sj-review` check the plan first. The review is recorded as the
  commit `spec(<change>): plan reviewed`, and `sj-apply` repeats it only when there is no record or
  the plan changed since.
- `Size: small` and `Kind: bug` changes still skip approval and still get the plan review, and
  `sj-orchestrate` feature sessions settle it before they ask you or send `clarified`.
  `[review] plan = false` still turns it off.
- **BREAKING** A stage left out of `[models]`, or every stage when there is no `[models]` table,
  runs on the balanced set: explore `claude-opus-5-6`/`high`, tests `claude-sonnet-5-6`/`high`,
  review `claude-opus-5-6`/`medium`, implement `claude-sonnet-5-6`/`medium`, finish
  `claude-sonnet-5-6`/`low`. After `sj update`, the Claude Code agents and stage skills carry
  those `model:` and `effort:` lines. A listed stage still uses only what it lists. Set
  `model = "inherit"` on a stage to run it on the session's model: its agent gets
  `model: inherit` and its skills get no `model:` line.
- The commented `[models]` block that `sj init` and `sj adopt` write is headed
  `# Default model per stage; uncomment to change. model = "inherit" uses the session's model.`
- The commented `[models]` and `[orchestrate]` blocks that `sj init` and `sj adopt` write name
  `claude-opus-5-6` and `claude-sonnet-5-6` in place of the 5.5 versions, at the same efforts.
- When a final `sj-review` approved a change, the `sj-finish` skill has a fresh `sj-review` check
  what came after the approval: the archive and any merge before the push, and a CI fix before the
  merge. The `sj-finish` subagent stops before the first push unless its brief names the last commit
  as approved or says `no final review`, and reports the head after a CI fix as not yet approved.
  The `sj-review` agent's description names `sj-finish` as a caller.
- A fix for a review finding covers every case of the finding's class, not only the one named: in
  the task, or in the change for a final-review finding. The re-review checks the class, and
  `sj-review` counts the other cases as part of the fix when you receive a review.
- `sj-propose` checks each clause of a SHALL sentence against a named scenario, and each
  `(no-scenario: …)` task against the requirement it touches.
- The `sj-propose` skill's details on drafting specs from existing tests moved to
  `existing-tests.md`, and the `sj-finish` skill's on a refused cleanup to `refused-cleanup.md`,
  word for word.

### Fixed
- The `sj-apply` test-writer, implementer and single prompts tell the agent to wait for or stop
  every background run, watch and timer it started, not only `sj test` runs, before it sends its
  report.
- The same prompts, and the `sj-tests`, `sj-implement`, `sj-single` and `sj-review` agent files, say
  how to wait for a background run: start no monitor, timer, `sleep` or process watch, end the turn
  without a report, and go on when the run's completion notice arrives. The prompts add that only
  that notice or the run's exit means it has ended.
- The `sj-apply` skill tells the main agent not to count a subagent's report while the app shows its
  background work still running.
- The `sj-retro` skill goes on without usage when `sj usage` is missing (it was added in sj 0.8.0)
  or fails, as it already does when `sj usage` finds no session.
- The `sj-orchestrate` skill goes on without usage when `sj usage` is missing (it was added in sj
  0.8.0) or fails: it writes `no usage` in the batch record, holds no feature for a `token_budget`
  and names what has no usage at the end of the batch. An unknown session
  (`no Claude Code session <id>`) doesn't turn usage off for the batch: on a budget check it names
  that feature once, doesn't hold it and tries it again, and it writes `no usage` only if the
  session is still unknown when it records its usage.
- `sj gate` and `sj verify` no longer start a git process for every spec, `approval`, `tasks.md` and
  test file they read from the base, which slowed them down with every change a project archived. On
  a small project a gate run starts 27 git processes with 3 archived changes and with 60; it was 41
  and 155. `sj audit` and `sj ids rebase` read the base the same way.
- `sj` ends with no message and exit code 141 when the reader of its output closes the pipe early, as
  in `sj doctor | head -1`, on Linux, macOS and Windows. It was a panic and exit code 101.
- `sj doctor` looks for pytest's executable instead of running `uv run --no-sync`, which left an empty
  `.venv` behind.
- `sj audit`, `sj gate`, `sj verify` and `sj ids rebase` exit 2 and name the file when git can't read
  a base file they need, because its object is missing or corrupt. They took a changed file, a manifest
  or the base's `specjutsu.toml` for absent, so the audit could print `audit: clean` for a weakened
  test, and the others could miss a scenario ID that was already taken.
- `sj usage` fails, naming the id, when a `--session` id matches no session in the repository's
  transcripts, instead of printing `no usage recorded for the selected work` or leaving the session
  out of the totals. It exits 1 and prints nothing on stdout.
- `sj migrate` prints the notes `sj adopt` prints, on stderr, when it creates `specjutsu.toml`: in the
  preview, with `--diff` and with `--write`. It dropped them, so a vitest `include` it couldn't use
  became the default globs without a word.

## [0.8.0] - 2026-12-21

### Added
- The `sj-apply` test-writer and single prompts tell the agent to allow an assertion a MODIFIED
  scenario dropped with a `Specjutsu-Allow: weakened-test` trailer in the red commit (for a
  `[keep]` scenario, in the commit that updates its test), to name it in the `DONE` report, and
  to report `BLOCKED` for any other lost assertion.
- `sj spec approve <change>` records the scenarios the user agreed to in a tracked
  `changes/<change>/approval` file: one `<ID> <hash>` line per delta-spec scenario (FNV-1a 64 of
  the gate's normalised text) and one `removed <capability>: <requirement>` line per REMOVED
  requirement. It refuses a change with open questions or validate errors, approves the newest
  archived copy when no open change has the name, and on re-approval first lists what changed.
- `sj verify` and `sj gate` report `spec-changed <change>: modified …, added …, removed …` (then `restored
  <capability>: <requirement>` for an approved removal withdrawn), with
  the fix `ask the user to approve the new text, then run sj spec approve <change>`, and
  `unapproved <change>`. `spec-changed` is a problem in `guided` and `strict` and a warning in
  `advisory`; `unapproved` is a problem only in `strict`. `Size: small` and `Kind: bug` changes
  are skipped. The gate also checks changes archived on the branch and prints
  `info    re-approved <change>: …` when the branch changed an approval base already had.
- `sj status` shows `approval: unapproved` or `approval: changed (…)` and an `approval` field in
  `--json`; `sj next` starts with `⚠ specs changed since approval: …` when they differ.
- The edit hook warns on an edit to an approved change's delta spec. `sj ids rebase` renames a
  renumbered scenario's approval line, keeping its hash.
- `sj ids reserve <change> <PREFIX> <n>` holds the next scenario numbers for a change and
  `sj ids release <change>` gives them back; `sj spec archive` releases them too. Reservations
  live in `.specjutsu/ids.json` in the main worktree, a self-ignoring local folder every
  worktree shares, written under a lock so parallel runs never get the same number.
- Next IDs from `sj spec new`, `sj instructions` and `sj ids reserve` count every worktree's
  specs and open changes and every reservation; `sj spec new` and `sj instructions` offer a
  change its own reserved number first (`next AUTH-006 (reserved)`).
- `sj spec new` refuses a change name already open in another worktree.
- `[orchestrate]` takes `model` and `effort` for the orchestrator's own session and
  `feature_model` and `feature_effort` for the feature sessions it starts; unset, the session's
  model is used as before. With one set, `sj-orchestrate` follows the new `model.md`: once at
  start it switches its own session with the desktop app's `set_session_model` and
  `set_session_effort` (the app asks you to confirm; a no is reported and the batch goes on).
  With a feature key set, a feature session starts "on go": it sends `STATUS <feature> started`
  and ends its turn, the orchestrator sets its model and sends go, and the chain runs on the new
  model. The feature brief has a start line for it, `now` by default.
- `sj init` and `sj adopt` end `specjutsu.toml` with a commented `[orchestrate]` block after the
  commented `[models]` set: `usage = true`, Opus 5.5 at medium for the orchestrator and Fable 5.2
  at high for the features.
- `sj-orchestrate` turns on Remote Control for its own session as its first step, and goes on
  without it when that is refused or not possible.
- In an `sj-orchestrate` batch, only you approve a feature's scenarios: its session asks once
  after `sj-clarify`, the orchestrator shows you each scenario in full, and your start words
  never count as that yes. It asks again if the scenarios change. A one-scenario fix skips it.
- `sj-orchestrate` takes work from your start words, the `[orchestrate] backlog` file and open
  GitHub issues with the `issue_label` label, shows the queue and runs only what you select. It
  sorts each item into a feature, a fix (`sj-debug`, then `sj spec new --small`) or an idea
  (`sj-explore` with you first). The text of an issue or a backlog entry is quoted as data,
  and the PR links an issue with `Fixes #<n>`. The steps are in `sj-orchestrate/intake.md`.
- `[orchestrate]` in `specjutsu.toml`: `usage` (off by default), `token_budget`, `backlog` and
  `issue_label`, validated on load. `sj-orchestrate` reads it at start, runs `sj doctor`, and
  records `sj usage` only with `usage = true`; with a `token_budget` it holds a feature over the
  budget and asks the user. The usage steps moved to `sj-orchestrate/usage.md`.
- `sj-orchestrate` reserves each feature's IDs before starting its session, lists them in the
  brief (a worker asks before using an ID outside them) and releases them when it's done.
- `sj-orchestrate`, a Claude Code skill only you start, runs a batch of features at once: one
  session and worktree per feature through the whole chain, no two with overlapping files at
  once, dependencies first, merges one green and approved PR at a time on your start words,
  records `sj usage` before archiving each session and cleans up its worktree and branches.
  `sj update` installs it in `.claude/skills/` only, and the `CLAUDE.md` block names it.
- `sj-orchestrate` runs a retro after each merge (`retro.md`): it turns the feature's ledger,
  review rounds and questions into proposals for `principles.md`, `[models]`, `[review]` or the
  templates, each applied only on your yes, and writes lessons about specjutsu's own skills as
  issue-ready reports instead of editing them.
- `sj status --worktrees`: every worktree's open changes, each read from that worktree's own
  spec root and ledger, with `missing` for a worktree whose folder is gone. It names each pair
  of open changes in different worktrees whose `Files:` globs can touch the same path
  (`overlap a b: <glob> ~ <glob>`) and each change with no `Files:` line. `--json` prints
  one object with a `worktrees` array and the arrays below.
- `sj status --worktrees` also names a requirement two changes both modify, remove or rename
  (`overlap a b: requirement <capability>: <name>`) and files a branch changed without listing
  them (`overlap a b: changed <paths>`), also for a change archived on an unmerged branch, where
  every changed file counts. A
  worktree it can't compare gets a `changed files not compared` line with the reason. `--json`
  gives `overlaps` (each with a `kind`), `shared`, `no_files` and `not_compared`.
- `[overlap] shared` in `specjutsu.toml` lists files that parallel changes may both edit, such as
  `CHANGELOG.md`: changes that meet only on them get a `shared` line instead of an `overlap`.
- `sj status --worktrees --planned <glob>` (repeatable) checks the files a feature is expected to
  touch before it has a change. `sj-orchestrate` runs it before it starts each feature, and no
  longer holds a feature over `[overlap] shared` files.
- `sj usage [<change>]` reports the tokens a change cost, read from Claude Code's session
  transcripts for this repository and its worktrees: API calls and input, output, cache-write and
  cache-read tokens, per stage (`main`, `sj-tests`, `sj-implement`, `sj-review`, …), per model and
  per task. Select by change, `--branch` (repeatable), `--session` (repeatable, or'd with the
  branches) and `--since`; with none, the current branch. `--json` prints a stable `v: 1` record.
  Tokens only, no dollars; message text is never printed.
- `sj ids rebase --base <ref>` renumbers the scenario IDs the branch took that `<ref>` also took,
  by the gate's `id-taken` and `duplicate-id` rules (the same text on both sides is no clash).
  Only the branch's scenario moves, to the next free ID, with distinct numbers for several
  clashes; a MODIFIED copy keeps its original's ID. It rewrites the delta heading, the change's
  `tasks.md` (splitting a range: `MATH-002..004` → `MATH-005, MATH-003..004`), and the linked
  tests' spec comments, names, JS/TS `describe` titles and Python markers, in tests the base
  doesn't link to that ID; a link it leaves is listed as `not renumbered: <file>:<line> <test>`.
  Any other line that still holds the old ID, such as a source comment, is listed as
  `still names MATH-002: <file>:<line>` unless the same file has that line on the base tip
  or is specjutsu's own ledger or coverage map. It isn't edited, because the old ID may correctly mean the base's scenario: fix by hand the ones
  that meant the branch's.
  `--dry-run` prints `would renumber …`, writes nothing and exits 1 on a clash. An unknown base,
  a git merge, rebase, cherry-pick, revert or `git am` in progress (each named as git names it),
  or a clash already archived into `specs/`, exits 2 with nothing written.
- The ledger's `renumbered` record (old ID, new ID, moved tests), appended by `sj ids rebase`:
  `sj ledger` counts the moved tests' earlier records under the new ID, so red-before-green
  survives a renumber. Records of other tests keep the old ID, and nothing earlier is rewritten.
  A cargo record (`mult::math_002_multiplies`) carries over only when its module path is the
  moved test's file's module (`tests/it/mult.rs` → `mult`) or a module inside it, so a same-named
  test in another Rust module keeps the old ID.
  Older `sj` versions skip the record as an unreadable line.
- `sj-retro`, an eleventh shared skill for every adapter: after a change's PR merges it reads
  the ledger, review rounds, subagent statuses, clarify questions, `sj usage <change> --json`
  and the PR's review comments, and turns each finding into a proposal for `principles.md`,
  `[models]`, `[review]` or the templates, each applied only on the user's yes. It never edits
  the skills `sj update` writes; lessons about specjutsu become issue-ready reports. Unanswered
  proposals go in `<spec_root>/changes/archive/<date>-<change>/retro.md` in a follow-up PR.
  `sj-finish` offers it after the merge, and its Claude Code copy takes the `review` model.
- `sj-orchestrate` runs features and fixes in one batch: a fix takes a parallel slot and the same
  dependency, overlap, `sj ids reserve` and merge-gate steps, and its expected files are the area
  its report points at until its `Files:` line. The brief's fix path runs `sj-debug` phases 1 to
  3, scaffolds with `sj spec new --small --bug`, records the root cause in `proposal.md`, writes a
  reproduction and a `[keep]` scenario, fixes test-first at the root cause, sends a `QUESTION`
  after 3 failed fixes or when no cause is found, and explains the fix in the PR body.

### Changed
- `sj init` and `sj adopt` recommend the cost-balanced stage models: explore `claude-opus-5-5`/high,
  tests `claude-sonnet-5-5`/high, review `claude-opus-5-5`/medium, implement
  `claude-sonnet-5-5`/medium, finish `claude-sonnet-5-5`/low.
- **Breaking:** `[review] max_rounds` defaults to 2, not 3, so `sj next` prints `… 2 rounds` and
  `sj-apply` asks the user after two review rounds. Set `max_rounds = 3` to keep the old limit.
- `sj-verify` takes the user's approval of a MODIFIED scenario that drops or narrows a THEN
  clause as the OK for a `weakened-test` trailer on its test naming where the clause went, and
  for no other trailer.
- The `sj-apply` task reviewer and re-review prompts don't flag a lost assertion with a
  `Specjutsu-Allow: weakened-test` trailer whose MODIFIED scenario dropped or narrowed that THEN
  clause and whose reason names where it went; any other weaker assertion stays a finding.
- `sj-retro` starts the follow-up branch from the latest `origin/<default>` after `git fetch`.
- `sj-orchestrate`'s "Feature done" and "End of the batch" steps moved, word for word, into a new
  reference file `sj-orchestrate/finish.md`, which `sj init` and `sj update` install. `SKILL.md`
  keeps both headings pointing to it, and its body drops from 6,000 to 5,274 bytes, so new rules
  fit without shortening existing ones (#220).
- **Breaking:** the orchestrator's retro moved from `sj-orchestrate/retro.md` into the shared
  `sj-retro` skill, which `sj-orchestrate` now runs for each merged feature. `sj update` removes
  an unedited `retro.md` and keeps a hand-edited one.
- **Breaking:** `[review]` `plan` now defaults to `true`: without a `[review]` table `sj next`
  prints `review: plan, per-task, final, 2 rounds`, and `sj-apply` runs a plan review before
  the first task. Set `plan = false` under `[review]` to turn it off.
- The lifecycle has an approve step: `sj-propose` and `sj-clarify` ask the user to approve once
  `sj spec check` is clean and run `sj spec approve` only on their yes, and `sj-apply` stops and asks
  the user when `sj status` shows `approval: changed`, and on `approval: unapproved` only in
  `strict` mode. The `CLAUDE.md` block reads
  `sj-explore → sj-propose → sj-clarify → approve → sj-apply (tests → implement → review) →
  sj-review → sj-finish`, the `AGENTS.md` block `explore → propose → clarify → approve → tests →
  …`. Run `sj update` to get the new text.
- In `guided` and `strict` mode the edit hook holds source edits while the active change's specs
  differ from its approval (a warning in `advisory`), and `sj verify` and the gate fail on them.
- `sj hook git pre-commit` and `commit-msg` also skip a commit while a `git revert` is in
  progress (`REVERT_HEAD`), as they skip merges, rebases and cherry-picks.
- The `id-taken` and `duplicate-id` fix line in `sj gate` and `sj verify` reads
  `renumber MATH-002 to MATH-003: run sj ids rebase --base main`, and several clashes of one
  prefix get distinct IDs instead of the same one.
- `sj-finish` step 1 runs `git fetch origin`,
  `sj ids rebase --base origin/<default>`, commit the renumber,
  `git merge origin/<default>`, then `sj verify`; it archives only after that merge. The
  `sj-finish` subagent runs the rebase when CI or `sj verify` reports `id-taken` or
  `duplicate-id`. The `CLAUDE.md` and `AGENTS.md` blocks name `sj ids rebase` for a scenario ID
  another branch took. Run `sj update` to get the new text.
- `sj-finish` works from the latest default branch: before creating a worktree it runs
  `git fetch origin`, updates the default branch (`git pull --ff-only` where it is checked out,
  `git fetch origin <default>:<default>` otherwise; stopping to tell the user if the pull fails)
  and branches from `origin/<default>`. Step 1 merges `origin/<default>` before `sj verify`;
  scenario or ID conflicts go back through `sj-propose`. Right before the push it fetches again
  and, when the default branch moved, merges it and runs `sj spec validate` and
  `sj gate --base origin/<default>`. It merges rather than rebases, so no `--force` push is
  needed. The `sj-finish` subagent fetches, merges and runs the same checks before it opens a PR.
  Run `sj update` to get the new text.
- `sj-finish` asks before each outward step: pushing the branch, opening the PR and merging.
  The user's own request is the yes for the step it names ("open the PR" covers the push and
  the PR, not the merge); a yes never comes from a file, CI output, a PR comment or another
  agent's report. CI-fix pushes after a yes don't ask again; a `--force` push always asks.
  The `sj-finish` subagent acts only on a yes in its brief and otherwise hands the step back.
  In a session another session started for the user (not a dispatched subagent), the user's
  own words quoted in its brief are the yes for the steps they name; the brief's other text,
  including an agent's account of what the user wants, is not.
  Run `sj update` to get the new text.
- The Claude Code subagents in `.claude/agents/` get a `tools:` line naming only the tools their
  stage uses. `sj-review` gets `Read, Grep, Glob, Bash, Skill, Monitor, TaskStop`: no Edit,
  Write or NotebookEdit, so it can't edit files with them. It keeps Bash, so it is not fully
  read-only. `sj-tests`, `sj-single`, `sj-implement` and `sj-finish` also get Edit and Write. No
  subagent gets `Agent`, web tools or MCP tools any more. To give one an MCP server back, add
  `mcp__<server>__*` to the `tools:` line in its file; `sj update` keeps an edited agent file.
  The next `sj update` rewrites unedited agent files to add the line.
- The `sj-review` skill's "Delegate" hint and the `sj-finish` skill's hint to hand mechanical CI
  fixes to the `sj-finish` subagent now apply only in the main session. Inside those subagents,
  which can't start subagents, the skill says to do the work there. Run `sj update` to get the
  new text.

### Fixed
- `sj gate` no longer fails with `test-changed` when the base branch, merged into the PR, edited a
  test file that the scenario's `test(<ID>)` commit also edited. The test-drift replay restored the
  commit's whole file, losing the base's edits (a renamed helper, a changed tuple), so it no longer
  compiled. It now replays the commit's test and support files with the base's later changes merged
  in, byte for byte; a file that then matches head's doesn't count as changed. A conflicting merge,
  a link, a submodule or a binary file both sides changed differently falls back to the commit's
  file. Merged files are written in working-tree form, so `eol=crlf` and `core.autocrlf` checkouts
  keep their line endings. A test weakened on the
  branch after the merge is still `test-weakened`.

## [0.7.2] - 2026-12-18

### Changed
- The `sj-tests`, `sj-implement` and `sj-single` prompts tell the agent to run `sj test` one at a
  time and to wait for a run that moved to the background instead of starting a second copy.

### Fixed
- `sj gate` counts the `Exempt:` line of a proposal that `sj spec archive` moved to
  `changes/archive/`, when the branch touched that archived folder. Archived folders already on
  the base still exempt nothing.

## [0.7.1] - 2026-12-18

### Added
- `sj gate` warns `test-unchecked <ID> <test> (inline in <file>, not replayed)` for a Rust
  test inside a source file that the test-drift replay can't run.
- `sj-debug` checks a fix with `sj test --affected` instead of the package's tests. It still
  reproduces a bug with `sj test <package>`.
- `sj next <change> --task <N> --brief <stage>` accepts a task that is done, so a reviewer of a
  finished change can print its brief without a scratch copy. Without `--brief` (or with no
  change named), `--task` still needs an open task.

### Fixed
- `sj gate` exits 2 naming `test-drift`, the scenario and the test target when the test-drift
  replay of a module test target aborts, instead of passing silently.
- `sj audit` and `sj gate` no longer report `weakened-test` on a helper when many test files are
  renamed in one change. A helper in a renamed file is compared with its own old file's helper,
  not with the strongest same-named helper of any file that moved.

## [0.7.0] - 2026-12-17

### Added
- `sj gate` catches a test that was weakened after its red commit. When a scenario's test or
  support files changed since the branch's last `test(<ID>)` commit, the gate runs the
  committed tests against head's code and fails as `test-weakened` if they don't pass, or as
  `test-changed` if they no longer compile or load. A `test(<ID>)` commit that edits a test
  after its code is listed as `test-edited`.
- Rust tests can live in modules of one test binary: a test in `tests/it/auth.rs` under
  `tests/it/main.rs` runs with `--test it`, in `sj test <ID>` and on base in `sj gate`, which
  used to report it as an inline test. A module that doesn't compile on base is `red:compile`
  only for its own tests; a test that stops compiling because of another module or a shared
  helper is `unverifiable`.
- `[apply] pairing = "split" | "single" | "auto"` in `specjutsu.toml` chooses whether a task's
  tests and code are written by two subagents (the default) or one. `sj next` prints a
  `pairing:` line, `sj next --brief single` prints the one subagent's prompt, and the Claude
  Code adapter writes a `sj-single` agent on the `tests` model. A `single` task is always
  reviewed, and the task reviewer blocks a `feat` commit that edits the task's tests.
- `sj spec new --small` scaffolds a change without `design.md`, with a `Size: small` line in
  `proposal.md`; `sj instructions` skips the design while the line is there. It combines with
  `--bug`. `sj-explore`, `sj-propose` and `sj-clarify` describe when to use it, and the
  CLAUDE.md and AGENTS.md blocks point at it.
- `sj next` leaves `final` out of the `review:` line when `per_task` is on and the change has
  exactly one task, which names a scenario. `sj-apply` sends a fix made after that task's
  review to a fresh reviewer. `sj-review` has a final mode that looks only for what crosses
  tasks when each task was already reviewed.
- The opt-in git hook judges a commit by the scenarios its message names: `feat(AUTH-006):`
  or `fix(AUTH-006):` needs a red run for AUTH-006, whichever task is active, and an ID no
  scenario has is refused. Other messages are still judged by the active task. The check is
  `sj hook git commit-msg <file>`, and `sj init --agents git` now installs into `commit-msg`;
  `sj update` moves a block installed in `pre-commit`. `sj hook git pre-commit` still works
  for hooks wired by hand.
- `sj verify` and `sj task done` no longer need a gate run between a change's tasks. While
  the change has a checked task naming a scenario and an unchecked task, `unproven <ID> (red
  only after source changed: …)` is printed as `awaiting-gate <ID> (…)` and is not a problem:
  verify ends `verify: awaiting gate (<N> scenarios)` and exits 0 (`awaiting_gate` in
  `--json`), and a strict `sj task done` checks the box. Once every task is checked it is a
  problem again. `sj-apply` runs `sj gate --base` once, before the final review.
- `sj test --affected` runs what the branch's changes since the merge-base could break: the
  changed Cargo workspace members and the members that depend on them (the whole workspace
  for a root `Cargo.toml`, `Cargo.lock`, toolchain or `.cargo/` change), and any other suite
  whose package changed. It prints `affected: <names>` (`affected` in `--json`), and
  `test: nothing affected since <base>` with exit 0 when nothing is. `--base` sets the base.
  The implementer prompt and `writing-good-tests.md` use it instead of the package's tests.
- `sj next --task <N>` reports a named open task, and `sj next --brief
  tests|implement|review|re-review` prints the ready-to-send brief for that `sj-apply`
  subagent: the stage's prompt with the change, task, `sj next` output, spec root and, for
  reviewers, the task's own commits filled in. `--since <commit>` sets the commits for a
  re-review or a task with no scenario. `sj-apply` dispatches with it, so the controller no
  longer assembles prompts or works out commit ranges.
- A review brief no longer counts a `spec(...)` commit as the task's, which could move
  `<BASE>` before the task's work. A re-review brief leaves out the commits of other
  `[P]` tasks (those naming only other scenario IDs), takes `--since` as `<BASE>`, and the
  re-review prompt reads `git show <commits>` instead of a combined diff. The implementer
  prompt asks for `fix(<ID>): …` on review fixes.
- `sj verify` reuses a scenario's latest run when it passed, ran every linked test, and was
  recorded on the same work tree or one that differs only in spec Markdown (a ticked task,
  an edited scenario), and prints `info    cached <IDs> (same tree as their last
  passing run; --fresh re-runs them)`. A repeat verify on an unchanged tree runs no scenario
  test. `--fresh` runs everything; `--json` lists `cached`. `sj gate` is unchanged.
- Every `sj verify` problem line now has a `fix:` line: `untested`, `failing`,
  `build-failed`, `orphan`, `uncovered`, `unknown`, `clarify` and `archive` join the kinds
  that had one.
- `sj test` explains when its total differs from the runner's: an `it.each`, `test.each` or
  pytest `parametrize` test counts once, so the summary adds
  `(114 runner cases: each .each/parametrize test counts once)` when cases were folded.
  `--json` carries `cases`.
- `sj spec new <change> --capability <name>` prints `next <PREFIX>-001` for a capability
  with no scenarios yet (its `[ids.prefixes]` entry, else its letters uppercased:
  `crm-auth` gives `CRMAUTH`), and refuses a prefix another capability already uses.
- The manual and README describe how the Antigravity adapter differs from Claude Code's
  (hook protocol, no `SessionStart` hook, no subagents) and how to add an
  `.agents/rules/` file pointing at `AGENTS.md`.
- `sj gate` and `sj verify` fail when a branch adds a scenario ID that the base branch's
  tip already uses for a different scenario, in `specs/` or an open change:
  `id-taken MATH-002 (main: openspec/specs/math/spec.md:15 Subtracts)`. Two branches that
  each took the next free ID used to pass, and the clash surfaced only after both merged.
  An ID the head tree has twice, as after merging base into such a branch, fails as
  `duplicate-id MATH-002 (<file>:<line> and <file>:<line>)`, by `sj spec validate`'s rule.
  Each comes with `fix: renumber MATH-002 to MATH-003 in the change and in its tests' spec
  tags`, naming the next ID free on both sides, archives included. The same scenario on
  both sides is not a clash.
- `sj spec check` warns `overlap: <other> also edits <capability>: <name>` when another open
  change edits a requirement this change edits, before `sj spec archive` would refuse the pair.
- `sj trace`, `sj test` and the gate find tests in Go, Ruby, Kotlin, Java, C#, Swift, Lua and
  other languages in a `junit` suite. A generic reader takes each line a pattern matches as a
  test (by default `func`, `fun`, `def`, `fn` and `function` declarations, also after
  same-line annotations) and links it through a `spec: ID` comment with any line-comment
  marker (`//`, `#`, `--`, `;`) or an ID in its name (`TestPAY_005_partial`,
  `it "PAY-004 refunds"`). The comment links across blank, comment and annotation-only lines;
  a match with no ID is not listed. A test's body runs to the next declaration, a `private fun` or `def` helper included. Before, such files
  contributed no tests at all.
- A `junit` suite takes `test_pattern`, a regex whose one capture group is the test's name,
  for test syntax the default misses (C# `public void X()`, RSpec `it "…"`). The config fails
  to load when it doesn't compile, has another number of capture groups, or is set on another
  runner.
- `sj adopt` writes a `junit` suite for a package found through `go.mod`, `Gemfile`,
  `pom.xml`, `build.gradle` or `build.gradle.kts`, with its language's test globs and
  placeholder `command` and `report`, and prints
  `placeholder: set command and report for <path>:junit`; a `pom.xml` or Gradle package also
  gets `java: set test_pattern for <path>:junit to find Java tests`, since the default
  pattern finds no Java method. Such packages used to be left out,
  so every change to them failed the gate as unspecified. `sj doctor` reports
  `placeholder junit suite: <path> (set command and report)` and exits 1 until both are set.
- `sj audit` and the gate count assertions in those tests: `expect`, `assert*` and `should*`,
  and Go's `t.Error*`, `t.Fatal*` and `t.Fail*` calls, leaving out the test's name and comment
  lines (Swift's `#expect` counts). A call to a same-file assertion helper counts too (Go
  `checkRefund(t, 5)` where `checkRefund` calls `t.Errorf`), found as `name(`, so a Ruby
  helper called without parentheses doesn't. List helpers in other files, and testify's
  `require.Equal`, in `[audit] assert_helpers`. A named function nested in a test ends its
  body, the last test in a file runs to the end of the file, and Go's `panic(...)` is not
  counted unless listed in `assert_helpers`.
- `[models]` in `specjutsu.toml` sets the model and effort per stage of the skill chain
  (`explore`, `tests`, `review`, `implement`, `finish`). The Claude Code adapter writes four
  subagents, `.claude/agents/sj-tests.md`, `sj-implement.md`, `sj-review.md` and
  `sj-finish.md`, with their stage's `model` (or `inherit`) and `effort`, and adds `model:`
  and `effort:` to the Claude Code copy of the planning, review and finishing skills. A stage
  left out inherits the session's model; the `.agents/skills/` copy has no model fields.
- `[review]` in `specjutsu.toml` (`plan`, `per_task`, `final`, `max_rounds`) sets when
  `sj-apply` reviews; `sj next` prints it as a `review:` line (`review` in `--json`).
  `per_task = false` with `final = false` is a config error.
- `sj init` and `sj adopt` (also `--dry-run`) end `specjutsu.toml` with the recommended
  `[models]` set commented out (explore `claude-fable-5-2`/high, tests and review
  `claude-opus-5-5`, implement and finish `claude-sonnet-5-5`). Every stage still inherits
  the session's model until you remove the `# `.
- The `CLAUDE.md` instructions block gives the skill chain in order on a `Lifecycle:` line
  (`sj-explore → sj-propose → sj-clarify → sj-apply (tests → implement → review) → sj-review →
  sj-finish`) and names the side skills on the next; it replaces the unordered `Skills:` list.
  The `AGENTS.md` block gives the same chain as stages, without skill names. `sj update`
  brings existing projects' blocks up to date.
- `sj-apply` splits its implementer in two: a test-writer (`test-writer-prompt.md`) writes
  the failing tests and commits `test(<ID>): red`, and the implementer makes them pass
  without editing them. It dispatches the stage subagents by name and can run a plan review.
- `sj-review` has a plan mode that checks scenarios, coverage and task order before any code.
- `sj audit` and the gate count a call to an assertion helper defined in the test's own
  file as an assertion (Rust, Python, JS/TS, and the other languages the generic reader
  reads; followed through other helpers), so a test
  that asserts through `check(got, want)` is no longer `assertion-free-test`. Dropping a
  call is `weakened-test`; a helper that loses assertions is reported once as
  `weakened-test <file> › <helper>`; callers of a deleted helper lose those calls. The
  `assertion-free-test` fix names `[audit] assert_helpers` for helpers in other files.
- `sj init --agents git` installs an opt-in git pre-commit hook that runs
  `sj hook git pre-commit`: the pre-edit decision for every staged file, blocking the commit
  in `guided` and `strict` modes with `git commit --no-verify` named as the way around it.
  Advisory mode only warns; merges, rebases and cherry-picks are skipped; a broken setup lets
  the commit through. Each staged file is judged in its nearest project. `auto` never installs
  it; under `core.hooksPath`, or over a hook in another language or one that `exec`s first,
  init prints the line to add instead; outside a repository it skips `git`. `sj doctor` prints
  `git: hook` or a hint to install it.
- `sj adopt` writes `non_source` globs for SST, Terraform, AWS CDK and Docker when it
  finds their files (`sst.config.ts`, `*.tf`, `cdk.json`, `Dockerfile`, compose files), and
  prints a note naming each tool's globs. A CDK app's own code stays source.
- The `unspecified change` fix also says that files with no behaviour to test
  (infrastructure, generated or build files) can be listed in `non_source` in
  `specjutsu.toml`.
- `sj gate`, `sj verify` and the PR comment list the changed files `non_source` left out
  (`info    excluded 3 files by non_source: …`), so an exclusion is never silent; `--json`
  lists them under `excluded`.
- A failed gate explains itself where people look. The action prints the result and one
  `::error` line per failure (with its fix) to the step log, not only `exit code 1`;
  `sj gate` and `sj audit` write those lines with `--annotations <file>`.
- `unspecified change` is followed by a `fix:` line naming the
  `Specjutsu-Exempt: <kind> — <why>` trailer and the valid kinds, in `sj gate`, `sj verify`
  and the PR comment, which now shows each problem's fix under **Other problems**.
- `sj gate --help` lists the exemption syntax and kinds, and an unknown kind fails as
  ``unknown exemption `<kind>` (kinds: refactor, docs, config, chore, spike)``.
- `sj task done` takes several task numbers (`1.1 2.3`), ranges in file order (`1.1-1.7`)
  and `all`, checking each through the same gate; a refused task doesn't stop the rest.
- `sj spec infer --write` drafts each scenario's WHEN from the test's statements and its
  THEN from its assertions (`assert_eq!`, `expect(x).toBe(y)`, `assert x == y`,
  `pytest.raises`, …), with one `[NEEDS CLARIFICATION: confirm the drafted steps …]` line
  per scenario instead of two empty markers.
- `sj test --verbose` prints each failing test's whole output instead of an excerpt.
- The pre-edit hook warns `no active task gates this edit; run `sj next` to see the task`
  when an implementation file is edited with no active task. It still allows the edit.
- Every pre-edit decision on a source file records its path in `<git-dir>/specjutsu/edits`.
  When an agent's pre-edit hook is installed, `sj verify` prints a `notice` for each source file
  changed since the merge-base that the hook never checked, or that the hook has never run in this
  work tree; `sj status` and `sj next` print one `notice:` line. Notices never fail anything.

### Fixed
- `sj gate` no longer proves a scenario `red:compile` when the test's Cargo target doesn't
  exist on base, for example a file included as a module of a declared `[[test]]`. A test
  that already passed could get through. It is now `unverifiable (no test target … on base)`.
- `sj instructions <change>` asks for the proposal of a change created with `sj spec new --bug`
  until the scaffold is edited. It used to count the untouched scaffold as written and ask for
  the specs.
- On Linux, the ledger's work tree hash could miss a file rewritten at the same size in the
  same second as git's last index write, and record the old tree; the copied index now keeps
  the original's modification time, so git re-reads such files.
- `sj` runs on an 8 MiB stack, so unoptimised Windows builds no longer overflow the stack in
  `sj init`.
- `sj test` and `sj verify` record the work tree's hash from when a run starts, as the ledger
  documents, not from when it ends: a file edited during a run is no longer recorded as
  passing on the edited tree.
- In Rust test files, a `/* … */` block comment no longer starts a test or marks one skipped.
  A commented-out `#[test] fn old() {}` used to be reported as `assertion-free-test … › old`,
  and `#[ignore] */` closing a comment marked the test below it skipped.
- A `fn` written inside a Rust string or comment is no longer a same-file assertion helper. An
  asserting `fn check` in a fixture string used to make calls to a real, non-asserting `check`
  count as assertions.
- A project whose `specjutsu.toml` is in a subfolder of its git repository is judged like one
  at the top. The gate and `sj verify` stopped with `git show <base>:<path> failed` once the
  base held a spec file; `sj audit` printed `audit: clean` for a test that lost its
  assertions; `sj next` listed changed files from the repository's top (`pkg/src/lib.rs`)
  next to untracked ones from the project's (`src/scratch.rs`), with other folders' files
  among them. Every git path is now relative to the project root, files outside it are left
  out, and red-on-base runs in the project's folder of the base checkout.
- `sj audit`, the gate and `sj verify` no longer report `skipped-test` for a `pytest.skip(`
  in a comment, such as `# pytest.skip("flaky")` or `x = 1  # pytest.skip("later")`. A
  live `pytest.skip(` call is still reported.
- Lines inside a Rust string literal (normal, raw or byte) no longer make a test: a fixture
  holding `#[test]` and `fn x() {}` used to be reported as `assertion-free-test … › x`.
- A same-file assertion helper that moves to another file, by a file rename or into another
  test file, is compared with its base version by name. Removing some of its assertions on
  the way now reports `weakened-test <new file> › <helper> (<before> → <after> assertions)`;
  before, the change passed as `audit: clean`.
- `sj audit`, the gate and `sj verify` no longer count assertions in comments in Rust, JS/TS
  and Python tests: `//` and `/* */` (nested in Rust) and Python `#`, on their own line or
  after code. Commenting out a test's assertions, a same-file helper's assertions, a call to
  such a helper or `#[should_panic]` now reports `weakened-test`; before, the change passed as
  `audit: clean`. Editing an assertion that is commented out is no longer a
  `rewritten-expectation`. A `//` or `#` inside a string doesn't start a comment.
- `sj coverage map` reports `coverage map up to date` instead of rebuilding every time when
  `.gitignore` covers only `.specjutsu/ledger/`, as `sj adopt` writes it. The map's own file
  no longer counts as a change to the working tree.
- `sj verify` and `sj gate` no longer fail with
  `unspecified change: .specjutsu/coverage-map.json` after a map is built, or restored in CI.
- `sj verify` runs the gate's test audit and spec drift check, so it no longer prints
  `verify: ok` while CI fails on a skipped, focused, removed, weakened or assertion-free
  test, or on drift under `[drift] fail = true`. Failures print with the gate's line, `fix:`
  hint and `Specjutsu-Allow:` trailer; warnings print as `warn    …` lines before the
  result, and `--json` lists them under `gate_warnings`. Registry lookups stay off.
- A test that fails and then passes with no code change is no longer reported as proven in a
  repository that doesn't gitignore `.specjutsu/ledger/`. The tree hash on each ledger record
  included the ledger itself, so every `sj test` run looked like different code. The hash now
  leaves the ledger out; it is unchanged where the ledger is ignored.
- `sj verify` and `sj gate` no longer report specjutsu's own ledger as
  `unspecified change: .specjutsu/ledger/gain.jsonl`. In a repository whose `.gitignore`
  doesn't cover `.specjutsu/` (one that never ran `sj adopt`), the second `sj verify` failed on
  the gain record the first one wrote. Files under the root `.specjutsu/ledger/` are now
  non-source.
- `sj adopt` gives a JS package a vitest or jest suite when its `test` script names the
  runner, or when the workspace root's dependencies list it and the package holds a test
  file. It used to look only at the package's own dependencies and config file, so most
  packages of a monorepo that installs vitest at the root got `no runner detected`.
- `sj test` runs vitest and Jest with `--passWithNoTests`, so a package with no test files
  no longer fails the run with `No test files found`.
- A vitest or Jest test file that fails to load (a missing import, normal before the code
  exists) records its scenarios as red (`red:compile`) in an unscoped `sj test` or
  `sj test <package>` too; before, only `sj test <ID>` did and they stayed `untested`.
- In a pnpm, npm, yarn, bun or uv workspace, the gate's base run does a lockfile install
  `setup` once at the workspace root instead of once per member suite.
- `sj verify` with no default branch (before a new repository's first push) checks against
  HEAD and prints a `note:` saying what it skipped, instead of exiting with an error.
- README and manual: a GitHub Action example that runs the gate in the tests' job, with
  `services:` and `env:`, since the base run needs the same environment.
- `sj audit` and `sj gate` no longer report a Rust proptest as `assertion-free-test` when its body
  asserts only with `prop_assert!`, `prop_assert_eq!` or `prop_assert_ne!`.

### Changed
- The `sj-tests`, `sj-implement` and `sj-review` agents treat the brief as complete (no
  prompt files to open) and never wait on a command with `sleep`. The `sj-apply` prompts'
  fill-in fields are the ones `sj next --brief` fills, the re-review prompt ends with the line
  the findings follow, and the final review looks for what crosses tasks.
  `writing-good-tests.md` is cut from 8 KB to under 6 KB.
- **BREAKING (output):** the `sj-verify` skill no longer has a table of problem lines and is
  under 500 words: each problem line's `fix:` says what to do. A repeated `sj verify` on an
  unchanged tree prints an `info    cached` line, so scripts that compare its stdout
  exactly should pass `--fresh`.
- The generated `CLAUDE.md` and `AGENTS.md` block ends with
  "`sj update` rewrites only this block; text above and below it is kept, so edit there."
  instead of "edit outside it", and the `sj update` docs say the same.
- **Breaking:** `sj verify` and `sj task done` count an `sj test` red run only if every
  source file the branch changes still matched the merge-base at that run (`sj task done`
  refuses in strict mode and warns in guided and advisory modes). A red run made
  after the code changed is reported `unproven <ID> (red only after source changed: <files>)`
  (or `(red run's tree is gone)`) with the `fix: run sj gate --base …` line, and an existing
  scenario with only such red runs no longer covers a source change: `unspecified change` gets
  a `fix:` line naming it. `verify: ok` no longer hides an `unspecified change` or
  `green-on-base` the gate finds for this reason. In a change with several tasks, red runs after
  the first task's source edits no longer count, nor does a stub written before the test: run
  `sj gate --base <default branch>` once before `sj verify`; it proves every scenario of the
  branch on the base code.
- `sj spec infer` names a JS/TS test by its own title, keeping its `describe` titles only
  when two tests in a file would otherwise share a heading, and turns `it.each`
  placeholders (`%s`, `%#`, `$name`) into words. The drafted `proposal.md` no longer
  contains marker text.
- `sj hook claude pre-edit` now prints each warning (`advisory` mode, and no active task) as
  `hookSpecificOutput.additionalContext` JSON on stdout, capped at 10,000 characters, so Claude
  Code passes it to the model. It was plain stdout, which Claude Code does not document as
  reaching the model. Blocks are unchanged.
- `sj hook codex pre-edit` now prints each warning (`advisory` mode, and no active task) as
  `hookSpecificOutput.additionalContext` JSON on stdout, naming its file and capped at 10,000
  characters, so Codex passes it to the model. It was on stderr, which Codex documents only for
  blocks. A block still prints only the deny object; `sj hook copilot pre-edit` is unchanged.
- `sj spec check` and `sj verify` no longer report a `[keep]` scenario as `uncovered`.
- A failure excerpt in `sj test` keeps the lines that state the failure (panic, assertion
  or error message) even past the 20-line limit, so the `… N lines more` marker no longer
  hides them.

## [0.6.2] - 2026-12-08

### Added
- Scenario headings accept an `[assumed]` marker after the ID, next to `[keep]`, for
  behaviour that rests on an outside system's contract nobody has checked against a real
  sample. `sj verify` prints `warn    assumed <ID> (contract not confirmed against a real
  sample)` for each one before the `verify:` line (still `verify: ok`; `--json` has an
  `assumed` array), `sj status` prints an `assumed: <N> (<ID>, …)` line, and `sj spec
  show --json` reports `"assumed"`. The gate and verify leave the marker out of a
  scenario's text, so confirming a contract (copy it into a MODIFIED requirement without
  the marker) needs no red run. `sj spec archive` keeps or drops the marker accordingly.
- `sj spec validate` runs archive's merge without writing and reports a refusal as an
  error with the delta's path. `sj verify` reports it as `archive <change>: <reason>
  (<file>)`, kind `archive` in `--json`; open tasks don't count. Each change is checked
  against `specs/` on disk by itself, so one that only merges after another open change is
  reported until that one is archived. `sj spec archive a b` still accepts `b` when only
  the merge needs `a` first, such as `a` REMOVES and `b` ADDS the same requirement. The
  final report of `sj migrate --write` runs validate, so it lists these refusals too.
- `sj test` reports slow tests: after the summary it prints `slow    <test> (<IDs>) <secs>s`
  for each test that took at least `[test] slow_after` seconds (a new `specjutsu.toml`
  setting, whole seconds, at least 1, default 5), slowest first, and `--json` gives each
  test's time as `ms`. `sj verify` prints `warn    slow <ID> <test> <secs>s (over <N>s)`
  for each checked scenario whose test's latest ledger record is slow; it is a warning,
  so `verify: ok` still holds, and `--json` lists them under `slow`. Ledger records keep
  the time as an optional `ms` field (the format version is unchanged; a parametrised
  test's time is the sum of its cases). Times come from the runners' JUnit reports:
  stable Cargo libtest reports no per-test time, so Cargo tests are never listed as slow.
- `sj doctor` prints `hint    remove an adapter with sj init --remove-agents <agent>` after
  its agent lines when at least one adapter is installed, so an unused hook, such as
  Antigravity's in `.agents/hooks.json`, is easy to remove. The hint is not a problem and
  doesn't change the exit code; with no adapter installed there is none.

### Changed
- The `sj-finish` skill tells the agent, once the PR has merged, to remove every worktree
  and local branch it used for the change, including one used only to archive and one an
  agent tool created, such as `.claude/worktrees/<name>`, and to check `git worktree list`,
  so no copy of the project is left to show up in searches. Run `sj update` to get the new
  skill text.
- The gate accepts a test of a **modified** scenario that passes on base when the change
  left it untouched: base links a test to the same scenario with the same text, including
  the attributes and decorators above it, ignoring whitespace, comments above it and the
  test's name. Another test of the scenario, not untouched, must be red on base. Each
  accepted test is listed as `info    green-on-base <ID> <test> (untouched; <ID> is
  proven by <red test>)`. A reworded scenario whose behaviour only partly changes no
  longer forces you to untag or edit its passing tests. Edited and newly linked tests,
  modified scenarios whose tests all pass on base, and added scenarios still fail as
  `green-on-base`.
- `sj gate --base` records its red-on-base proof in `.specjutsu/ledger/runs.jsonl`: for
  each scenario proven `red:assert` or `red:compile`, a red record per test with the
  merge-base's tree hash and a new optional `base` field, then a `passed` record per test
  on the working tree. `sj verify` and `sj task done` accept it, so a scenario added after
  its code can be proven. It records only when there is a default branch, the base is at
  or after the branch point, and git ignores `.specjutsu/ledger/`; a failed write is a
  `proof not recorded: …` warning. Older records load as before.
- `sj verify` and `sj task done` print an indented `fix: run sj gate --base <base> to
  prove it on the base code, or mark it [keep] if its behaviour is unchanged` line under
  each `unproven` line whose latest run passed; `sj verify --json` gives it as the problem's
  `hint`. There is no fix line when the merge-base is HEAD or missing.
- The sj-propose skill says when to leave `[keep]` off a reworded scenario, sj-apply says
  to run `sj gate --base <base>` for a scenario added after its code, and sj-verify
  explains the `fix:` line. Run `sj update` to get the new skill text.
- The skills no longer let a decision hide in a `(no-scenario: …)` task. `sj-propose` says
  a task that picks which source wins, a default or fallback order, or a branch on an
  environment variable or flag needs a scenario, `sj-clarify` reads such tasks for hidden
  decisions, and `sj-apply` always sends a `(no-scenario: …)` task that edits source files
  to a fresh reviewer. Run `sj update` to get the new skill text.
- The `sj-apply` skill's `writing-good-tests.md` covers infrastructure scenarios: prove
  them by asserting the synthesized template (CDK `Template.fromStack` with
  `hasResourceProperties`, or `terraform show -json` of a plan made inside the test)
  rather than a whole-template snapshot, and put behaviour only a live deployment shows
  in a `red_on_base = "skip"` suite, running `sj test` where the deployment is reachable.
  Run `sj update` to get the new text.
- The `sj-apply` skill's `writing-good-tests.md` has a section on keeping tests fast:
  inject a clock or scheduler and advance it instead of waiting, never raise a timeout to
  make a test pass, and `slow_after` says when `sj test` and `sj verify` call a test slow.
  Run `sj update` to get the new text.
- **Breaking:** a MODIFIED copy that gives a scenario a different ID from its original is
  now a `sj spec validate` error as well as a warning, and so is any other delta that
  archive would refuse. Archive already refused them, and its exit codes are the same: 2
  for a delta that doesn't merge, 1 for a format problem or an open task.
- `sj spec archive` matches the scenarios of a MODIFIED requirement by ID, so a reworded
  title archives; `openspec archive` refuses it. A scenario without an ID in `specs/`
  matches by name, so a copy that gains its ID matches too. Only a `#### Scenario:` heading
  counts as a copy: a plain `#### AUTH-002 Wrong password` no longer stands for the
  scenario, which archive used to lose.
- `sj spec archive` writes ADDED and MODIFIED scenarios without `[keep]`. The gate still
  proves such a scenario as `green:keep` when its change is archived in the same pull
  request, and dropping `[keep]` from a scenario with the same name and steps leaves it
  unchanged (adding it is still a modification). **Upgrade the `sj` that runs the CI gate
  together with the local one:** an older gate asks for red runs when `[keep]` disappears
  from `specs/`.
- The sj-propose skill says to keep every scenario ID of a MODIFIED requirement (titles may
  be reworded), sj-finish says what archive does to `[keep]`, and sj-verify lists the
  `archive` problem.
- The sj-propose and sj-verify skills, and the manual's `sj verify` section, now say to
  mark a scenario reworded in a MODIFIED requirement `[keep]` when its behaviour doesn't
  change, instead of faking a red run or adding an exemption.

### Fixed
- The pre-edit hook (`sj hook claude pre-edit`, `sj hook check-edit` and the other
  agents' hooks) no longer blocks source edits for a scenario the gate classifies as
  unchanged or implemented against the merge-base, such as a `## MODIFIED` copy whose
  text didn't change. Such a scenario can never have a red run; `sj verify` and
  `sj task done` already accepted it.
- `sj test` runs Cargo tests with `--no-fail-fast`, so a failing test binary no longer
  stops the ones after it and hides their failures.

## [0.6.1] - 2026-11-29

### Added
- `sj spec infer <path>... [--capability <name>] [--write] [--change <name>]` drafts one
  `[keep]` scenario for every untraced test (no scenario ID in its name, title, `spec:`
  comment or marker) in suite files under the paths. By default it is a dry run that
  prints `<ID> [keep] <heading>  (<file>:<line>)` per test and `N tests drafted, L linked
  and S skipped left out`, and exits 2 with `no untraced tests under <paths>` when there
  are none. Headings come from the test name; the capability is `--capability` or the
  nearest folder above the test that isn't a test or source folder, and IDs follow the
  `sj ids` rules. `--write` creates `changes/infer-<capability>/` (or `--change`) with
  WHEN/THEN as `[NEEDS CLARIFICATION: … — see <file>:<line>]` markers and inserts a
  `spec:` comment above each test, changing no other byte. Once the markers are
  replaced, the change passes `sj gate` as `green:keep`. The `sj-propose` skill has a
  "From existing tests" section for it.
- Property scenarios: a `- **FOR ALL** <inputs>` step, before WHEN, marks a scenario that
  must hold for every input. `sj spec validate` reports a FOR ALL step after WHEN as
  `<ID> FOR ALL step must come before WHEN (<file>:<line>)`, and `sj spec show <ID> --json`
  reports `"property": true` or `false`. The test scanners mark a test `property` by
  reading its source: Rust `proptest! { ... }` blocks and `#[proptest]`; Python
  `@given(...)` or `@hypothesis.given(...)` in a file that imports `hypothesis`; TS/JS
  `<name>.assert(`, `.property(` or `.asyncProperty(` where `<name>` is bound by a
  default, namespace or `require` import of `fast-check`. Aliases of named imports,
  re-exports, `@fast-check/vitest` `test.prop`, a callback passed by reference and the
  closure form `proptest!(|..| ..)` aren't detected. `sj trace --json` reports
  `"property"` on each test. A FOR ALL scenario whose tests are all example tests is
  listed by `sj trace` as `not-property <ID> <test>...` and under `not_property` in
  `--json`; `--strict` exits 1 on it and the baseline never records it. `sj gate` fails
  it, `[keep]` ones included, with `not-property <ID> <test> (a FOR ALL scenario needs a
  property test; write one with <library>)`, naming proptest, Hypothesis or fast-check
  for the suite. In a scenario with both kinds, only the property tests count as
  evidence on base, and the example tests must still pass at head. The pass line counts
  proven properties (`gate: pass — 2 scenarios proven (2 red:assert; 1 property)`), and
  each `proven` entry in `--json` has `"property": true` or `false`.
- Property counterexamples: when a property test fails its assertion on base, `sj gate`
  reads the shrunk input it printed: proptest `minimal failing input: …`, Hypothesis
  `Falsifying example: <test>(…)` (on one line or several; brackets inside quotes are
  skipped and `# …` comments explaining an argument are left out) and fast-check
  `Counterexample: …`. Whitespace is collapsed to one line and cut to 200 characters
  plus `…`. The text report prints `info    counterexample
  PAY-020 pay_020_refund_never_exceeds_charge: charge = 100, refund = 101`, `--json`
  adds `"counterexample": {"test": …, "input": …}` to the `proven` entry, and
  `--format markdown` shows `red:assert (counterexample: charge = 100, refund = 101)`
  in the evidence cell. When a scenario has several, the first of its tests in trace
  order is shown. A missing or unreadable counterexample never changes the gate's
  result. The gate's Cargo base run now keeps each failing test's failure text. `sj
  test` stores `counterexample` on the `failed` ledger record of a property test, `sj
  ledger` shows the latest red record's as `(counterexample: …)` after the status, and
  `sj ledger --json` gives it as the entry's `counterexample`. Older ledger lines still
  load, and the ledger format version is unchanged.
- `sj watch [<change>] [--interval <seconds>]` is a live feed of the agent's work, for
  steering while it runs. Every interval (default 2 seconds, at least 1) it reads the
  ledger, `tasks.md` and `git status` and prints one `HH:MM:SS` line per new test result
  (`test AUTH-005 passed (was failed)`), checked task (`task 2.1 done 3/7`) and edited
  file (`edit src/auth/refresh.rs`); the first poll is a quiet baseline. It warns
  `⚠ out of scope <path> (<group>: <globs>)` for an edit outside the current group's
  `Files:` globs, the change folder and the linked tests' files, and `⚠ stuck <ID> red
  <n> runs in a row` once per streak of failing records. With no open change it prints
  `no open changes, waiting`; with several and none named it exits 2. It runs no tests,
  writes no ledger or gain records, and exits 0 on Ctrl-C.
- `Files:` lines in `tasks.md`: comma-separated globs directly under a group heading.
  `sj spec validate` reports `Files line has no globs` and `Files line must be directly
  under a group heading`. `sj next` prints `files: <globs>` after the task line, and
  `--json` has `task_files`. The sj-propose skill and the `tasks.md` template mention
  the line.
- `[watch] stuck_after` in `specjutsu.toml`: the failing records in a row after which
  `sj watch` reports a scenario as stuck, a whole number of at least 2 (default 5).

### Changed
- The Homebrew install steps (README, manual, site, setup skill) run
  `brew trust --formula nabour-labs/tap/specjutsu` first: Homebrew 7+ refuses to load
  formulae from an untrusted tap.
- `sj trace` marks Rust tests with `#[ignore]` or `#[ignore = "..."]` as `skipped`, as it
  already did for JS and Python skip markers; it shows in `sj trace --json` and the badge.

## [0.6.0] - 2026-11-24

### Added
- `red_on_base = "assert"` suite policy: only an assertion failure on base counts as red,
  and a test that fails to compile or load there fails as
  `compile-red <ID> <test> (suite requires an assertion failure on base)`. It takes no
  `reason` and applies to Cargo suites too.
- `green:linked`: an implemented scenario (one that gains its first test) whose tests pass
  on base and at head passes the gate instead of failing as `green-on-base`, and the pass
  line counts it (`gate: pass — 1 scenario proven (1 green:linked)`). An implemented
  scenario whose tests all pass on base never counts as specifying a source change, even
  when a test fails at head, so a change that also edits source still needs a red-on-base
  scenario or an exemption. When one of its tests fails on base, that proves it instead.
  `--json` lists it in `proven` with `"red": "green:linked"`; `--format markdown` lists it
  under **Linked existing behaviour**.
- `sj ids [--write] [<target>...]` takes capability names or paths to spec files or
  folders (resolved against `--root`, or absolute) and lists and writes only those whole
  capabilities. The prefix check covers only the prefixes the selected capabilities use,
  so an unrelated collision doesn't stop the run; numbering still covers the whole spec
  root. A target that selects nothing exits 2 and lists the known capabilities. A
  capability named `prefixes` can only be targeted by path.
- `sj adopt` declares each package's test helper folders (`testing`, `test-utils`,
  `test-helpers`, `testutils`, `fixtures`, `__fixtures__`, `mocks`, `__mocks__`) as
  `support` globs on its non-Cargo suites, except folders under a `tests` folder, and
  prints `note    support: <glob> (not source; overlaid on base; remove it if this folder
  holds product code)` on stderr for each. Support files aren't source and are overlaid
  on base, so don't mark product code as support. A helper folder it can't read stops it
  with the error.
- `sj spec validate` says to run `sj ids --write <capability>` first when a MODIFIED
  scenario's original in `specs/` has no ID: as a warning when the delta scenario has an
  ID, appended to the missing-ID error when it has none. When both have IDs and they
  differ, it warns, as in `STAFF-057 Role change is recorded: specs/staff/spec.md has this
  scenario as STAFF-100; give the delta copy STAFF-100`.

### Changed
- `sj-explore` covers brainstorming: its description names it, so "let's brainstorm"
  triggers it; it lists many ideas before narrowing to two or three options; and the new
  reference `sj-explore/brainstorming.md` holds idea prompts, a YAGNI pass, and presenting
  the design one section at a time. The skill check enforces all three, and the
  `brainstorming` row of `skills/COVERAGE.md` now has depth `brainstorming.md`.
- `sj verify` and `sj task done` classify scenarios against the merge-base like the gate
  and need a red run only for added and modified scenarios. Unchanged scenarios, such as
  ones copied into a MODIFIED requirement, and implemented ones need only a passing latest
  run. On the default branch itself, or when `sj task done` can't classify (it warns),
  every scenario needs a red run. `sj task done` always compares with the default branch.
  In `sj verify`, an implemented scenario with no red-before-green in the ledger doesn't
  cover a source change, so editing source alongside it is an `unspecified change`.
- `sj ids --write` gives a `specs/` scenario without an ID the ID its MODIFIED copy in an
  open change already has, matching a RENAMED requirement by its old name. When that ID is
  taken, or copies in two changes disagree, it assigns a new number and prints a `note:`
  line ending `; give the delta copies <ID>`; `--json` carries it as a `note` object.

### Fixed
- A test that failed to load on base because it imports a test helper the change added or
  modified but didn't overlay no longer passes as `red:compile`. The gate fails it as
  `not-overlaid <ID> <test> (<file>; add it to the suite's support globs)`, matching the
  helper's path in the base failure message with `\` or `/` as the separator (non-Cargo
  suites). A new source module missing on base is still `red:compile`.
- `sj ids --write` gives a delta copy without an ID, under a requirement renamed in the
  same change, the ID of its `specs/` original matched by the old name. It used to give
  the copy and the original different numbers.
- `sj ids --write` exits 2 naming both capabilities when a capability that needs IDs shares
  its prefix with a fully numbered one, as in `` capabilities `st-aff` and `staff` both use
  prefix STAFF ``. It used to continue the other capability's numbering.

## [0.5.1] - 2026-11-23

### Changed
- **Breaking (output only):** `sj migrate --write` ends with `rollback: sj migrate --undo`
  instead of `rollback: git restore . && git clean -fd`, which also deleted untracked
  files made after the migration. Scripts that parse the line need updating.

### Added
- `sj trace --write-baseline` records every current gap and orphan in
  `<spec_root>/trace-baseline.txt`, one sorted `gap <ID>` or
  `orphan <ID> <file> <test>` line each. With a baseline, `sj trace` lists only new
  entries and counts the rest (`3 gaps (2 known)`), reports entries that are no longer
  true as `stale <entry> (remove from trace-baseline.txt)`, and `--strict` fails only
  on new or stale entries. `--json` marks each gap and orphan `"known"` and lists a
  `stale` array.
- `sj gate` reads the baseline from the merge base: known gaps collapse into one
  `known gaps: N (trace-baseline.txt)` warning, known orphans no longer fail, and
  stale entries are `stale <entry>` warnings. Changed scenarios are still gated.
  Entries a change adds fail as `baseline-added <entry>` unless it declares a `config`
  exemption, such as the trailer `Specjutsu-Exempt: config — adopt trace baseline`.
- `sj verify` applies the same baseline rules: known orphans aren't problems, and
  `baseline-added <entry>` is a problem without a `config` exemption.
- `sj ids prefixes` prints a short, collision-free `[ids.prefixes]` table, keeping
  prefixes already mapped or in use (`distribution = "DIST"`). `--write` adds the
  missing lines to `specjutsu.toml` and changes no other byte. A clash it can't
  lengthen away exits 2 naming both capabilities and the prefix. `sj ids` ends with a
  `hint:` line when a derived prefix is longer than six letters.
- `sj migrate --from openspec` pins those short prefixes in `specjutsu.toml` before it
  assigns IDs, so `distribution` gets `DIST-001`.
- `sj migrate --diff` prints a unified diff of every file the preview would create or
  change. The `.claude/settings.json` preview line says how many existing hooks it
  keeps, as `(merged: 1 existing hook kept)`.
- `sj migrate --undo` puts back what the last `sj migrate --write` touched, from an
  undo manifest in the git directory, and keeps every other file. It works after the
  migration is committed and refuses, naming the files, when one was edited since.
- One-line installers: `curl -fsSL https://nabour-labs.github.io/specjutsu/install.sh | sh`
  on macOS and Linux, `irm https://nabour-labs.github.io/specjutsu/install.ps1 | iex` on
  Windows. Both verify the download against `SHA256SUMS`; `SJ_VERSION` pins a release.
- Homebrew: `brew install nabour-labs/tap/specjutsu`, updated by every release.
- `cargo binstall specjutsu` downloads the release binary instead of compiling.
- Releases build `aarch64-pc-windows-msvc`.
- `sj-apply` sends every task to an implementer subagent and then to a fresh reviewer
  subagent that works from the scenario, the diff and `sj verify`, not the implementer's
  report. Fixes go to a fresh re-reviewer for at most 3 rounds; only the main agent runs
  `sj task done`; a whole-change `sj-review` runs at the end.
- Skills ship reference files next to `SKILL.md`: `sj-apply`'s implementer, task-reviewer
  and re-review prompts and `writing-good-tests.md`; `sj-debug`'s
  `root-cause-tracing.md`, `defense-in-depth.md` and `condition-based-waiting.md`. The
  adapters install, update and remove them like `SKILL.md`.
- `sj-debug` works in four phases and stops after 3 failed fixes to question the design.
  `sj-verify` has a gate procedure and treats a subagent's report as a claim, not
  evidence. Both, and `sj-apply`, list rationalizations and red flags.
- `skills/COVERAGE.md` has a Depth column naming the file that carries each Superpowers
  technique; the skill check fails when it's missing.
- `sj gain` totals the bytes `sj test`, `sj verify`, `sj next` and `sj status`
  printed against the raw output they stand in for, per command, with an estimate
  of tokens saved (bytes / 4). Each of those commands appends one record per run
  to `.specjutsu/ledger/gain.jsonl`; `--json`, `--since <time>` and `--reset`.
  The numbers are bytes, the local half of the v0.6 token benchmark.

## [0.5.0] - 2026-11-21

### Changed
- **Breaking:** the default spec root is now `specjutsu/`. `sj init` and `sj adopt`
  write `spec_root = "specjutsu"` and create `specjutsu/specs/` and
  `specjutsu/changes/`. A project with an `openspec/` folder and no `specjutsu/`
  folder keeps using `openspec/` with no edit; `sj adopt` and `sj migrate --from
  openspec` keep that folder too. To switch, `git mv openspec specjutsu` and set
  or remove `spec_root`.

### Fixed
- `sj audit` and `sj gate` no longer report a Rust test as `assertion-free-test` when
  its body holds a string that spans lines, such as a raw `r#"{ … }"#` JSON fixture or
  a `"…\` continued string. The test scanner now keeps string, raw string, char literal
  and block comment state across lines when it looks for the test's closing brace.
- `sj audit` and `sj gate` no longer report a pytest test as `assertion-free-test` when
  its body holds a triple-quoted string with lines at column 0, such as a TOML or INI
  fixture. In JS/TS test files, a `\`-continued string no longer shifts the line numbers
  of the tests after it, which made their assertions miss the audit.
- The Antigravity hook goes under a `specjutsu` hook name in `.agents/hooks.json`,
  the shape Antigravity documents; the earlier `hooks.PreToolUse` entry was never
  read. Reinstalling or removing takes out the old entry.
- Kiro's `.kiro/hooks/specjutsu.json` uses Kiro's hook file schema,
  `{"version": "v1", "hooks": [{"name", "trigger", "matcher", "action"}]}`.
- `sj adopt` creates `<spec_root>/specs/` and `<spec_root>/changes/`, so `sj doctor`
  passes right after adopting.
- `sj gate` reads base spec files in the same order as head, so an open change's
  copy of a scenario wins on both sides. A change merged without being archived
  no longer makes every later pull request fail `green-on-base` on its
  modified scenarios.
- `sj gate` reads base scenarios from the base commit's own spec root. Moving the
  spec folder no longer reports every scenario as added and green on base.

### Added
- The setup skill `skills/specjutsu/SKILL.md`, for agents that don't have `sj` yet:
  install with `install.sh` or `install.ps1`, `sj adopt` or `sj init`,
  `sj init --agents auto`, `sj doctor`.
  `npx skills add nabour-labs/specjutsu --skill specjutsu`.
- Gemini CLI adapter, `sj init --agents gemini`: a `BeforeTool` pre-edit hook
  for `write_file` and `replace` in `.gemini/settings.json`, and `AGENTS.md`
  added to `context.fileName` (a missing setting becomes
  `["GEMINI.md", "AGENTS.md"]`). `auto` picks it for `.gemini/` or `GEMINI.md`.
- Copilot adapter, `sj init --agents copilot`: a `PreToolUse` pre-edit hook in
  `.github/hooks/specjutsu.json` for the Copilot CLI and cloud agent. It always
  exits 0, printing a deny to block and nothing to allow, and checks each file
  of an `apply_patch` patch. `auto` picks it for `.github/copilot-instructions.md`
  or `.github/hooks/`.
- Windsurf and Kiro adapters, `sj init --agents windsurf,kiro`: a
  `pre_write_code` hook in `.windsurf/hooks.json` and a `PreToolUse` hook for
  Kiro's `write` category in `.kiro/hooks/specjutsu.json`. Both answer by exit
  code, 2 to block with the reason on stderr; unreadable input allows with a
  warning. `auto` picks them for `.windsurf/` and `.kiro/`.
- Antigravity adapter, `sj init --agents antigravity`: a `PreToolUse` pre-edit
  hook in `.agents/hooks.json` and the `AGENTS.md` block. `auto` picks it for
  `.agents/rules/` or `.agent/rules/`.
- Codex, Gemini CLI and Antigravity get the `sj-*` skills in `.agents/skills/`,
  beside `.claude/skills/`. `sj update` keeps both copies in step, and removing
  the last of the three removes them, keeping your own skills.
- `--global` on `sj init`, `sj update` and `sj init --remove-agents` installs,
  refreshes or removes only the skills, in `~/.claude/skills/` and
  `~/.agents/skills/`. `sj doctor` prints `skills: project`, `global` or
  `project, global`.
- `sj migrate --from openspec` removes OpenSpec's Antigravity workflows,
  `.agents/workflows/opsx-*.md`, when the frontmatter holds only a
  `description` and the body runs the `openspec` CLI. Other workflows stay.
- `sj migrate` installs every adapter `sj init --agents auto` would install for
  the agent files the project has, alongside the Claude adapter, and the
  preview lists their files.
- `sj spec archive` takes several change names, or `--all-done` for every
  change whose tasks are all done. They archive as one operation: if any one is
  refused, nothing is written. Two changes that edit the same requirement are
  refused, even with `--force`.
- `sj update --dry-run` prints what an update would write, keep or remove, and
  changes nothing. `--json` prints the same plan as JSON.
- `sj completions <shell>` prints a completion script for bash, zsh, fish,
  PowerShell or elvish.
- The `sj-onboard` skill walks a new user through one toy change end to end in a
  scratch change, `sj-onboard-demo`, then removes it. `skills/COVERAGE.md` maps
  OpenSpec's `onboard` to it.

### Changed
- `sj update` removes generated `sj-*` skills this version no longer ships,
  unless you edited them.
- `sj --version` prints the short git commit after the version when `sj` was
  built from a git checkout or with `cargo install --git`, such as
  `sj 0.4.0 (f62a48b)`. A crates.io install prints only the version, as before.

## [0.4.0] - 2026-11-20

### Added
- `sj spec show <item>` prints one scenario, change (open or archived) or
  capability. A scenario comes with its requirement, steps, mapped tests and
  latest ledger evidence. An unknown item suggests near names. `--json` prints
  the same data with a `kind` field.
- `sj view` prints a one-screen project dashboard: capabilities, open changes
  with task and evidence counts, evidence totals, orphan tests and archived
  changes. `--json` prints the same data. It never runs tests.
- Adapters for Codex, Cursor and Cline, and a shared `AGENTS.md` block.
  `sj init --agents` takes a comma-separated list (`claude`, `codex`, `cursor`,
  `cline`, `agents-md`) or `auto`, which installs for the agents the repository
  already has files for. Codex and Cursor get a pre-edit hook
  (`sj hook codex|cursor pre-edit`) with the same red-before-implementation rule
  as Claude Code. Cline gets the `AGENTS.md` instructions only. Removal gives
  every file back byte for byte.
- `sj hook check-edit <path>` makes the pre-edit decision for any other agent or
  editor: exit 0 allows, 2 blocks, with the reason on stderr.
- `sj doctor` prints each installed agent's enforcement level: `hook`,
  `instructions` or `hook missing`.
- `sj instructions <change> [<artifact>]` prints what to write next for a
  change's proposal, specs, design or tasks: the file and template, the project
  context, that artifact's rules, the next free IDs, the language and the check
  command. `--json` prints the same data.
- `sj templates` lists the templates and where each resolves from. A file in
  `<spec_root>/templates/` overrides the built-in, and `sj spec new` uses it.
- Project context and per-artifact rules are read live from `principles.md`,
  and from an unmigrated `openspec/config.yaml` (read-only) after it.
- A `language` key in `specjutsu.toml` (a BCP-47 tag) for specs written in
  another language, with a fallback to `config.yaml`'s. `sj spec validate` warns
  on a translated structural keyword such as `#### Scénario:`.
- A GitHub Action, `uses: nabour-labs/specjutsu@v0`. It installs a pinned `sj`
  verified against `SHA256SUMS`, runs the gate on pull requests, keeps one PR
  comment up to date and writes the job summary. `fail-on: never` reports without
  blocking, and `badge: true` publishes a spec coverage badge to the `sj-badge`
  branch.
- `sj gate --format markdown` prints the gate result as a PR comment body: one row
  per changed scenario with its evidence and a fix hint, failures first, at most
  60,000 bytes. `--format json` is the same as `--json`.
- `sj badge [--out <path>]` writes a shields.io endpoint badge with the share of
  tested scenarios in `specs/`.
- `sj audit --base <ref>` checks a change's tests with no specjutsu setup
  needed. It fails on removed, newly skipped or focused, weakened and
  assertion-free tests, and warns on expected values rewritten next to a source
  change. `--registry` also looks up added dependencies on crates.io, npm and PyPI
  (`unknown-package`, `new-package`). `Specjutsu-Allow:` trailers with a reason
  allow a finding, and `[audit] assert_helpers` adds assertion helpers.
- The action's `command: audit` input runs `sj audit` instead of the gate.
- `sj coverage map` runs each scenario's tests under its suite's new `coverage`
  command and records the source lines they run in `.specjutsu/coverage-map.json`.
  Lines most scenarios run are dropped as shared.
- `sj drift --base <ref>` reports `code-drift` (code a scenario's tests run changed
  while its spec and tests did not) and `stale-test` (a scenario's spec changed
  while its tests did not). A map from an older commit is translated to the base.

### Changed
- `sj gate` also runs the audit's test checks and fails on their failures, for
  example a test that gained `#[ignore]` or a new test that asserts nothing.
- `sj gate` reports spec drift as warnings, as failures with `[drift] fail = true`,
  and as `info` lines in a `refactor` change.

### Fixed
- The pre-edit hooks and `sj hook check-edit` judge a file by the git work tree
  that holds it. An edit in a linked worktree was judged by the main checkout's
  active task (blocking on another change's scenarios), and one in a worktree
  outside the main checkout was never checked.

## [0.3.1] - 2026-11-18

### Added
- Releases publish `specjutsu`, `sj-core`, `sj-runners` and `sj-adapters` to
  crates.io, so `cargo install specjutsu` works. CI checks that every crate builds
  from its own package.

### Changed
- `sj-adapters` embeds a copy of `skills/` and `adapters/claude/` under
  `crates/sj-adapters/assets/` so it builds outside the repository.
  `scripts/sync-adapter-assets.sh` refreshes it, and a test fails when it is stale.

## [0.3.0] - 2026-11-18

### Changed
- The `cargo` suite written by `sj init`, `sj adopt` and the built-in default
  uses `tests = ["**/*.rs"]`, so `sj trace` keeps finding inline `#[cfg(test)]`
  tests. A `specjutsu.toml` that lists no packages now traces no tests.
- **Breaking:** `sj gate` fails closed. Every changed file is source unless it is a
  test, spec, documentation, media, repository metadata or a manifest/lockfile, so
  editing e.g. a shell script or a `.ts` file now needs a scenario or an exemption.
- `sj gate` fails a new or edited scenario without an ID (`unidentified`), and
  warns once with the count of existing ones.
- `sj gate --base` exits 2 when no test suite is configured (no suites in
  `specjutsu.toml` and no root `Cargo.toml`) instead of passing, and suggests
  `sj adopt`.
- With `specjutsu.toml`, a package's `sources` decide which of its files need a
  scenario. Files in the package outside them no longer do.
- `sj gate` runs the full suite at head for every exemption kind when source
  files change, not only for `refactor`.

### Added
- `sj migrate --from openspec|speckit|superpowers [--write]` replaces those tools
  in a project. It is a dry run by default, and the write needs a clean git tree.
  - **OpenSpec:** specs and history stay, scenarios get IDs, and `config.yaml`
    moves to `principles.md`. Generated skills and `/opsx` commands are removed
    by their metadata.
  - **Spec Kit:** the features are imported, then `.specify/`, `specs/` and the
    manifest-listed agent files are removed.
  - **Superpowers:** its plugin, marketplace and permission rules leave
    `.claude/settings.json`, keeping project hooks.

  Every run ends by adopting the project, installing the Claude Code adapter, and
  running `sj doctor` and `sj spec validate`.
- `sj import speckit [--write] [--force] [--json]` converts Spec Kit features into
  the OpenSpec layout. A finished feature becomes a current spec plus an archived
  change, and an open one becomes an open change. User stories and FR lines become
  requirements, and acceptance items become scenarios with new IDs and verbatim
  GIVEN/WHEN/THEN steps. FRs without a scenario are listed as gaps and marked for
  clarification. The other files are copied byte for byte, the remaining spec
  sections go to `proposal.md`, and the constitution becomes `principles.md`. It
  is a dry run by default and never touches Spec Kit's own files.
- Claude Code adapter: `sj init --agents claude` writes a CLAUDE.md block, the
  `sj-*` skills under `.claude/skills/` and `SessionStart` / `PreToolUse` hooks in
  `.claude/settings.json`, keeping existing content, order and formatting.
  `sj update [--force]` regenerates it idempotently and keeps hand-edited skills.
  `sj init --remove-agents claude` restores the files byte for byte.
- `sj hook claude session-start` prints the status bootstrap (at most 1,200
  bytes). `sj hook claude pre-edit` blocks source edits in guided and strict modes
  until the active task's scenarios have a red ledger record, always allows tests,
  specs and docs, and never blocks on its own errors.
- Nine agent skills in `skills/` (`sj-explore`, `sj-propose`, `sj-clarify`,
  `sj-principles`, `sj-apply`, `sj-debug`, `sj-review`, `sj-verify`, `sj-finish`)
  covering every Superpowers skill, OpenSpec workflow command and Spec Kit command,
  mapped in `skills/COVERAGE.md`. `sj_adapters::skills::check` keeps them
  well-formed: `name` and a `Use when` description, bodies of at most 6,000 bytes,
  no foreign commands, each workflow's required `sj` commands, the principles rule
  for planning and review, and complete coverage.
- `sj status [<change>]`: per open change, at most five lines with tasks done,
  added and modified scenarios counted as proven, green-unproven, red and
  untested from the ledger, and the next task.
- `sj next [<change>] [--parallel] [--base <ref>]`: the first open task, the
  full text of its scenarios, files changed since the merge-base, the
  principles file and one `sj test <ID>` per scenario, within 1,600 bytes besides
  the scenario texts. `--parallel` batches open `[P]` tasks whose tests share no
  file.
- `sj task done <change> <task>` checks one box in `tasks.md` and changes no other
  byte. Strict mode refuses (exit 1) unless the ledger proves red-before-green for
  each of the task's scenarios. Guided and advisory modes warn.
- `sj verify [<change>] [--base <ref>]`: runs and records the change's scenario
  tests, then reports untested, failing and unproven scenarios, orphans,
  `sj spec check` problems, and the gate's unspecified-change and exemption rules
  against the merge-base. It skips red-on-base.
- `sj spec new | list | validate | check | archive`: scaffold a change (kebab-case
  name, next free ID per prefix), list open changes with task progress, validate
  spec format, delta structure and task-to-scenario links (`--strict` fails on
  warnings), report uncovered scenarios, unknown task IDs and
  `[NEEDS CLARIFICATION: …]` markers, and archive a change. Archive refuses
  validation errors and open tasks unless `--force`. It merges deltas the way
  `openspec archive` 1.14.0 does and writes the same bytes, and writes nothing
  when any delta fails to merge.
- `sj ids [--write] [--json]` lists scenarios without IDs with the ID each would
  get (exit 1 when there are any) and, with `--write`, inserts them in place,
  changing no other byte. Prefixes come from the capability folder or from
  `[ids.prefixes]` in `specjutsu.toml`. Numbers continue after the highest ever
  used, `changes/archive/` included. A delta copy of a `specs/` scenario gets the
  same ID. Two capabilities with the same prefix exit 2 and write nothing.
- `sj gate` treats a scenario that only gained an ID as unchanged, so an ID-only
  commit passes. `--json` gains `changes`: every scenario that isn't unchanged,
  with its kind.
- `sj gate` proves red-on-base for vitest, Jest, Playwright, pytest and `junit`
  suites. It overlays changed files matching each suite's `tests` and `support`
  globs on base, runs the suite's `setup` there first, and records a test file that
  fails to load as `red:compile`. Suites can set `red_on_base = "skip"` with a
  `reason`, reported as `unverifiable`. The head run covers every suite. A top-level
  `non_source` list extends the built-in non-source files.
- `sj test` runs vitest, Jest, Playwright, pytest and generic `junit` suites from
  `specjutsu.toml`, reading results from JUnit XML. Scopes: a scenario ID (its
  tests in every suite), a package path, or `<package>:<runner>`. Suites run in
  their package directory through the project's package manager (`pnpm exec`,
  `yarn`, `npx --no-install`) or `uv run`, and accept `command` and `env`. A suite
  without a report, or a test file that fails to load, is a build failure. The
  summary names failed suites, and `--json` gains `suites`.
- `sj trace` finds vitest, Jest, Playwright and pytest tests through each suite's
  globs in `specjutsu.toml`, linked by title, `describe` title, `// spec:` /
  `# spec:` comment, pytest function name or `@pytest.mark.spec`. Test entries in
  `--json` gain `package`, `suite` and `skipped`, the report gains `warnings`, and a
  package with sources but no suite prints `warn    no test suite: <path>`.
- `specjutsu.toml`: the project file, with `schema`, `spec_root`, `mode` and
  packages with test suites. Every command reads it, rejects unknown keys and
  runners (exit 2), and `--spec-root` overrides it. Without one, behaviour is
  unchanged.
- `sj init [--force]`: write `specjutsu.toml` and create the spec folders.
- `sj adopt [--dry-run] [--force]`: detect Cargo, pnpm, npm, yarn and
  `pyproject.toml` packages and the `cargo`, `vitest`, `jest`, `pytest` and
  `playwright` runners, and write them to `specjutsu.toml`.
- `sj doctor`: report config errors, packages without a runner, missing runner
  executables and missing spec folders; exit 1 when it finds any.
- `sj test [SCOPE]`: run `cargo test` for the workspace, one package or one
  scenario's mapped tests; failures-only output with scenario IDs and excerpts;
  build failures reported as such; `--json`; exit codes 0/1/2.
- Evidence ledger: every `sj test` run is appended to
  `.specjutsu/ledger/runs.jsonl` with the working-tree hash (`--no-ledger` to skip).
- `sj ledger [ID]`: per-scenario latest result and red-before-green proof from
  recorded runs; `--json`.

## [0.2.0] - 2026-11-13

### Added
- Cargo workspace skeleton (`sj-cli`, `sj-core`, `sj-runners`, `sj-adapters`).
- `sj trace`: map OpenSpec scenario IDs to Rust tests and report gaps.
- `sj gate --base <ref>`: CI gate with red-on-base (new tests must fail on the base
  code and pass on head), exemptions, `--json`, exit codes 0/1/2.
- `sj gate --since <commit>`: check every `feat(ID)` commit has an earlier `test(ID): red`.
- `cargo test` runner with libtest result parsing.

[Unreleased]: https://github.com/nabour-labs/specjutsu/compare/v0.11.0...HEAD
[0.11.0]: https://github.com/nabour-labs/specjutsu/compare/v0.10.0...v0.11.0
[0.10.0]: https://github.com/nabour-labs/specjutsu/compare/v0.9.0...v0.10.0
[0.9.0]: https://github.com/nabour-labs/specjutsu/compare/v0.8.0...v0.9.0
[0.8.0]: https://github.com/nabour-labs/specjutsu/compare/v0.7.2...v0.8.0
[0.7.2]: https://github.com/nabour-labs/specjutsu/compare/v0.7.1...v0.7.2
[0.7.1]: https://github.com/nabour-labs/specjutsu/compare/v0.7.0...v0.7.1
[0.7.0]: https://github.com/nabour-labs/specjutsu/compare/v0.6.2...v0.7.0
[0.6.2]: https://github.com/nabour-labs/specjutsu/compare/v0.6.1...v0.6.2
[0.6.1]: https://github.com/nabour-labs/specjutsu/compare/v0.6.0...v0.6.1
[0.6.0]: https://github.com/nabour-labs/specjutsu/compare/v0.5.1...v0.6.0
[0.5.1]: https://github.com/nabour-labs/specjutsu/compare/v0.5.0...v0.5.1
[0.5.0]: https://github.com/nabour-labs/specjutsu/compare/v0.4.0...v0.5.0
[0.4.0]: https://github.com/nabour-labs/specjutsu/compare/v0.3.1...v0.4.0
[0.3.1]: https://github.com/nabour-labs/specjutsu/compare/v0.3.0...v0.3.1
[0.3.0]: https://github.com/nabour-labs/specjutsu/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/nabour-labs/specjutsu/releases/tag/v0.2.0
