## Context

See the proposal. All three were reproduced against vitest 5.1.2.

## Decisions

- Root dependencies count only for packages that hold a JS test file, so a workspace whose root lists vitest doesn't give every config or UI package an empty suite. A `test` script naming the runner counts on its own.
- `--passWithNoTests` rather than matching vitest's `No test files found` text: both runners support the flag and it doesn't depend on wording. vitest still writes an empty JUnit report with it.
- A file-level load error was only added to the run's build-failed list when the run was scoped to scenarios. The ledger already records that list for any run, so the scope check goes.

## Risks / Trade-offs

- [A suite whose test glob matches nothing now passes silently] -> the run summary still counts 0 tests for it, and `sj doctor`/`sj status` report scenarios without tests.
