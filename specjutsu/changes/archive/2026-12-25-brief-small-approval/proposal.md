## Why

The batch feature brief has a feature session ask for the user's approval of every feature, while
`sj-explore`, `sj-propose` and `sj-clarify` let a small change skip it (issue #274). The brief only
exempts a one-scenario fix, so a session with a small feature gets two answers.

Size: small

## What Changes

- `sj-orchestrate/feature-brief.md`: a small change (`Size: small`), feature or fix, skips the
  approval but not the plan review. A change that stops being small asks, as before.
- README and manual say the same.

## Capabilities

### New Capabilities

### Modified Capabilities

- `skills`: the feature brief's approval rule.

## Impact

The shipped `sj-orchestrate` brief and its installed copy, README.md, site/manual.html,
CHANGELOG.md. No CLI behaviour changes.
