## Why

We can't tell how many projects use specjutsu. Release downloads and clones count installs,
upgrades and CI runs, not projects. Every project that uses specjutsu commits a
`specjutsu.toml`, so GitHub code search can count the public ones, and a daily record of that
count shows whether adoption grows.

## What Changes

- `scripts/census/count.sh` counts the public GitHub repositories with a specjutsu config,
  split into our own and everyone else's. It prints repository names only with `--list`.
- `scripts/census/publish.sh` records one row per day in `census.csv` on the `sj-census` branch.
- `.github/workflows/census.yml` runs both daily and on demand.
- CONTRIBUTING.md says how to read the count and set it up.

`sj` itself doesn't change, and nothing is collected from users' machines.

## Capabilities

### New Capabilities

### Modified Capabilities

- `distribution`: adds the adoption count.

## Impact

- New: `scripts/census/`, `.github/workflows/census.yml`, a test module in `crates/sj-cli/tests/it/`.
- Uses GitHub's code search and contents APIs through `gh`, and `jq`.
- Needs a repository secret, `CENSUS_TOKEN`, that only a maintainer can create.
  `CENSUS_OWN_OWNERS` is optional.
- The `sj-census` branch is public, so the counts are public.
