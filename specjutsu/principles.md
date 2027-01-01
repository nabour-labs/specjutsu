# Principles

specjutsu is a Rust CLI (binary `sj`) that reads this very folder: specjutsu is built with itself.
Every scenario name MUST start with a stable ID: `#### Scenario: TRACE-001 Short name`.
One prefix per capability (TRACE, GATE, LEDGER, RUN, CONF, IDS, SPEC, IMP, LOOP, ADAPT, SKILL, MIG, CI, AUDIT, DRIFT, DIST, DEMO). Never reuse an ID.
Tests carry the ID in their name, e.g. `fn trace_001_short_name()`.
Must work on Windows, macOS and Linux. specjutsu never calls an LLM.

## Rules

### tasks

- Each task names the scenario IDs it covers
- Commit the failing test first (test(ID): red), then the code (feat(ID): green)

## Principles

### P1. Formatted before every commit
Run `cargo fmt` before every commit, red commits included. No commit's only change is formatting
a file an earlier commit on the same branch added.

**Why:** unformatted red commits needed follow-up `cargo fmt` commits on #204 and #210, and one
reached CI unformatted on #215.

### P2. Windows file behaviour has a scenario
Code that locks, renames or deletes files names its Windows behaviour in a scenario (a file
another process holds open, a delete that is still pending), and its review checks the Windows
path.

**Why:** Windows refuses or delays these operations where macOS and Linux don't. On #204 three
lock fixes for Windows followed a CI failure, after review had approved the code.

### P3. Docs show what the binary does
A docs task runs every command and example it shows against the built `sj` and checks each
link. A docs task that documents a new flag, setting or output line gets its own review. A docs
task for a changed behaviour first searches `README.md` and `site/` for phrases describing the
old behaviour, and updates or removes every hit.

**Why:** on #216 the unreviewed docs tasks said `--planned` printed less than it does, and linked
to the wrong heading. Only the final review caught them. On #235 the README still said to
uncomment the recommended models to use them, after they had become the default (b0e9d7d0). On
#242 the manual still named only one exception to the gate being the same in every mode
(8b96e93b).

### P4. A change's PR carries its spec and its implementation
Don't open a spec-only PR. The spec, its tests and its code land in one PR.

**Why:** the gate needs every added or modified scenario red on base and green on head, so the
spec-only #217 failed it with 13 problems at 06e8bb54 and had to be implemented first.

### P5. Skill-text tests assert each THEN clause's exact phrase
A test of a skill's text asserts the words of each THEN clause, never a substring that the
item's other required words already contain (`"pr"` inside "approved").

**Why:** on #217 the SKILL-112 test still passed with the follow-up PR clause deleted; the task
review caught it (a23dfbed).

### P6. A rule change's plan finds the text it makes wrong
When a change adds or alters a rule, a setting or a failure, the plan review searches the
skills, agent files, docs, specs and tests for text that makes wrong or incomplete, before the
scenarios go to the user. Each hit is in a task, or the design says why it stays. For a change to a
skill or agent file, the search reads the existing scenarios for that file and compares their exact
phrases with the new wording. When a finding changes the plan's rule, the search runs again. When a
change stops printing or doing something, the proposal's What Changes says so, and a scenario
asserts that it is gone.

**Why:** on #242 `sj-finish` still described archiving after the merge without the new setting,
so SKILL-145 was added after the docs task had closed, and two LOOP-130 fixtures had to change
(d4cce259). On #246 the agent files (f0431d4d) and an older requirement (6255acff) came into the
plan only after the first approval. On #254 SKILL-160's approved wording clashed with SKILL-092,
which needed a second approval (34704081). On #255 the second plan review found another rule that
contradicted the change, of the same kind as the first review's (afc0f6b8, 7046f509). On #289
`sj watch` stopped printing lines for tests with no scenario ID, and only `CHANGELOG.md` said so,
not the proposal or scenarios the user approved.

### P7. CI's lint runs before the PR opens
Before opening a PR, run every command of CI's `lint` job on current stable Rust. If this
machine's Rust is older, the PR says so and names the version.

**Why:** on #242 clippy 1.100 refused `gate.rs` after the change was finished and archived
(3d7f2ff9), and it took another commit to fix (568698be).

### P8. A scenario for a changed default leaves the setting out
When a change alters a default or a fallback, each new scenario for it has at least one THEN
clause that observes a case relying on it, such as a stage left out of `[models]` or a key
absent from the config.

**Why:** a case that sets the value behaves the same on base, so it can't fail there. On #235
CONF-089 and ADAPT-127 checked only stages that were set; each needed a spec fix (229dd979,
190d4a8e) and a second approval.

### P9. A skill step says when it runs and where it goes next
A step added to or changed in a skill or agent file says when it runs, when it is skipped, where the
agent goes on afterwards, and whether it runs again when something is repeated, such as a second
approval. The plan review follows each of these paths, and checks that the step's condition can be
true at the point where the step runs.

**Why:** on #251 five fixes added such missing directions to the plan review's steps (a82fb029,
afe83da3, a28519bf, 229caf93, 9ad2b794). On #255 a planned `sj-finish` step depended on a line that
`sj next` no longer prints by then (7046f509).

### P10. Tests control the variables a script reads
A test sets or clears every environment variable the code under test branches on, from its
first red commit. Before opening a PR, also run `GITHUB_ACTIONS=true sj gate --base origin/main`.

**Why:** on #261 `gate` passed locally but failed on CI: four older tests didn't clear
`GITHUB_ACTIONS`, so a check added later stopped the script (219d19b2).

### P11. A live sample says whose login took it
When a claim rests on live data, the design names the login that took the sample and checks each
field the claim depends on, such as whether a repository is private.

**Why:** on #261 a search run with a maintainer's login was read as three public repositories.
Two were private, and the plan review caught it.

### P12. A test with no red run is shown to be able to fail
A `[keep]` scenario's test runs the scenario's WHEN exactly, and its review checks that the test
would fail if the rule it names were broken.

**Why:** on join-report-files the RUN-092 test ran `sj test AUTH-001` where the scenario said
unscoped `sj test`, so the picked file won and the tie rule was never reached. The task review
caught it (ec271a1e).

### P13. A branch's changelog entry stays under Unreleased
After merging the default branch into a change's branch, check that the branch's `CHANGELOG.md`
entry is still under `## [Unreleased]`.

**Why:** on #298, 0.10.0 was released while the change was open, and the merge put the entry under
`## [0.10.0]` without a conflict (ab32e8bb).

### P14. A rule added after the last plan review is reviewed before approval
When a plan review's last round leads to a new rule, scenario or design decision, a fresh plan
review reads that addition before the user is asked to approve, even when the rounds are used up.

**Why:** on #338 the rule for scenarios with no ID on the merge base (GATE-286, GATE-287) was
added after plan review round 2 and approved unreviewed (d62f48b1). Every later defect was in it:
three fix cycles (ba682c27, 4e319387, 6597fe9b), a second approval (07f691da) and a known limit
left open (c60f6494).

### P15. A planned scenario's fixture runs on the current binary before the plan review
Before the plan review, the author builds the fixture of each `[keep]` scenario, and of each
scenario about a command the change doesn't edit, and runs its WHEN on the current `sj`. A
`[keep]` one must already give its THEN; the other must fail for the reason the change removes.

**Why:** on #338 GATE-280 expected `sj verify` to report an archived change's scenario, which
verify never reads, so it was dropped, and GATE-284 and GATE-285 said "the gate passes", which
was false in strict mode. Plan review round 1 found both by running them.

### P16. A finding's regression test is linked to a scenario it can prove
A test added for a review finding is run on the base code first. If it passes there, it is linked
to a `[keep]` scenario of the same requirement; only a test that fails on base is linked to an
added or modified scenario.

**Why:** on #338 the regression test for a review finding was committed under GATE-283
(ee2df6c1), the gate failed it as `green-on-base`, and it had to be relinked to GATE-287
(f89a1c67).

### P17. A bug fix lists every reader of the faulty data before it is sized
When a fix changes how data is keyed, stored or read, the proposal names every place that reads or
writes that data, and says for each whether it has the same bug. This is done before the fix is
called small and before the plan review.

**Why:** on #341 the fix for #329 was planned as small for one use of a (scenario ID, test name)
key. The plan review found the test-drift replay and the untouched set using the same key, both
with the same bug, so the scope went back to the user and the scenarios needed approval.

## Amendments

- 2026-12-20: added P1, P2 and P3 (from the orchestrator work's retro).
- 2026-12-20: added P4 and P5 (from the add-sj-retro retro).
- 2026-12-22: added P6 (from the report-unarchived-change and subagents-wait-on-notices retros).
- 2026-12-22: added P7 (from the report-unarchived-change retro).
- 2026-12-22: added P8 (from the balanced-default-models retro).
- 2026-12-22: amended P3 to search for the old behaviour's phrases (from the
  balanced-default-models retro).
- 2026-12-23: amended P6 to cover existing scenarios' phrases and to search again after a finding
  (from the red-history-before-push and retro-skill-rules retros).
- 2026-12-23: added P9 (from the plan-review-before-approval and retro-skill-rules retros).
- 2026-12-24: added P10 and P11 (from the public-repo-census retro).
- 2026-12-28: amended P6 to name and test removed behaviour (from the watch-whole-runs retro).
- 2026-12-29: added P12 and P13 (from the join-report-files retro).
- 2027-01-01: added P14, P15 and P16 (from the prove-ticked-scenarios retro).
- 2027-01-01: added P17 (from the gate-skipped-unverifiable retro).
