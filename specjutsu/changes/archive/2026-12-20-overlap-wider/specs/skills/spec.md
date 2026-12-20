## MODIFIED Requirements

### Requirement: sj-orchestrate runs features in parallel without overlapping files
The installed `sj-orchestrate` skill SHALL start a feature only when every feature it depends
on is merged, SHALL run at most the parallel limit the user gave at once (3 when none was
given), and SHALL NOT run two features at the same time whose expected files overlap, other than
on `[overlap] shared` files. Before it starts a feature it SHALL run `sj status --worktrees` with
`--planned <glob>` for each expected file, and hold the feature while an `overlap planned` line
names a running feature. It SHALL compare the expected files itself with a running feature that has
no change yet or that a `no Files:` or `not compared` line leaves unknown. Once a feature has a
`tasks.md`, the skill SHALL run `sj status --worktrees` before that feature starts `sj-apply`, and
hold it while an `overlap` line names it with a feature already in flight. A `shared` line SHALL
hold nothing.

#### Scenario: SKILL-073 Dependencies, the limit and overlaps decide what runs
- **WHEN** the installed `sj-orchestrate/SKILL.md` is read
- **THEN** it says a feature starts only once its dependencies are merged, that at most the user's parallel limit run at once with 3 when none was given, and that before `sj-apply` it runs `sj status --worktrees` and holds a feature an `overlap` line names

#### Scenario: SKILL-129 The start check uses --planned
- **WHEN** the installed `sj-orchestrate/SKILL.md` is read
- **THEN** its "Starting a feature" section says to run `sj status --worktrees --planned <glob>` before a start and hold while an `overlap planned` line names a running feature, to compare expected files itself when a running feature has no change yet or sj couldn't compare it, and that a `shared` line holds nothing
