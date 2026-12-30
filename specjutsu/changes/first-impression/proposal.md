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
  followed by how it works and the differentiator, "no LLM in the loop".
  [NEEDS CLARIFICATION: the exact lines and the motto's place are the user's choice; options
  A, B and C were sent to the orchestrator, A recommended]
- `site/index.html` leads with the same claim in its `<title>`, `og:title`, `h1`, hero text,
  meta description and `og:description`.
- The `description` in `crates/sj-cli/Cargo.toml` leads with the same claim.
- `.github/assets/terminal.svg` shows an excerpt of a real `sj demo` run, ending with the gate
  refusing the deleted test and the `demo: ok` line. Left-out lines are marked `...`. It keeps
  the line-by-line animation and the `prefers-reduced-motion` still.
- The image's alt text and caption in `README.md` describe the `sj demo` run.
- The old session (`sj status`, `sj test`, `sj task done`, `sj verify`, `sj gate` typed by hand
  in `~/auth`) no longer appears at the top of the README.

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
