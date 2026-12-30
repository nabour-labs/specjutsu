## Context

Three places are a visitor's first sight of specjutsu: the top of `README.md` on GitHub, the
hero of `site/index.html` (and its `<head>`, which search results and link previews show), and
the crate description on crates.io. Today each says something different, and the motto comes
before the claim.

Under the README header sits `.github/assets/terminal.svg`: a hand-written SVG, 900 by 598,
with 21 text lines that fade in one after another over a 20 second loop. A
`prefers-reduced-motion` rule shows every line at once. `README.md` shows it 820 wide. Its
session was typed by hand in a sample crate. `sj demo` (#310) now prints the same loop and
more: 45 lines on a cargo run, ending with a gate that fails on a deleted test.

## Goals / Non-Goals

**Goals:**

- One claim, "The quality gate for AI-generated code", leads in the README header, the site's
  title, `h1` and descriptions, and the crate description, with "no LLM in the loop" beside it.
- The top demo is an excerpt of one real `sj demo` run, readable at the top of a page.

**Non-Goals:**

- The `sj --help` first line (`crates/sj-cli/src/main.rs`), the Homebrew formula's `desc`
  (`scripts/release/homebrew.sh`) and the GitHub repository description. They carry the old
  pitch too, but they are source, release tooling and an outward action; the orchestrator has
  been told.
- `docs/specjutsu — Project Kickoff & Design.md`: a historical record.
- The README below "At a glance", with one exception: the Action comment under "How it works"
  is introduced as the comment "for the change in the demo at the top of this page", so its
  table names `sj demo`'s test, `auth_002_accepts_current_token`, where it named the old
  session's `auth_002_accepts_fresh_token`. That one word changes in task 2.1 (P3). Otherwise
  the README below "At a glance", `site/manual.html` and the rest of `site/index.html`. Other
  open changes edit them.
- Tagging a release.

## Decisions

1. **The claim is the heading; the motto is a sign-off.** The README header's heading and the
   site's `h1` become the claim. "Master the art of the spec." stays where it already closes
   the README (its last line) and takes the small tagline under the site's install box.
   Rejected: keeping the motto as the heading with the claim under it (today's state: the
   first words a visitor reads don't say what the tool is); keeping the motto as a small line
   in the header and above the `h1` as well (two slogans at each landing spot). The user chose
   these lines:

   - README header, replacing the motto heading and the bold paragraph under it:
     `### The quality gate for AI-generated code.`, then "Every spec scenario gets a test,
     every test must fail before the code exists, and the pull request is refused until both
     hold." and, on its own line in bold, "One binary, one Action, no LLM in the loop."
   - `<title>` and `og:title`: "specjutsu — The quality gate for AI-generated code".
   - `h1`: "The quality gate for" and, on the second line in the gradient,
     "AI-generated code."
   - First hero paragraph: "Every spec scenario gets a test, every test must fail before the
     code exists, and one GitHub Action refuses the pull request until both hold. **One
     binary, no LLM in the loop.**"
   - Second hero paragraph: "Spec-driven development your AI agent can't shortcut, at less
     than half the token cost of OpenSpec or Spec Kit with Superpowers in a public
     benchmark.", with "less than half the token cost" keeping its link to `#benchmark`.
   - Meta description: "specjutsu is the quality gate for AI-generated code: every spec
     scenario needs a test that failed first, or the pull request is refused. No LLM in the
     loop."
   - `og:description`: "The quality gate for AI-generated code. Every spec scenario needs a
     test that failed first, or the pull request is refused. No LLM in the loop."
   - Site tagline: "*Master the art of the spec.* Bring your OpenSpec folders; specjutsu takes
     it from there."
   - Crate description: "The quality gate for AI-generated code: every spec scenario needs a
     test that failed first. No LLM in the loop."

2. **`og:title` and `og:description` change with the title and meta description.** They are the
   text of every link preview, and leaving them would keep a second pitch alive. Rejected:
   changing only `<title>` and the meta description, as the task's file list literally says.

3. **An excerpt, with `...` for left-out lines.** A full run is 45 lines; the image holds
   about 22. Every line shown is copied from one captured run of the built binary, in the
   run's order, and a dim `...` line stands wherever lines are left out. The README Quickstart
   already shows its `sj demo` excerpt this way. One cut is unmarked: the image stops at
   `demo: ok`, and the two lines the run prints after it (`project` with a temporary path, and
   the `hint` line) are left out with no `...`, as the Quickstart excerpt also ends. A `...`
   as the last line would end the image on a gap instead of the result. Rejected: showing all 45 lines (twice the
   height of the header above it); cutting lines without a mark (a reader comparing with their
   own run would see lines the image skipped).

4. **What the excerpt keeps: 22 lines in four unbroken runs.** The typed command `$ sj demo`;
   the failing `sj test` with its first `fail` line; `# write the code`, the passing `sj test`
   and `sj task done` with its `task: done` line; `# commit the change` and the passing
   `sj gate --base main`; the `# merge it into main, then delete the AUTH-001 test on a
   branch` line; the failing gate with its `fail    removed-test` line and its `fix:` line;
   and `demo: ok`. Four `...` lines stand for the rest. It leaves out lines that differ
   between runs (the panic lines carry a thread number, the archive line a date, the
   `project` line a temporary path) and the setup and bookkeeping steps (`sj spec approve`,
   `sj status`, `sj verify`, `sj spec archive`). Rejected: keeping `sj status` and `sj verify`
   as the old image did; each sits between lines that must be cut, so each costs a `...` line
   as well as its own, and the refusal, which is the point, would fall below 22 lines.

5. **Hand-written SVG, same structure as today.** Same size class, colours, window frame,
   one CSS class per step and the same reduced-motion rule. Two pieces of text inside it
   describe the old session and change: the window title `~/auth — specjutsu` becomes
   `sj demo — specjutsu`, and the root `aria-label` becomes "sj demo: a failing sj test, a
   passing sj test, sj task done, a passing sj gate, then sj gate failing on a deleted test". Colours are presentation: the
   binary prints plain text when piped, and the image colours it as the old one did (red for
   `fail`, green for `pass` and `ok`, magenta for scenario IDs). Rejected: a recorded GIF or
   asciinema cast (large, not text, no reduced-motion still); committing a generator script (a
   new tool to maintain for one image, outside this change's files).

6. **Checked by comparison, not by eye.** The apply step extracts the text of every `<text>`
   line from the SVG, other than the window title, and checks that each one, other than
   `$ sj demo` and `...`, is a whole line of the captured run and that they appear in the
   run's order. It also checks that a `...` stands between two shown lines exactly when the
   run has lines between them, and that the last shown line is `demo: ok`.

7. **The `h1` is checked at two widths.** The new heading's lines are longer than the motto's
   (20 and 18 characters against 14), and `site/assets/site.css` gives the `h1` a 40px
   minimum. Task 1.1 renders the hero at desktop width and at 375px. If the two-line form
   wraps to more than two lines on the phone, the `<br>` comes out and the heading flows as one
   sentence, with "AI-generated code." still in the gradient. `site.css` is not edited.
   Done in task 1.1: the two-line form took four lines at 375px, so the `<br>` came out.
   Flowing freely, the heading then broke after "AI-" at 1280px, so "AI-generated" sits in
   a `white-space:nowrap` span: two lines at 1280px and 800px, three at 375px.
   Rejected: a smaller phone size in `site.css` (outside this change's files, and it would
   shrink every page's `h1`).

8. **The alt text and caption say what the image now is.** The old caption's "One change, end
   to end" and "Every line is real `sj` output" no longer hold for an excerpt with `...`
   lines. The new ones say it is an excerpt, say the text is real output, and make no claim
   about colour:

   - Alt text: "Terminal session: sj demo runs the loop on a sample project. sj test fails,
     then passes, sj task done closes the task, and sj gate prints gate: pass with 2 scenarios
     proven. After the AUTH-001 test is deleted, sj gate prints gate: fail with a removed-test
     problem. The last line is demo: ok."
   - Caption: "An excerpt of what `sj demo` prints: the loop on a sample project, then the
     gate refusing a deleted test. The text is real output, and `...` marks lines left out.
     Run it yourself from the Quickstart.", with "Quickstart" linking to `#quickstart`.

## Principles

No deviation. P3 applies to both tasks: `sj demo` is run on the built binary and the image is
compared with its output; each link in the edited README lines and the site hero is checked;
and `README.md` and `site/` are searched for the old pitch's phrases ("Master the art of the
spec", "prove their work", "can't shortcut", "One tool from spec to proof", the SVG's old
`aria-label`, and the old image's alt text and caption). Hits
outside this change's lines are listed for the orchestrator, not edited.

## Risks / Trade-offs

- [The image goes stale when `sj demo`'s output changes] -> The Quickstart excerpt has the same
  exposure; P3's search for old phrases on any change to `sj demo` finds both.
- [The longest line, the gate's `fix:` line, is 98 characters] -> It fits a 900 wide image at
  14px; the render is checked at the README's 820 width before the task closes.
- [Other open changes edit `README.md`] -> This change touches only the header and the demo
  block above "At a glance", and one test name in the Action comment under "How it works".
- [A reader takes the colours for the binary's own] -> The caption says the text is real
  output; it makes no claim about colour.
