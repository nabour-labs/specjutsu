## ADDED Requirements

### Requirement: The census counts public repositories that use specjutsu
`scripts/census/count.sh` SHALL search GitHub code for files named `specjutsu.toml` and count each public repository once when at least one of its matches is named exactly `specjutsu.toml` and has a line that sets `schema`, with any spacing around `=`. It SHALL NOT count or name a repository the search marks private. It SHALL read every page of results. It SHALL print `total=<n> own=<n> external=<n>`, where own repositories are those whose owner, compared without case, owns the repository named in `GITHUB_REPOSITORY` (`nabour-labs/specjutsu` when unset) or is listed in `CENSUS_OWN_OWNERS` (separated by spaces). It SHALL print repository names only with `--list`.

#### Scenario: DIST-010 Each repository is counted once and split by owner
- **WHEN** the search returns `specjutsu.toml` and `apps/api/specjutsu.toml` in `acme/web`, and `specjutsu.toml` in `nabour-labs/specjutsu` and in `jdoe/tool`, with `GITHUB_REPOSITORY=nabour-labs/specjutsu` and `CENSUS_OWN_OWNERS=JDoe`
- **THEN** `count.sh` exits 0 and prints `total=3 own=2 external=1`

#### Scenario: DIST-024 A private repository is neither counted nor named
- **WHEN** the search returns our own config, public `acme/web` and private `acme/secret`, and `count.sh --list` runs
- **THEN** it prints `total=2 own=1 external=1`, and neither stdout nor stderr contains `acme/secret`

#### Scenario: DIST-011 A file that isn't a specjutsu config is not counted
- **WHEN** besides our own config, the only match in `acme/web` is a `specjutsu.toml` with no `schema` line, the only match in `beta/app` is `specjutsu.toml.example`, and `gamma/cli`'s `specjutsu.toml` says `schema=1`
- **THEN** `count.sh` prints `total=2 own=1 external=1`

#### Scenario: DIST-012 Repository names are printed only with --list
- **WHEN** the search finds configs in `nabour-labs/specjutsu` and `acme/web`, `CENSUS_OWN_OWNERS` and `GITHUB_REPOSITORY` are unset, and `count.sh` runs without and then with `--list`
- **THEN** neither stdout nor stderr of the first run contains `acme/web`, and the second also prints `own nabour-labs/specjutsu` and `external acme/web`

#### Scenario: DIST-013 Results past the first page are counted
- **WHEN** the search reports 150 results in 150 public repositories, 100 on page 1 and 50 on page 2, and `nabour-labs/specjutsu`, the `GITHUB_REPOSITORY`, is on page 2
- **THEN** `count.sh` prints `total=150 own=1 external=149`

### Requirement: The census refuses an unreliable result
`count.sh` SHALL exit 1 and print no `total=` line when a request to GitHub fails, when the search reports `incomplete_results`, when it reports more than 1000 results, or when the results don't include the config of the repository named in `GITHUB_REPOSITORY`. A result whose file is gone (HTTP 404) SHALL be skipped. In GitHub Actions with no token it SHALL exit 1 and name the secret to set.

#### Scenario: DIST-014 An incomplete search is refused
- **WHEN** the search answers with `"incomplete_results": true`
- **THEN** `count.sh` exits 1, stderr contains `search returned incomplete results`, and stdout has no `total=`

#### Scenario: DIST-015 A failed request is refused
- **WHEN** the search request, or a later read of `acme/web`'s file, fails with HTTP 403
- **THEN** `count.sh` exits 1, stderr contains `HTTP 403`, stdout has no `total=`, and neither contains `acme/web`

#### Scenario: DIST-016 More results than search can return are refused
- **WHEN** the search reports `total_count` 1001
- **THEN** `count.sh` exits 1, stderr contains `more than 1000 results`, and stdout has no `total=`

#### Scenario: DIST-017 A search that misses our own config is refused
- **WHEN** `GITHUB_REPOSITORY=nabour-labs/specjutsu` and the results hold only `acme/web`
- **THEN** `count.sh` exits 1, stderr contains `search did not find nabour-labs/specjutsu`, and stdout has no `total=`

#### Scenario: DIST-018 A stale search result is skipped
- **WHEN** reading `gone/repo`'s matched file answers HTTP 404, and the other results are our own config and `acme/web`'s
- **THEN** `count.sh` exits 0 and prints `total=2 own=1 external=1`, and neither stdout nor stderr contains `gone/repo`

#### Scenario: DIST-019 A missing token is named
- **WHEN** `count.sh` runs with `GITHUB_ACTIONS=true` and an empty `GH_TOKEN`
- **THEN** it exits 1 before calling `gh`, and stderr contains `set the CENSUS_TOKEN secret`

### Requirement: The census history is kept on its own branch
`scripts/census/publish.sh <total> <own> <external>` SHALL record the counts in `census.csv`, under the header `date,total,own,external`, on the `sj-census` branch, creating it as an orphan branch if needed. It SHALL keep one row per UTC date, and SHALL NOT commit when the file is unchanged.

#### Scenario: DIST-020 The first run creates the branch
- **WHEN** `publish.sh 3 2 1` runs on 2026-12-23 and the remote has no `sj-census` branch
- **THEN** `sj-census` holds one commit whose only file is `census.csv`, with the header and `2026-12-23,3,2,1`, and `main` is unchanged

#### Scenario: DIST-021 A later day adds a row
- **WHEN** `publish.sh 4 2 2` runs on 2026-12-24 after the 2026-12-23 row was published
- **THEN** `census.csv` has the header, the 2026-12-23 row and `2026-12-24,4,2,2`, in that order

#### Scenario: DIST-022 A second run on the same day replaces the row
- **WHEN** on 2026-12-23, after `publish.sh 3 2 1`, `publish.sh 3 2 1` runs again and then `publish.sh 4 2 2`
- **THEN** the repeat adds no commit, and the last run leaves `2026-12-23,4,2,2` as the only row for that date

### Requirement: The census runs daily
`.github/workflows/census.yml` SHALL run daily and on manual dispatch. It SHALL give `count.sh` the `CENSUS_TOKEN` and `CENSUS_OWN_OWNERS` secrets, without `--list`, and SHALL publish only the counts of a successful run. Overlapping runs SHALL queue rather than push at once.

#### Scenario: DIST-023 The workflow counts daily without listing names
- **WHEN** `census.yml` is read
- **THEN** it has the cron `17 6 * * *` and `workflow_dispatch`, grants `contents: write`, passes both secrets to `count.sh` with no `--list`, runs `publish.sh` only after `count.sh` succeeds, and has a `concurrency` group that doesn't cancel a run in progress
