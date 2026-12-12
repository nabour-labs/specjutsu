## ADDED Requirements

### Requirement: sj init --agents git installs an opt-in git pre-commit hook
`sj init --agents git` SHALL add a block marked `# specjutsu:begin` / `# specjutsu:end` that runs
`sj hook git pre-commit` to the `pre-commit` file in the hooks folder of the repository's common
git directory, so linked worktrees share it. A missing file SHALL be created with a `#!/bin/sh`
line and made executable; an existing file SHALL keep every byte, with the block appended.
`sj init --remove-agents git` SHALL remove the block byte for byte and delete a file left with
only the shebang. When `core.hooksPath` is set, init SHALL write nothing for `git`, SHALL print
`git: core.hooksPath is <path>; add "sj hook git pre-commit" to its pre-commit hook`, and SHALL
still exit 0. `--agents auto` SHALL NOT install `git`.

#### Scenario: ADAPT-065 Init creates an executable pre-commit with the block
- **WHEN** the repository has no `.git/hooks/pre-commit` and `sj init --agents git` runs
- **THEN** `.git/hooks/pre-commit` starts with `#!/bin/sh`, holds the marked block running `sj hook git pre-commit`, and is executable on Unix

#### Scenario: ADAPT-066 An existing pre-commit is kept and restored on removal
- **WHEN** `.git/hooks/pre-commit` holds `#!/bin/sh` and `npm run lint`, then `sj init --agents git` and `sj init --remove-agents git` run
- **THEN** after init the block follows `npm run lint`, and after removal the file is byte for byte what it was

#### Scenario: ADAPT-067 A hooks path set by another tool is left alone
- **WHEN** `git config core.hooksPath .husky` is set and `sj init --agents git` runs
- **THEN** no file under `.husky` or `.git/hooks` changes, it prints `git: core.hooksPath is .husky; add "sj hook git pre-commit" to its pre-commit hook`, and it exits 0

#### Scenario: ADAPT-068 Auto never installs the git hook
- **WHEN** the repository has `.claude/` and `sj init --agents auto` runs
- **THEN** `.git/hooks/pre-commit` is not created

### Requirement: sj hook git pre-commit checks the staged files
`sj hook git pre-commit` SHALL make the pre-edit decision (ADAPT-006) for every path in
`git diff --cached --name-only --diff-filter=ACMRD`. In `guided` and `strict` modes, when any
file is blocked, it SHALL print `specjutsu: <path>: <reason>` on stderr for each blocked file, then
`specjutsu: to commit anyway, git commit --no-verify`, and exit 1. In `advisory` mode it SHALL
print the same lines for warned files and exit 0. Unstaged and untracked files SHALL NOT be
judged. During a merge, rebase or cherry-pick (`MERGE_HEAD`, `CHERRY_PICK_HEAD`, `rebase-merge/`
or `rebase-apply/` in the git directory) it SHALL exit 0 without judging. Any internal error SHALL
exit 0 with a warning; the installed block SHALL let the commit through with a warning when `sj`
is not on `PATH`.

#### Scenario: ADAPT-069 A staged source file before red blocks the commit
- **WHEN** mode is `guided`, the active task names AUTH-005 with no red record, and `src/auth.rs` is staged
- **THEN** `sj hook git pre-commit` prints `specjutsu: src/auth.rs: write a failing test for AUTH-005 first (sj test AUTH-005)` and `specjutsu: to commit anyway, git commit --no-verify` on stderr and exits 1

#### Scenario: ADAPT-070 Only staged files are judged
- **WHEN** the same `src/auth.rs` is modified but not staged and only `tests/auth.rs` is staged
- **THEN** `sj hook git pre-commit` exits 0

#### Scenario: ADAPT-071 Advisory mode warns and lets the commit through
- **WHEN** mode is `advisory` and `src/auth.rs` is staged with AUTH-005 unproven
- **THEN** it prints the same `specjutsu: src/auth.rs: …` line and exits 0

#### Scenario: ADAPT-072 A merge in progress is not judged
- **WHEN** `.git/MERGE_HEAD` exists and `src/auth.rs` is staged with AUTH-005 unproven
- **THEN** `sj hook git pre-commit` exits 0 and prints nothing

#### Scenario: ADAPT-073 A broken setup never blocks a commit
- **WHEN** `specjutsu.toml` is not valid TOML and `src/auth.rs` is staged, and separately `git commit` runs the installed hook with no `sj` on `PATH`
- **THEN** both let the commit through, each printing a warning

### Requirement: sj doctor reports the git hook
`sj doctor` SHALL print `git: hook` when the block is installed, among the agent lines. When at
least one agent has a pre-edit hook installed and the git hook is not installed, it SHALL print
`hint    back the agent hooks with a git pre-commit: sj init --agents git` once. The hint SHALL
NOT be a problem and SHALL NOT change the exit code.

#### Scenario: ADAPT-074 Doctor shows the git hook or suggests it
- **WHEN** `claude` is installed without the git hook and `sj doctor` runs, then `sj init --agents git` runs and `sj doctor` runs again
- **THEN** the first prints `claude: hook` and the `sj init --agents git` hint and exits 0; the second prints `git: hook` and no such hint
