## Context

`run::excerpt` takes the first `EXCERPT_LINES` (20) lines and counts the rest as `omitted`. It has no idea which line states the failure.

## Goals / Non-Goals

**Goals:** the failure message is never the thing that gets cut. A full dump is available on request.

**Non-Goals:** making the default excerpt longer, or parsing every runner's output format perfectly.

## Decisions

- After taking the first lines, also keep any later line that matches the failure-message patterns (`panicked at`, `assertion`, `left:`/`right:`, `Error`, `expected`/`received`), in order, and report only the remainder as omitted. Rejected: raising the limit, which only moves the cliff. Rejected: keeping the tail, which suits stack traces but misses assertions printed mid-output.
- `--verbose` is a flag on `sj test`, not a config setting. Rejected: a separate command to show one failure, which adds surface for the same output.

## Risks / Trade-offs

- Pattern matching can keep a misleading line from noisy output. It only adds lines, so the worst case is a slightly longer excerpt.
- `--json` consumers may see an excerpt that is no longer a pure prefix. Task 1.1 checks that and documents it.
