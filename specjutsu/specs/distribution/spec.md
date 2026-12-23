# distribution Specification

## Purpose
How a released `sj` reaches a machine: the macOS, Linux and Windows install scripts and the Homebrew formula, all installing the same checksummed release archives. Also how many public repositories use it: the daily adoption count.

## Requirements

### Requirement: install.sh installs a verified sj on macOS and Linux
`scripts/install.sh` SHALL detect the platform from `uname -s` and `uname -m` and download `sj-<target>.tar.gz` and `SHA256SUMS` from `$SJ_DOWNLOAD_BASE/latest/download/`, or from `$SJ_DOWNLOAD_BASE/download/v$SJ_VERSION/` when `SJ_VERSION` is set (default base `https://github.com/nabour-labs/specjutsu/releases`). It SHALL map Darwin arm64 to `aarch64-apple-darwin`, Darwin x86_64 to `x86_64-apple-darwin`, Linux x86_64 to `x86_64-unknown-linux-musl` and Linux aarch64 or arm64 to `aarch64-unknown-linux-gnu`. It SHALL install `sj` into `$SJ_INSTALL_DIR` (default `$HOME/.local/bin`) only after the archive's SHA-256 matches its line in `SHA256SUMS`, and SHALL never edit shell profile files.

#### Scenario: DIST-001 The latest release is installed for the detected platform
- **WHEN** `install.sh` runs with `uname` reporting `Darwin arm64`, `SJ_INSTALL_DIR=<tmp>/bin` and a release that serves `sj-aarch64-apple-darwin.tar.gz` with a matching `SHA256SUMS` line under `latest/download/`
- **THEN** it exits 0, `<tmp>/bin/sj` exists and is executable, and the output contains `installed sj to <tmp>/bin/sj`

#### Scenario: DIST-002 SJ_VERSION pins the release
- **WHEN** `install.sh` runs with `SJ_VERSION=0.4.0` and `uname` reporting `Linux x86_64`, and only `download/v0.4.0/` serves `sj-x86_64-unknown-linux-musl.tar.gz` and `SHA256SUMS`
- **THEN** it exits 0 and installs the `sj` from that archive

#### Scenario: DIST-003 A tampered download is refused
- **WHEN** `install.sh` runs and the archive's SHA-256 doesn't match its line in `SHA256SUMS`
- **THEN** it exits 1, stderr contains `checksum mismatch for sj-aarch64-apple-darwin.tar.gz`, and no `sj` is written to the install folder

#### Scenario: DIST-004 An unsupported platform is named
- **WHEN** `install.sh` runs with `uname` reporting `FreeBSD amd64`
- **THEN** it exits 2, stderr contains `no sj release for FreeBSD/amd64`, and it downloads nothing

#### Scenario: DIST-005 A folder missing from PATH gets a hint
- **WHEN** `install.sh` installs into a folder that is not on `PATH`
- **THEN** the output contains `export PATH="<folder>:$PATH"`, and no file outside the install folder changes

### Requirement: install.ps1 installs a verified sj on Windows
`scripts/install.ps1` SHALL download `sj-<target>.zip` and `SHA256SUMS` the same way as `install.sh` (`SJ_DOWNLOAD_BASE`, `SJ_VERSION`), where the target is `aarch64-pc-windows-msvc` on Arm64 and `x86_64-pc-windows-msvc` otherwise, or `SJ_TARGET` when set. It SHALL install `sj.exe` into `$env:SJ_INSTALL_DIR` (default `%LOCALAPPDATA%\Programs\sj`) only after the archive's SHA-256 matches. It SHALL add the install folder to the user `PATH` when the folder isn't already on it, unless `SJ_NO_MODIFY_PATH=1`, in which case it prints the folder to add.

#### Scenario: DIST-006 The Windows archive is installed after verification
- **WHEN** `install.ps1` runs with `SJ_TARGET=x86_64-pc-windows-msvc`, `SJ_NO_MODIFY_PATH=1`, `SJ_INSTALL_DIR=<tmp>\bin` and a release serving `sj-x86_64-pc-windows-msvc.zip` with a matching `SHA256SUMS` line
- **THEN** it exits 0, `<tmp>\bin\sj.exe` exists, and the output contains `installed sj to` and `add <tmp>\bin to your PATH`

#### Scenario: DIST-007 A tampered Windows download is refused
- **WHEN** `install.ps1` runs and the zip's SHA-256 doesn't match its line in `SHA256SUMS`
- **THEN** it exits 1, the output contains `checksum mismatch for sj-x86_64-pc-windows-msvc.zip`, and no `sj.exe` is written

### Requirement: Releases publish a Homebrew formula
`scripts/release/homebrew.sh <version> <SHA256SUMS>` SHALL print a Homebrew formula named `Specjutsu` that installs `sj` from the release's `aarch64-apple-darwin`, `x86_64-apple-darwin`, `aarch64-unknown-linux-gnu` and `x86_64-unknown-linux-musl` archives, each with the URL `https://github.com/nabour-labs/specjutsu/releases/download/v<version>/sj-<target>.tar.gz` and the SHA-256 from `SHA256SUMS`. When any of the four archives has no line in `SHA256SUMS` it SHALL exit 1 and print no formula.

#### Scenario: DIST-008 The formula pins every archive with its checksum
- **WHEN** `homebrew.sh 0.5.0 SHA256SUMS` runs with a `SHA256SUMS` that lists all six release archives
- **THEN** it exits 0, the output contains `version "0.5.0"`, the four macOS and Linux URLs for `v0.5.0`, each followed by its own `sha256` from the file, and `bin.install "sj"`

#### Scenario: DIST-009 A missing archive stops the formula
- **WHEN** `homebrew.sh 0.5.0 SHA256SUMS` runs with a `SHA256SUMS` that has no `sj-x86_64-apple-darwin.tar.gz` line
- **THEN** it exits 1, stderr contains `SHA256SUMS has no sj-x86_64-apple-darwin.tar.gz`, and stdout is empty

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
