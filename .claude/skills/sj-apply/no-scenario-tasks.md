# Tasks with no scenario

Dispatch a `(no-scenario: …)` task without the test steps, to `sj-implement`. Do it yourself
only if it edits no source files. Run it on its own, not in a `[P]` batch. Always review a
`(no-scenario: …)` task that edits source files, whatever its stated reason; its brief has
the task line in place of scenario text. Review any other only if it changes behaviour or
files other than its stated kind.

For a decision the code should keep that no scenario describes, stop: add the scenario with
`sj-propose`, name it in the task in place of `(no-scenario: …)`, revert that code and redo
the task from step 1.
<!-- specjutsu:generated 7506720a04d1e0dc -->
