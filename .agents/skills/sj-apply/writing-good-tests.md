# Writing good tests

`sj test` and the ledger enforce the order: red, then green, on different code. They can't
tell whether the test is any good. A test that passes for the wrong reason proves nothing,
and the gate will still call the scenario proven. This file covers that judgment.

## A test proves one scenario

- **Assert the THEN, with its values.** If the scenario says "the response is 200 with a
  token valid for 24 hours", assert the 200 and the 24 hours. "Returns something" or "does
  not panic" is not the THEN.
- **One behaviour per test.** If the name needs "and", it is probably two scenarios. Split
  the test, or ask whether the scenario should be split.
- **Name it after the behaviour:** `fn auth_005_refreshes_a_token_expiring_in_5_minutes`,
  not `fn test_refresh_2`.
- **Use the scenario's concrete values**, not values you made up. If the scenario has none,
  that's a spec gap. Ask; don't invent them.

## FOR ALL scenarios need a property test

A scenario with a `- **FOR ALL**` step needs a property test that generates the inputs:
`proptest! { ... }` or `#[proptest]` in Rust, `@given(...)` from `hypothesis` in Python,
`fc.assert(fc.property(...))` or `fc.asyncProperty(...)` in TypeScript or JavaScript, with
`fc` imported from `fast-check`. Example tests may sit beside it: they don't have to fail on
base, but they must pass at head. Only property tests count as red-on-base evidence. Without
one, `sj gate` fails `not-property <ID> <test>`.

## Watch it fail for the right reason

Run `sj test <ID>` and read the failure excerpt before you write any code.

- **Right reason:** the assertion fails because the behaviour is missing ("expected 200, got
  404"), or it doesn't compile because the function doesn't exist yet.
- **Wrong reason:** a typo, a wrong import, a fixture that doesn't load, a panic in setup.
  Fix the test and run it again until it fails on the assertion that matters.
- **It passes straight away:** either the behaviour already exists or the test doesn't test
  it. Find out which before you go on. If the behaviour exists and must stay, it belongs
  in a `[keep]` scenario; tell the controller. Never leave a test you have only seen pass.

## Test behaviour, not mocks

- Call the code through its public interface: the function, the command, the endpoint.
- Mock only what you don't own or can't run in a test: the network, the clock, a paid API.
  Never mock the code under test.
- If you have to assert that a mock was called, check what the real result would be
  instead. A test that only checks the mock passes whatever the real code does.
- Don't add methods, flags or hooks to production code just so a test can reach in. If the
  code is hard to test, the design is telling you something; mention it in your report.

A test that only checks the mock, and one that checks the result:

```rust
// Passes whatever `refresh` returns: it only proves the clock was asked.
#[test]
fn auth_005_refreshes_token() {
    let clock = MockClock::new();
    let _ = refresh(&clock, &token());
    assert!(clock.was_called());
}

// Asserts the THEN: a new token, valid for 24 hours.
#[test]
fn auth_005_refreshes_a_token_expiring_in_5_minutes() {
    let clock = FixedClock::at("2026-01-01T12:00:00Z");
    let fresh = refresh(&clock, &token_expiring_in(Duration::from_secs(300))).unwrap();
    assert_eq!(fresh.expires_at, clock.now() + Duration::from_secs(24 * 3600));
}
```

## Keep tests fast

- Don't wait for real time. Inject a clock or scheduler and advance it: test a retry after
  30 seconds by moving the clock 30 seconds, not by sleeping.
- Never raise a timeout to make a test pass. A test that needs more time is waiting on
  something; find it.
- `sj test` and `sj verify` list a test that takes at least `slow_after` seconds (`[test]`
  in the config, default 5) as slow: a warning, not a failure. Cargo reports no per-test
  time, so its tests are never listed.

## Infrastructure scenarios

A scenario about deployed resources is proven by the synthesized template, not by a
deploy. Synthesize, then assert the properties the scenario names. Don't snapshot the whole
template: a snapshot goes red on any unrelated change and proves nothing about the THEN.

For CDK, load the stack with `Template.fromStack` and assert with `hasResourceProperties`:

```ts
import { App } from "aws-cdk-lib";
import { Template } from "aws-cdk-lib/assertions";

test("INFRA-003 a bucket in the stack blocks all public access", () => {
  const template = Template.fromStack(new StorageStack(new App(), "Storage"));
  template.hasResourceProperties("AWS::S3::Bucket", {
    PublicAccessBlockConfiguration: {
      BlockPublicAcls: true, BlockPublicPolicy: true,
      IgnorePublicAcls: true, RestrictPublicBuckets: true,
    },
  });
});
```

For Terraform, the test runs `terraform plan -input=false -out=tfplan` itself, so it plans
the code it is checked against, then reads the plan with `terraform show -json` and asserts
the resource's values. `terraform init` and the provider credentials must be available
where the test runs; on the gate's base checkout, give the suite
`setup = "terraform -chdir=infra/storage init -input=false"` (setup runs in the
package directory).

```python
import json, subprocess

MODULE = "infra/storage"

def test_infra_004_uploads_bucket_blocks_public_acls():
    subprocess.check_call(
        ["terraform", "plan", "-input=false", "-out=tfplan"], cwd=MODULE)
    plan = json.loads(subprocess.check_output(
        ["terraform", "show", "-json", "tfplan"], cwd=MODULE))
    block = next((r for r in plan["planned_values"]["root_module"]["resources"]
                  if r["address"] == "aws_s3_bucket_public_access_block.uploads"), None)
    assert block is not None
    assert block["values"]["block_public_acls"] is True
```

Other tools follow the same pattern: synthesize, then assert.

Behaviour that only a live deployment shows, such as a request through the real gateway,
can't run against base code. Put its test in a suite with `red_on_base = "skip"` and a
`reason`, such as `reason = "needs staging API"`. The gate then reports a new test there as
`unverifiable` unless it runs with `--allow-unverifiable`. Run `sj test <ID>` where the
deployment is reachable: record red against the deployment before the change, deploy, then
record green. A connection error is not a red.

## Make it pass with the least code

- Write only what the failing test needs. No options, settings or branches no scenario asks
  for. You aren't going to need them, and nobody has tested them.
- Hard-coding the expected value to get green is not done. If a second value from the
  scenario would break it, the code isn't finished.
- Run the package's tests (`sj test <package>`), not just the one, before you call it
  green.

## Refactor only while green

- Rename, extract and simplify only with every test passing, and run `sj test <ID>` after
  each step.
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
- The failure message is about setup, not about the behaviour.
- The test would still pass if you deleted the code you just wrote.
- The test asserts a mock was called, and nothing else.
- You changed an assertion to match what the code does instead of what the scenario says.
<!-- specjutsu:generated 0bdbec74a2ccc009 -->
