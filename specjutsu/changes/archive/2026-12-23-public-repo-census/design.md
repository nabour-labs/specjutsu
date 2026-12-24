## Context

`sj` sends nothing anywhere. Every project that uses it has a `specjutsu.toml` with a
`schema` key, which `sj` requires. Code search also returns the private repositories its token
can read: on 2026-12-23, of the matches for `filename:specjutsu.toml`, the only public one was
this repository.
`main` accepts changes only through pull requests, so a workflow can't commit history to it.

## Goals / Non-Goals

**Goals:**

- A daily number of public repositories that use specjutsu, with its history.
- Our own repositories counted apart from other people's.

**Non-Goals:**

- Counting private repositories, GitHub Enterprise or other hosts.
- Telemetry in `sj`.
- A chart, page or badge.

## Decisions

- **Code search for the config file.** Rejected: searching for the AGENTS.md block or the
  action's `uses:` line, which a project can use specjutsu without (and both returned nothing
  on 2026-12-23); release downloads and clones, which don't count projects.
- **Drop private results by the response's `repository.private`.** Rejected: `is:public` in the
  query, which returned nothing on 2026-12-23; relying on the token's permissions, which a
  wider token would break.
- **Under the `distribution` capability**, with the other maintainer scripts. Archiving widens
  its Purpose to cover the count. Rejected: a new capability for one script.
- **Bash scripts beside the workflow**, like `scripts/action/`. Rejected: an `sj` subcommand,
  which would ship a maintainer's tool to every user.
- **History on an orphan `sj-census` branch**, like `sj-badge`. Rejected: committing to `main`,
  which the ruleset refuses; run artifacts, which expire.
- **Counts only in anything public.** The repository is public, so its branches and logs are
  too. Rejected: storing the repository list, which would publish a directory of other people's
  projects. Maintainers run `count.sh --list` on their own machine.
- **A separate `CENSUS_TOKEN`.** Rejected: the workflow's `GITHUB_TOKEN`, which is scoped to
  this repository. `GITHUB_TOKEN` still pushes the branch.
- **Refuse rather than record a doubtful number**, with our own config as the check that the
  search index works. Rejected: recording what came back, which shows false drops.
- **Our other accounts come from a secret.** Rejected: naming them in the workflow, which
  would publish the link between those accounts and this project.

## Risks / Trade-offs

- [The count misses private repositories and anything search hasn't indexed] -> it is a lower
  bound, and CONTRIBUTING.md says so.
- [Whether a public-read fine-grained token can search all public repositories is unverified;
  the search was sampled only with a maintainer's `gh` login] -> after the merge, run the
  workflow once by hand and compare its counts with a local run.
- [GitHub turns off schedules in a public repository after 60 days without activity] ->
  run it by hand, or turn the schedule back on.
- [Code search's REST API may change] -> a failed request fails the run, and records nothing.

## Principles

- "Must work on Windows, macOS and Linux": the census scripts are bash and their tests are
  Unix-only, as for `scripts/action/`. They run only in an Ubuntu job or on a maintainer's
  machine, and aren't part of `sj`.
