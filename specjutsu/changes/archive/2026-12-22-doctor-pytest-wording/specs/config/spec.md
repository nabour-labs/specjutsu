## MODIFIED Requirements

### Requirement: sj doctor checks the setup
`sj doctor` SHALL report, one line each: config errors, packages without a runner, runners whose executable is not installed, `junit` suites whose `command` or `report` is still adopt's placeholder, and spec-root folders that are missing. It SHALL exit 0 when it finds nothing and 1 otherwise.

#### Scenario: CONF-011 [keep] Doctor reports a missing runner executable
- **WHEN** package `python/worker` uses runner `pytest` and `pytest` is neither on `PATH` nor, with `uv` on `PATH`, in the virtual environment of the package's folder or of a folder above it (`.venv`, or instead of it the one `UV_PROJECT_ENVIRONMENT` names when that is set)
- **THEN** `sj doctor` prints `missing runner pytest (python/worker)` and exits 1

#### Scenario: CONF-069 Doctor flags a placeholder junit suite
- **WHEN** package `go/sdk` has a junit suite whose `command` is `TODO: a command that writes a JUnit report`
- **THEN** `sj doctor` prints `placeholder junit suite: go/sdk (set command and report)` and exits 1
