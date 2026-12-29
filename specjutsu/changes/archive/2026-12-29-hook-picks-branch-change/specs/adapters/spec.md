## ADDED Requirements

### Requirement: The edit hooks judge an edit by the branch's own change
An open change belongs to the branch when the work tree, untracked files included, differs under
`<spec_root>/changes/<change>/` from the merge-base of the default branch and `HEAD`. Every
pre-edit hook, `sj hook check-edit`, `sj hook git pre-commit` and `sj hook git commit-msg` for a
message that names no scenario ID SHALL judge an edit by the first open task of one open change,
chosen as follows. Where changes belong to the branch, it SHALL be one of them with an open
task: first one with any open task whose group has a `Files:` glob matching the edited file,
then the first by name. Where none belongs and `HEAD` is the merge-base, or there is no git or
merge-base, it SHALL be the first by name with an open task. In the other cases where an open
change has an open task (those that belong have none, or none belongs and `HEAD` is not the
merge-base) no change SHALL gate the edit: it SHALL be allowed with a `no active task` warning
in every mode, which `sj hook git` prints, as other warnings, only in `advisory` mode. With two
or more open changes, each reason asking for a red run of the chosen task's scenarios SHALL end
`, for change <name>`; with one, the reason SHALL be unchanged.

#### Scenario: ADAPT-133 The branch's own change gates the edit, not an older one
- **WHEN** mode is `guided`, `main` holds the open change `add-api`, whose next task names AUTH-005, branch `feature` commits the change `fix-token`, whose next task names AUTH-006, neither has a red record, and `sj hook check-edit src/auth.rs` runs
- **THEN** it exits 2 and stderr is `write a failing test for AUTH-006 first (sj test AUTH-006), for change fix-token`
- **AND** with `src/auth.rs` staged and the commit message `chore: tidy`, `sj hook git commit-msg` blocks with `specjutsu: src/auth.rs: write a failing test for AUTH-006 first (sj test AUTH-006), for change fix-token`
- **AND** once AUTH-006 has a `failed` record, `sj hook check-edit src/auth.rs` exits 0 and prints nothing

#### Scenario: ADAPT-134 An uncommitted change belongs to the branch
- **WHEN** mode is `guided`, `HEAD` is `main`, which holds `add-api` with its next task naming AUTH-005, the untracked change `tidy-token` has the next task `1.1 split the parser (no-scenario: refactor)`, and `sj hook check-edit src/auth.rs` runs
- **THEN** it exits 0 and prints nothing

#### Scenario: ADAPT-135 A Files line decides between two of the branch's changes
- **WHEN** mode is `guided`, branch `feature` commits `add-api`, one group with `Files: src/api/**` naming AUTH-005, and `fix-token`, whose first group has `Files: src/parse/**` naming AUTH-006 and second `Files: src/token/**` naming AUTH-007, no scenario has a red record, and `sj hook check-edit` runs on `src/token/refresh.rs` and then on `src/lib.rs`
- **THEN** the first refusal is `write a failing test for AUTH-006 first (sj test AUTH-006), for change fix-token`, and the second, which no `Files:` line matches, is `write a failing test for AUTH-005 first (sj test AUTH-005), for change add-api`

#### Scenario: ADAPT-136 A branch with no open change of its own is warned, not gated
- **WHEN** mode is `strict`, `main` holds the open change `add-api` with its next task naming AUTH-005 and `Files: src/**`, branch `feature` has one commit that touches no change folder, and `sj hook check-edit src/auth.rs` runs
- **THEN** it exits 0 and stderr is ``specjutsu: no active task gates this edit: no change of this branch has an open task; run `sj next <change>` for another's``
- **AND** with `src/auth.rs` staged, `sj hook git pre-commit` exits 0 and prints nothing
- **AND** the same `check-edit` output appears once the branch also has its own change with every task done

#### Scenario: ADAPT-137 With nothing to tell changes apart the first by name gates
- **WHEN** mode is `guided`, `HEAD` is `main`, which holds the open changes `add-api`, naming AUTH-005, and `fix-token`, naming AUTH-006, and `sj hook check-edit src/auth.rs` runs
- **THEN** it exits 2 and stderr is `write a failing test for AUTH-005 first (sj test AUTH-005), for change add-api`
- **AND** in the same project with no git repository, it prints the same
- **AND** with git again and an untracked change folder `new-idea` that has no `tasks.md`, it exits 0 with the `no active task` warning
