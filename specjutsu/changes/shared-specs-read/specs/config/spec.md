## ADDED Requirements

### Requirement: A project can declare shared specs
`specjutsu.toml` SHALL accept a `[shared]` table with `path`, the folder of a git submodule, and
`capabilities`, the shared capabilities this repo implements. The shared spec root SHALL be the
first of `<path>/specjutsu`, `<path>/openspec` and `<path>` that has a `specs/` or `changes/`
folder. A table that lacks either key, a `path` that is not a git submodule, or a listed capability that
the shared specs have neither in `specs/` nor in an open change, SHALL be an error.

#### Scenario: CONF-101 A shared table without capabilities is refused
- **WHEN** `[shared]` has `path = "contract"` and no `capabilities`, or `capabilities` and no `path`, and `sj trace` runs
- **THEN** it exits 2 and names the missing key

#### Scenario: CONF-102 A capability the shared specs lack is refused
- **WHEN** `capabilities = ["atuh"]` and `contract/specjutsu` has `specs/auth/spec.md` only, and `sj trace` runs
- **THEN** it exits 2 and names `atuh` and `contract`

#### Scenario: CONF-103 An OpenSpec store layout is read
- **WHEN** `contract` has its specs in `openspec/specs/auth/spec.md` with `AUTH-001`, `auth` is listed, and `sj trace` runs
- **THEN** `AUTH-001` is in the report

#### Scenario: CONF-104 A plain folder is not a shared submodule
- **WHEN** `contract` is a committed folder rather than a submodule, `[shared]` names it, and `sj trace` runs
- **THEN** it exits 2 and says `contract` is not a git submodule

#### Scenario: CONF-105 Specs at the submodule's root and in open changes are read
- **WHEN** `contract` has `changes/add-pay/specs/pay/spec.md` with `PAY-001` directly under it and no `specs/pay`, `pay` is listed, and `sj trace` runs
- **THEN** it accepts `pay` and `PAY-001` is in the report
