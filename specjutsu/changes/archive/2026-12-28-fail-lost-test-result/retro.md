# Retro: fail-lost-test-result (#290)

Both lessons are about specjutsu's own skills and commands, and were filed on the user's yes. No
principle, `[models]`, `[review]` or template change.

## 1. `sj spec approve` should warn when the plan review has not run (#292)

The agent asked for approval before the plan review, which then changed the specs, so the user
approved again (94409da8 comes before f08274eb and 7e45efb3).

## 2. Scenarios added while revising a plan should get reserved IDs (#293)

A plan-review fix numbered two scenarios by hand, and another session had reserved those
numbers. The renumber needed the approval recorded again (9b932c49, 3305d7ed).

## Not proposed

- Task 1.1 needed a third review round. `sj-apply` already says a fix covers every case of a
  finding's class.
- Clippy was not run before the PR opened. P7 already requires it.
