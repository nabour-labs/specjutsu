## Context

`gate::evaluate` judges a scenario's tests one by one. For an added or modified scenario any
`green-on-base` fails it; for `[keep]` any red does. An implemented scenario already takes a mix:
one red test proves it and green ones are accepted.

`sj verify` asks `why_unproven_against_base`, which reads the ledger. Only `sj test` and
`sj verify` write there, and both run the working tree. The ledger judges per scenario, not per
test, so verify already accepts one red test among several; only the gate does not.

## Goals / Non-Goals

**Goals:** a modified scenario with an honest mix of red and green tests passes; a scenario the
gate proves is not reported unproven by verify; an unproven line says what to do.

**Non-Goals:** red-on-base for added scenarios, what `[keep]` means, the existing rule that a file
failing to compile on base makes all its tests `red:compile`, and running base from verify.

## Decisions

1. **Accept only untouched green tests, next to a red test that is not untouched.** How much proof
   each option gives up:

   | Option | What can now slip through | Cost |
   |---|---|---|
   | Today: every test red | Nothing new, but it pushes people to untag or edit passing tests | None |
   | A. One red, the rest green at head | A new or edited test that proves nothing, next to any red one | Small |
   | **B. A, but green tests must be untouched (chosen)** | Only tests already on base, with the same body, linked to the same scenario | Medium: compare test bodies with base |
   | C. `[reword]`, no red test needed | Any modified scenario: the author declares the proof away | New marker in spec, validate, archive, gate and skills |
   | D. `[reword]`, one red test needed | The same as A | A plus the cost of C |

   In B the proof still rests on a test the change wrote that fails on base. The green tests are
   regression evidence that existed before the change, so the author could not have shaped them
   to pass. If the new wording contradicts one, it fails at head. A drops that for every test but
   one. C is weaker than `[keep]`, which at least requires green on base. D buys nothing over A.
2. **Untouched means the same body, not the same name or file.** The test is compared without its
   name and whitespace, using the audit's `body_key`, against base tests linked to the same ID.
   `body_key` starts at the declaration, so the attributes and decorators above it are compared
   too: changed `#[case]` or `@pytest.mark.parametrize` values are an edit.
   Tests carry the scenario's wording in their name, so a retitled scenario often renames its
   test. Rejected: the same file and name (a rename would fail), and unchanged file (one new test
   in a file would touch all of them).
3. **The red test must not be untouched.** Otherwise a new test for another scenario, which stops
   a file compiling on base, would prove this one through an unedited neighbour.
4. **Accepted green tests are `info` lines.** Reviewers see which tests prove nothing new. They
   are not warnings, since nothing needs doing.
5. **The gate writes its proof to the ledger.** `ledger::report` then calls the scenario proven
   with no change: a red record, then a passed one on a different tree. Rejected: verify running
   base itself (slow, and the loop spec says it SHALL NOT), and a hint alone (the user would still
   have no command that satisfies verify).
6. **Only where git ignores the ledger.** `sj init` ignores `.specjutsu/ledger/`. Elsewhere,
   such as a bare CI checkout, writing it would leave an untracked file (GATE-010).
7. **Only bases at or after the branch point count.** `sj gate --base <old commit>` makes most
   tests `red:compile`, so recording it would be an easy fake. A stacked branch, whose base is
   newer than its merge-base with the default branch, still counts.
8. **The `fix:` line offers both ways out**, gate or `[keep]`, in the format the audit uses
   (AUDIT-022).

## Risks / Trade-offs

- [An untouched test may not cover the new wording at all] -> Already so for any unchanged
  scenario. The `info` line shows it.
- [A helper the change edits can make an unedited test pass on base] -> The same is true of every
  red-on-base run; helpers not overlaid are `not-overlaid`.
- [A recorded proof stays after the test is weakened] -> As with red runs from `sj test`. The CI
  gate runs base again and has the last word.
- [A pre-edit hook accepts any red record, so a gate run unlocks edits] -> The gate only records a
  scenario that is red on base and green at head, which is what the hook asks for.
- [`sj watch` prints the base run as a failed and then a passed line] -> Accepted. The passed
  record comes last, so the stuck count restarts.
- [`archive-by-id` (merged) reworked `prepare` and `run` in gate.rs] -> This change builds on it.
- [A test edited only trivially (a comment in its body) that is `red:compile` because its file
  gained a test calling new code can prove a modified scenario, and so excuse its untouched
  tests] -> Accepted. Requiring `red:assert` would refuse the usual honest case, a new test
  calling a new function (GATE-009), and the rule that a file failing to compile makes all its
  tests red is out of scope. The `info` lines name the proving test for reviewers.
- [The branch-point check stops an old base, not a broken commit on the branch] -> A base on the
  branch whose build fails makes its tests `red:compile`, as a broken `sj test` run would. The
  ledger is local and the CI gate runs base again.
- [CI gates this repository with the pinned sj 0.6.1, without this rule] -> Keep this change's
  own scenarios within the old rule.

## Principles

- **Commit the failing test first (test(ID): red), then the code.** LOOP-060 needed no new code:
  the gate's recording (LEDGER-016) already made it pass, so its test has no red commit. It is
  red on base, which the gate checks, and it is the case this change is about.
