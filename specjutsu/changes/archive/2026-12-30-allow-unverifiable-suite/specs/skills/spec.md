## MODIFIED Requirements

### Requirement: Writing good tests covers infrastructure scenarios
The installed `sj-apply/writing-good-tests.md` SHALL have a section on infrastructure scenarios.
It SHALL tell the agent to prove a scenario about deployed resources by asserting the
synthesized template, naming CDK `Template.fromStack` with `hasResourceProperties` and
`terraform show -json` of a plan, and to assert the properties the scenario names rather than
snapshot the whole template. For a behaviour that only a live deployment shows, it SHALL tell
the agent to put the test in a suite with `red_on_base = "skip"` and a `reason`, say that
the gate then reports such a test as `unverifiable` unless it runs with
`--allow-unverifiable` or the suite has `allow_unverifiable = true`, which a change adds only
with a `config` exemption, and that `sj test` must run where the deployment is reachable to
record red and green.

#### Scenario: SKILL-029 Infra scenarios are proven by template assertions
- **WHEN** the installed `sj-apply/writing-good-tests.md` is read
- **THEN** it has a section on infrastructure that names `Template.fromStack`, `hasResourceProperties` and `terraform show -json`, and says to assert the properties the scenario names rather than snapshot the whole template

#### Scenario: SKILL-030 Deploy-only behaviour goes in a skipped suite
- **WHEN** the installed `sj-apply/writing-good-tests.md` is read
- **THEN** its infrastructure section names `red_on_base = "skip"`, `reason`, `unverifiable` and `--allow-unverifiable`, says `sj test` must run where the deployment is reachable, and says a change that adds `allow_unverifiable = true` to the suite needs a `config` exemption
