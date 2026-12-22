# From existing tests

- Run without `--write` first. Narrow the paths to one area a reviewer can judge.
- `--write` creates `changes/infer-<capability>/` (or `--change <name>`) and adds a
  `spec:` comment above each test.
- Each scenario has a WHEN and THEN drafted from its test and a `[NEEDS CLARIFICATION:
  confirm the drafted steps — see <file>:<line>]` line. Check the draft against the
  test, reword it with its values, then remove the line. Replace
  any step left as a marker. Rename weak headings.
- Run `sj spec check <change>` until no `clarify` lines remain, answering from the
  test, not with sj-clarify. The scenarios are `[keep]`: don't change the test bodies.
  Then `sj task done <change> all` closes every task.
<!-- specjutsu:generated b3972c3392a06455 -->
