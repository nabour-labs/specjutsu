## Why

The requirement "Claude Code skills carry their stage's model" lists which skills each stage's
model goes on, but leaves out `sj-retro`. The skill does carry the `review` stage's model: the
requirement "sj-retro carries a stage's model" (ADAPT-126) says so, the code does it and
`README.md` documents it. The list reads as complete, so a reader concludes that `sj-retro`
carries no model.

Size: small

## What Changes

- The list names `sj-retro` under the review stage and points at ADAPT-126. Only the
  requirement's wording changes: no scenario, test or code does.

## Capabilities

### Modified Capabilities

- `adapters`: the requirement "Claude Code skills carry their stage's model" names `sj-retro`.

## Impact

`specjutsu/specs/adapters/spec.md` only.
