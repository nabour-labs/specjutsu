## ADDED Requirements

### Requirement: A relative GIT_DIR or GIT_WORK_TREE is read from the folder sj starts in
`sj` SHALL read a relative `GIT_DIR` and a relative `GIT_WORK_TREE` against the folder it starts
in, whichever folder it then runs git in.

#### Scenario: ADAPT-146 The commit hook holds a commit made with a relative GIT_DIR and GIT_WORK_TREE
- **WHEN** a main checkout stages `app/src/auth.rs`, the project in `app`, with `sources = ["src/**"]`, has a task for `AUTH-002` with no red run, the `commit-msg` hook runs `sj hook git commit-msg --root app "$1"`, and `git --work-tree=. commit` gives it `GIT_DIR=.git` and `GIT_WORK_TREE=.`
- **THEN** the commit is refused with `specjutsu: app/src/auth.rs: write a failing test for AUTH-002 first (sj test AUTH-002)`

#### Scenario: ADAPT-147 A file outside the project is not judged under a relative GIT_WORK_TREE
- **WHEN** the same hook runs for `git --git-dir=<top>/.git --work-tree=<top> commit`, which gives it `GIT_WORK_TREE=.`, and only `tools/build.rs`, outside `app`, is staged
- **THEN** the commit is made
