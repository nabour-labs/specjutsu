#!/usr/bin/env python3
"""Builds the three Stage 2 pages. Usage: build-pages.py <repo-root>. Output blocks are cut from the
v0.11.0 transcripts next to this file, so a page block can only differ from a run by an edit here."""
import html
import os
import re
import sys

ROOT = sys.argv[1]
RUNS = os.path.dirname(os.path.abspath(__file__)) + "/"
SK = open(RUNS + "spec-kit.v0.11.0.txt").read()
OS = open(RUNS + "openspec.v0.11.0.txt").read()
BASE = "https://nabour-labs.github.io/specjutsu/"
README = "https://github.com/nabour-labs/specjutsu/blob/main/README.md"
STAR = ('<svg viewBox="0 0 24 24" fill="currentColor" aria-hidden="true"><path d="M12 .5a12 12 0 0 0-3.8 23.4c.6.1.8-.3.8-.6v-2.2c-3.3.7-4-1.4-4-1.4-.6-1.4-1.4-1.8-1.4-1.8-1-.7.1-.7.1-.7 1.2.1 1.8 1.2 1.8 1.2 1 1.8 2.8 1.3 3.5 1 .1-.8.4-1.3.7-1.6-2.7-.3-5.5-1.3-5.5-6 0-1.2.5-2.3 1.2-3.1-.1-.4-.5-1.6.1-3.2 0 0 1-.3 3.3 1.2a11.5 11.5 0 0 1 6 0C17.3 4.7 18.3 5 18.3 5c.7 1.6.3 2.8.1 3.2.8.8 1.2 1.9 1.2 3.1 0 4.6-2.8 5.6-5.5 5.9.4.4.8 1.1.8 2.2v3.3c0 .3.2.7.8.6A12 12 0 0 0 12 .5z"/></svg>')


def block(transcript, command, nth=1):
    """The nth `$ command` in a transcript with its output, up to its [exit=N] line."""
    lines = transcript.split("\n")
    seen = 0
    for i, line in enumerate(lines):
        if line == "$ " + command:
            seen += 1
            if seen == nth:
                out = [line]
                for nxt in lines[i + 1:]:
                    if re.fullmatch(r"\[exit=\d+\]", nxt):
                        return "\n".join(out)
                    out.append(nxt)
    raise SystemExit(f"no block {nth} for: {command}")


def term(*blocks):
    """A terminal block: `$ ` lines are commands, `# ` lines are comments."""
    rows = []
    for line in "\n\n".join(blocks).split("\n"):
        esc = html.escape(line, quote=False)
        if line.startswith("$ "):
            rows.append('<span class="c-m">$</span> ' + esc[2:])
        elif line.startswith("# "):
            rows.append('<span class="c-m">' + esc + "</span>")
        else:
            rows.append(esc)
    return '<pre class="code">' + "\n".join(rows) + "</pre>"


def code(text):
    return '<pre class="code">' + html.escape(text.strip("\n"), quote=False) + "</pre>"


def page(path, title, desc, eyebrow, h1, lead, byline, body, crumbs):
    url = BASE + path
    return f"""<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{title} · specjutsu</title>
<link rel="canonical" href="{url}">
<meta name="description" content="{desc}">
<meta property="og:title" content="{title}">
<meta property="og:description" content="{desc}">
<meta property="og:image" content="{BASE}assets/og.jpg">
<meta property="og:url" content="{url}">
<meta property="og:type" content="article">
<meta name="twitter:card" content="summary_large_image">
<meta name="theme-color" content="#0b0716">
<link rel="icon" href="../favicon.ico" sizes="48x48">
<link rel="icon" type="image/png" href="../assets/favicon-48.png" sizes="48x48">
<link rel="icon" type="image/png" href="../assets/favicon-192.png" sizes="192x192">
<link rel="apple-touch-icon" href="../assets/apple-touch-icon.png">
<link rel="preconnect" href="https://fonts.googleapis.com">
<link rel="preconnect" href="https://fonts.gstatic.com" crossorigin>
<link href="https://fonts.googleapis.com/css2?family=Inter:wght@400;500;600;700;800&family=JetBrains+Mono:wght@400;600&display=swap" rel="stylesheet">
<link rel="stylesheet" href="../assets/site.css">
<link rel="stylesheet" href="../assets/article.css">
</head>
<body>

<nav class="top" aria-label="Main">
  <div class="wrap">
    <a class="brand" href="../index.html"><img src="../assets/sj-mark.png" alt="" width="34" height="34">specjutsu</a>
    <div class="nav-links">
      <a href="../index.html#why">Why</a>
      <a href="../index.html#compare">Compare</a>
      <a href="../index.html#benchmark">Benchmark</a>
      <a href="../manual.html">Manual</a>
    </div>
    <a class="btn" href="https://github.com/nabour-labs/specjutsu">
      {STAR}
      Star on GitHub
    </a>
  </div>
</nav>

<main class="wrap article prose">
  <header>
    <p class="crumbs">{crumbs}</p>
    <p class="eyebrow">{eyebrow}</p>
    <h1>{h1}</h1>
    <p class="lead">{lead}</p>
    <p class="byline">{byline}</p>
  </header>
{body}
</main>

<footer>
  <div class="wrap">
    <span>© 2026 nabour-labs · MIT licensed</span>
    <nav aria-label="Footer">
      <a href="https://github.com/nabour-labs/specjutsu">GitHub</a>
      <a href="../manual.html">Manual</a>
      <a href="../guides/spec-kit.html">Spec Kit guide</a>
      <a href="../guides/openspec.html">OpenSpec guide</a>
      <a href="../blog/token-benchmark.html">Benchmark story</a>
      <a href="https://github.com/nabour-labs/specjutsu/releases">Releases</a>
    </nav>
  </div>
</footer>
</body>
</html>
"""


INSTALL = """$ curl -fsSL https://nabour-labs.github.io/specjutsu/install.sh | sh
$ sj --version
sj 0.11.0 (df2f162)"""

WORKFLOW = """# .github/workflows/test.yml
on: pull_request
jobs:
  test:
    runs-on: ubuntu-latest
    permissions: { contents: read, pull-requests: write }
    steps:
      - uses: actions/checkout@v4
        with: { fetch-depth: 0 }
      - uses: actions/setup-node@v4
        with: { node-version: 22, cache: npm }
      - run: npm ci
      - run: npm test
      - uses: nabour-labs/specjutsu@v0"""

ACTION_STEP = f"""      <li>
        <h3>Gate every pull request</h3>
        <p>The same check runs in CI as a GitHub Action. It installs a pinned <code>sj</code>, runs <code>sj gate</code> against the pull request's base and posts the result as one comment. Run it in the job that runs your tests, so the base run has the same environment:</p>
{code(WORKFLOW)}
        <p><code>fetch-depth: 0</code> is needed so the base commit is in the checkout. Use your own install and test steps if you aren't on npm.</p>
        <div class="callout warn"><p><b>Not run for this guide.</b> The steps above ran in a local folder, which has no pull requests, so this workflow is written from <a href="{README}#the-github-action">the README's Action section</a> and was not executed here.</p></div>
      </li>"""

# ---------------------------------------------------------------- Spec Kit guide

SK_SPEC = """**Acceptance Scenarios**:

1. **Given** a token that expired at 100, **When** it is checked at 200, **Then** it is rejected
2. **Given** a token that expires at 200, **When** it is checked at 100, **Then** it is accepted"""

SK_STUB = """// src/auth.js
// Whether a token that expires at `expiresAt` is accepted at `now`.
export function accepts(_expiresAt, _now) {
  throw new Error("not implemented: check the expiry");
}"""

SK_TEST = """// test/auth.test.js
import { expect, test } from "vitest";
import { accepts } from "../src/auth.js";

test("TOKENEXPIRY-001 rejects an expired token", () => {
  expect(accepts(100, 200)).toBe(false);
});

test("TOKENEXPIRY-002 accepts a current token", () => {
  expect(accepts(200, 100)).toBe(true);
});"""

SK_CODE = """// src/auth.js
// Whether a token that expires at `expiresAt` is accepted at `now`.
export function accepts(expiresAt, now) {
  return now < expiresAt;
}"""

SK_TASKS = """- [ ] T001 [US1] Write the token check in src/auth.js (TOKENEXPIRY-001, TOKENEXPIRY-002)
- [ ] T002 [US1] Test the token check in test/auth.test.js (no-scenario: covered by T001)"""

sk_scenarios = block(SK, "grep -A4 ^#### Scenario specjutsu/changes/001-token-expiry/specs/001-token-expiry/spec.md").split("\n", 1)[1].strip("\n")

sk_body = f"""
  <section id="what">
    <h2>What you get</h2>
    <p>Spec Kit turns an idea into a spec, a plan and tasks. After that, nothing checks that each acceptance scenario has a test, or that the test ever failed before the code was written. An agent can write the code, write a test that passes on the first try, and say it is done.</p>
    <p><code>sj gate</code> is that check. It is one binary with no model in it. For every scenario a branch has to prove, it runs the linked tests on the base branch, where they must fail, and on your branch, where they must pass. If that proof is missing, the pull request is refused.</p>
    <p><strong>Keep your specs, add enforcement.</strong> The import below copies your features into a <code>specjutsu/</code> folder, and the gate reads that copy. You import once; changes you start after that are written in specjutsu's layout. It doesn't change or delete anything under <code>specs/</code> or <code>.specify/</code>, so Spec Kit's files and skills stay where they are.</p>
    <div class="callout">
      <p><b>What you start with</b></p>
      <ul>
        <li>A git repository on <code>main</code> with at least one Spec Kit feature: <code>specs/001-…/spec.md</code>.</li>
        <li>A test runner <code>sj adopt</code> detects: vitest, Jest, Playwright, pytest or cargo. Other runners work through a JUnit report; see <a href="../manual.html#other-languages">other languages</a> in the manual.</li>
        <li><code>sj</code> v0.11.0 or later. Step 1 installs it.</li>
      </ul>
    </div>
    <p>Every command and output block on this page comes from one run: <code>sj</code> v0.11.0, Spec Kit 1.5.1 (<code>specify init --integration claude</code>) and vitest 3.2, on a project with one feature, <code>001-token-expiry</code>. The commands from <code>sj adopt</code> to the passing gate ran in under a minute; the five minutes are for reading and typing. The feature's <code>spec.md</code> has two acceptance scenarios:</p>
{code(SK_SPEC)}
    <p>The code isn't written yet. <code>src/auth.js</code> holds only a stub:</p>
{code(SK_STUB)}
  </section>

  <section id="steps">
    <h2>From a Spec Kit feature to a passing gate</h2>
    <ol class="flow">
      <li>
        <h3>Install <code>sj</code></h3>
{term(INSTALL)}
        <p>This is the macOS and Linux installer. For Windows, Homebrew and Cargo see <a href="../manual.html#install">Install</a> in the manual.</p>
      </li>
      <li>
        <h3>Detect your test runner</h3>
        <p>In the project's folder:</p>
{term(block(SK, "sj adopt"))}
        <p><code>specjutsu.toml</code> now says where the specs live and which test suites the project has. <code>sj adopt --dry-run</code> prints the file without writing it.</p>
      </li>
      <li>
        <h3>Import the feature</h3>
        <p>Preview first. Without <code>--write</code> nothing is written:</p>
{term(block(SK, "sj import speckit"))}
        <p><code>open</code> means the feature still has unchecked tasks, so it becomes an open change. The two <code>gap</code> lines are the <code>FR-</code> requirements: Spec Kit doesn't link a requirement to a scenario, so the import can't either, and it says so. Now convert:</p>
{term(block(SK, "sj import speckit --write").split(chr(10))[0] + chr(10) + "import: wrote 1 feature" + chr(10) + "…")}
        <p>The rest of the output repeats the preview. Each acceptance scenario is now a scenario with a stable ID, in <code>specjutsu/changes/001-token-expiry/specs/001-token-expiry/spec.md</code>:</p>
{code(sk_scenarios)}
      </li>
      <li>
        <h3>Tie the tasks to the scenarios</h3>
        <p>This is the step that makes the gate insist on every scenario, so don't skip it. As imported, the change doesn't validate:</p>
{term(block(SK, "sj spec validate 001-token-expiry", 1))}
        <p>Two edits fix it. First, name the scenario IDs in the tasks of <code>specjutsu/changes/001-token-expiry/tasks.md</code>. A task that proves no scenario says so:</p>
{code(SK_TASKS)}
        <p>Second, in the converted <code>spec.md</code>, give each <code>FR-</code> requirement a scenario, or delete the requirement when the acceptance scenarios already cover it. Here FR-001 and FR-002 say the same as the two scenarios, so both were deleted. Then check and commit to <code>main</code>:</p>
{term(block(SK, "sj spec validate 001-token-expiry", 2), '$ git add -A' + chr(10) + '$ git commit -m "Add specjutsu: config and the imported feature"')}
      </li>
      <li>
        <h3>Write the tests first</h3>
        <p>On a branch, write one test per scenario. The ID in the test's name is the link between the scenario and the test:</p>
{term("$ git checkout -b token-expiry")}
{code(SK_TEST)}
{term(block(SK, "sj test", 1), '$ git add -A' + chr(10) + '$ git commit -m "test: token expiry, failing"')}
        <p>Both tests fail, which is what you want at this point. <code>sj test</code> prints only the failures and names the scenario each one belongs to.</p>
      </li>
      <li>
        <h3>Write the code</h3>
{code(SK_CODE)}
{term(block(SK, "sj test", 2), '$ git add -A' + chr(10) + '$ git commit -m "feat: check the token expiry"')}
      </li>
      <li>
        <h3>Run the gate</h3>
{term(block(SK, "sj gate --base main", 1))}
        <p><code>red:assert</code> is the proof. The gate put your new tests on top of <code>main</code>'s code and ran them: both ran and failed. Then it ran them on your branch: both passed. Nobody had to say the tests were written first. The gate checked it. With no <code>src/auth.js</code> at all on <code>main</code>, the tests could not even load there, and the gate would report that as <code>red:compile</code>, which also counts.</p>
      </li>
      <li>
        <h3>Finish the feature</h3>
        <p>Tick the tasks in the change's <code>tasks.md</code> and commit. A change with every task ticked has to be archived on the same branch, so its scenarios move into <code>specjutsu/specs/</code>. Until then the gate says so:</p>
{term(block(SK, "sj gate --base main", 2))}
{term(block(SK, "sj spec archive 001-token-expiry"), '$ git add -A' + chr(10) + '$ git commit -m "Archive 001-token-expiry"', block(SK, "sj gate --base main", 3))}
        <p>Your <code>specs/</code> and <code>.specify/</code> folders are still exactly as Spec Kit left them. If your team archives after the merge, set <code>unarchived = "warn"</code> under <code>[gate]</code> in <code>specjutsu.toml</code>; the README explains it under <a href="{README}#finished-changes-that-arent-archived">Finished changes that aren't archived</a>.</p>
      </li>
      <li>
        <h3>Watch it refuse</h3>
        <p>Here is another branch from <code>main</code>: the same code, the tasks ticked, but only the first of the two tests.</p>
{term(block(SK, "sj gate --base main", 4))}
        <p><code>untested TOKENEXPIRY-002</code> is the refusal this guide is about: a scenario that a ticked task claims, with no test that proves it. This needs <code>sj</code> v0.11.0. On v0.10.0 the same branch gets only a warning for that scenario.</p>
        <p>A branch with the code and no tests at all, tasks still open, is refused for a different reason:</p>
{term(block(SK, "sj gate --base main", 5))}
        <p>It edits a source file without proving any scenario. The <code>warn</code> lines show the limit to know about: while a change's tasks are open, a scenario that is already on <code>main</code> and has no test is a warning. It becomes a failure when its task is ticked.</p>
      </li>
{ACTION_STEP}
    </ol>
  </section>

  <section id="rough">
    <h2>What is still rough</h2>
    <p>These came up in the run. Read them before you start.</p>
    <h3>The import is a one-time copy</h3>
    <p>The gate reads the converted copy in <code>specjutsu/</code>, not <code>specs/</code>. Import when the features you want gated are written. Running the import again on the same folder refuses, because the files exist:</p>
{term(block(SK, "sj import speckit --write", 2))}
    <p>Don't reach for <code>--force</code> once tests are linked. In this run it rewrote the imported feature with new IDs, <code>TOKENEXPIRY-001</code> became <code>TOKENEXPIRY-003</code>, which leaves the tests pointing at IDs that no longer exist. After the import, write new changes in specjutsu's layout with <code>sj spec new &lt;name&gt;</code>. Your Spec Kit files stay as the record of how each feature started.</p>
    <p>For the same reason, <code>sj migrate --from speckit</code>, which imports and then removes Spec Kit, refuses after this guide's import:</p>
{term(block(SK, "sj migrate --from speckit --write"))}
    <h3>An import needs the two edits of step 4</h3>
    <p>Without them, the gate in step 7 still passes, but it only warns about a scenario you leave untested, and <code>sj spec archive</code> refuses the change. <code>sj verify</code>, the stricter local check that specjutsu's own agent loop runs, lists what is missing. On a project imported and left as it came:</p>
{term(block(SK, "sj verify", 2))}
    <h3>Scenario titles come from the "When" clause</h3>
    <p>A Spec Kit acceptance scenario has no title, so the import names it from its position and its When clause: <code>US1.1 it is checked at 200</code>. You can reword a title. Tests link to the ID, so keep that.</p>
  </section>

  <section id="next">
    <h2>Where to go next</h2>
    <ul>
      <li><strong>Let your agent run the loop.</strong> <code>sj init --agents claude</code> (or <code>codex</code>, <code>cursor</code>, <code>copilot</code> and others) installs specjutsu's skills and the hook that blocks source edits before a failing test exists. In this run its skills sat next to Spec Kit's <code>speckit-*</code> skills in <code>.claude/skills/</code>. See <a href="../manual.html#agents">Set up your agent</a>.</li>
      <li><strong>Would rather remove Spec Kit's files too?</strong> <code>sj migrate --from speckit</code> does the import and removes Spec Kit in one step. It is an alternative to step 3, not a follow-up: once the import is done it refuses, as shown above. See <a href="../manual.html#migrating">Migrating from other tools</a>.</li>
      <li><strong>On OpenSpec?</strong> There is <a href="openspec.html">a guide for that</a> too.</li>
    </ul>
    <p class="next-links"><a class="btn primary" href="../manual.html">Read the manual</a><a class="btn" href="https://github.com/nabour-labs/specjutsu">specjutsu on GitHub</a></p>
  </section>
"""

sk_page = page(
    "guides/spec-kit.html",
    "Add a test gate to your Spec Kit project in 5 minutes",
    "Keep your Spec Kit files and add enforcement: import a feature, write the tests first, and have sj gate refuse a pull request that can't prove them. Every command shown was run.",
    "Guide · Spec Kit",
    'Add a test gate to your <span class="grad-text">Spec Kit</span> project in 5 minutes',
    "Spec Kit writes the spec. This guide adds the check that the code was built against it: once a feature's tasks are ticked, its pull request is refused unless every acceptance scenario has a test that failed before the code existed.",
    "Run on Dec 30, 2026 · sj v0.11.0 · Spec Kit 1.5.1 · vitest 3.2",
    sk_body,
    '<a href="../index.html">specjutsu</a> / Guides',
)

# ---------------------------------------------------------------- OpenSpec guide

OS_DELTA = """## ADDED Requirements

### Requirement: Expired tokens are rejected
The system SHALL reject a token whose expiry time has passed.

#### Scenario: Expired token
- **WHEN** a token that expired at 100 is checked at 200
- **THEN** it is rejected"""

OS_TEST = """// added to test/auth.test.js
test("AUTH-002 rejects an expired token", () => {
  expect(accepts(100, 200)).toBe(false);
});"""

OS_CODE = """// src/auth.js
// Whether a token that expires at `expiresAt` is accepted at `now`.
export function accepts(expiresAt, now) {
  return now < expiresAt;
}"""

OS_LINK = """// test/auth.test.js: the test that was already there, with the ID added to its name
test("AUTH-001 accepts a current token", () => {
  expect(accepts(200, 100)).toBe(true);
});"""

OS_TASK = "- [ ] 1.1 Reject an expired token in src/auth.js (AUTH-002)"

os_body = f"""
  <section id="what">
    <h2>What you get</h2>
    <p>OpenSpec keeps a durable spec and a clean history of changes to it. It doesn't check that a scenario has a test, or that the test ever failed before the code was written. An agent can write the code, write a test that passes on the first try, and say it is done.</p>
    <p><code>sj gate</code> is that check. It is one binary with no model in it. For every scenario a branch has to prove, it runs the linked tests on the base branch, where they must fail, and on your branch, where they must pass. If that proof is missing, the pull request is refused.</p>
    <p><strong>Keep your specs, add enforcement.</strong> specjutsu reads your <code>openspec/</code> folder where it is. You keep proposing, validating and archiving with OpenSpec. The one change to your specs is an ID at the start of each scenario heading, which tests point at.</p>
    <div class="callout">
      <p><b>What you start with</b></p>
      <ul>
        <li>A git repository on <code>main</code> with an <code>openspec/</code> folder.</li>
        <li>A test runner <code>sj adopt</code> detects: vitest, Jest, Playwright, pytest or cargo. Other runners work through a JUnit report; see <a href="../manual.html#other-languages">other languages</a> in the manual.</li>
        <li><code>sj</code> v0.11.0 or later. Step 1 installs it.</li>
      </ul>
    </div>
    <p>Every command and output block on this page comes from one run: <code>sj</code> v0.11.0, OpenSpec 2.5.0 and vitest 3.2, on a project with one spec, <code>auth</code>, and one open change, <code>add-token-expiry</code>. The commands from <code>sj adopt</code> to the passing gate ran in under a minute; the five minutes are for reading and typing. The change's delta spec:</p>
{code(OS_DELTA)}
  </section>

  <section id="steps">
    <h2>From an OpenSpec change to a passing gate</h2>
    <ol class="flow">
      <li>
        <h3>Install <code>sj</code></h3>
{term(INSTALL)}
        <p>This is the macOS and Linux installer. For Windows, Homebrew and Cargo see <a href="../manual.html#install">Install</a> in the manual.</p>
      </li>
      <li>
        <h3>Detect your specs and tests</h3>
        <p>In the project's folder:</p>
{term(block(OS, "sj adopt"))}
        <p><code>spec root openspec</code>: it found your folder and will read it in place. <code>specjutsu.toml</code> also lists the test suites it detected. <code>sj adopt --dry-run</code> prints the file without writing it.</p>
      </li>
      <li>
        <h3>Give every scenario an ID</h3>
        <p>Preview, then write:</p>
{term(block(OS, "sj ids"), block(OS, "sj ids --write"))}
        <p>That is the whole edit to your specs, one ID per scenario heading:</p>
{term(block(OS, "git diff -U0 -- openspec"))}
        <p>One more edit, for a change that is already open: name its scenario's ID in a task of its <code>tasks.md</code>. This is what makes the gate insist on that scenario later, instead of only warning about it:</p>
{code(OS_TASK)}
        <p>OpenSpec is still happy with all of it. Check, then commit to <code>main</code>:</p>
{term(block(OS, "openspec validate --all --strict", 3), '$ git add -A' + chr(10) + '$ git commit -m "Add specjutsu: config and scenario IDs"')}
      </li>
      <li>
        <h3>Write the test first</h3>
        <p>On a branch for the open change, write the test for its scenario. The ID in the test's name is the link:</p>
{term("$ git checkout -b add-token-expiry")}
{code(OS_TEST)}
{term(block(OS, "sj test", 1), '$ git commit -am "test: expired token, failing"')}
        <p>It fails, which is what you want at this point. <code>sj test</code> prints only the failure and names its scenario.</p>
      </li>
      <li>
        <h3>Write the code</h3>
{code(OS_CODE)}
{term(block(OS, "sj test", 2), '$ git commit -am "feat: reject an expired token"')}
      </li>
      <li>
        <h3>Run the gate</h3>
{term(block(OS, "sj gate --base main", 1))}
        <p><code>red:assert</code> is the proof. The gate put your new test on top of <code>main</code>'s code and ran it: it failed on an assertion. Then it ran it on your branch: it passed.</p>
        <p>The <code>warn</code> line is a scenario that was in your specs before today and has no linked test. Old scenarios are warnings, not failures: only what a change adds or modifies must be proven. Step 8 links it.</p>
      </li>
      <li>
        <h3>Keep using OpenSpec</h3>
        <p>Finish the change the way you always have: tick its task in <code>tasks.md</code>, archive it with OpenSpec and commit.</p>
{term(block(OS, "openspec archive add-token-expiry --yes"), '$ git add -A' + chr(10) + '$ git commit -m "Archive add-token-expiry"', block(OS, "openspec validate --all --strict", 4), block(OS, "sj gate --base main", 3))}
        <p>The scenario moved into <code>openspec/specs/auth/spec.md</code> with its ID, OpenSpec's strict validation passes, and so does the gate.</p>
        <p>Archive on the same branch that ticks the last task. A change with every task ticked that is still under <code>changes/</code> fails the gate, so its deltas can't be left out of <code>specs/</code>. Here is the gate between the tick and the archive:</p>
{term(block(OS, "sj gate --base main", 2))}
        <p>The fix it prints names <code>sj spec archive</code>; <code>openspec archive</code> clears it just as well, as the run above shows. If your team archives after the merge, set <code>unarchived = "warn"</code> under <code>[gate]</code> in <code>specjutsu.toml</code>; the README explains it under <a href="{README}#finished-changes-that-arent-archived">Finished changes that aren't archived</a>.</p>
      </li>
      <li>
        <h3>Link a test that already existed</h3>
        <p>To clear the warning, put the scenario's ID in the name of the test that already covers it:</p>
{code(OS_LINK)}
{term(block(OS, "sj trace", 2), block(OS, "sj gate --base main", 4))}
        <p><code>green:linked</code> means the test passes on base too, as it should for behaviour that already existed.</p>
      </li>
      <li>
        <h3>Watch it refuse</h3>
        <p>Back before the first change was merged: here is its code on another branch from <code>main</code>, with its task ticked, this time without its test:</p>
{term(block(OS, "sj gate --base main", 5))}
        <p><code>untested AUTH-002</code> is the refusal this guide is about: a scenario that a ticked task claims, with no test that proves it. This needs <code>sj</code> v0.11.0. On v0.10.0 the same branch is refused too, but as an <code>unspecified change</code> to <code>src/auth.js</code>, with only a warning for the scenario.</p>
      </li>
      <li>
        <h3>For each later change: <code>sj ids --write</code></h3>
        <p>This is the step to add to your routine. A scenario OpenSpec writes has no ID yet, and the gate refuses a change whose scenario it can't identify. With the first change merged into <code>main</code>, here is the next one, <code>add-revocation</code>, proposed the usual way on a new branch:</p>
{term(block(OS, "sj gate --base main", 6))}
        <p>Give it its ID before you write its test:</p>
{term(block(OS, "sj ids --write", 2), block(OS, "openspec validate --all --strict", 6))}
        <p>Then the loop is the same as before, a failing test named <code>AUTH-003</code> and then the code:</p>
{term(block(OS, "sj gate --base main", 7))}
      </li>
{ACTION_STEP}
    </ol>
  </section>

  <section id="rough">
    <h2>What is still rough</h2>
    <p>These came up in the run. Read them before you start.</p>
    <h3>A change that is already on <code>main</code> needs its IDs in its tasks</h3>
    <p>That is the extra edit in step 3. The gate proves every scenario a branch adds or changes. A scenario that was already on <code>main</code> when the branch started is different: the gate fails it as <code>untested</code> only when a ticked task names it, and otherwise warns. A change you propose on its own branch, as in step 10, is added by that branch, so it needs no such edit. <code>sj verify</code>, the stricter local check that specjutsu's own agent loop runs, asks for the task IDs in every change; in this run it passed after step 5:</p>
{term(block(OS, "sj verify", 1))}
    <h3>The fix line names <code>sj spec archive</code></h3>
    <p>When a finished change isn't archived, the gate's fix line says to run <code>sj spec archive</code>. Beside OpenSpec, <code>openspec archive</code> is the command you want, as in step 7.</p>
    <h3>Give a capability its IDs before you modify it</h3>
    <p>If a change modifies a requirement whose scenarios have no IDs yet, run <code>sj ids --write &lt;capability&gt;</code> and commit it first. Otherwise the copy with an ID and the original without one don't match by name, and <code>openspec validate --strict</code> reads that as a dropped scenario plus a new one. The README covers this and test helper folders under <a href="{README}#adopting-a-repo-that-already-has-openspec-specs">Adopting a repo that already has OpenSpec specs</a>. Step 3 above gives every scenario its ID at once, which avoids the problem. The same section has one more rule for changes that modify a requirement: keep a scenario's title as it is, because <code>openspec archive</code> refuses a reworded one.</p>
  </section>

  <section id="next">
    <h2>Where to go next</h2>
    <ul>
      <li><strong>Let your agent run the loop.</strong> <code>sj init --agents claude</code> (or <code>codex</code>, <code>cursor</code>, <code>copilot</code> and others) installs specjutsu's skills and the hook that blocks source edits before a failing test exists. See <a href="../manual.html#agents">Set up your agent</a>.</li>
      <li><strong>Thousands of old scenarios?</strong> Commit a <a href="../manual.html#baseline">trace baseline</a> so each pull request shows only the gaps it adds.</li>
      <li><strong>Want one tool instead of two?</strong> <code>sj migrate --from openspec</code> previews replacing the OpenSpec CLI and keeps your <code>openspec/</code> folder. See <a href="../manual.html#migrating">Migrating from other tools</a>.</li>
      <li><strong>On Spec Kit?</strong> There is <a href="spec-kit.html">a guide for that</a> too.</li>
    </ul>
    <p class="next-links"><a class="btn primary" href="../manual.html">Read the manual</a><a class="btn" href="https://github.com/nabour-labs/specjutsu">specjutsu on GitHub</a></p>
  </section>
"""

os_page = page(
    "guides/openspec.html",
    "Add a test gate to your OpenSpec project in 5 minutes",
    "Keep OpenSpec and add enforcement: give your scenarios IDs, write the test first, and have sj gate refuse a pull request that can't prove it. Every command shown was run.",
    "Guide · OpenSpec",
    'Add a test gate to your <span class="grad-text">OpenSpec</span> project in 5 minutes',
    "OpenSpec writes the spec. This guide adds the check that the code was built against it: a pull request is refused unless every scenario it adds has a test that failed before the code existed. OpenSpec stays.",
    "Run on Dec 30, 2026 · sj v0.11.0 · OpenSpec 2.5.0 · vitest 3.2",
    os_body,
    '<a href="../index.html">specjutsu</a> / Guides',
)

# ---------------------------------------------------------------- benchmark post

BENCH = "https://nabour-labs.github.io/specjutsu-bench/"
BENCH_REPO = "https://github.com/nabour-labs/specjutsu-bench"

bench_body = f"""
  <section id="number">
    <div class="big-number">
      <div class="n grad-text">54%</div>
      <p>fewer context tokens than the nearer of two rival stacks, in total over three tasks. specjutsu: <b>38,189</b>. OpenSpec + Superpowers: <b>84,355</b>. Spec Kit + Superpowers: <b>94,595</b>.</p>
    </div>
    <p>A spec-driven workflow costs tokens before the agent writes a line of code. It loads skills and command templates, reads spec files and runs commands whose output lands in the context window. We wanted to know how much, so we built <a href="{BENCH}">a public benchmark</a> that counts it for three workflows doing the same work.</p>
    <p>The short version: for the same code and the same tests, specjutsu put less than half as much into the agent's context as either rival stack. The longer version has two tasks where the gap is smaller than that, and a list of things this number doesn't tell you. Both are below.</p>
  </section>

  <section id="measured">
    <h2>What was measured</h2>
    <ul>
      <li><strong>One app, three tasks.</strong> A small TypeScript invoice library with a Vitest suite. The tasks are a feature (payment terms), a bug fix (a bulk-discount boundary) and a change to existing behaviour (a higher free-shipping threshold).</li>
      <li><strong>Three workflows.</strong> specjutsu on its own, Spec Kit with Superpowers, and OpenSpec with Superpowers. The two spec tools are paired with Superpowers because that is how a team gets test-first discipline with them.</li>
      <li><strong>Same output.</strong> Every workflow writes the same code and the same tests, plus its own spec documents carrying the same requirements. Only the context differs.</li>
      <li><strong>A replay, step by step.</strong> For each tool and task, a script lists the steps the tool's own docs prescribe: each file it loads or reads, each command it runs. The benchmark counts the bytes each step puts into context. Tokens are those bytes divided by four, an estimate.</li>
      <li><strong>Every step cited.</strong> Each step names the doc or template it comes from, and where it cites a file in the pinned install, the replay checks that citation. Where a doc leaves a choice, the script takes the reading that costs that tool the least.</li>
      <li><strong>Pinned and re-run.</strong> specjutsu 0.5.1, Spec Kit 1.4.3, OpenSpec 2.1.1 and Superpowers 7.0.2. CI replays every step on each pull request to the benchmark and fails if a number moves.</li>
    </ul>
  </section>

  <section id="numbers">
    <h2>The numbers, task by task</h2>
    <p>Context tokens per task. The saving is specjutsu against each stack, rounded down as the benchmark's own headline does.</p>
    <div class="tbl"><table>
      <thead><tr><th>Task</th><th class="num">specjutsu</th><th class="num">OpenSpec + Superpowers</th><th class="num">saving</th><th class="num">Spec Kit + Superpowers</th><th class="num">saving</th></tr></thead>
      <tbody>
        <tr><th scope="row">Feature</th><td class="num">16,347</td><td class="num">26,963</td><td class="num">39%</td><td class="num">34,825</td><td class="num">53%</td></tr>
        <tr><th scope="row">Bug fix</th><td class="num">6,117</td><td class="num">29,339</td><td class="num">79%</td><td class="num">20,524</td><td class="num">70%</td></tr>
        <tr><th scope="row">Change</th><td class="num">15,724</td><td class="num">28,052</td><td class="num">43%</td><td class="num">39,245</td><td class="num">59%</td></tr>
        <tr class="sj"><th scope="row">Total</th><td class="num">38,189</td><td class="num">84,355</td><td class="num">54%</td><td class="num">94,595</td><td class="num">59%</td></tr>
      </tbody>
    </table></div>
    <p>specjutsu was lowest on all three tasks. But "less than half" is a statement about the total. Against OpenSpec with Superpowers the feature saved 39% and the change 43%; the bug fix, at 79%, is what pulls the total under half. If your work is mostly new features on OpenSpec, expect the smaller figure.</p>
  </section>

  <section id="why">
    <h2>Where the difference comes from</h2>
    <p>The benchmark publishes every step in <a href="{BENCH_REPO}/blob/main/results/results.json"><code>results.json</code></a>. Summing its context bytes by kind of step, over all three tasks, shows where each workflow spends:</p>
    <div class="tbl"><table>
      <thead><tr><th>Context bytes</th><th class="num">specjutsu</th><th class="num">OpenSpec + Superpowers</th><th class="num">Spec Kit + Superpowers</th></tr></thead>
      <tbody>
        <tr><th scope="row">Session start</th><td class="num">7,281</td><td class="num">27,966</td><td class="num">13,983</td></tr>
        <tr><th scope="row">Skills and templates loaded</th><td class="num">80,896</td><td class="num">265,073</td><td class="num">289,641</td></tr>
        <tr><th scope="row">Workspace files read</th><td class="num">27,646</td><td class="num">36,182</td><td class="num">66,305</td></tr>
        <tr><th scope="row">Command output</th><td class="num">36,934</td><td class="num">8,199</td><td class="num">8,452</td></tr>
        <tr class="sj"><th scope="row">Total</th><td class="num">152,757</td><td class="num">337,420</td><td class="num">378,381</td></tr>
      </tbody>
    </table></div>
    <p>Almost all of the gap is in the second row. The rival stacks load more than three times as much instruction text: skills and command templates that tell the agent, in prose, how to do each step. specjutsu's skills are shorter because the binary does the deciding. <code>sj next</code> hands the agent one task with its scenarios and test command, and <code>sj test</code> prints one line when the run is green. The skill doesn't have to explain how to work those out.</p>
    <p>The command output row goes the other way, and it is worth being plain about it. specjutsu spends more than four times as many bytes on command output, because its workflow runs 85 commands across the three tasks, 73 of them <code>sj</code>. The rivals' rows are low partly because the replay doesn't run their own CLIs at all, as the next section says.</p>
  </section>

  <section id="limits">
    <h2>What this number is not</h2>
    <ul>
      <li><strong>It is a replay, not a live agent.</strong> The steps are the ones each tool's docs prescribe. A real agent re-reads files, retries and wanders. The benchmark has a second layer that runs Claude Code on the same tasks and counts real tokens; it has no published results yet.</li>
      <li><strong>The tokens are estimated.</strong> Context bytes divided by four, not a tokenizer's count.</li>
      <li><strong>It counts context, not output.</strong> Every workflow writes the same code and tests, but its own spec documents differ in size: 24,824 bytes written for specjutsu, 27,192 for OpenSpec and 39,251 for Spec Kit. Output isn't in the headline.</li>
      <li><strong>The rivals' totals are lower bounds.</strong> Only specjutsu's CLI runs in the replay. Where a rival's docs prescribe its own CLI, that step is left out, so their real totals are higher than shown.</li>
      <li><strong>The stacks include Superpowers.</strong> OpenSpec or Spec Kit on their own would load less. There is no published figure for either alone.</li>
      <li><strong>One small app, three tasks.</strong> A large monorepo or a different language may move the numbers.</li>
      <li><strong>The pins are old.</strong> The results were committed on Nov 23, 2026 with specjutsu 0.5.1. specjutsu is at v0.11.0 now, and the other tools have moved too. The figure is for those versions.</li>
      <li><strong>The benchmark is ours.</strong> specjutsu's author wrote it. That is why every step cites its source: if a step misreads a tool's docs, <a href="{BENCH_REPO}">open a pull request</a> that changes it, and CI shows how the results move.</li>
    </ul>
  </section>

  <section id="point">
    <h2>Tokens are not the point</h2>
    <p>specjutsu exists for a different reason: it is a gate that refuses a pull request unless every spec scenario has a test that failed before the code existed, with no model in the loop. The token saving is a side effect of the same design. When a program can decide something, it decides it and prints a few lines, so the agent's instructions can be short.</p>
    <p>You can get the gate without redoing your specs. An OpenSpec project keeps using OpenSpec and adds the gate beside it. A Spec Kit project keeps its files untouched, imports them once, and writes later changes in specjutsu. This benchmark measures neither of those: it compares specjutsu's own workflow with the others' full stacks.</p>
    <p class="next-links"><a class="btn primary" href="../guides/openspec.html">Add the gate to OpenSpec</a><a class="btn primary" href="../guides/spec-kit.html">Add the gate to Spec Kit</a><a class="btn" href="{BENCH}">See the per-step breakdown</a></p>
    <p>The method, the pins and how to run the replay yourself are in the <a href="{BENCH_REPO}#readme">benchmark's README</a>.</p>
  </section>
"""

bench_page = page(
    "blog/token-benchmark.html",
    "Same three tasks, same tests, less than half the context",
    "A public, replayable benchmark of three spec-driven workflows: specjutsu put 54% fewer tokens into the agent's context than OpenSpec with Superpowers, in total over three tasks. The method, the per-task numbers and the limits.",
    "Benchmark · Dec 30, 2026",
    'Same three tasks, same tests, <span class="grad-text">less than half the context</span>',
    "We ran a feature, a bug fix and a change on the same small TypeScript app with three spec-driven workflows, and counted what each one put into the coding agent's context.",
    "Figures from specjutsu-bench, results of Nov 23, 2026 · specjutsu 0.5.1 · Spec Kit 1.4.3 · OpenSpec 2.1.1 · Superpowers 7.0.2",
    bench_body,
    '<a href="../index.html">specjutsu</a> / Blog',
)

for rel, text in (("site/guides/spec-kit.html", sk_page), ("site/guides/openspec.html", os_page), ("site/blog/token-benchmark.html", bench_page)):
    import os
    os.makedirs(os.path.dirname(ROOT + "/" + rel), exist_ok=True)
    open(ROOT + "/" + rel, "w").write(text)
    print("wrote", rel, len(text))
