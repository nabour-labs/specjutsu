## ADDED Requirements

### Requirement: sj reports source edits the edit hook never checked
When at least one agent's pre-edit hook is installed (an `sj doctor` line `<agent>: hook`),
`sj verify`, `sj status` and `sj next` SHALL compare the implementation files changed since the
merge-base with the default branch, including uncommitted and untracked ones, against the paths in
`<git-dir>/specjutsu/edits`. With no trace at all and at least one changed implementation file,
they SHALL report that the edit hook has never run in this work tree. Otherwise they SHALL report
each changed implementation file the trace does not hold. A file deleted since the merge-base SHALL
NOT be reported, since no edit hook sees a deletion. Changed files and trace paths SHALL be compared
in the same frame, so a project root in a subfolder of its repository is judged like one at the top. `sj verify` SHALL print one
`notice  ` line per finding; `sj status` and `sj next` SHALL print a single `notice:` line with the
count and at most three paths, sorted. A notice SHALL NOT be a problem: it SHALL NOT change
`verify: ok` or any exit code. With no pre-edit hook installed, none of them SHALL print a notice.

#### Scenario: LOOP-073 Verify notices a source file the hook never checked and still passes
- **WHEN** the Claude adapter is installed, `src/auth.rs` and `src/token.rs` changed since the merge-base, the trace holds `src/auth.rs`, and nothing else is wrong
- **THEN** `sj verify` prints `notice  src/token.rs changed without the edit hook; start the agent in this repository so its hook runs` before `verify: ok` and exits 0

#### Scenario: LOOP-074 Verify says when the edit hook has never run
- **WHEN** the Claude adapter is installed, `src/auth.rs` changed since the merge-base, and `.git/specjutsu/edits` does not exist
- **THEN** `sj verify` prints `notice  the edit hook has never run in this work tree; start the agent in this repository so its hook runs`, and no per-file notice

#### Scenario: LOOP-078 A deleted source file is not reported
- **WHEN** the Claude adapter is installed, `src/old.rs` was deleted and `src/auth.rs` and `src/token.rs` changed since the merge-base, and the trace holds `src/auth.rs`
- **THEN** `sj verify` prints exactly one line starting with `notice`, the one for `src/token.rs`, and none for `src/old.rs`

#### Scenario: LOOP-075 Status prints one notice line with at most three paths
- **WHEN** the Claude adapter is installed and `src/a.rs`, `src/b.rs`, `src/c.rs` and `src/d.rs` changed since the merge-base with none of them in the trace, which holds `src/z.rs`
- **THEN** `sj status` prints exactly one line `notice: 4 source files changed without the edit hook (src/a.rs, src/b.rs, src/c.rs, …)`

#### Scenario: LOOP-076 Next prints the same notice line
- **WHEN** the same repository runs `sj next`
- **THEN** it prints the same `notice:` line as `sj status`

#### Scenario: LOOP-077 No notice without an installed pre-edit hook
- **WHEN** only the `agents-md` adapter is installed and `src/token.rs` changed with no trace
- **THEN** `sj verify`, `sj status` and `sj next` print no line starting with `notice`
- **AND** once the Claude adapter is installed as well, `sj status` prints `notice: the edit hook has never run in this work tree`
