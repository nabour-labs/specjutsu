## ADDED Requirements

### Requirement: sj doctor says how to remove an adapter
When at least one agent adapter is installed, `sj doctor` SHALL print `hint    remove an adapter
with sj init --remove-agents <agent>` once, after its agent lines. With no adapter installed it
SHALL print no such line. The hint SHALL NOT be a problem and SHALL NOT change the exit code.

#### Scenario: ADAPT-050 Doctor names the command that removes an adapter
- **WHEN** `claude` and `antigravity` are installed and `sj doctor` runs with no other problem
- **THEN** it prints `claude: hook`, then `antigravity: hook`, then `hint    remove an adapter with sj init --remove-agents <agent>`, and exits 0

#### Scenario: ADAPT-051 [keep] No hint without an adapter
- **WHEN** no agent adapter is installed and `sj doctor` runs
- **THEN** it prints no line starting with `hint`
