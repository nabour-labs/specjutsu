## ADDED Requirements

### Requirement: sj verify reports what archive would refuse
For each change it checks, `sj verify` SHALL run archive's merge against `specs/` without writing,
and SHALL report a refusal as a problem of kind `archive`. Open tasks SHALL NOT count.

#### Scenario: LOOP-059 Verify fails on a change archive would refuse
- **WHEN** change `drop-login` has a MODIFIED `Login` without AUTH-002, which `specs/auth/spec.md` has, and `sj verify` runs
- **THEN** it prints a line starting `archive drop-login` containing `not present in the modified block: "AUTH-002 Wrong password"`, exits 1, and changes no spec file
