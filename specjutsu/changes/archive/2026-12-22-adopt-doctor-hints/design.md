## Context

`adopt::js_suites` gives every vitest suite the same default glob. It reads Playwright's `testDir`
with a regular expression, and never runs a tool. `doctor::check` returns the problem lines that
`sj doctor` and `sj migrate` print. All of `sj`'s output goes through `println!` and `print!` in
`crates/sj-cli/src/main.rs`, except `sj completions`, where `clap_complete` writes to stdout itself, and
`--help` and `--version`, which clap prints. All but clap's panic when the pipe is closed.

A suite's `setup` is the command that makes a fresh checkout able to run its tests: the gate runs it
in the base worktree, which has no installed dependencies.

## Goals / Non-Goals

**Goals:**

- An adopted vitest suite claims the tests vitest runs, when the config says so plainly.
- A fresh clone's `sj doctor` names the command to run.
- Piping `sj` into `head` is quiet on every OS, and can't be read as success.

**Non-Goals:**

- Evaluating JavaScript. Running the project's config is ruled out.
- Reading `vite.config.*`, `exclude`, Jest's `testMatch`, or vitest projects.

## Decisions

### Read `include` with a small scanner, not a regular expression

`include` also appears under `coverage`, `typecheck`, `benchmark` and `optimizeDeps`, and globs hold
`/*`, which looks like a comment. The scanner skips comments, strings and regular expressions, and
tracks the property names around each `{` and `[`. Only `include` directly in a `test` object that is
under no other property counts, so `test.coverage.include` and an `include` inside `test.projects`
don't.

Rejected: a regular expression, as for `testDir`: it would take `coverage.include`. Rejected: a
JavaScript parser crate: a new dependency for one property.

### Fall back when the globs wouldn't mean the same thing

The default globs and a note are used when `test.include`:

- isn't an array of plain strings (a variable, the shorthand `{ include }`, a spread, a template with
  `${}`, `as const`, a call), is empty, or appears more than once. A quoted `"include"` key counts;
- holds a glob outside the syntax both matchers read alike. This is an allow-list: letters, digits and
  the plain characters `_ - . / @ + ~ $` and space, `*`, `**`, `?`, `[…]`, and `{a,b}` with at least
  two alternatives, none empty and no `..` range. So `?(c|m)`, `(test|spec)`, `{1..3}`, `{ts}`, `{,x}`
  and backslashes fall back. `globset` compiles several of these but matches nothing with them, and
  the suite would silently claim no tests;
- holds a glob that leaves the package or excludes: a leading `/` or `!`, or a `..` part;
- is resolved against another folder, because the config sets `root`, `test.root` or `test.dir`;
- applies only sometimes: at any level around it there is a `?`, `&`, `|`, `if`, `else` or `case` in the
  same expression or statement. The check is cautious, so `?.` or `??` there falls back
  too, and without semicolons so can a condition in the statement before.

A config with `test.projects` or `test.workspace` also gets the default globs and the note, because
its projects hold the globs. A config with none of these keeps the default globs with no note.

If the scanner can't follow the file (it ends inside a string or a bracket) and the file has the word
`include`, that is a fallback with the note too.

In `mergeConfig(base, …)`, vitest joins both lists, and `test: shared` or `test: { ...shared }` can hide
an `include`. Adopt reads the package's own file only: it uses a literal `include` found there, and
without one keeps the default globs with no note, as today. Most merged bases are the package's
`vite.config.ts`, with no `include`, so falling back on every merge would lose the common case. The
README says so.

### Which files are "other vitest configs"

The config adopt reads is `vitest.config.<ext>`, with the extensions `config_file` knows. Files in the
package's own folder named `vitest.<name>.config.<ext>` or `vitest.config.<name>.<ext>` are named in a
note, one each, sorted, whether or not the package has a vitest suite. `vitest.config.d.ts` is a type
declaration and isn't named. The names come from the files `scan` already listed, so ignored files
don't appear.

### The hint covers any declared `setup`

A suite counts when its runner is missing, it has a `setup`, and the install folder
(`node_modules` for vitest, Jest and Playwright; `.venv` for pytest) is in neither its package folder
nor a parent up to the project root, which is where doctor looks for the runner. Suites are grouped by
their trimmed `setup`, in config order, and the count is the number of suites. The hint isn't a problem line: it isn't
in `doctor::check`'s result, so the problem count, `sj migrate` and the exit code stay the same. It
prints after the problem lines and before the agent lines.

Rejected: only the lockfile commands adopt writes. A hand-written
`corepack enable && pnpm install --frozen-lockfile` is as good an answer.

### Doctor looks for pytest's file and doesn't call `uv`

`uv run --no-sync` creates an empty `.venv` when the project has none, also when a parent folder has
one. The next `sj doctor` would find it and drop the hint, and doctor promises to install nothing. So
when `uv` is on `PATH`, doctor looks for the `pytest` executable in the environment's `bin` (`Scripts`
on Windows), as it does for Node runners. The environment is `UV_PROJECT_ENVIRONMENT` if set, else
`.venv`, in the package folder or any parent, so a project in a subfolder of a uv workspace still
finds the workspace's. The hint checks for the same folder name, up to the project root.

Rejected: calling `uv` only when a `.venv` exists. For a package that isn't a workspace member, uv
still creates one beside a parent's. The cost: a standalone package can be credited with a parent's
pytest that `uv run` wouldn't use.

### A closed pipe unwinds quietly

`main.rs` gets its own `println!` and `print!` macros, which shadow the standard ones. On
`ErrorKind::BrokenPipe` they call `std::panic::resume_unwind` with a private marker, which runs
destructors but prints nothing; `main` turns the marker into exit code 141. Any other write error
panics as today. `sj completions` writes to a buffer first and prints that.

Rust maps `EPIPE` and Windows' `ERROR_BROKEN_PIPE` and `ERROR_NO_DATA` to the same `ErrorKind`, so all
three systems take one path.

Rejected: restoring `SIGPIPE` on Unix. It does nothing on Windows, and would also kill `sj` when a git
process it writes to exits early. Rejected: `process::exit`, which skips destructors and could leave a
base worktree or a lock behind. Rejected: exit code 0, because `sj gate | head` under `pipefail` would
then pass although the gate never finished printing its result. Rejected: finishing the work and
dropping the output, because `sj watch | head` would never end.

## Risks / Trade-offs

- [A config that returns early (`if (ci) { return a }`) or chooses in a loop, a `switch` `default:`
  or a `case` with a statement before its `return`,
  still has its one literal `include` used] → the scanner doesn't follow control flow, and such a
  config is rare. The suite's `tests` line shows what was taken.
- [Tests outside `include` become source, so a change to one needs a scenario] → that is what the
  config says; the note names the other config, and the README says to add a suite or a `non_source`
  glob.
- [A command stops part-way when its reader leaves, for example `sj migrate --write | head`] → it does
  so today; only the panic text and the code change.
- [Yarn Plug'n'Play has no `node_modules`, so it gets the hint] → doctor already reports its runners
  as missing.
- [A tool can create `node_modules` before the install, which hides the hint] → the `missing runner`
  lines still print.
