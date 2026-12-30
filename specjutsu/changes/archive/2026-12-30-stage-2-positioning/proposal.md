## Why

People search for Spec Kit and OpenSpec, not for specjutsu. A reader who already has one of
them finds the README and the site telling them to switch: "`sj migrate` replaces OpenSpec,
Spec Kit and Superpowers", "built to replace the stack with one binary". Switching tools is a
big ask from a project with one star. Adding a check to the tool they already use is a small
one, and it is true today: `sj adopt`, `sj ids --write` and `sj gate` run beside OpenSpec with
its own `validate` and `archive` still passing, and `sj import speckit` reads a Spec Kit
project without touching `specs/` or `.specify/`. Nothing on the site shows either path from
start to a passing gate.

The benchmark has the same problem from the other side. Its numbers are on the home page and
on the benchmark site, but there is no page that tells what was measured, where the difference
comes from and what the limits are, so there is nothing to link from a post.

## What Changes

- New page `site/guides/spec-kit.html`: "Add a test gate to your Spec Kit project in 5
  minutes". It starts from a git repository with one Spec Kit feature and a test runner, takes
  it to `gate: pass`, shows the gate refusing the same code without its tests, and says what
  the import leaves rough.
- New page `site/guides/openspec.html`: "Add a test gate to your OpenSpec project in 5
  minutes". It takes a project with one spec and one open change to `gate: pass` while
  `openspec validate --all --strict` and `openspec archive` keep working, and shows the one
  extra step every later OpenSpec change needs: `sj ids --write`.
- New page `site/blog/token-benchmark.html`: "Same three tasks, same tests, less than half the
  context". One number (54% fewer context tokens in total than the nearer rival stack), the
  per-task figures including the two where the saving is under half, how it was measured,
  where the bytes go and the limits.
- New stylesheet `site/assets/article.css` for the three pages' article layout.
- `site/sitemap.xml` lists the three pages.
- The README, `site/index.html`, `site/manual.html` and `docs/competitive-analysis.md` say you
  can keep your spec tool and add the gate, with different words per tool, because the runs
  support different things:
  - **OpenSpec:** "keep using OpenSpec; specjutsu adds scenario IDs and the gate". Its folder
    is read in place and its own `validate` and `archive` keep passing.
  - **Spec Kit:** "your Spec Kit files stay untouched; import them once, and the gate reads
    the copy". Later changes are written in specjutsu's layout.
  - **Superpowers:** no claim. It was not tested.
  `sj migrate` stays, described as the step for a project that wants one tool. design.md
  lists every line that changes.
- The benchmark section of `site/index.html` says its "less than half" is the total over the
  three tasks, and it and the README's benchmark mentions link the post.

## Clarifications

- Where do the pages live? → `site/guides/` for the two guides and `site/blog/` for the post
  (the user's choice, Dec 30, 2026).
- Which number leads the post? → "Less than half", 54%: the smaller of the two savings, so it
  holds against both rival stacks (the user's choice). The plan review found that the title
  first proposed, "Same feature, same tests…", was wrong for the feature task alone (39% less
  than OpenSpec + Superpowers), so the title says "three tasks".
- Which versions are the guides tested on? → the released `sj` v0.11.0, which they ask for, and
  v0.10.0 for comparison, with Spec Kit 1.5.1 and OpenSpec 2.5.0 (the user's choice to re-test on
  the latest of both).

## Capabilities

### New Capabilities

None.

### Modified Capabilities

None.

## Impact

- `site/guides/spec-kit.html`, `site/guides/openspec.html`, `site/blog/token-benchmark.html`
  and `site/assets/article.css` are new.
- `site/sitemap.xml`, `site/index.html`, `site/manual.html`, `README.md` and
  `docs/competitive-analysis.md` change wording and links.
- `runs/` in this change folder holds the two replay scripts and their v0.11.0 and v0.10.0 transcripts.
- No code, test, config or workflow changes.

Exempt: docs — three new site pages, a stylesheet, sitemap entries, and wording and links in the README, the site and one docs file; no behaviour changes.
