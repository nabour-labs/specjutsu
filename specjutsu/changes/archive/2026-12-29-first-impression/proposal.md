## Why

A visitor meets three different pitches. The README header and the site's `h1` lead with the
motto, "Master the art of the spec.", which says nothing about what the tool does. The site's
title and descriptions say "spec-driven development your AI agent can't shortcut" and "AI agents
that prove their work". The crate description says "Makes AI coding agents prove their work."
The claim that tells a stranger what specjutsu is, "the quality gate for AI-generated code", and
what sets it apart, "no LLM in the loop", comes second or not at all.

The animated terminal under the README header shows a hand-built `add-token-check` session in
a `~/auth` folder that no visitor can reproduce, and it ends on a passing gate. Since #310 one
command, `sj demo`, runs the same loop on a sample project and then shows the gate refusing a
deleted test. The demo at the top of the page should be that command, so what a visitor sees is
what they get when they type it.

## What Changes

- The README header leads with "The quality gate for AI-generated code." as its heading,
  followed by how it works and the differentiator, "no LLM in the loop". The motto, "Master
  the art of the spec.", leaves the header; the README's last line already carries it.
- `site/index.html` leads with the same claim in its `<title>`, `og:title`, `h1`, hero text,
  meta description and `og:description`. The motto replaces "One tool from spec to proof." in
  the tagline under the install box.
- The `description` in `crates/sj-cli/Cargo.toml` leads with the same claim.
- `.github/assets/terminal.svg` shows an excerpt of a real `sj demo` run, ending with the gate
  refusing the deleted test and the `demo: ok` line. Lines left out before that line are
  marked `...`. Its window title and `aria-label` name `sj demo`. It keeps
  the line-by-line animation and the `prefers-reduced-motion` still.
- The image's alt text and caption in `README.md` describe the `sj demo` run.
- The old session (`sj status`, `sj test`, `sj task done`, `sj verify`, `sj gate` typed by hand
  in `~/auth`) no longer appears at the top of the README.

## Clarifications

- Which wording leads, and where does the motto go? → Option A: the claim is the only
  headline; the motto stays as the README's last line and becomes the site's small tagline.
  The lines are in design.md, decision 1.
- Do `og:title` and `og:description` change too? → Yes, with the title and meta description.
- How does a 45-line run fit? → An excerpt of about 22 lines copied from the run, a dim `...`
  where lines are left out, and a caption that says it is an excerpt.
- Does the old pitch change outside these files (the repository description, the `sj --help`
  first line, the Homebrew formula, the kickoff document)? → No.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

None.

## Impact

`README.md` (the header and the demo block above "At a glance"), `site/index.html` (the
`<head>` title and descriptions, and the hero), `.github/assets/terminal.svg` and one line of
`crates/sj-cli/Cargo.toml`. No code, no command output and no spec changes. The crate
description doesn't reach the binary: `sj --help` takes its first line from a doc comment in
`main.rs`.

Exempt: docs — wording of the README header, the site's hero and head, the crate description, and one image; no behaviour changes.
