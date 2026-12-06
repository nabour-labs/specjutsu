## MODIFIED Requirements

### Requirement: Prefixes come from the capability, or from config
A scenario's prefix SHALL be chosen in this order: the prefix `[ids.prefixes]` in `specjutsu.toml` maps its capability to; else, when the capability's scenarios already carry IDs anywhere under the spec root (`changes/archive/` included), the prefix those IDs use, the most used one when there are several and the alphabetically first on a tie; else its capability folder's name, uppercased with non-letters removed. A scenario that already has an ID keeps it. When two capabilities produce the same prefix, `sj ids --write` SHALL write nothing and exit 2, naming both capabilities. This holds when one of them already has every scenario numbered, as long as the other still needs IDs.

#### Scenario: IDS-004 [keep] A configured prefix overrides the folder name
- **WHEN** `[ids.prefixes]` maps `user-auth = "AUTH"`
- **THEN** new IDs in `user-auth` are `AUTH-001`, `AUTH-002`, …

#### Scenario: IDS-005 [keep] Colliding prefixes stop the write
- **WHEN** capabilities `chat` and `c-hat` both produce `CHAT`
- **THEN** `sj ids --write` changes no file and exits 2 naming `chat` and `c-hat`

#### Scenario: IDS-023 A numbered capability's prefix is taken
- **WHEN** every scenario in `specs/staff/spec.md` has an ID (STAFF-001), `specs/st-aff/spec.md` has scenarios without IDs, and both capabilities produce `STAFF`
- **THEN** `sj ids --write` and `sj ids --write st-aff` each change no file and exit 2 naming `staff` and `st-aff`

#### Scenario: IDS-024 A capability keeps the prefix its IDs already use
- **WHEN** there is no `[ids.prefixes]` entry for `skills`, `specs/skills/spec.md` holds SKILL-001 to SKILL-003, and an open change's `specs/skills/spec.md` adds a scenario without an ID
- **THEN** `sj ids` lists it as `SKILL-004`, and `sj ids --write` gives it `SKILL-004`, not `SKILLS-001`

#### Scenario: IDS-025 Mixed prefixes reuse the most used one
- **WHEN** there is no `[ids.prefixes]` entry for `skills`, and `specs/skills/spec.md` holds SK-001, SKILL-001 and SKILL-002 and a scenario without an ID
- **THEN** `sj ids --write` gives it `SKILL-003`

#### Scenario: IDS-026 A reused prefix still collides
- **WHEN** `specs/skills/spec.md` holds SKILL-001 and a scenario without an ID, `specs/skill/spec.md` has scenarios without IDs, and neither is in `[ids.prefixes]`
- **THEN** `sj ids --write` changes no file and exits 2 naming `skill` and `skills`

#### Scenario: IDS-027 A fully numbered capability's reused prefix is taken
- **WHEN** every scenario in `specs/skills/spec.md` has an ID (SKILL-001), `specs/skill/spec.md` has scenarios without IDs, and neither is in `[ids.prefixes]`
- **THEN** `sj ids --write` changes no file and exits 2 naming `skill` and `skills`

#### Scenario: IDS-028 A tie between prefixes picks the alphabetically first
- **WHEN** there is no `[ids.prefixes]` entry for `skills`, and `specs/skills/spec.md` holds SKILL-001 and SK-001 and a scenario without an ID
- **THEN** `sj ids --write` gives it `SK-002`
