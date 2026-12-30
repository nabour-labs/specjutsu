## ADDED Requirements

### Requirement: sj verify honours allow_unverifiable as the gate does
`sj verify` SHALL compare each suite's `allow_unverifiable` with the merge base as the gate does:
a setting the gate wouldn't honour from the merge base is a problem
`allow-unverifiable-added <package>:<runner>` unless the change declares a `config` exemption, and
a warning with one.

#### Scenario: LOOP-265 A setting added without an exemption is a verify problem
- **WHEN** the change adds `allow_unverifiable = true` to the skipped Playwright suite of `apps/app` with no exemption, and `sj verify` runs
- **THEN** it prints the problem line `allow-unverifiable-added apps/app:playwright` and exits 1

#### Scenario: LOOP-266 With a config exemption it only warns
- **WHEN** the change of LOOP-265 also has a commit trailer `Specjutsu-Exempt: config — browser tests need staging`
- **THEN** `sj verify` lists `allow-unverifiable-added apps/app:playwright` as a warning, not a problem
