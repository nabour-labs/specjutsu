## ADDED Requirements

### Requirement: A git hook in a linked worktree reads the repository as outside the hook
When `GIT_DIR` is set, `GIT_WORK_TREE` is not, and git run without `GIT_DIR` in the folder `sj` starts in
finds that same git directory, with that folder as the top of its work tree, `sj` SHALL run as though `GIT_DIR` were unset. Otherwise it SHALL keep `GIT_DIR`.

#### Scenario: ADAPT-142 The commit hook checks a subfolder project named by --root
- **WHEN** a linked worktree stages `app/src/auth.rs`, the project in `app`, with `sources = ["src/**"]`, has a task for `AUTH-002` with no red run, and the `commit-msg` hook runs `sj hook git commit-msg --root app "$1"`
- **THEN** the commit is refused with `specjutsu: app/src/auth.rs: write a failing test for AUTH-002 first (sj test AUTH-002)`

#### Scenario: ADAPT-143 The installed hook needs no red run for a subfolder's unchanged scenario
- **WHEN** a branch in a linked worktree has committed a change in `app` whose task names `AUTH-001`, unchanged from `main`, and `AUTH-002`, new, neither with a red run, and then commits `app/src/auth.rs` through the installed hook with the subject `chore: lock`
- **THEN** the refusal asks for a failing test for `AUTH-002` and none for `AUTH-001`

#### Scenario: ADAPT-144 A gate run by a hook reads a subfolder project's shared specs
- **WHEN** `sj gate --base main --root app` runs at the top of a linked worktree with `GIT_DIR` naming the worktree's git directory and `GIT_WORK_TREE` unset, for a project whose shared specs it passes outside a hook
- **THEN** it prints `gate: pass`

#### Scenario: ADAPT-145 [keep] A GIT_DIR is kept where the start folder isn't the top of its work tree
- **WHEN** `GIT_DIR` names `o/.git`, whose work tree `o/b` has no `.git` of its own, and the `commit-msg` hook run in `o/b` commits source for `AUTH-002`, which has no red run
- **THEN** the commit is refused, asking for a failing test for `AUTH-002`
