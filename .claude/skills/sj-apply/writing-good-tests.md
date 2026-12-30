# Writing good tests

`sj test` and the ledger enforce red, then green, on different code. They can't tell
whether the test is any good: a test that passes for the wrong reason proves nothing, yet
the gate calls the scenario proven.

## A test proves one scenario

- **Assert the THEN, with its values.** For "200 with a token valid for 24 hours", assert
  the 200 and the 24 hours. "Returns something" or "does not panic" is not the THEN.
- **One behaviour per test.** A name that needs "and" is probably two scenarios: split the
  test, or ask whether to split the scenario.
- **Name it after the behaviour:** `fn auth_005_refreshes_a_token_expiring_in_5_minutes`,
  not `fn test_refresh_2`.
- **Use the scenario's concrete values**, not made-up ones. None in the scenario is a spec
  gap: ask.

## FOR ALL scenarios need a property test

A scenario with a `- **FOR ALL**` step needs a property test that generates the inputs:
`proptest! { ... }` or `#[proptest]` in Rust, `@given(...)` from `hypothesis` in Python,
`fc.assert(fc.property(...))` or `fc.asyncProperty(...)` in TypeScript or JavaScript, with
`fc` imported from `fast-check`. Example tests beside it need not fail on base, but must
pass at head; only property tests count as red-on-base evidence. Without one, `sj gate`
fails `not-property <ID> <test>`.

## Watch it fail for the right reason

Run `sj test <ID>` and read the failure excerpt before you write any code.

- **Right reason:** the assertion fails because the behaviour is missing ("expected 200, got
  404"), or it doesn't compile because the function doesn't exist yet.
- **Wrong reason:** a typo, a wrong import, a fixture that doesn't load, a panic in setup.
  Fix the test and run it again until it fails on the assertion that matters.
- **It passes straight away:** the behaviour already exists or the test doesn't test it.
  Find out which. Behaviour that exists and must stay belongs in a `[keep]` scenario; tell
  the controller. Never leave a test you have only seen pass.

## Test behaviour, not mocks

- Call the code through its public interface: the function, the command, the endpoint.
- Mock only what you don't own or can't run in a test: the network, the clock, a paid API.
  Never mock the code under test.
- Assert the real result, not that a mock was called: a test that only checks the mock
  passes whatever the real code does.
- Don't add methods, flags or hooks to production code just so a test can reach in. Code
  that is hard to test is a design problem; mention it in your report.

## Keep tests fast

- Don't wait for real time. Inject a clock or scheduler and advance it: test a retry after
  30 seconds by moving the clock 30 seconds, not by sleeping.
- Never raise a timeout to make a test pass: find what it is waiting on.
- `sj test` and `sj verify` list a test that takes at least `slow_after` seconds (`[test]`
  in the config, default 5) as slow: a warning, not a failure. Cargo reports no per-test
  time, so its tests are never listed.

## Infrastructure scenarios

A scenario about deployed resources is proven by the synthesized template, not by a
deploy. Synthesize, then assert the properties the scenario names. Don't snapshot the whole
template: a snapshot goes red on any unrelated change.

For CDK, load the stack with `Template.fromStack` and assert with `hasResourceProperties`,
such as an `AWS::S3::Bucket`'s `PublicAccessBlockConfiguration`.

For Terraform, the test runs `terraform plan -input=false -out=tfplan` itself, so it plans
the code it is checked against, then reads the plan with `terraform show -json` and asserts
the resource's values under `planned_values`. `terraform init` and the provider credentials
must be available where the test runs; on the gate's base checkout, give the suite
`setup = "terraform -chdir=infra/storage init -input=false"` (setup runs in the package
directory).

Other tools follow the same pattern: synthesize, then assert.

Behaviour that only a live deployment shows can't run against base code. Put its test in a suite with `red_on_base = "skip"` and a
`reason`, such as `reason = "needs staging API"`. The gate then reports a new test there as
`unverifiable` unless it runs with `--allow-unverifiable`. A suite can set
`allow_unverifiable = true` to warn instead; a change that adds `allow_unverifiable = true`
to the suite needs a `config` exemption. Run `sj test <ID>` where the deployment is
reachable: record red against the deployment before the change, deploy, then record green.
A connection error is not a red.

## Make it pass with the least code

- Write only what the failing test needs: no options, settings or branches no scenario asks
  for.
- Hard-coding the expected value is not done: if a second value from the scenario would
  break it, the code isn't finished.
- Run `sj test --affected`, not just the one, before you call it green.

## Refactor only while green

- Rename, extract and simplify only with every test passing; run `sj test <ID>` after each
  step.
- A refactor that changes behaviour is not a refactor. Stop, and write the scenario first.

## Rationalizations

| Thought | Reality |
| --- | --- |
| "I'll write the test after; it's the same thing." | A test written after the code is shaped by the code, and you never saw it fail. |
| "The test is obvious, I don't need to watch it fail." | Obvious tests fail for the wrong reason most often. |
| "Mocking it is faster." | You are now testing the mock. |
| "I'll add the option now, we'll need it." | No scenario, no test, no option. |
| "It's too simple to test." | Then the test takes a minute. Write it. |
| "I'll just delete the test, it's flaky." | A flaky test is a bug. Use `sj-debug`. |

## Red flags

- You wrote implementation code before you saw `sj test <ID>` fail.
- The test would still pass if you deleted the code you just wrote.
- You changed an assertion to match what the code does instead of what the scenario says.
<!-- specjutsu:generated 1a21b56084b8bef4 -->
