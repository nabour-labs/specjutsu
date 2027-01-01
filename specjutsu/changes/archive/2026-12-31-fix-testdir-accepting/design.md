## Context

`allow_unverifiable_added` compares head's and the merge base's suites and places head's test
files by both configs. A suite without `tests` is the `None` glob in the comparison, and
`Placer` resolves it from the `playwright.config` in the checkout.

## Goals / Non-Goals

- Goal: the merge base's side is judged by what the merge base says, `testDir` included.
- Non-goal: other uses of the head config on the base tree (mapping tests, GATE-023).

## Decisions

- The placer takes the text of `playwright.config` from its caller: the checkout for head, the
  merge base commit for the base placer. Rejected: failing on any edit of `playwright.config`,
  which would ask for an exemption on edits that move no test, such as a reporter or a timeout.
- The comparison resolves a default glob to its value on each side, and still compares default
  globs only with default globs, so nothing but `testDir` changes the outcome. Rejected:
  comparing `testDir` alone, which misses a file that moves between suites.
- A symbolic link at the merge base is followed within the merge base's tree, as the checkout
  read follows it. Rejected: reading the link as no config, which would fail every pull request
  of a project with a linked config, and miss the change that replaces the link.
- A changed `testDir` is new even when no test file is under it yet, as an added glob is
  (GATE-261). Rejected: judging only the files present, which lets one pull request move
  `testDir` and the next add the test.

## Risks / Trade-offs

- Renaming or narrowing `testDir` under an accepting suite now needs a `config` exemption, as
  changing its `tests` does.
- A link that leaves the repository or goes into a submodule can't be read at the merge base,
  which then uses `e2e`.
  When head's `testDir` differs, the suite counts as new: give it `tests`.
- A Windows checkout with `core.symlinks=false` writes a linked config as a text file. Head then
  reads `e2e` while the merge base follows the link, so a local run can report the line on an
  unchanged config.
