## ADDED Requirements

### Requirement: sj status --worktrees names a requirement two changes edit
`sj status --worktrees` SHALL print `overlap <a> <b>: requirement <capability>: <name>` when two
changes in different worktrees both have that requirement of that capability under MODIFIED or
REMOVED, or as the FROM name under RENAMED. It SHALL compare open changes and the changes archived
on an unmerged branch. Two changes that only add requirements to the same capability SHALL NOT
overlap for that.

#### Scenario: LOOP-214 Two changes edit the same requirement
- **WHEN** capability `auth` has the requirements `Login tokens expire` and `Logout`; change `a` in `../app-a` has both under MODIFIED; `b` in `../app-b` has the first under REMOVED and renames the second FROM `Logout`; `c` in `../app-c` only adds a requirement to `auth`; and no `Files:` globs meet
- **THEN** `sj status --worktrees` prints `overlap a b: requirement auth: Login tokens expire` and `overlap a b: requirement auth: Logout`, and no `overlap` line naming `c`

#### Scenario: LOOP-222 A requirement edited by a change archived on an unmerged branch
- **WHEN** the branch of `a` in `../app-a` archived `a`, whose delta has `Login tokens expire` under MODIFIED, and the open change `b` in `../app-b` has it under MODIFIED too
- **THEN** `sj status --worktrees` prints `overlap a b: requirement auth: Login tokens expire`, and no longer prints it once the base contains that branch

### Requirement: sj status --worktrees names files a branch changed without listing them
For each worktree, `sj status --worktrees` SHALL take the files that differ from its merge-base
with the base, committed, uncommitted and untracked, and leave out everything under the spec root.
The base is the one `sj next` uses by default. The files belong to the one change the worktree
works on: the change whose folder under `changes/` differs too, or whose folder under
`changes/archive/` is new since the merge-base; a change the branch moved from one to the other is
one change. For an open change, the files its own `Files:` globs match, as `sj watch` matches them,
SHALL be left out, since the globs are compared already. Where such a file is matched by a `Files:` glob of another change in another
worktree, or is such a file of that change too, sj SHALL print one line per pair of changes,
`overlap <a> <b>: changed <path>, <path>`, the paths sorted and at most three, then ` +<n> more`.

#### Scenario: LOOP-215 Unlisted changed files count
- **WHEN** `a` in `../app-a` has `Files: src/a.rs` and its worktree committed `README.md`, edited the tracked `docs/a.md`, added the untracked `docs/b.md` and `docs/c.md`, and committed `src/a.rs`; `b` in `../app-b` has `Files: README.md, docs/**`; and `c` in `../app-c` has `Files: site/**` and also committed `README.md`
- **THEN** `sj status --worktrees` prints `overlap a b: changed README.md, docs/a.md, docs/b.md +1 more`, `overlap a c: changed README.md` and `overlap b c: changed README.md`

#### Scenario: LOOP-216 A change archived on an unmerged branch still counts
- **WHEN** the branch of `a` in `../app-a` changed `src/a.rs` and archived `a`, a branch in `../app-x` with no change of its own changed `src/x.rs` and edited a file in the archived folder of `old`, which was there before its merge-base, and `b` in `../app-b` has `Files: src/**`
- **THEN** `sj status --worktrees` prints `overlap a b: changed src/a.rs` and no line naming `old`, and once the base contains the branch of `a` it prints no `overlap` line

### Requirement: sj status --worktrees says which changed files it could not compare
When `sj next` would have no base sj SHALL print `changed files not compared: no base`. A worktree
whose changed files can't be compared SHALL be named in a line `changed files not compared in
<path>: <reason>`: `no merge-base with <base>`, or `it works on <a>, <s>` when it works on more than
one change, as a branch stacked on another does. With no base or no merge-base, changes archived on
that branch SHALL NOT be looked for either. A worktree whose folder is gone SHALL be skipped. The rest of
the output SHALL stay as usual, and the exit code 0.

#### Scenario: LOOP-217 No default base
- **WHEN** `sj status --worktrees` runs in a repository where none of the default bases resolves, with the changes of LOOP-183
- **THEN** it prints `changed files not compared: no base`, still prints the `overlap a b` line of LOOP-183, and exits 0; with `--json`, `not_compared` has one entry with `path` null and `reason` `no base`

#### Scenario: LOOP-224 A worktree that can't be compared is named
- **WHEN** `s` in `../app-s` is stacked on `spec/a`, whose worktree is `../app-a`, each changed its own file under `src/` and lists it in `Files:`, and the branch in `../app-o` shares no history with `main`
- **THEN** `sj status --worktrees` prints `changed files not compared in ../app-s: it works on a, s` and `changed files not compared in ../app-o: no merge-base with main`, no `overlap` line, and exits 0

### Requirement: Shared files do not make an overlap
`[overlap] shared` SHALL be read from the worktree sj runs in, and its globs match paths as `sj
watch` matches `Files:`. A pair of `Files:` globs SHALL be shared, not an `overlap` line, when one
side is a path that a listed glob matches, or is written exactly as a listed glob. A path that
would be in a `changed` line and that a listed glob matches SHALL be shared too, and left out of
that line. sj SHALL print one `shared <a> <b>: <path>, <path>` line per pair of changes, sorted,
each entry once: the side that is a path, or the listed glob when neither is.

#### Scenario: LOOP-218 A shared file is named apart
- **WHEN** `specjutsu.toml` has `[overlap] shared = ["CHANGELOG.md", "docs/*.md"]`, `a` in `../app-a` has `Files: CHANGELOG.md, docs/a.md, src/**`, and `b` in `../app-b` has `Files: CHANGELOG.md, docs/**, src/b.rs`
- **THEN** `sj status --worktrees` prints `overlap a b: src/** ~ src/b.rs` as the only `overlap` line, and `shared a b: CHANGELOG.md, docs/a.md`

#### Scenario: LOOP-225 A shared file leaves the changed line
- **WHEN** `specjutsu.toml` has `[overlap] shared = ["CHANGELOG.md"]`, `a` in `../app-a` changed `CHANGELOG.md` and `src/a.rs` without listing them, and `b` in `../app-b` has `Files: CHANGELOG.md, src/**`
- **THEN** `sj status --worktrees` prints `overlap a b: changed src/a.rs` and `shared a b: CHANGELOG.md`

### Requirement: The worktrees output has one order and the JSON gives each overlap its kind
After the worktree blocks, `sj status --worktrees` SHALL print the `Files:` glob overlaps as today,
then the requirement, changed and shared lines, each kind sorted by change names, then by the rest
of the line, and each of these once however many worktrees hold the change; then the `no Files:`
lines and the `changed files not compared` lines. With `--json`, each `overlaps` entry SHALL have
`changes` and `kind`: `files` with `globs`, `requirement` with `capability` and `requirement`, or `changed` with `paths`, all of them. The
object SHALL also have `shared` (`changes` and `paths`), `no_files` (change names) and
`not_compared` (`path`, null when there is no base, and `reason`).

#### Scenario: LOOP-219 The order of the lines and the JSON
- **WHEN** worktrees of `a`, `b` and `d` have one overlap of each kind between `a` and `b`, the last with four paths, a shared `CHANGELOG.md`, no `Files:` line in `d`, and a stacked `../app-s` as in LOOP-224
- **THEN** the lines come in the order `Files:` globs, requirement, changed, shared, `no Files:`, not compared; and with `--json` the `overlaps` have `kind` `files` (once for each worktree holding `a`), `requirement` (`capability` `auth`, `requirement` `Login tokens expire`) and `changed` (four `paths`), `shared` has `CHANGELOG.md`, `no_files` is `["d"]`, and `not_compared` has `../app-s` with its reason

### Requirement: A planned feature's files can be checked before it has a change
`sj status --worktrees --planned <glob>` (repeatable) SHALL compare the globs, as if they were the
`Files:` of a change in a worktree of its own, with the changes of every worktree, the current one
included. It SHALL print only the lines that name `planned`, always first in its pair, each once;
`no overlap with planned` after them when none is an `overlap` line; then the `no Files:` and the
`changed files not compared` lines. `--planned` without `--worktrees`, or with `--json`, SHALL be a
usage error.

#### Scenario: LOOP-220 A planned feature that overlaps
- **WHEN** `a` in `../app-a` and in `../app-b` has `Files: src/ids.rs` and `../app-a` also changed the unlisted `site/index.html`, and `sj status --worktrees --planned 'src/ids*' --planned site/index.html` runs
- **THEN** it prints `overlap planned a: src/ids* ~ src/ids.rs` once and `overlap planned a: changed site/index.html`, no worktree block and no `no overlap with planned`; the same command without `--worktrees`, or with `--json`, fails as a usage error

#### Scenario: LOOP-221 A planned feature that is clear
- **WHEN** `[overlap] shared` lists `CHANGELOG.md`, `a` in `../app-a` has `Files: src/ids.rs, CHANGELOG.md`, `d` in `../app-d` has no `Files:` line, and `sj status --worktrees --planned site/index.html --planned CHANGELOG.md` runs
- **THEN** it prints `shared planned a: CHANGELOG.md`, `no overlap with planned` and `no Files: line in d`

## MODIFIED Requirements

### Requirement: sj status --worktrees names overlapping files between parallel changes
`sj status --worktrees` SHALL compare the `Files:` globs of the open changes' `tasks.md` across
different worktrees, and print one `overlap <change> <change>: <glob> ~ <glob>` line for each
pair of globs that can match the same path, once per pair even when a glob repeats across task
groups, except a pair that meets only on `[overlap] shared` files. The same change open in two worktrees (a branch stacked on another) SHALL NOT be
compared with itself. Two globs SHALL be taken to overlap when the part of
one before its first `*`, `?` or `[` is a prefix of the other's, or the reverse. A change with no
`Files:` line SHALL be named in one `no Files: line in <change>` line, since its reach is unknown.
The JSON SHALL have an `overlaps` array with `changes` and `globs` per such pair.

#### Scenario: LOOP-183 Overlapping globs in two worktrees are named
- **WHEN** change `a` in `../app-a` has `Files: crates/sj-core/src/gain.rs, README.md`, change `b` in `../app-b` has `Files: crates/sj-core/src/**`, and change `c` in `../app-c` has `Files: site/**`
- **THEN** `sj status --worktrees` prints `overlap a b: crates/sj-core/src/gain.rs ~ crates/sj-core/src/**` and no overlap line naming `c`

#### Scenario: LOOP-185 No repeated lines and no change against itself
- **WHEN** change `a` is open in both `../app-a` and `../app-s` (a branch stacked on `spec/a`), its `tasks.md` lists `crates/sj-core/src/gain.rs` in two task groups, and change `b` in `../app-b` has `Files: crates/sj-core/src/**`
- **THEN** `sj status --worktrees` prints no `overlap a a:` line, and the line `overlap a b: crates/sj-core/src/gain.rs ~ crates/sj-core/src/**` appears once for each worktree holding `a`, never twice for the same worktree

#### Scenario: LOOP-186 JSON lists the overlaps
- **WHEN** the user runs `sj status --worktrees --json` in the setup of LOOP-183
- **THEN** the object has an `overlaps` array with one entry whose `changes` is `["a", "b"]` and whose `globs` is `["crates/sj-core/src/gain.rs", "crates/sj-core/src/**"]`

#### Scenario: LOOP-184 A change without a Files line is named
- **WHEN** change `d` in `../app-d` has a `tasks.md` with no `Files:` line
- **THEN** `sj status --worktrees` prints `no Files: line in d`
