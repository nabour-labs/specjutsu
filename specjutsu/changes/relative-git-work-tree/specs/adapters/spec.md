## ADDED Requirements

### Requirement: A relative GIT_DIR or GIT_WORK_TREE is read from the folder sj starts in
When `GIT_WORK_TREE` is set, and git run without it and `GIT_DIR` in the folder it names, read from
the folder `sj` starts in, finds the git directory `GIT_DIR` names with that folder as the top of its
work tree, `sj` SHALL read a relative `GIT_DIR` and `GIT_WORK_TREE` against the folder it starts in,
whichever folder it then runs git in.

#### Scenario: ADAPT-146 The commit hook holds a commit made with a relative GIT_DIR and GIT_WORK_TREE
- **WHEN** a main checkout stages `app/src/auth.rs`, the project in `app`, with `sources = ["src/**"]`, has a task for `AUTH-002` with no red run, the `commit-msg` hook runs `sj hook git commit-msg --root app "$1"`, and `git --work-tree=. commit` gives it `GIT_DIR=.git` and `GIT_WORK_TREE=.`
- **THEN** the commit is refused with `specjutsu: app/src/auth.rs: write a failing test for AUTH-002 first (sj test AUTH-002)`

#### Scenario: ADAPT-147 The commit hook holds a commit made with a relative GIT_WORK_TREE and an absolute GIT_DIR
- **WHEN** the same staged `app/src/auth.rs` and hook meet `git --git-dir=<top>/.git --work-tree=<top> commit`, which gives the hook an absolute `GIT_DIR` and `GIT_WORK_TREE=.`
- **THEN** the commit is refused with the same line

#### Scenario: ADAPT-148 A file outside the project is not judged under a relative GIT_WORK_TREE
- **WHEN** the project of ADAPT-146, with no red run for `AUTH-002`, has only `src/build.rs` staged, at the top of the repository and outside `app`, and `git --git-dir=<top>/.git --work-tree=<top> commit` runs the same hook
- **THEN** the commit is made
