## MODIFIED Requirements

### Requirement: sj verify warns about a finished change that is not archived
For each open change it checks whose `tasks.md` has at least one task and every task checked,
`sj verify` SHALL print `warn    unarchived <change> (<n>/<n> tasks done)`, followed by the line
`        fix: once the final review approves, run sj spec archive <change>`, before the `verify:`
line. When `specjutsu.toml` sets `spec_root = "openspec"` and `openspec/config.yaml` exists, the fix line and the JSON `hint` SHALL
instead read `once the final review approves, run openspec archive <change> (or sj spec archive <change>)`. It SHALL do so in every mode, whatever `[gate] unarchived` says, and also for a change that was already
finished on the merge base. The warning SHALL NOT be a problem or change the exit code.
`sj verify --json` SHALL list these changes under `unarchived`, each with `kind`, `change`,
`message` and `hint`, and SHALL omit the key when there are none.

#### Scenario: LOOP-226 A finished change is a warning, not a problem
- **WHEN** change `add-login` has 2 of 2 tasks checked, every other check passes, and
  `sj verify add-login` runs once in each of the modes `advisory`, `guided` and `strict`
- **THEN** each run prints `warn    unarchived add-login (2/2 tasks done)`, then
  `        fix: once the final review approves, run sj spec archive add-login`, then `verify: ok`, and
  exits 0

#### Scenario: LOOP-227 Only finished changes among those checked are warned about
- **WHEN** open change `add-login` has 1 of 2 tasks checked, open change `add-search` has 2 of 2
  checked, and `sj verify` and `sj verify add-login` run
- **THEN** `sj verify` prints one line containing `unarchived`, the one for `add-search`, and
  `sj verify add-login` prints none

#### Scenario: LOOP-228 A leftover on the default branch is still warned about
- **WHEN** `main` holds open change `old-search` with 2 of 2 tasks checked, branch `feature` edits
  only `README.md`, and `sj verify` runs there
- **THEN** it prints `warn    unarchived old-search (2/2 tasks done)`

#### Scenario: LOOP-229 The JSON report lists unarchived changes
- **WHEN** `sj verify --json` runs with `add-login` at 2 of 2 tasks and nothing else wrong, and
  again after `sj spec archive add-login`
- **THEN** the first report has `"ok": true` and one `unarchived` entry with kind `unarchived`, change
  `add-login`, message `unarchived add-login (2/2 tasks done)` and hint
  `once the final review approves, run sj spec archive add-login`
- **AND** the second report has no `unarchived` key

#### Scenario: LOOP-230 A gate that fails only on unarchived still records its proof
- **WHEN** AUTH-006's only red run came after `src/auth.rs` changed, its change `add-login` has all
  tasks checked, and `sj gate --base main` exits 1 with
  `fail    unarchived add-login (1/1 tasks done)` as its only failure
- **THEN** `sj verify add-login` then prints no `unproven` line, ends with `verify: ok` and exits 0

#### Scenario: LOOP-267 Verify names openspec archive when the config names an OpenSpec folder
- **WHEN** `specjutsu.toml` holds `spec_root = "openspec"`, `openspec/config.yaml` exists, change `add-login` under
  `openspec/changes/` has 1 of 1 tasks checked, every other check passes, and `sj verify` and
  `sj verify --json` run
- **THEN** `sj verify` prints `warn    unarchived add-login (1/1 tasks done)` followed by
  `        fix: once the final review approves, run openspec archive add-login (or sj spec archive add-login)`
- **AND** the JSON entry under `unarchived` has the `hint`
  `once the final review approves, run openspec archive add-login (or sj spec archive add-login)`
- **AND** with `openspec/config.yaml` deleted, the fix line is
  `        fix: once the final review approves, run sj spec archive add-login`
