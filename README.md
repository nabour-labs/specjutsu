<div align="center">

<a href="https://nabour-labs.github.io/specjutsu/"><img src="site/assets/banner.jpg" alt="specjutsu" width="100%"></a>

### The quality gate for AI-generated code.

Every spec scenario gets a test, every test must fail before the code exists,<br/>
and the pull request is refused until both hold.<br/>
**One binary, one Action, no LLM in the loop.**

[![Release](https://img.shields.io/github/v/release/nabour-labs/specjutsu?logo=github&logoColor=white&color=8b5cf6)](https://github.com/nabour-labs/specjutsu/releases)
[![crates.io](https://img.shields.io/crates/v/specjutsu?logo=rust&logoColor=white&color=e43717)](https://crates.io/crates/specjutsu)
[![CI](https://img.shields.io/github/actions/workflow/status/nabour-labs/specjutsu/ci.yml?branch=main&logo=githubactions&logoColor=white&label=CI)](https://github.com/nabour-labs/specjutsu/actions/workflows/ci.yml)
[![GitHub Marketplace](https://img.shields.io/badge/Marketplace-specjutsu%20gate-2ea44f?logo=github&logoColor=white)](https://github.com/marketplace/actions/specjutsu-gate)
[![License: MIT](https://img.shields.io/github/license/nabour-labs/specjutsu?color=34d399)](LICENSE)
[![Status](https://img.shields.io/badge/status-beta-34d399)](#status)

**[Website](https://nabour-labs.github.io/specjutsu/)** · **[User manual](https://nabour-labs.github.io/specjutsu/manual.html)** · **[Benchmarks](https://nabour-labs.github.io/specjutsu-bench/)** · **[GitHub Marketplace](https://github.com/marketplace/actions/specjutsu-gate)** · **[Changelog](CHANGELOG.md)**

[Why](#verification-not-vibes) · [How it works](#how-it-works) · [Architecture](#architecture) · [Compare](#how-specjutsu-compares) · [Install](#install) · [Quickstart](#quickstart) · [Commands](#command-reference) · [The gate](#how-the-gate-works) · [Action](#the-github-action) · [Skills](#skills) · [Contributing](#contributing)

</div>

---

<p align="center">
  <img src=".github/assets/terminal.svg" alt="Terminal session: sj demo runs the loop on a sample project. sj test fails, then passes, sj task done closes the task, and sj gate prints gate: pass with 2 scenarios proven. After the AUTH-001 test is deleted, sj gate prints gate: fail with a removed-test problem. The last line is demo: ok." width="820">
</p>

<p align="center">
  An excerpt of what <code>sj demo</code> prints: the loop on a sample project, then the gate
  refusing a deleted test. The text is real output, and <code>...</code> marks lines left out.
  Run it yourself from the <a href="#quickstart">Quickstart</a>.
</p>

## At a glance

| | |
| --- | --- |
| 🎯 **Specs with IDs** | Durable Markdown specs, like OpenSpec or Spec Kit, where every scenario has a stable ID such as `AUTH-003` that tests point at. |
| 🔴 **Red first, for real** | `sj test` records each run in a ledger. A task closes only after its tests were seen failing, then passing. |
| 🛡️ **The gate** | `sj gate` re-runs the change's new tests against the base branch's code. A test that already passed there didn't drive the change. |
| 🕵️ **Tamper checks** | `sj audit` catches deleted, skipped and focused tests, lost assertions, weakened tests and dependencies that don't exist. No specs needed. |
| 🤖 **Agent adapters** | Instruction blocks, hooks, subagents and eleven skills for Claude Code, Codex, Cursor, Cline, Copilot, Gemini CLI, Windsurf, Kiro, Antigravity and `AGENTS.md`. |
| 🪶 **Few tokens** | The binary decides what a program can decide and hands the agent a few lines: `sj next` is one task's brief, a green run is one line. |
| 🔁 **Keep your specs** | Add the gate beside [OpenSpec](https://nabour-labs.github.io/specjutsu/guides/openspec.html) and keep using it, or [import your Spec Kit features](https://nabour-labs.github.io/specjutsu/guides/spec-kit.html) once with the Spec Kit files left untouched. `sj migrate` replaces OpenSpec, Spec Kit or Superpowers when you want one tool. |
| ⚙️ **Deterministic** | No model decides whether the work is done, so CI gives the same answer every time. Every command takes `--json`. |

## Verification, not vibes

specjutsu does in the binary and in CI what other spec-driven tools hand to the model.

- **Proof, not promises.** Every spec scenario is traced to a test. A scenario with
  no test, or a test pointing at a scenario that no longer exists, blocks the merge.
- **Red first, for real.** CI runs your new tests against the old code. If they
  already pass there, they didn't drive the change, and the gate says so.
- **Fewer tokens.** If a program can decide it, the binary does it and hands your
  agent a few lines, not whole folders and raw test logs. `sj next` gives the agent
  one task's scenarios, files and test commands; a green test run prints one line;
  a red one prints only the failing tests and their scenarios. Every command takes
  `--json`. The [public token benchmark](https://nabour-labs.github.io/specjutsu-bench/) runs the same three tasks with
  specjutsu, Spec Kit, OpenSpec and Superpowers and counts every byte each puts into
  the agent's context. [The story behind the number](https://nabour-labs.github.io/specjutsu/blog/token-benchmark.html) has the
  method, the per-task figures and the limits.

**Spec-driven development your AI agent can't shortcut.** Every behaviour is a scenario
with a test that must fail before the code exists: the same durable Markdown specs as
OpenSpec or Spec Kit, plus a deterministic engine that proves your coding agent actually
built them.
[Less than half the token cost](https://nabour-labs.github.io/specjutsu/#benchmark) of
OpenSpec or Spec Kit with Superpowers in a public benchmark.

## How it works

<p align="center">
  <img src=".github/assets/how-it-works.svg" alt="Spec, red, green, proof, gate: each scenario gets an ID, its test fails first, the code makes it pass, the ledger proves red before green, and CI re-runs the new tests on the old code" width="100%">
</p>

For the change in the demo at the top of this page, this is the comment the GitHub Action
keeps up to date on its pull request:

> ### ✅ gate: pass — 2 scenarios proven (2 red:assert)
>
> | Scenario | Evidence | Test | Fix |
> | --- | --- | --- | --- |
> | AUTH-001 | red:assert | `auth_001_rejects_expired_token` |  |
> | AUTH-002 | red:assert | `auth_002_accepts_current_token` |  |

Delete a test to make the build green, and the gate refuses it, with the fix:

```text
gate: fail — 1 problem
fail    removed-test src/lib.rs › it_works
        fix: restore the test, or allow the removal with a `Specjutsu-Allow:` trailer and a reason
```

### The agent loop

```mermaid
sequenceDiagram
    autonumber
    participant D as 🧑‍💻 You
    participant A as 🤖 Coding agent
    participant H as 🪝 sj hooks
    participant S as ⚙️ sj
    participant L as 📒 Ledger
    participant CI as 🛡️ GitHub Action

    D->>A: "add token expiry"
    A->>S: sj-propose: sj spec new, scenarios with IDs, tasks
    A->>A: a fresh sj-review checks the plan, findings get fixed
    A->>D: approve these scenarios?
    D-->>A: yes
    A->>S: sj spec approve
    A->>S: sj next
    S-->>A: one task: scenarios, files, test commands
    A->>H: edit src/lib.rs
    H-->>A: blocked: write a failing test for AUTH-001 first
    A->>S: sj test AUTH-001 (new test)
    S->>L: record red
    A->>H: edit src/lib.rs
    H-->>A: allowed
    A->>S: sj test
    S->>L: record green
    A->>S: sj task done · sj verify
    S-->>A: verify: ok
    A->>CI: open the pull request
    CI->>CI: sj gate: new tests on the base code must fail
    CI-->>D: one PR comment: scenarios, evidence, fixes
```

### The skill chain

```mermaid
flowchart LR
    explore["💡 sj-explore<br/>options, one chosen"]
    propose["📝 sj-propose<br/>proposal · specs · tasks"]
    clarify["❓ sj-clarify<br/>no open questions"]
    planrev["🔍 sj-review<br/>the plan"]
    approve["✍️ approve<br/>your yes, sj spec approve"]
    subgraph apply["sj-apply · per task"]
        direction LR
        tests["🔴 sj-tests<br/>test(ID): red"]
        impl["🟢 sj-implement<br/>feat(ID): green"]
        rev["🔍 sj-review<br/>APPROVED"]
        tests --> impl --> rev
        rev -. "next task" .-> tests
    end
    review["🔎 sj-review<br/>whole diff"]
    finish["🚀 sj-finish<br/>verify · archive · PR"]

    explore --> propose --> clarify --> planrev --> approve --> apply --> review --> finish

    principles["📜 sj-principles"] -.-> propose
    principles -.-> review
    debug["🐞 sj-debug"] -.-> tests
    verify["✅ sj-verify"] -.-> finish

    classDef red fill:#3b0d1c,stroke:#fb7185,color:#ffe4e6
    classDef green fill:#062e22,stroke:#34d399,color:#d1fae5
    classDef plan fill:#1e1442,stroke:#a78bfa,color:#ede9fe
    classDef ship fill:#2a0b33,stroke:#d946ef,color:#fae8ff
    class tests red
    class impl green
    class explore,propose,clarify,approve,principles plan
    class planrev,review,rev,finish,verify,debug ship
```

## Architecture

specjutsu is one Rust workspace that builds one binary, `sj`. Agents and CI call it; it
reads the spec folder, runs your test suites through runner adapters and keeps the
evidence in a ledger in the repository.

```mermaid
flowchart LR
    subgraph users["Who calls sj"]
        dev(["🧑‍💻 Developer"])
        agent(["🤖 Coding agent<br/>Claude Code · Codex · Cursor<br/>Copilot · Gemini CLI · …"])
        action(["🛡️ GitHub Action<br/>nabour-labs/specjutsu@v0"])
    end

    subgraph sj["sj · one binary, no runtime"]
        cli["sj-cli<br/>commands · --json"]
        core["sj-core<br/>specs · trace · gate · audit<br/>ledger · agent loop · migrate"]
        runners["sj-runners<br/>cargo · JUnit XML"]
        adapters["sj-adapters<br/>instruction blocks · skills<br/>hooks · subagents"]
    end

    subgraph repo["Your repository"]
        specs[("specjutsu/<br/>specs · changes")]
        tests[("Test suites<br/>Rust · TS · Python · …")]
        ledger[("📒 .specjutsu/ledger")]
        agentfiles[("CLAUDE.md · AGENTS.md<br/>.claude/ · .agents/ · …")]
        toml[["specjutsu.toml"]]
    end

    pr["💬 PR comment<br/>job summary"]

    dev & agent --> cli
    action --> cli
    cli --> core
    cli --> adapters
    core --> runners
    core --> adapters
    core <--> specs
    core <--> ledger
    core --> toml
    runners --> tests
    adapters --> agentfiles
    agentfiles -. "hooks call sj" .-> agent
    action --> pr

    classDef bin fill:#1e1442,stroke:#8b5cf6,color:#ede9fe
    classDef store fill:#0b2530,stroke:#22d3ee,color:#cffafe
    class cli,core,runners,adapters bin
    class specs,tests,ledger,agentfiles,toml store
```

### How the gate decides

```mermaid
flowchart TD
    start(["Pull request"]) --> diff["Diff head against the base branch"]
    diff --> src{"Source files changed?"}
    src -- "no: docs, tests, config" --> trace
    src -- yes --> scen{"A changed scenario<br/>or an exemption?"}
    scen -- no --> f1["❌ unspecified change"]
    scen -- yes --> trace{"Every changed scenario<br/>has a test?"}
    trace -- no --> f2["❌ untested"]
    trace -- yes --> base["Check out base,<br/>overlay only the new tests"]
    base --> red{"Do they fail on base?"}
    red -- "no, they pass" --> f3["❌ green-on-base"]
    red -- "yes: red:assert / red:compile" --> head["Run them on head"]
    head --> green{"Pass on head?"}
    green -- no --> f4["❌ failing"]
    green -- yes --> tamper{"A test weakened<br/>or removed?"}
    tamper -- yes --> f5["❌ test-weakened · removed-test"]
    tamper -- no --> pass(["✅ gate: pass<br/>scenarios proven"])

    classDef bad fill:#3b0d1c,stroke:#fb7185,color:#ffe4e6
    classDef good fill:#062e22,stroke:#34d399,color:#d1fae5
    class f1,f2,f3,f4,f5 bad
    class pass good
```

### Repository layout

```text
crates/
  sj-cli/        the sj binary: argument parsing, output, --json
  sj-core/       spec parsing, IDs, trace engine, gate, audit, drift, ledger, agent loop,
                 authoring, Spec Kit import, migrations, gain and usage
  sj-runners/    test-runner adapters: cargo and JUnit XML (vitest, Jest, Playwright, pytest, …)
  sj-adapters/   agent adapter generators: Claude Code, Codex, Cursor, Copilot, Gemini CLI,
                 Windsurf, Kiro, Antigravity, AGENTS.md, shared and global skills, git hook
skills/          the eleven sj-* skills and the specjutsu setup skill
adapters/        instruction blocks and subagents installed into agent projects
specjutsu/       specjutsu's own specs: every behaviour of sj is a scenario with a test
action.yml       the GitHub Action (specjutsu gate on the Marketplace)
site/            the website and the user manual
docs/            design doc, analysis, competitive analysis, skill evals
fixtures/        a sample project the tests run against
```

### Crate boundaries

```mermaid
flowchart TB
    cli["sj-cli<br/><sub>binary: sj</sub>"] --> core["sj-core"]
    cli --> adapters["sj-adapters"]
    core --> runners["sj-runners"]
    core --> adapters

    style cli fill:#1e1442,stroke:#8b5cf6,color:#ede9fe
    style core fill:#2a0b33,stroke:#d946ef,color:#fae8ff
```

> [!NOTE]
> **specjutsu is built with specjutsu.** Every behaviour of `sj` is one of its 1,368
> scenarios in [`specjutsu/specs/`](specjutsu/specs), each with a test, and CI gates this
> repository's own pull requests with the released `sj`, never the binary built from the
> PR, so a change can't approve itself.

## One Action, every pull request

```yaml
# .github/workflows/specjutsu.yml
on: pull_request
jobs:
  gate:
    runs-on: ubuntu-latest
    permissions: { contents: read, pull-requests: write }
    steps:
      - uses: actions/checkout@v4
        with: { fetch-depth: 0 }
      - uses: nabour-labs/specjutsu@v0
```

Every PR gets one comment, updated on each push, listing the scenarios the change
touches, the evidence for each (`red:assert`, `red:compile`, `green:linked`,
`unverifiable`, `untested`, `green-on-base`, …) and how to fix what fails. The Action is
listed on the GitHub Marketplace as [specjutsu gate](https://github.com/marketplace/actions/specjutsu-gate). See [The GitHub Action](#the-github-action).

**No specs yet?** Start with `command: audit`. It needs no setup and catches the ways
an agent makes checks pass without doing the work: deleted, skipped or focused
tests, lost assertions, and dependencies that don't exist. See
[Works without specs](#works-without-specs-sj-audit).

Under the Action is `sj`, a CLI that covers the whole loop: authoring (`sj spec`),
the agent's working loop (`sj status`, `next`, `verify`), the proof layer
(`sj trace`, `sj test`, `sj gate`), adapters for Claude Code, Codex, Cursor, Cline,
Copilot, Gemini CLI, Windsurf, Kiro, Antigravity and `AGENTS.md` with eleven skills, and `sj migrate`. Specs live in `specjutsu/`.

**Keep your specs, add enforcement.** You don't have to redo your specs to get the gate:

- **On OpenSpec?** Keep using it. specjutsu reads your `openspec/` folder in place, gives each
  scenario an ID and adds the gate, while `openspec validate` and `openspec archive` keep
  working: [add a test gate to your OpenSpec project in 5 minutes](https://nabour-labs.github.io/specjutsu/guides/openspec.html).
- **On Spec Kit?** Your `specs/` and `.specify/` files stay untouched. You import the features
  once, the gate reads the copy, and later changes are written in specjutsu:
  [add a test gate to your Spec Kit project in 5 minutes](https://nabour-labs.github.io/specjutsu/guides/spec-kit.html).

When you would rather have one tool, `sj migrate` replaces OpenSpec, Spec Kit or Superpowers
in one step.

## How specjutsu compares

OpenSpec, Spec Kit, Kiro, Superpowers and BMAD stop at writing the spec, or ask a model
whether the code matches it. specjutsu is the only spec-driven tool that proves the work,
and it checks it deterministically:

| | OpenSpec | Spec Kit | Kiro | Superpowers | **specjutsu** |
| --- | --- | --- | --- | --- | --- |
| Scenario → test trace checked | No | No | Partly (property tests, in the IDE) | No | **Yes, `sj trace`** |
| Requirement for all inputs backed by a property test | No | No | Optional, in the IDE | No | **Enforced, `FOR ALL` scenarios** |
| Test must fail before the code | No | No | No | By prompt | **Enforced, then proven in CI** |
| PR blocked until proof holds | No | No | No | No | **Yes, GitHub Action** |
| Test-tampering checks | No | No | No | No | **Yes, `sj audit`** |
| Bug fix proven not to break nearby behaviour | No | LLM | LLM | No | **Yes, `[keep]` scenarios** |
| How the result is checked | LLM | LLM | LLM + optional tests | Prompt | **Deterministic, no LLM** |
| Runtime needed | Node | Python + uv | IDE | None | **None: single binary** |

The [public token benchmark](https://nabour-labs.github.io/specjutsu-bench/) is out: see how many context bytes each workflow
spends on the same feature, bug fix and change, or read
[the story behind the number](https://nabour-labs.github.io/specjutsu/blog/token-benchmark.html). specjutsu is not ahead everywhere yet:
of the rest of OpenSpec parity, spec stores ship as [shared specs](#shared-specs), and custom
workflow schemas and worksets stay planned for v0.12. Specs for code that already exists ship as
`sj spec infer`, which drafts `[keep]` scenarios from untraced tests, and
[`FOR ALL` scenarios](#property-scenarios) need a property test, whose shrunk
counterexample the gate shows as evidence. See [How specjutsu compares](docs/competitive-analysis.md) for the full
comparison, its sources, and the change that closes each gap.

## Status

**Beta, v0.11.0**: specjutsu is in steady daily use across many projects, including
production ones. `sj trace`, `sj test` and
`sj gate` work with Rust, vitest, Jest, Playwright and pytest, and any runner that
writes JUnit XML; a generic reader finds the tests in Go, Ruby, Kotlin and other
languages. Adapters install into Claude Code, Codex, Cursor, Cline, Copilot,
Gemini CLI, Windsurf, Kiro, Antigravity and any agent that reads `AGENTS.md`. See the [user manual](https://nabour-labs.github.io/specjutsu/manual.html)
for install, your first change, CI setup, agent setup and the command reference, and
the [design doc](docs/specjutsu%20%E2%80%94%20Project%20Kickoff%20%26%20Design.md)
and [analysis](docs/analysis.md) for the thinking behind it.

specjutsu is built with specjutsu, and its own gate runs on every pull request:

![specjutsu](https://img.shields.io/badge/specjutsu-1368%20scenarios-8044f6)
![Trace](https://img.shields.io/badge/trace-0%20gaps%20%C2%B7%200%20orphans-34d399)

## Install

macOS and Linux:

```bash
curl -fsSL https://nabour-labs.github.io/specjutsu/install.sh | sh
```

Windows (PowerShell):

```powershell
powershell -ExecutionPolicy ByPass -c "irm https://nabour-labs.github.io/specjutsu/install.ps1 | iex"
```

Both download the latest release for your platform, check it against the release's
`SHA256SUMS` and install `sj` into `~/.local/bin` (Windows: `%LOCALAPPDATA%\Programs\sj`,
added to your user `PATH`). Set `SJ_VERSION=0.11.0` to pin a release or `SJ_INSTALL_DIR`
to choose the folder. Or use a package manager:

```bash
brew trust --formula nabour-labs/tap/specjutsu   # Homebrew 7+ asks you to trust it first
brew install nabour-labs/tap/specjutsu           # macOS and Linux
cargo binstall specjutsu                         # downloads the release binary
cargo install specjutsu                          # builds from source; needs Rust
```

The archives themselves (macOS arm64 and x64, Linux x64 and arm64, Windows x64 and
arm64) are on the [releases page](https://github.com/nabour-labs/specjutsu/releases). A
browser download on macOS is quarantined by Gatekeeper; clear it with
`xattr -d com.apple.quarantine sj`. The installers and Homebrew don't need this.

To update, run the installer again, `brew upgrade specjutsu`, or
`cargo install specjutsu --force`. To get a fix that is merged but not yet released,
build from `main`. Then run `sj update` in each project:

```bash
cargo install specjutsu --force
cargo install --git https://github.com/nabour-labs/specjutsu --branch main specjutsu --force
cargo install --list | grep -A1 specjutsu   # the installed build and its source
```

`sj --version` prints the commit after the version for a build from a git
checkout, such as `sj 0.11.0 (f62a48b)`. The release archives, and so the installers,
Homebrew and `cargo binstall`, are built from the release's tagged commit and print that
commit too. Only a crates.io install prints the version alone.
Open agent sessions use the new binary on their next hook call.

### Let your agent install it

The `specjutsu` setup skill takes an agent from no `sj` to a checked setup: it
installs `sj` (asking first), runs `sj adopt` on an existing project or `sj init` on
a new one, installs the agent adapters with `sj init --agents auto`, and finishes
with `sj doctor` and `sj status`. On a project with tests it offers `sj spec infer` to
draft their scenarios. It never replaces an existing `specjutsu.toml`.
Add it with the [skills CLI](https://skills.sh), where it is also the `/specjutsu`
command in Claude Code:

```bash
npx skills add nabour-labs/specjutsu --skill specjutsu
```

Or paste this into any agent:

```text
Set up specjutsu in this project: read
https://raw.githubusercontent.com/nabour-labs/specjutsu/main/skills/specjutsu/SKILL.md
and follow it.
```

Once set up, the project has the `sj-*` skills, so the setup skill isn't needed again.

### Shell completions

`sj completions <shell>` prints a completion script for `bash`, `zsh`, `fish`,
`powershell` or `elvish`, generated from the binary's own commands and flags. It
writes no file; save the output where your shell looks, and regenerate it after
upgrading:

```bash
# bash
sj completions bash > ~/.local/share/bash-completion/completions/sj
# zsh: then add `fpath=(~/.zfunc $fpath)` before `compinit` in ~/.zshrc
mkdir -p ~/.zfunc && sj completions zsh > ~/.zfunc/_sj
# fish
sj completions fish > ~/.config/fish/completions/sj.fish
# elvish: then add `use sj` to ~/.config/elvish/rc.elv
sj completions elvish > ~/.config/elvish/lib/sj.elv
```

In PowerShell, add `sj completions powershell | Out-String | Invoke-Expression` to
your `$PROFILE`.

## Quickstart

Four steps take you from nothing to one proven change in your project.

**1. Install `sj`.** On macOS and Linux (see [Install](#install) for Windows, Homebrew
and Cargo):

```bash
curl -fsSL https://nabour-labs.github.io/specjutsu/install.sh | sh
```

**2. See it work.** One command, with no setup and no agent:

```bash
sj demo
```

It writes a small project into a new temporary folder and runs the loop on it: a failing
test, the code that passes it, a passing gate, and a gate that refuses a deleted test.
It needs git, and cargo or Node 22 or later. Part of what it prints:

```text
$ sj test
test: fail — 2 failed, 0 passed
...
$ sj test
test: pass — 2 passed
...
$ sj gate --base main
gate: pass — 2 scenarios proven (2 red:assert)
# merge it into main, then delete the AUTH-001 test on a branch
$ sj gate --base main
gate: fail — 1 problem
fail    removed-test tests/auth.rs › auth_001_rejects_expired_token
...
demo: ok — the gate passed the proven change and refused the deleted test
```

[`sj demo`](#sj-demo) lists every step and flag.

**3. Set up your project.** Two commands, run in the project's folder. `sj adopt` detects
your packages and test runners and writes them to `specjutsu.toml`. `sj init` creates the
spec folders and installs the skills and hooks for your agent:

```bash
sj adopt
sj init --agents claude
```

Use your agent's name in place of `claude`: `codex`, `cursor`, `cline`, `copilot`,
`gemini`, `windsurf`, `kiro` or `antigravity`. `sj adopt --dry-run` prints what it would
detect and writes nothing. In a new project with no code yet, skip `sj adopt`: `sj init`
writes `specjutsu.toml` itself, with no packages, and doesn't detect any. Check the result
with `sj doctor`, which must print `doctor: ok`.

**4. Watch one change go through.** Commit what step 3 wrote, then tell your agent:

```text
Run the sj-onboard skill.
```

It takes one toy scenario through the whole loop in your project (a spec, a test that
fails, the code that passes it, `sj task done`, `sj verify`) and then removes it, so your
specs are unchanged.

From here, `sj-explore` thinks an idea through, `sj-propose` turns an agreed one into a
change and `sj-apply` builds it. To refuse pull requests that can't prove their work, add
[the GitHub Action](#the-github-action). The
[user manual](https://nabour-labs.github.io/specjutsu/manual.html) covers each step in
full.

## `sj demo`

`sj demo` shows the loop before you set anything up. It writes a small project with one
change, `add-token-check`, of two scenarios, `AUTH-001` and `AUTH-002`, and runs this
`sj` on it. Each `sj` command is printed on a line starting `$ sj`, followed by its own
output. Lines starting `# ` say what the demo does to files and git in between.

1. Writes the project, with the function under test not implemented, and commits it on
   `main`. On a branch it adds the change and two tests.
2. `sj spec approve`, `sj status`, then `sj test`, which fails.
3. Writes the code. `sj test` passes, then `sj task done`, `sj verify` and
   `sj spec archive`.
4. Commits, and `sj gate --base main` passes.
5. Merges into `main`, deletes the `AUTH-001` test on a new branch, and
   `sj gate --base main` refuses it.

```bash
sj demo                  # cargo if it is installed, otherwise Node
sj demo --runner node    # pick the test runner: cargo or node
sj demo --dir try-sj     # pick the folder: absent or empty
```

It needs git (2.31 or later), and cargo or Node 22 or later, on your `PATH`. It uses no
network. The project is left in place, in a new `sj-demo-` folder under the system's
temporary folder, or in the `--dir` folder. The `project` line at the end prints its
path. Nothing is written to your current folder unless `--dir` points into it, and your
git config and repositories are left alone.

| Exit code | When |
|---|---|
| 0 | Every step ended as expected, the refusal in step 5 included. |
| 1 | A step ended with another result. The demo stops there, prints a `demo: failed at` line that names the step and what it expected, then the project's path. |
| 2 | git or the test runner is missing, or `--dir` is a file or a folder that isn't empty: the demo writes nothing. Or the folder can't be written: the demo stops with the error and may leave part of the project. |

## Command reference

```bash
sj demo             # run the loop on a small sample project; no setup needed
sj trace            # map scenario IDs in specjutsu/ to tests; list gaps
sj trace --json     # machine-readable
sj trace --write-baseline  # record today's gaps and orphans; later runs list only new ones
sj gate --base origin/main   # CI: changed scenarios tested, red on base, green on head
sj test             # run the tests; print failures and slow tests only; record the run
sj test GATE-004    # run only the tests mapped to one scenario (or pass a package)
sj test --affected  # only what the branch's changes could break
sj ledger           # per scenario: latest result, red-before-green proven or not
sj gain             # bytes sj printed vs the raw output it replaced, per command
sj usage my-change  # tokens a change cost, from Claude Code transcripts: per stage, model, task
sj init             # new project: write specjutsu.toml, create specjutsu/specs and changes
sj adopt --dry-run  # existing project: detect packages, runners and infra files, print the config
sj doctor           # check the config, runner executables and spec folders
sj ids              # list scenarios without IDs and the IDs they would get
sj ids --write      # assign them in place
sj ids --write staff  # only one capability (a name, or a path to a spec file or folder)
sj ids prefixes     # suggest a short ID prefix per capability; --write adds them to specjutsu.toml
sj ids reserve add-login AUTH 3  # hold 3 unused AUTH numbers for a change, across worktrees
sj ids release add-login     # give back what a change still holds
sj ids rebase --base origin/main  # renumber IDs this branch took that main took too; --dry-run lists them
sj spec new add-oauth-login  # scaffold a change; prints the next free ID per prefix
sj spec list        # open changes: tasks done, scenarios added or modified
sj spec show AUTH-003   # one scenario, change or capability; a scenario with its tests and evidence
sj spec validate    # spec format, delta structure, every new task names its scenarios
sj spec check add-oauth-login    # uncovered scenarios, unknown IDs, open questions
sj spec approve add-oauth-login  # record the scenarios the user agreed to; verify and the gate report later edits
sj spec archive add-oauth-login  # merge the deltas into specs/, move to changes/archive/
sj spec archive --all-done       # archive every change whose tasks are all done, together
sj spec infer tests/refunds.rs   # existing tests: draft a [keep] scenario per untraced test; --write makes a change
sj status           # each open change: tasks, scenario evidence, the next task
sj status --worktrees  # every worktree's open changes, and where they would collide
sj view             # one-screen dashboard: capabilities, open changes, evidence totals
sj next             # the next task: its scenarios, changed files, test commands
sj watch            # live feed of the agent's work, with out-of-scope and stuck warnings, for steering while it runs
sj task done add-oauth-login 2.1  # check the box (strict mode needs red-before-green); also 1.1-1.7, 1.1 2.3, all
sj verify           # before a PR: what the gate checks, without red-on-base; reuses passing runs of an unchanged tree (--fresh re-runs)
sj init --agents claude  # install the Claude Code adapter: CLAUDE.md block, skills, hooks
sj init --agents auto    # install for every agent the repo already has files for
sj update           # regenerate installed adapters; hand-edited files are kept
sj update --dry-run # print what update would write, keep or remove; change nothing
sj completions zsh  # print a shell completion script (bash, zsh, fish, powershell, elvish)
sj import speckit   # preview converting Spec Kit's specs/NNN-*/ features; --write converts, --specs <dir> reads another folder, --history imports new ones as finished, --write --baseline also records the untested debt
sj migrate --from openspec --diff  # preview replacing OpenSpec, with each file's diff
sj migrate --undo   # put back what the last sj migrate --write changed
```

When a program that reads `sj`'s output closes the pipe while `sj` is still printing, as
`sj doctor | head -1` can, `sj` stops with no message and exits 141, on Linux, macOS and
Windows. That is the code a shell reports for `git` or `cat` in the same place, and it is
never a pass: under `pipefail`, a cut-off `sj gate` still fails the step. Only `--help` and
`--version` end with 0 there.

## How tracing works

Give every scenario a stable ID:

```markdown
#### Scenario: AUTH-003 Reject expired token
- **WHEN** the client calls GET /me with a token issued 25 hours ago
- **THEN** the response is 401 with code TOKEN_EXPIRED
```

Reference it from a test, by name or by comment:

```rust
#[test]
fn auth_003_rejects_expired_token() { /* ... */ }

// spec: AUTH-003
#[test]
fn rejects_expired() { /* ... */ }
```

In vitest, Jest and Playwright, put the ID in the test title, in an enclosing
`describe` title (it then covers every test inside), or in a `// spec:` comment:

```ts
it("AUTH-003 rejects expired token", () => { /* ... */ })

describe("AUTH-004 refresh", () => {
  it("issues a new token", () => { /* ... */ })
})

// spec: CHAT-002, CHAT-003
test("sends a message", async ({ page }) => { /* ... */ })
```

In pytest, use the function name, a marker, or a `# spec:` comment above the
function or its `Test*` class:

```python
def test_inv_002_removes_item(): ...

# spec: INV-003
class TestDiff:
    @pytest.mark.spec("INV-004")
    def test_added(self): ...
```

`sj trace` reports which scenarios are covered, which have no test, and which
tests point at scenarios that no longer exist. It finds test files through each
suite in `specjutsu.toml` (see [The project file](#the-project-file)), so each
test in `--json` carries its `package` and `suite`, `skipped` for
`.skip`/`.todo`/`.fixme`, `@pytest.mark.skip` and Rust `#[ignore]`, and `property`
for a proptest, Hypothesis or fast-check test (see
[Property scenarios](#property-scenarios)). A package with source files but
no suite gets a `warn    no test suite: <path>` line. Titles built at runtime
(variables, `${}` templates) are not read. Use a `// spec:` comment for those.

A test file with bytes that aren't UTF-8, such as a Latin-1 `é` in a comment, is read like any
other. One in UTF-16 isn't: no test is found in it. When a test file is there but can't be read (no
permission, or another program holds it on Windows), every command that looks for tests stops with
exit 2 and names it, as `cannot read tests/math.test.ts: …`. It never takes such a file for one
with no tests. In a Cargo project `sj test` does so for any `.rs` file. Three only report it:
`sj watch` prints the error and goes on, `sj migrate --write`, which looks for tests once its work is
done, prints a warning, and the pre-edit and git hooks add it to the reasons when they
hold a change back.

### Tests in other languages

A `junit` suite (see [Test runs](#test-runs-and-the-evidence-ledger)) can hold tests in
any language. Rust, JS/TS and Python files in it keep their own readers; every other file
(Go, Ruby, Kotlin, Java, C#, Swift, Lua, …) is read by a generic reader:

- **Tests** are the lines the suite's `test_pattern` matches, each named by the pattern's
  capture group. Without one, the default matches `func`, `fun`, `def`, `fn` and
  `function` declarations, also after a Go receiver (`func (s *RefundSuite) TestVoid()`)
  and after annotations on the same line (`@Test fun refundsFive()`). A comment line is
  never a test.
- **Links** come from a `spec: ID` comment written with any line-comment marker (`//`,
  `#`, `--`, `;`), or from IDs in the test's name: an ID written as is
  (`it "PAY-004 refunds the charge"`), or a run of capitals closing a `_`-separated
  segment followed by a number segment, so `TestPAY_005_partial` and `Test_PAY_005_x`
  give PAY-005. Lowercase segments give no ID (`test_refund_2`, `helper_v_2`), and
  neither does `test_PAY-004`.
- **A match with no ID is not a test.** The default pattern also matches helpers, so
  only matches that carry an ID are listed. Unlinked tests in these languages don't show
  in `sj trace`, and `sj spec infer` can't draft from them.
- **A `spec:` comment links the next test** only across blank lines, comment lines and
  lines that hold nothing but annotations: `@name` with optional arguments, `[…]` or
  `#[…]`, several on a line, with an optional trailing comment. Brackets inside quotes
  don't count. Any other line between them breaks the link.
- **A test's body** runs from its line to the line before the next declaration, or to the
  end of the file, leaving out blank, comment and annotation lines at its end. A declaration
  is a line the suite's pattern matches, a line the default pattern matches, or one it
  matches once leading modifiers (`public`, `private`, `protected`, `internal`, `static`,
  `final`, `open`, `override`, `suspend`, `async`, `inline`, `export`, `local`) are dropped, so a
  `private fun` or `def` helper after a test is not part of it. Only lines the suite's
  pattern matches can be tests. A named function nested inside a test is a declaration too,
  so it ends the body.
  `sj audit` counts its assertions there, calls to same-file helpers included (see
  [Works without specs](#works-without-specs-sj-audit)).

```go
// spec: PAY-001
// refunds the whole charge
func TestRefund(t *testing.T) { /* ... */ }

func TestPAY_005_partial(t *testing.T) { /* ... */ }
```

```ruby
# spec: PAY-002
def test_refund
```

```kotlin
// spec: PAY-006
@Test
@DisplayName("refunds twice")
fun refundsTwice() { /* ... */ }
```

A broken link raises no error; the scenario just shows as a gap. Watch for:

- **A multi-line block comment** (KDoc and Javadoc included) between the `spec:` line and
  the test. Put the `spec:` line directly above the test or its annotations.
- **An annotated declaration the pattern misses**, such as
  ``@Test fun `refunds five`()``, `@Test private fun refundsFive()` or
  `#[Test] public function refundsFive()`. It breaks the link, and its lines count as the
  body of the test above it. Set a `test_pattern` that matches it.
- **Elixir's `@tag :slow`** between the comment and the test is not an annotation by this
  rule, so it breaks the link too. Put the `spec:` line below it.

When the default doesn't fit a language's test syntax, set `test_pattern` on the suite: a
regular expression with exactly one capture group, the test's name. It is only for `junit`
suites. Loading the config fails when it doesn't compile, has another number of capture
groups, or is set on another runner, so every command exits 2 and `sj doctor` prints, for
example, ``specjutsu.toml: package go/sdk: junit suite: `test_pattern` needs exactly one capture group``.
Write it as a TOML literal string (single quotes) so backslashes stay as they are:

```toml
# C# (xUnit, NUnit, MSTest): public void X() and public async Task X()
[[package.suite]]
runner = "junit"
tests = ["cs/**/*Tests.cs"]
command = "dotnet test --logger junit"
report = "TestResults/results.xml"
test_pattern = '^\s*(?:\[[^\]]*\]\s*)*public\s+(?:async\s+)?(?:void|Task)\s+(\w+)\s*\('

# RSpec: it "PAY-003 refunds the charge" do
[[package.suite]]
runner = "junit"
tests = ["rb/spec/**/*_spec.rb"]
command = "bundle exec rspec --format RspecJunitFormatter --out rspec.xml"
report = "rspec.xml"
test_pattern = '^\s*it\s+"([^"]+)"'

# JUnit-style Java: void refundsFive(), also after @Test on the same line
[[package.suite]]
runner = "junit"
tests = ["java/src/test/**/*.java"]
command = "mvn test"
report = "target/surefire-reports/TEST-RefundTest.xml"
test_pattern = '^\s*(?:@\w+(?:\([^)]*\))?\s+)*(?:public\s+|protected\s+)?void\s+(\w+)\s*\('
```

With the RSpec pattern the test is named by its title, so `it "PAY-003 refunds the charge"`
links PAY-003 with no comment. Tests are found in source: when `sj test` runs the suite, a
report case named after a test records that test's result when the report gives no file,
such as a Go case with classname `example.com/pay` and name `TestRefund`. Linking a test from the names in a JUnit report
alone is not supported; a test the reader doesn't find links nothing.

### Trace baseline

A project that adopts specjutsu late may have thousands of scenarios without
tests. `sj trace --write-baseline` records today's gaps and orphans in
`<spec_root>/trace-baseline.txt`, one sorted entry per line, and replaces any
earlier baseline:

```
$ sj trace --write-baseline
baseline: 3 entries → ./specjutsu/trace-baseline.txt
$ cat specjutsu/trace-baseline.txt
gap AUTH-002
gap AUTH-005
orphan AUTH-009 tests/auth.rs auth_009_old
```

An orphan is keyed by its ID, test file and test name, so a new test that reuses a
baselined unknown ID is still new. Test file paths with spaces aren't supported: such
an orphan never matches its baseline line, so it always counts as new.

With a baseline, `sj trace` prints a line only for entries it doesn't list, and the
summary counts the known ones in parentheses:

```
$ sj trace --strict
trace: 2 mapped, 2 gaps (1 known), 1 orphan (1 known), 1 without ID
gap     AUTH-006 Expired  (specjutsu/specs/auth/spec.md:23)
stale gap AUTH-002 (remove from trace-baseline.txt)
no-id   Ships binaries  (specjutsu/specs/distribution/spec.md:11)
```

A **stale** entry is one that is no longer a gap or orphan, here because AUTH-002
gained a test. `--strict` exits 1 only for entries the baseline doesn't list and for
stale entries, so CI notices both new debt and lines left behind; known entries
alone pass.
`sj trace --write-baseline` drops stale entries. In `--json`, every gap and orphan
carries `"known": true` or `false`, and a `stale` array lists stale entries as their
baseline lines (`["gap AUTH-002"]`). See
[Adopting a baseline](#adopting-a-baseline) for the gate's side.

## How the gate works

`sj gate --base origin/main` fails a change when an added, modified or newly
implemented scenario has no test, a test fails, or a test points at a missing
scenario that the base branch's [baseline](#adopting-a-baseline) doesn't list.
Its core check is **red-on-base**: it checks out the base commit,
overlays only the change's test files, and requires each new test to fail
there. It does this for every suite in `specjutsu.toml`: Cargo `tests/` files, including
modules of a test target (`tests/it/auth.rs` under `tests/it/main.rs`), and
for other runners every changed file matching the suite's `tests` or `support`
globs, so a co-located `auth.test.ts` runs against the base `auth.ts`. A test that passes on the old code didn't drive the change. Refactors and
chores declare an exemption with a reason (`Exempt: refactor — <why>` in the
change's `proposal.md`, or a commit trailer `Specjutsu-Exempt: refactor — <why>` for
changes without a change folder). The exemption still counts after `sj spec archive` moves
the proposal to `changes/archive/`, as long as the branch touched that archived folder. The
kinds are `refactor`, `docs`, `config`, `chore` and `spike`; `sj gate --help` lists them, and an unknown kind fails as
``unknown exemption `<kind>` (kinds: …)``. An exempted change that edits source still has to pass
the full test suite.

A test in a module of a Cargo test target runs on base with that target (`--test it`).
If a module doesn't compile there, its own tests are `red:compile` and the other modules
still run. A test is `unverifiable` instead when nothing shows it fails on the old code:
its build breaks only because of another module or a shared helper, `main.rs` doesn't
compile, or the test target doesn't exist on base.

At head the gate runs `cargo test --workspace` once. A linked Cargo test in a file a test target
builds, whose function name another function shares, then has its own test target run again, so
such tests run twice and a namesake's result never stands for them. Other linked tests, such as a
unit test in `src/` or a test in a shared module under `tests/`, are still looked up by name.

A test with a shared name can be `not-run` although `cargo test --workspace` shows it passing:
when it needs a feature that another workspace member turns on, when it is in an inline module `m`
next to `m.rs` or `m/mod.rs`, or when its file is mounted with `#[path]`. Give it a name of its
own. On base, a file module's test doesn't stand in for the test of the same name in the target's
own file.

The gate fails closed. Any changed file counts as source, so it needs a scenario or an exemption,
unless it is a test, a spec, documentation or media (`*.md`, `*.txt`, images), repository metadata
(`.github/`, `.gitignore`, `LICENSE`), tool configuration (`specjutsu.toml` and the root agent
folders `.claude/`, `.agents/`, `.agent/`, `.codex/`, `.cursor/`, `.gemini/`, `.kiro/`,
`.windsurf/`, `.clinerules/`), specjutsu's own files (the root `.specjutsu/ledger/` and
`.specjutsu/coverage-map.json`, even when they aren't gitignored), a manifest or lockfile
(`Cargo.toml`, `package.json`, `pyproject.toml`, …), or, with a [`[shared]` table](#shared-specs),
the shared submodule's commit (the pin) and `.gitmodules`. Files that hold no behaviour a scenario
could check, such as infrastructure as code, generated files and build configuration, go in a
top-level `non_source` list in `specjutsu.toml`:

```toml
non_source = ["sst.config.ts", "**/sst-env.d.ts", "**/Dockerfile", "infra/**"]
```

`sj adopt` fills this list for the infrastructure and container tools it detects (see
[The project file](#the-project-file)); add or remove globs by hand
afterwards.

The gate, `sj verify` and the PR comment list the changed files these globs left
out, as `info    excluded 3 files by non_source: …` (`file` when there is one), so
the list never hides a change silently; `--json` lists them under `excluded` (left
out when empty), and the PR comment shows the line under **Info**. Files that would be
skipped anyway (built-in rules, suite test and support globs, or outside a package's
`sources`) aren't listed. A new
or edited scenario without an ID fails as `unidentified`, followed by
`fix: give the scenario an ID in its heading; sj ids --write does it for this project's own specs`.
Existing scenarios without IDs are counted in one warning. A scenario with an ID, of an open change,
that no task names fails as `uncovered`; see [Scenarios no task names](#scenarios-no-task-names). A scenario ID the branch adds that the base branch's tip
already uses for another scenario fails as
`id-taken MATH-002 (main: openspec/specs/math/spec.md:15 Subtracts)`, and an ID the head tree has
twice (after merging base into such a branch) as `duplicate-id`. Both come with
`fix: renumber MATH-002 to MATH-003: run sj ids rebase --base main`, naming the next ID free on both
sides (and past every [shared](#shared-specs) ID). A local scenario that reuses a shared ID is also
`duplicate-id`, with a by-hand fix line unless it is new in an open change (see **Read only** under
[Shared specs](#shared-specs)). Several clashes of one prefix get distinct IDs, the ones
`sj ids rebase` gives them (see [Parallel branches took the same
ID](#parallel-branches-took-the-same-id)). `sj verify` reports them too, against the base tip as of
the last fetch. With no test suite configured (no `specjutsu.toml` suites and no root `Cargo.toml`),
the gate exits 2 and suggests `sj adopt` instead of passing changes it can't test.

When git can't read a base file the gate needs, because its object is missing or corrupt, the
gate exits 2 and names the file, as `reading <commit>:specjutsu.toml failed: …`. It never
takes such a file for one the base doesn't have. `sj verify`, `sj audit` and
`sj ids rebase` do the same. A git submodule counts as absent when they read the base, even
when a suite's `tests` glob matches its path: its files belong to another repository. The one
exception is the specs of the [`[shared]`](#shared-specs) submodule, which the gate and
`sj verify` read from the commit the base records for it.

A source change with no scenario and no exemption fails as `unspecified change`,
followed by its fix:

```text
fail    unspecified change: src/lib.rs
        fix: add or change a scenario for these files, or exempt the change with the commit trailer `Specjutsu-Exempt: <kind> — <why>` (or `Exempt: <kind> — <why>` in its proposal.md); kinds: refactor, docs, config, chore, spike; or, for files with no behaviour to test (infrastructure, generated or build files), list them in non_source in specjutsu.toml
```

`sj verify` prints the same fix, and the PR comment shows it under **Other problems**.

A base checkout has no installed dependencies, so a suite that needs them declares
`setup`. The gate runs it once in the base package directory before that suite's
base run, and a failing setup exits 2 with its last 20 lines. In a workspace (a
`pnpm-workspace.yaml`, a `package.json` with `workspaces`, or a `pyproject.toml` with
`[tool.uv.workspace]` next to the lockfile), one of the lockfile installs below runs
once at the workspace root instead, however many member suites declare it. Any other
command runs once per package. A suite whose base run
writes no report at all, because its runner couldn't start, also exits 2 rather than
counting as red. `sj adopt` writes `setup` from the nearest lockfile (`pnpm install
--frozen-lockfile`, `npm ci`, `yarn install --frozen-lockfile`, `bun install
--frozen-lockfile`, `uv sync --frozen`) and notes suites it found none for. A suite that can't run
on old code at all, such as end-to-end tests against a deployed API, says so (a `cargo` suite
takes `skip` too):

```toml
[[package.suite]]
runner = "vitest"
tests = ["apps/api/src/**/*.test.ts"]
setup = "pnpm install --frozen-lockfile"
support = ["apps/api/test/fixtures/**"]

[[package.suite]]
runner = "playwright"
tests = ["apps/app/e2e/**"]
red_on_base = "skip"
reason = "needs staging API"
```

A package can have several suites of one runner, such as end-to-end tests against a deployed
API beside ones that run anywhere. Each test [follows the suite whose globs matched its
file](#suites-of-one-runner), so give each suite its own settings.

A new test in a skipped suite fails as `unverifiable CHAT-002 sends a message
(needs staging API)` unless the gate runs with `--allow-unverifiable` or the suite
accepts such tests. Its head run is never skipped. A test file that fails to load on
base, for example because it imports a function that doesn't exist yet, counts as
`red:compile`.

If your CI can run a skipped suite on the pull request but never on the old code, set
`allow_unverifiable = true` beside `red_on_base = "skip"`:

```toml
[[package.suite]]
runner = "playwright"
tests = ["apps/app/e2e/**"]
red_on_base = "skip"
reason = "needs staging API"
allow_unverifiable = true
```

The gate then lists the suite's `unverifiable` lines as warnings. The tests must still run
and pass on the pull request. The key is refused on a suite that isn't `skip` and on a `cargo`
suite. It covers the tests of the suite that sets it, so a second `playwright` suite in the
package needs its own.

A test that is accepted as unverifiable, by this setting or by `--allow-unverifiable`, never
ran on the old code, so it proves nothing there. A scenario with one is never `green:keep` or
`green:linked`. Unless another of its tests is red on base, it isn't listed in `proven`: the
PR comment shows its evidence as `unverifiable`, and a passing run counts it, as in
`gate: pass — no scenario proven; 1 unverifiable` or, when another scenario is proven,
`gate: pass — 1 scenario proven (1 red:assert); 1 unverifiable`.

A pull request can't switch this on for itself without saying so. The gate honours the
setting for a package's suites of a runner only when all of these hold:

- the change adds no test glob to that package's suites of the runner;
- every test glob of an accepting suite (one with the setting) is a test glob of an accepting
  suite of that package and runner at the merge base, so the merge base already has the
  setting;
- every test file the change's `specjutsu.toml` puts in an accepting suite is in an accepting
  one by the merge base's `specjutsu.toml` too.

A suite without `tests` counts as having its runner's default glob, which is compared only with
the default globs on the merge base. Playwright's comes from `testDir` in the package's
`playwright.config`, and each side reads its own, following a symbolic link: changing
`testDir` under an accepting suite adds a test glob, and so does writing the default out as
`tests`. The merge base can't follow a link that leaves the repository or goes into a
submodule, and uses `e2e` there, so give such a suite `tests`. A Windows checkout with
`core.symlinks=false` writes a linked config as a text file, so a local run there can report
the line on an unchanged config.

When one of these conditions fails, none of those suites is honoured, and the gate reports
`allow-unverifiable-added <package>:<runner>`, which `--allow-unverifiable` doesn't excuse, and
`sj verify` reports the same line by the same rule. The setting changes nothing else in `sj
verify`, which still wants a red run of each new test: record it with `sj test <ID>` where the
suite can run. To turn it on for a suite, to add a glob, or to move test files into an
accepting suite, declare a `config` exemption, such as the commit trailer `Specjutsu-Exempt:
config — browser tests need staging`; the line is then a warning. Older `sj` releases refuse a
`specjutsu.toml` with this key, so upgrade everyone, CI included, before you add it.

Infrastructure scenarios rarely need a skipped suite. A scenario about deployed
resources ("the uploads bucket blocks all public access") is proven by the synthesized
template, which runs against base code like any other test: load the stack with CDK's
`Template.fromStack` and assert with `hasResourceProperties`, or run `terraform plan`
inside the test and assert on `terraform show -json`. Assert the properties the scenario
names rather than snapshot the whole template. Keep `red_on_base = "skip"` for behaviour
only a live deployment shows. Run `sj test <ID>` where that deployment is reachable:
record red against it before the change, deploy, then record green, so strict mode has a
red and a green run to accept. A connection error is not a red. The `sj-apply` skill's
`writing-good-tests.md` gives both examples.

A test can also fail to load on base because it imports a test helper the change
added or modified but the gate didn't overlay. That shows nothing about the old code, so the
gate fails it as `not-overlaid STAFF-073 lists admins (apps/api/src/testing/admin.ts;
add it to the suite's support globs)` instead. The gate checks the files the change
added or modified under a helper folder (`testing`, `test-utils`, `test-helpers`,
`testutils`, `fixtures`, `__fixtures__`, `mocks` or `__mocks__`) that weren't overlaid,
and looks for each one in the base failure message, by its path from the repository, the
package or the test's folder, with or without its extension, with `\` or `/` as the
separator. A helper base already has counts too, such as an edited `testing/index.ts`
whose new export the base run reports as `does not provide an export named 'makeAdmin'`. Only
non-Cargo suites report failure messages, so Cargo tests are never `not-overlaid`.
A new source module that base can't load stays `red:compile`. Declare helpers
outside these folders in `support` by hand.

A suite that wants no compile red at all sets `red_on_base = "assert"` (it takes no
`reason`, and works for Cargo suites too). There only an assertion failure on base
counts, and a test that fails to compile or load fails as `compile-red AUTH-004
rejects expired token (suite requires an assertion failure on base)`. A
`not-overlaid` failure is reported first, before the `[keep]` checks, and both come
before `compile-red`.

A scenario that already existed but gains its first test in the change is
**implemented**, and is gated like an added one, with one exception: when its tests
pass on base and at head, the behaviour predates the change and the test only links
to it. The gate passes it as `green:linked` instead of failing it as
`green-on-base`, unless one of them is [accepted as unverifiable](#how-the-gate-works).
`--json` lists it in `proven` with `"red": "green:linked"`, and
`--format markdown` lists it under **Linked existing behaviour**, and the pass line
counts it, as in `gate: pass — 1 scenario proven (1 green:linked)`. When one of its
tests fails on base, that failure proves it instead, and its other tests may pass there.
An implemented scenario whose tests all pass on base never counts as specifying a source
change, even when a test then fails at head, so a change that also edits source still
needs a scenario that is red on base, or an exemption, or it fails as
`unspecified change`. A scenario that is
[unfinished on the merge base](#scenarios-merged-ahead-of-their-code) and that the change takes
on is added or modified instead, so it gets no `green:linked`.

A test must also **keep proving what it proved when it was committed**. For each added
or modified scenario, the gate finds the last commit on the branch whose subject is
`test(<IDs>)` naming it. If the scenario's test or support files have changed since, it
runs that commit's version of the tests against head's code:

- they pass: nothing to report, so renames, formatting and added assertions are fine
- they fail, or crash: `fail    test-weakened TXT-002`, naming the test and the commit
- they no longer compile or load: `fail    test-changed TXT-002`. If the change to the test
  is meant, such as a renamed function, commit it as `test(TXT-002): …`
- they can't be run at all (no report, a failing `setup`), or a module test binary ends before
  reporting (an abort, so it isn't known which test did it): the gate exits 2, naming
  `test-drift`, the scenario and the test target

A `test(<ID>)` commit may change a test on purpose, for example after a review finding. When
it edits an existing test after the scenario's `feat` commit, the gate passes and prints
`warn    test-edited TXT-002 after its code, in 1a2b3c4 test(TXT-002): accept underscores`,
so the reviewer can read that commit. Changes that came in by merging the base branch don't
count: the gate replays the `test(<ID>)` commit's files with the base's later changes to them
merged in, byte for byte, so a test file the base also edited (a renamed helper, say) is replayed
as merged, and a file that then matches head's doesn't count as changed. If that merge conflicts,
or the file is a link or a binary file both sides changed differently, the commit's
file is replayed as it is. A submodule isn't replayed (the temporary checkouts get a copy of
the [`[shared]`](#shared-specs) folder as head has it), and moving one is no edit to a test.
A merged file is written in working-tree form, with `.gitattributes` line endings and filters applied. A Rust test inside a source file can't be replayed; when its file changed
since the red commit, the gate prints
`warn    test-unchecked TXT-002 txt_002_slugifies_a_greeting (inline in src/lib.rs, not replayed)`.
Not checked this way: a branch without `test(<ID>)` commits, a change with a
`refactor` or `spike` exemption, `red_on_base = "skip"` suites, and a weakening folded into the red commit by rewriting history.

The replayed tests run with the gate's own environment plus the suite's `env` (for Cargo, the
`env` of all `cargo` suites), so a test that doesn't set or clear a variable the code reads can
pass on your machine and fail on CI. When the run has `CI` or `GITHUB_ACTIONS` set to `true`, the
`test-weakened` fix line names them. To reproduce it, set the same variables locally, such as
`GITHUB_ACTIONS=true sj gate --base origin/main`, and fix the test so it sets or clears what it
depends on.

If that fix to the test or its harness is already committed, the last `test(<ID>)` commit still
has the old harness. An empty commit takes its place, so nothing is replayed, and no
comment-only edit is needed:

```bash
git commit --allow-empty -m "test(TXT-002): red"
```

This gives up the check: the earlier commit's test is no longer run on head's code, so use it
only when what the test asserts hasn't changed. The gate still lists edits made in or after the
scenario's first `feat(<ID>)` commit as `test-edited`; an earlier edit, or any edit when there
is no `feat(<ID>)` commit, isn't listed.

A **modified** scenario can keep tests that still pass on base, as long as the change
left them alone. When a reworded scenario's behaviour only partly changes, its new or
edited test fails on base and its old tests may still pass there. The gate accepts such
an old test when it is **untouched**: base links a test to the same scenario with the same
text, including the attributes and decorators directly above it, ignoring whitespace,
comments above it and the test's name. So a renamed test is untouched, and one with an
extra assertion or new `@pytest.mark.parametrize` values is not. At least one other test
of the scenario, not untouched, must be red on base. The gate lists each accepted test as
`info    green-on-base AUTH-005 auth_005_refreshes (untouched; AUTH-005 is proven by
auth_005_rejects_expired)`. Everything else still fails as `green-on-base`: an edited
or newly linked test that passes on base, a modified scenario whose tests all pass on
base, and any test of an added scenario that passes on base.

Each `green-on-base` failure has a `fix:` line, and the PR comment shows the same sentence:

```text
fail    green-on-base MATH-002 math_002_muls
        fix: the test passes on the base code: make it check the new behaviour, or mark MATH-002 [keep] if its behaviour is unchanged
```

A change whose scenarios differ from its `approval` fails as `spec-changed`, with the
`mode` rules and lines of [Approving a change](#approving-a-change), whether it is open at
head or archived on the branch.

### Scenarios merged ahead of their code

A change's specs can reach the default branch before its code. Such a scenario is **unfinished
on the merge base** when, there:

- an open change adds it, or modifies it so that it differs from `specs/` (giving it only an ID
  doesn't count);
- no checked task of that change names it; and
- the change isn't finished: its `tasks.md` is missing, holds no task or holds an unchecked one.

An unfinished scenario is also **waiting for its code** when an unchecked task there names its
ID. Only the local spec root's changes can hold one.

`sj gate`, `sj verify` and `sj drift` classify an unfinished scenario as **added** (when `specs/`
on the merge base lacks its ID) or **modified** once your branch takes it on:

- a task of that change that names it is checked;
- the branch archives that change, even with `sj spec archive --force`; or
- for a waiting scenario only, a test linked to it is new or edited since the merge base
  (renaming it, or reformatting its whitespace or the comments above it, doesn't count).

The first two apply whether or not a task on the merge base named the scenario, so you can name
its ID, do the work and tick the task in one branch. They apply too when the scenario had no ID
there and your branch gives it one: it is matched by its name and steps, which must be unchanged
and not in `specs/` on the merge base. An archive takes such a scenario on only under an ID that
`specs/` has at head. Another open change's scenario with the same name and steps is not taken
on with it.

Its tests must then fail on base: one that passes there is `green-on-base`, never
`green:linked`, and with no test at all it is `untested`. The exception is a modified one: an
old test the change left untouched may pass on base when another of its tests is red there. A
modified one whose tests didn't change is also `stale-test` in [`sj drift`](#spec-drift). Until
the branch takes it on, these three compare it between base and head like any other scenario, so
a pull request that leaves the change alone isn't classified as implementing it.

The edit hooks and [`sj task done`](#the-agent-loop-1) require a red run for a waiting scenario at
once, as for any added or modified one. For a scenario no task on the merge base named, they
judge it like any other until the task is ticked. From then on `sj verify` asks for the red run,
and when the ledger has only passing runs it says how to get one:

```text
unproven MATH-001 (no red run recorded)
        fix: run sj gate --base main to prove it on the base code, or mark it [keep] if its behaviour is unchanged
```

Once the branch archives a change, `sj verify` still checks its added and modified scenarios. It
finds them in `specs/` by ID, or by name and steps, and counts one as `[keep]` when the gate does.
`sj verify <change>` accepts the archived change's name. Verify doesn't check the change's other
scenarios, or a [shared scenario](#shared-specs) that only a task of an archived change names.
The gate still checks that shared one, and fails it when it has no test.

An untested scenario stays a `gap` warning, not a failure, when:

- it is in `specs/` and no open change holds it, such as a finished feature that
  [`sj import speckit`](#importing-spec-kit) wrote there, or an older archived change;
- a task checked on the merge base already names it;
- its change was finished on the merge base (at least one task, all checked), even if your
  branch archives it; or
- it is unfinished and your branch hasn't taken it on, as while its task is still open.

If the code is already on the default branch and only the box was left unchecked, a later pull
request that checks it, or archives the change, takes the scenario on, and its passing test is
`green-on-base`. Mark the scenario `[keep]` in its change, and approve the change again if it
was approved. The same goes for any unfinished scenario whose behaviour already exists.

### Scenarios no task names

A scenario of an open change that is already on the base branch is held to a test once your branch
[takes it on](#scenarios-merged-ahead-of-their-code), for example by ticking a task that names
it. A tick can't take on a scenario that no task names. So for each change open in your spec root
whose `tasks.md` has at least one task, the gate fails every scenario with an ID that no task
names, the list [`sj spec check`](#writing-and-archiving-changes) gives. This includes changes
already on the base branch:

```text
gate: fail — 1 problem
fail    uncovered AUTH-002 (add-login)
        fix: name AUTH-002 in a task of specjutsu/changes/add-login/tasks.md
warn    gap AUTH-001 Sign in
warn    gap AUTH-002 Wrong password
```

Once a task names the ID, an untested scenario stays a `gap` warning while that task is open, and
fails as `untested` when your branch ticks the task or archives the change. Naming, work and tick
can all be in one branch; nothing has to reach the base branch first.

- A scenario copied unchanged into a `## MODIFIED Requirements` block counts too: name it in a
  task, or mark it `[keep]`.
- Neither the [trace baseline](#adopting-a-baseline) nor the `legacy-tasks.txt` of a
  [Spec Kit import](#importing-spec-kit) excuses it.
- A change with no task, such as a proposal with no `tasks.md` yet, isn't reported.

It is a failure in `guided` and `strict` mode and a warning in `advisory`. To make it a warning
in every mode, add this to `specjutsu.toml`:

```toml
[gate]
uncovered = "warn"
```

The default is `"fail"`. Any other value is a config error,
`gate.uncovered must be "fail" or "warn"`. An older `sj` refuses a `specjutsu.toml` that has
this key, so upgrade everyone, CI included, before you add it.

### Finished changes that aren't archived

A change is finished when its `tasks.md` has at least one task and every task is checked. When
the branch finishes a change and leaves it under `changes/`, the gate fails, so the change can't
merge with its deltas missing from `specs/`:

```text
fail    unarchived add-login (2/2 tasks done)
        fix: once the final review approves, run sj spec archive add-login
```

When `specjutsu.toml` sets `spec_root = "openspec"` and `openspec/config.yaml` exists, the fix
line of `sj gate` and `sj verify` names OpenSpec's command first:
`once the final review approves, run openspec archive add-login (or sj spec archive add-login)`.

It is a failure in `guided` and `strict` mode and a warning in `advisory`. Small and bug changes
count too. The gate says nothing about a change that was already finished on the merge base, so
a leftover on the default branch doesn't fail unrelated pull requests; [`sj verify`](#the-agent-loop-1)
still warns about it. Expect the failure when you run the gate before the final review: the
red-on-base proof is recorded all the same.

If your team archives after the merge or in a separate pull request, make it a warning in
`specjutsu.toml`:

```toml
[gate]
unarchived = "warn"
```

The default is `"fail"`. Any other value is a config error,
`gate.unarchived must be "fail" or "warn"`. An older `sj` refuses a `specjutsu.toml` that has
`[gate]`, so upgrade everyone, CI included, before you add it.

When a package declares `sources`, only changed files matching them need a scenario,
and files elsewhere in that package don't. A top-level `non_source = ["infra/**"]`
adds globs to the built-in non-source list (see above).

### Adopting a baseline

The gate reads `<spec_root>/trace-baseline.txt` (see [Trace
baseline](#trace-baseline)) as it is on the merge base, not as the pull request
leaves it:

- **Known gaps collapse into one warning**, `known gaps: 2981 (trace-baseline.txt)`,
  instead of a `gap <ID>` line each.
- **Known orphans don't fail the gate.**
- **Changed scenarios are still gated.** An added, modified or newly implemented
  scenario needs its red-on-base test (or, for an implemented one, a
  `green:linked` pass) whether the baseline lists it or not.
- **Stale entries only warn**, as `stale gap AUTH-002`, so adding a test to an old
  scenario doesn't fail a pull request because of the baseline. Run
  `sj trace --strict` in CI to make someone remove the line.
- **Entries a change adds fail** as `baseline-added <entry>`, so a pull request
  can't hide its own orphans. With a `config` exemption they are honoured and listed
  as `baseline-added <entry>` warnings, for the reviewer to see.

So the first baseline needs a `config` exemption. It can land in its own commit, as
below, or in the commit of a Spec Kit import with
[`sj import speckit --write --baseline`](#importing-spec-kit) (there the gate still
fails `untested` for finished features):

```bash
sj trace --write-baseline
git add specjutsu/trace-baseline.txt
git commit -m "chore: adopt trace baseline" -m "Specjutsu-Exempt: config — adopt trace baseline"
```

Its gate run passes and lists what it adopted:

```
gate: pass — no changed scenarios to prove
warn    baseline-added gap AUTH-002
warn    baseline-added gap AUTH-005
warn    baseline-added orphan AUTH-009 tests/auth.rs auth_009_old
warn    known gaps: 2 (trace-baseline.txt)
warn    1 scenario without ID
exempt  config — adopt trace baseline
```

Without the trailer, each added entry fails as `baseline-added gap AUTH-002`, and so
on. Regenerating the baseline later, to drop stale entries, needs no exemption: only
added entries do.

## The GitHub Action

The Action is published on the GitHub Marketplace as
[specjutsu gate](https://github.com/marketplace/actions/specjutsu-gate), where you can also find its latest version.

`uses: nabour-labs/specjutsu@v0` installs a pinned `sj` release (checked against the
release's `SHA256SUMS`), runs `sj gate` against the pull request's base, writes the
result to the job summary and keeps one PR comment up to date. It runs on Linux,
macOS and Windows runners. The checkout needs `fetch-depth: 0` so the base commit is
there, and the job needs the toolchains your suites use (Rust, Node, uv) to run
tests on both sides.

Run the gate in the same job as your tests, with the same services and environment.
The gate runs the changed tests twice, on the base commit and on the PR, so the base
run needs the database and variables your tests need; in a separate job they aren't
there, and the base run fails as an environment error instead of proving anything:

```yaml
# .github/workflows/test.yml
on: pull_request
jobs:
  test:
    runs-on: ubuntu-latest
    permissions: { contents: read, pull-requests: write }
    services:
      postgres:
        image: postgres:16
        env: { POSTGRES_PASSWORD: postgres }
        ports: ["5432:5432"]
        options: >-
          --health-cmd pg_isready --health-interval 5s --health-timeout 5s --health-retries 10
    env:
      DATABASE_URL: postgres://postgres:postgres@localhost:5432/postgres
      NODE_ENV: test
    steps:
      - uses: actions/checkout@v4
        with: { fetch-depth: 0 }
      - uses: pnpm/action-setup@v4
      - uses: actions/setup-node@v4
        with: { node-version: 22, cache: pnpm }
      - run: pnpm install --frozen-lockfile
      - run: pnpm -r test
      - uses: nabour-labs/specjutsu@v0
```

`env:` at the job level reaches every step, the gate's base run included. Database
migrations your tests expect belong in the tests' own setup (a vitest `globalSetup`, a
pytest fixture) or in the suite's `setup` command, so they run on both sides.

| Input | Default | What it does |
| --- | --- | --- |
| `command` | `gate` | `audit` runs `sj audit --registry` instead, for repositories without specs |
| `version` | the release the action is tagged with | `sj` version to install |
| `base` | `origin/<PR base branch>` | ref to compare against |
| `comment` | `true` | post and update the PR comment; `false` writes only the job summary |
| `fail-on` | `gate` | `never` reports without failing the step, to try specjutsu without blocking merges |
| `badge` | `false` | on pushes to the default branch, publish `badge.json` to the `sj-badge` branch |
| `github-token` | `github.token` | token for the download, the comment and the badge push |

The comment needs `pull-requests: write`. On pull requests from forks the default
token is read-only, so the action warns and leaves the result in the job summary.
An environment error (gate exit 2) always fails the step.

The step log shows the same result as the comment, followed by one `::error` line per
failure with its fix, so the Actions log and the run's annotations name the cause
rather than only `exit code 1`.

The same output works in any CI: `sj gate --format markdown` prints the comment
body (at most 60,000 bytes, failures first, each problem with its fix), and
`sj gate --json` the data. `--annotations <file>` (on `sj gate` and `sj audit`) also
writes one GitHub workflow command `::error title=specjutsu gate::<failure>` per
failure to the file, with its fix on a second line, and leaves it empty when the
check passes.

### Spec coverage badge

`sj badge` writes a [shields.io endpoint](https://shields.io/badges/endpoint-badge)
file: scenarios in `specs/` with at least one test that isn't skipped, out of all of
them, coloured green from 90%, yellow from 70% and red below. Turn on `badge: true`
in a workflow that runs on pushes to the default branch with `contents: write`, then
add to your README:

```markdown
![specs](https://img.shields.io/endpoint?url=https://raw.githubusercontent.com/<owner>/<repo>/sj-badge/badge.json)
```

The badge says *tested*, not *proven*: red-before-green is checked per change by the
gate, not for the whole project at once.

## Works without specs: `sj audit`

`sj audit --base origin/main` compares the change's tests with the base and needs
no `specjutsu.toml` and no spec folder. Without a config it finds tests with
default globs (`*.rs` with `#[test]`, `*.test.ts`/`*.spec.js` and friends,
`test_*.py`/`*_test.py`); with one it uses each suite's globs. It reports:

| Finding | What happened | Severity |
| --- | --- | --- |
| `removed-test` | a test was deleted (a test moved or renamed with the same body is not) | fail |
| `skipped-test` | a skip marker was added: `#[ignore]`, `.skip`, `.todo`, `xit`, `@pytest.mark.skip`, `pytest.skip(` … (a `pytest.skip(` in a `#` comment doesn't count) | fail |
| `focused-test` | a focus marker was added (`.only`, `fit`, `fdescribe`); reported once per `describe` | fail |
| `weakened-test` | a test, or a same-file assertion helper, has fewer assertions than on base, e.g. `(5 → 2 assertions)` | fail |
| `assertion-free-test` | a new test asserts nothing | fail |
| `rewritten-expectation` | an expected literal changed in a change that also edits source, e.g. `108 → 110` | warn |
| `unknown-package` | with `--registry`: an added dependency doesn't exist on crates.io, npm or PyPI | fail |
| `new-package` | with `--registry`: an added dependency was first published under 30 days ago | warn |

A test file or manifest with bytes that aren't UTF-8, such as a Latin-1 `é` in a comment, is
compared like any other, on the base and on the branch. A test file in UTF-16 isn't: no test is
found in it. A test file the branch changed that can't be read, or with `--registry` such a manifest,
stops the audit with exit 2 and an error that names it. Other files that can't be read don't.

Assertions are counted per language: `assert*!`, `prop_assert*!`, `panic!` and
`#[should_panic]` in Rust; `expect(` and `assert(` in JS/TS; `assert`, `pytest.raises` and
`self.assert*` in Python. Comments don't count in these languages: `//` and `/* */` in Rust
and JS/TS and `#` in Python, on their own line or after code, so commenting an assertion out
weakens the test. A `//` or `#` inside a string (`"http://x"`, `"#1"`) doesn't start a
comment; an assertion inside a string literal still counts. In Rust, a line inside a
string literal (normal, raw or byte) or a `/* … */` block comment never starts a test or
marks one skipped: a fixture or a commented-out block holding `#[test]` and `fn x() {}` is
not read as a test, and a `fn` in a string or comment is never a same-file helper. In a test the
[generic reader](#tests-in-other-languages)
found (Go, Ruby, Kotlin, Java, Swift, …), each `expect`, `assert*` and `should*` word
counts, and so does each Go `t.Error`, `t.Errorf`, `t.Fatal`, `t.Fatalf`, `t.Fail` and
`t.FailNow` call. The test's own name doesn't count (`fun shouldRefund()` is not an
assertion), and neither do comment lines (`//`, `#`, `--`, `;`), except that a `#` line is
code in Swift, so `#expect(refund(5) == 5)` counts, and a line starting with `#[` is
always code. The words are matched case-sensitively, so testify's `require.Equal`, xUnit's
`Assert.Equal` and XCTest's `XCTAssertEqual` are not counted; list them, and any other
assertion helper, in `[audit] assert_helpers`:

```toml
[audit]
assert_helpers = ["require.Equal", "require.NoError", "Assert.Equal", "XCTAssertEqual"]
```

A test may also assert through a helper defined in its own file, such as
`fn check(got: u32, want: u32) { assert_eq!(got, want); }`: each call to a function in the
same file that asserts, directly or through another such function, counts as one assertion
(Rust `fn`, Python `def` and `self.<name>(` calls, JS/TS `function` and `const name = (…) =>`).
So dropping a call, or commenting it out, weakens the test. A helper that loses assertions is reported once, as
`weakened-test <file> › <helper>`, not once per test that calls it. If a helper's definition
is removed, its callers lose those calls. A moved or renamed test is compared with the base
test that has the same body. A helper that moves to another file (a renamed file, or a
helper moved into another test file) is compared with the base helper of the same name
that left its file, so `weakened-test <new file> › <helper>` reports a partial loss there
too; a helper that loses every assertion on the way is reported on its callers instead.
A file git sees as renamed is compared with its own old file's helper alone, so moving many
files at once (such as `tests/*.rs` into `tests/it/`) doesn't set their same-named helpers
against each other.

The same holds in a test the [generic reader](#tests-in-other-languages) found, where a
helper is any other declaration in the same file (see the body rule above): Go's
`func TestRefund(t *testing.T) { checkRefund(t, 5) }` counts one assertion when
`func checkRefund(t *testing.T, n int)` calls `t.Errorf`. A call is found as `name(`, so a
Ruby helper called without parentheses (`check_refund 5`) is not counted, and neither is a
method call after a `.` (`s.checkRefund(t, 5)`).

In every language, helpers in other files are not followed; list them
in `specjutsu.toml`:

```toml
[audit]
assert_helpers = ["assert_snapshot", "expect_json"]
```

In a test the generic reader found, watch for:

- **A named function nested inside a test**, such as a Kotlin local `fun setup() = 5`. It is a
  declaration, so it ends the test's body: assertions after it don't count for the
  test, which can then be `assertion-free-test`. Move the function out of the test, or
  use a lambda (`val setup = { 5 }`).
- **The last test in a file runs to the end of the file**, so code after it that the
  pattern doesn't match (a class or object holding assertions) counts as its body.
- **Go's `panic(...)`** is not an assertion. A test that only panics is
  `assertion-free-test`; list `panic` in `[audit] assert_helpers` to count it.

Each failure is followed by how to fix it. For a removed, skipped or weakened test,
the next line is a trailer you can paste:

```text
audit: fail — 1 problem
fail    removed-test tests/test_export.py › test_legacy_export
        fix: restore the test, or allow the removal with a `Specjutsu-Allow:` trailer and a reason
        Specjutsu-Allow: removed-test tests/test_export.py › test_legacy_export — <reason>
```

When a finding is intended, for example a test deleted because its requirement was
reversed, put that trailer in a commit message on the branch and replace `<reason>`.
The audit then lists the finding as `allowed` instead of failing:

```text
Specjutsu-Allow: removed-test tests/test_export.py › test_legacy_export — legacy export removed in #212
```

A trailer that still says `<reason>`, or has no reason, fails as `allow without reason`.

A test can also lose an assertion because the spec asked for it: a MODIFIED scenario drops or
narrows a THEN clause, so its test checks less than before. Approving that scenario
(`sj spec approve`) is your OK for exactly one trailer. `sj-apply`'s test-writer puts
`Specjutsu-Allow: weakened-test <file> › <test> — <reason>` in the red commit (for a `[keep]`
scenario, in the commit that updates its test), with a reason naming where the clause went:
another scenario's ID, or removed. It names the trailer in its `DONE` report. The task
reviewer accepts that trailer and still flags any other weaker assertion, and `sj-verify`
takes the approval as the OK for that trailer only. Any other lost assertion is weakening:
the test-writer reports `BLOCKED` instead of allowing it.
In `--json`, each finding carries `hint` and, where a trailer applies, `allow`; the
gate's JSON has the same pair under `fixes`, keyed by the failure or warning line (where
`unspecified change` also carries its fix).

`--registry` is the only part that uses the network. Without it the audit makes
no requests, and an unreachable registry only warns. `sj gate` runs the test
checks (not the registry ones) on every change and fails on their failures. The
output and exit codes match the gate's (`--json`, `--format markdown`,
`--annotations <file>`; 0 pass, 1 fail, 2 error). A changed file whose base version git
can't read is an error that names it, not a new file.

## Spec drift

The gate proves the scenarios a change touches. Drift is about the ones it
doesn't touch: an agent fixes a bug in `src/pricing.rs`, which also decides how
discounts work, and the discount scenarios now describe behaviour the code no
longer has. specjutsu finds that without reading the code: coverage says which
lines each scenario's tests run, and the diff says which of them changed.

```bash
sj coverage map              # run each scenario's tests under coverage; write .specjutsu/coverage-map.json
sj drift --base origin/main  # what the change did to code its scenarios own
```

`sj drift` reports two things:

- `code-drift AUTH-003 src/auth.rs:15` means lines AUTH-003's tests run changed,
  but AUTH-003's spec and the files holding its tests did not.
- `stale-test AUTH-002` means AUTH-002's spec text changed but none of its tests
  did. This one needs no map. A modified scenario that is
  [unfinished on the merge base](#scenarios-merged-ahead-of-their-code) counts once the branch
  takes it on.

Lines that more than half of the mapped scenarios run (setup, `main`, shared
helpers) are dropped from the map as shared, so they don't flag everything. A map
built on an older commit is translated to the base through `git diff`, and lines
changed in between are dropped. Without a map, `sj drift` runs only `stale-test`
and says so. `sj gate` reports drift as warnings. With `[drift] fail = true`
they fail it, and in a change exempted as `refactor` code drift is only `info`.

```toml
[drift]
fail = true             # drift findings fail the gate (default false)
shared_threshold = 0.5  # share of scenarios above which a line is shared
```

Each suite that takes part declares a `coverage` command. `{lcov}` is the LCOV
file to write and `{tests}` the scenario's tests in the runner's own syntax
(test names for cargo, files for vitest and Jest, `file::name` for pytest). A test is mapped
with the `coverage` of [its own suite](#suites-of-one-runner), so a second suite of a runner,
`cargo` included, needs its own `coverage`, or its tests are left out of the map:

```toml
[[package.suite]]
runner = "cargo"
coverage = "cargo llvm-cov --lcov --output-path {lcov} -- {tests}"

[[package.suite]]
runner = "vitest"
coverage = "npx vitest run --coverage.enabled --coverage.reporter=lcov --coverage.reportsDirectory=.sj-cov {tests} && mv .sj-cov/lcov.info {lcov}"

[[package.suite]]
runner = "jest"
coverage = "npx jest --coverage --coverageReporters=lcov --coverageDirectory=.sj-cov {tests} && mv .sj-cov/lcov.info {lcov}"

[[package.suite]]
runner = "pytest"
coverage = "uv run pytest --cov --cov-report=lcov:{lcov} {tests}"
```

With no edit since the last map, `sj coverage map` runs nothing and prints
`coverage map up to date`. The map's own file doesn't count as an edit, whether or not
git ignores it.

The map runs each scenario's tests once, so build it on the default branch and
reuse it on pull requests:

```yaml
# On pushes to main
- run: sj coverage map
- uses: actions/cache/save@v4
  with:
    path: .specjutsu/coverage-map.json
    key: sj-coverage-${{ github.sha }}

# On pull requests, before the gate
- uses: actions/cache/restore@v4
  with:
    path: .specjutsu/coverage-map.json
    key: sj-coverage-${{ github.event.pull_request.base.sha }}
    restore-keys: sj-coverage-
```

A restored map from a commit that isn't an ancestor of the base is not used, and
`sj drift` says so.

## The project file

`specjutsu.toml` at the repository root says where the specs are and which
packages and test suites the project has. Without one, every command uses
`specjutsu/` (or `openspec/`, when only that folder exists) and, when there is a root
`Cargo.toml`, one Cargo suite at the root.
It may also set the model per stage of the skill chain and when changes are
reviewed, in `[models]` and `[review]`; see [Models per stage](#models-per-stage). `[orchestrate]`
holds `sj-orchestrate`'s settings: usage recording, off by default, and the model its own
session and its feature sessions run on. `[overlap]` lists the files that parallel changes may
both edit; see `sj status --worktrees` under [The agent loop](#the-agent-loop-1). `[gate]` sets
whether the gate fails on a scenario no task names
([`uncovered`](#scenarios-no-task-names)) and on a finished change that isn't archived
([`unarchived`](#finished-changes-that-arent-archived)). `[shared]` names
a git submodule of specs this repository implements; see [Shared specs](#shared-specs).

Nobody should write it by hand. `sj init` writes it for a new project. `sj adopt`
reads an existing one's manifests (Cargo, pnpm, npm and yarn workspaces,
`pyproject.toml`, `go.mod`, `Gemfile`, `pom.xml`, `build.gradle` and
`build.gradle.kts`) and config files, and never runs a tool. It detects `cargo`,
`vitest`, `jest`, `pytest` and `playwright`. A JS package gets a vitest or jest
suite when its own dependencies list the runner, it has a `vitest.config.*` or
`jest.config.*`, its `test` script names the runner (`"test": "vitest run"`), or the
workspace root's dependencies list the runner and the package holds a test file. For a
pnpm monorepo with a uv service, `sj adopt --dry-run` prints:

```toml
schema = 1
spec_root = "specjutsu"
mode = "guided"

[[package]]
path = "apps/app"
sources = ["apps/app/**"]

[[package.suite]]
runner = "vitest"
tests = ["apps/app/**/*.{test,spec}.{ts,tsx,js,jsx,mts,cts}"]

[[package.suite]]
runner = "playwright"
tests = ["apps/app/e2e/**"]

[[package]]
path = "python/worker"
sources = ["python/worker/**"]

[[package.suite]]
runner = "pytest"
tests = ["python/worker/**/test_*.py", "python/worker/**/*_test.py"]

# Default model per stage; uncomment to change. model = "inherit" uses the session's model.
# [models]
# explore = { model = "claude-opus-5-6", effort = "high" }
# tests = { model = "claude-sonnet-5-6", effort = "high" }
# review = { model = "claude-opus-5-6", effort = "medium" }
# implement = { model = "claude-sonnet-5-6", effort = "medium" }
# finish = { model = "claude-sonnet-5-6", effort = "low" }

# Recommended sj-orchestrate settings; uncomment to use.
# [orchestrate]
# usage = true
# model = "claude-opus-5-6"
# effort = "medium"
# feature_model = "claude-fable-5-2"
# feature_effort = "high"
```

Both commands end the file with the [default models](#recommended-models) and the
recommended [`[orchestrate]` settings](#running-several-features-at-once) as comments. The
`[models]` lines are the defaults every stage already runs on, so uncomment one only to change
it. The orchestrator inherits the session's model until you uncomment its block.

Paths and globs are relative to the project root, the folder that holds
`specjutsu.toml`, and use forward slashes on every OS. The project root may be a
subfolder of its git repository: every command then reads git's changed files, base
files and untracked files relative to it, and leaves out files outside it. A file
belongs to the package with the longest matching path. A package with no runner is
written with no suites, and adopt reports it as `no runner detected: <path>`. Both
commands refuse to replace an existing file without `--force`.

A vitest suite's `tests` come from `test.include` in the package's `vitest.config.*`, when that
is an array of plain strings: with `include: ["src/**/*.test.ts"]`, the `apps/api` suite gets
`tests = ["apps/api/src/**/*.test.ts"]`. Adopt reads the file as text and never runs it. When it
can't use the `include`, it writes the default globs you see above and prints a note on stderr,
in `--dry-run` too:

```
note    vitest: could not use include from apps/web/vitest.config.ts; check the tests of apps/web:vitest
```

That happens when the `include`:

- is empty or a variable, or holds a spread or a template with `${}`;
- applies only under a condition, such as `process.env.CI ? { … } : {}`;
- has a glob that `sj` and vitest would read differently, such as `*.(test|spec).ts`,
  `*.?(c|m)ts` or `{1..3}`, or one that leaves the package or starts with `!`;
- is relative to another folder, because the config sets `root`, `test.root` or `test.dir`.

A config with `test.projects` or `test.workspace` gets the note too. A config with no
`include` at all keeps the default globs, with no note.

Two cases can get no note, so check the suite's `tests` yourself:

- **The config picks its settings with control flow:** the `include` comes after an early return
  (`if (ci) { return a }`), or sits in a loop, in a `switch`'s `default:` or after the `switch`.
  Adopt can still use that literal `include`, although vitest may use other settings.
- **Another file holds an `include`:** adopt doesn't follow `mergeConfig`, a spread or an import,
  and doesn't read `vite.config.*`.

A test file outside the suite's `tests` counts as source, so changing it needs a scenario, unless
it is under a `tests/` or `fixtures/` folder. Add a suite for it, or a `non_source` glob if it
proves none. Adopt names each other vitest config in the package's folder
(`vitest.<name>.config.*` or `vitest.config.<name>.*`), and adds no suite for it. It leaves out
type declarations (`.d.ts`, `.d.mts`, `.d.cts`):

```
note    vitest: apps/api/vitest.deployed.config.ts is not a suite; add one by hand if its tests prove scenarios
```

A directory with `go.mod`, `Gemfile`, `pom.xml`, `build.gradle` or `build.gradle.kts` is a
package too. specjutsu has no built-in runner for it, so adopt gives it a `junit` suite
with placeholder `command` and `report` and its language's test globs:

| Manifest | `tests` |
| --- | --- |
| `go.mod` | `<path>/**/*_test.go` |
| `Gemfile` | `<path>/spec/**/*_spec.rb`, `<path>/test/**/*_test.rb` |
| `pom.xml`, `build.gradle`, `build.gradle.kts` | `<path>/src/test/**/*.java`, `<path>/src/test/**/*.kt` |

```toml
[[package]]
path = "go/sdk"
sources = ["go/sdk/**"]

[[package.suite]]
runner = "junit"
tests = ["go/sdk/**/*_test.go"]
command = "TODO: a command that writes a JUnit report"
report = "TODO-junit.xml"
```

It prints a note on stderr for each, in `--dry-run` too:

```
note    placeholder: set command and report for go/sdk:junit
```

A `pom.xml` or Gradle package gets a second note, since the default pattern finds no Java
method (it does find Kotlin's `fun`):

```
note    java: set test_pattern for services/billing:junit to find Java tests
```

Set the suite's `test_pattern`, for example the JUnit-style Java one in
[Tests in other languages](#tests-in-other-languages).

Fill in the suite yourself: a `command` that runs the tests and writes a JUnit report,
such as `gotestsum --junitfile report.xml ./...` or `bundle exec rspec --format
RspecJunitFormatter --out rspec.xml`, and the `report` path it writes.
Widen `tests` when your tests live elsewhere, for example Kotlin tests outside `src/test`
or Minitest files not named `*_test.rb`, and set a `test_pattern` when the default doesn't
find them (see [Tests in other languages](#tests-in-other-languages)). Until both
placeholders are replaced, the suite's command fails when it runs and `sj doctor` reports
`placeholder junit suite: go/sdk (set command and report)`.

For each non-Cargo suite, adopt also declares the package's test helper folders
(`testing`, `test-utils`, `test-helpers`, `testutils`, `fixtures`, `__fixtures__`,
`mocks`, `__mocks__`) that its `tests` globs don't cover, so the gate overlays them
on base. With `apps/api/src/testing/admin.ts` and `apps/api/src/__fixtures__/user.json`,
the `apps/api` vitest suite gets
`support = ["apps/api/src/__fixtures__/**", "apps/api/src/testing/**"]`. A suite
with no helper folder gets no `support` key. Helper folders under a `tests` folder are
left out, since the gate always overlays those. Adopt prints a note on stderr for each
glob it adds:

```
note    support: apps/api/src/testing/** (not source; overlaid on base; remove it if this folder holds product code)
```

Support files are not source: they need no scenario, and the gate runs the head copy
against the base code. Don't mark a folder of product code as support; remove the glob if
one is. A helper folder adopt can't read stops it with the error.

Adopt also writes `non_source` globs for the infrastructure and container tools it finds,
so changes to their files need no scenario. It reads only file names, honours
`.gitignore` in a git repository, and skips hidden files and folders (so a
`.devcontainer/Dockerfile` alone doesn't count) and `node_modules`, `.venv`, `venv`,
`target`, `.terraform`, `cdk.out` and `.sst`:

| Tool | Detected by | Globs |
| --- | --- | --- |
| SST | `sst.config.ts` | `**/sst.config.ts`, `**/sst-env.d.ts` |
| Terraform | any `*.tf` | `**/*.tf`, `**/.terraform.lock.hcl` |
| AWS CDK | `cdk.json` | `**/cdk.json`, `**/cdk.context.json` |
| Docker | `Dockerfile`, `Dockerfile.*`, `docker-compose*.yml`/`.yaml`, `compose.yml`/`.yaml` | `**/Dockerfile`, `**/Dockerfile.*`, `**/.dockerignore`, `**/docker-compose*.yml`, `**/docker-compose*.yaml`, `**/compose.yml`, `**/compose.yaml` |

Globs follow the table's order, each once; with no tool found there is no `non_source`
key. A tool's globs are the same whichever of its files was found. The CDK app itself
(`bin/`, `lib/`) is ordinary code with its own tests, so it stays source. Adopt prints a
note on stderr for each tool, and one for each CDK app, in `--dry-run` too:

```
note    non_source: Terraform detected: **/*.tf, **/.terraform.lock.hcl (need no scenario; remove any you want specified)
note    non_source: CDK app code in infra stays source; add its folders to non_source if it will have no scenarios
```

Remove a glob if your project keeps behaviour in those files, for example logic in
`sst.config.ts` you want specified.

Every command that works on your project reads the file first. An unknown key or runner exits 2
and names the problem. `--spec-root` still overrides `spec_root`, though not with one that
overlaps a [shared folder](#shared-specs). `sj doctor` lists config errors, packages without a
runner, runners that are not installed, `junit` suites that still hold adopt's placeholder
`command` or `report` (`placeholder junit suite: <path> (set command and report)`), and missing
spec folders, one per line, and exits 1 when it finds any. It never installs anything and runs
none of these tools: it looks for pytest on `PATH` or, when `uv` is on `PATH`, in the `.venv`
(or the folder `UV_PROJECT_ENVIRONMENT` names) of the package or a parent folder, and for Node
runners in `node_modules/.bin`.

In a fresh clone, every runner can be missing only because nothing is installed yet. When a missing
runner's suite has a `setup`, and neither its package nor a parent up to the project root has a
`node_modules` (for pytest, a `.venv` or the folder `UV_PROJECT_ENVIRONMENT` names), `sj doctor`
also prints the `setup` to run, once per command:

```
doctor: 3 problems
missing runner vitest (apps/api)
missing runner vitest (apps/shop)
missing runner vitest (apps/web)
hint    dependencies are not installed: run pnpm install --frozen-lockfile (3 suites)
```

The hint is not a problem and doesn't change the exit code.

`sj trace`, `sj test` and `sj gate` read the packages and suites.

### Spec language

`language = "fr"` (any BCP-47 tag, such as `pt-BR`) says the specs are written in
that language. `sj instructions` then asks for prose in it, with the structural
keywords kept in English: `### Requirement:`, `#### Scenario:`, `WHEN`, `THEN`,
`SHALL`, `MUST`, `## Purpose` and the delta section headers. The parsers only see
those English words. `sj spec validate` warns at a heading that looks translated,
such as `#### Scénario:`. An invalid tag exits 2. When `specjutsu.toml` sets no
`language`, an unmigrated `openspec/config.yaml`'s `language` is used.

## Shared specs

Several repositories can implement one contract. Keep it in its own repository, add that as a
git submodule, and name it in `specjutsu.toml`:

```sh
git submodule add https://github.com/acme/contract contract
```

```toml
[shared]
path = "contract"
capabilities = ["auth"]   # the capabilities this repository implements
```

Both keys are required. The specs are read from the first of `contract/specjutsu`,
`contract/openspec` and `contract` itself that has a `specs/` or `changes/` folder, both
`specs/` and open changes. The repository keeps its own specs beside them. A path that isn't a
git submodule, or a listed capability with no spec there, exits 2. So does a submodule that
isn't checked out, with `git submodule update --init contract`: run that in each new clone and
worktree. The spec root must stay apart from the shared folder: one inside it, or one whose
`specs/` or `changes/` holds it or is a symlink into it, exits 2, whether it comes from
`spec_root`, the default or `--spec-root` (compared ignoring case; links deeper than `specs/`
and `changes/` aren't followed).

**What this repository owns.** The scenarios of the listed capabilities are yours to prove.
`sj trace`, `sj test`, `sj next`, `sj task done`, `sj spec check`, `sj spec show`, `sj verify`,
`sj gate` and the hooks treat them as local ones, and a task of a local change can name them.
Scenarios of other capabilities are neither gaps nor, when a test names one, orphans; a task
that names one is reported as `unknown`. Test files inside the shared folder aren't read as
this repository's tests. `sj status`, `sj drift`, `sj badge`, `sj view`, `sj watch` and
`sj migrate` read the local specs only.

**Read only.** `sj` writes no file under the shared folder, unless a symlink deeper in your spec
root, such as a linked capability or change folder, leads there; edit and archive the contract in
its own repository. A local scenario can't reuse a shared ID, of any capability: `sj gate` and
`sj verify` fail with `duplicate-id` (`sj spec validate` doesn't report it). `sj ids rebase`
renumbers the local scenario only when it is new in an open change. For one in `specs/`, or one the
base tip already has, the fix line is `the shared specs have BILL-001: give the local scenario
another ID, such as BILL-002, and change its test links`, and you do that by hand. `sj ids`,
`sj ids reserve`, `sj ids rebase`, `sj spec new`, `sj instructions` and `sj spec infer` number
after the shared IDs.

**Moving the pin.** The gate compares the shared folder as checked out with the submodule commit the
merge base records, so run `git submodule update` after switching branches. Every owned scenario the
new pin adds or rewords needs the same proof as a local one and counts as the specification of the
branch's source changes. A new owned scenario without an ID fails as `unidentified`: give it one in
the shared repository. A move that changes nothing you own passes. Neither the move nor
`.gitmodules` is a source change. Listing another capability doesn't by itself make its existing
scenarios new, and nor does adding the `[shared]` table: link tests to them as they come
(`green:linked`). If the submodule lacks the commit the base records, the gate exits 2 with
`git -C contract fetch`.

**CI.** The checkout needs the submodule and, for the base commit and the pin it records, the
full history:

```yaml
# .github/workflows/specjutsu.yml
on: pull_request
jobs:
  gate:
    runs-on: ubuntu-latest
    permissions: { contents: read, pull-requests: write }
    steps:
      - uses: actions/checkout@v4
        with:
          fetch-depth: 0
          submodules: true
      # set up your toolchains and install dependencies here
      - uses: nabour-labs/specjutsu@v0
```

A private shared repository also needs a `token` or `ssh-key` on the checkout step that can
read it.

## Scenario IDs across worktrees

Changes worked on in parallel, each in its own worktree, would otherwise pick the same next
ID. The next free ID that `sj spec new`, `sj instructions` and `sj ids reserve` print is one
more than the highest number that any worktree's specs or open changes use (from `git worktree
list`, skipping a worktree whose folder is gone), that a task line in an open change's
`tasks.md` names, or that any reservation holds. A task line alone doesn't add a prefix to the
printed list. Outside git, only the current spec root counts. With [shared specs](#shared-specs),
their IDs count too. Branches that no worktree has checked out aren't read.

`sj ids reserve <change> <PREFIX> <n>` gives a change `n` numbers (1 to 100) that no scenario
uses yet and prints `reserved AUTH-005..007 for add-login`, one line for each run of consecutive
numbers. It prints the unused numbers the change already holds first and reserves only the
shortfall, so running it again before the scenarios are written prints the same range and holds
nothing more. Reservations live in `.specjutsu/ids.json` in
the main worktree, a local folder that ignores itself (its `.gitignore` holds `*`), so every
worktree of the repository shares them and none is committed. A lock file (`ids.lock`) makes
reservations for different changes taken at the same moment never overlap; one left by a crashed run is taken over
after 60 seconds. For a change that holds a reservation, `sj spec new` and `sj instructions`
offer its lowest reserved number no worktree uses yet, as `next AUTH-006 (reserved)`; other
changes get the number after every reservation. `sj ids release <change>` drops what a change
still holds and prints `released 3 reserved IDs for add-login`; `sj spec archive` releases it
too, and if that fails the archive still succeeds with a `warn` line naming the
`sj ids release` command to run.

`sj spec new` refuses a name that's open in another worktree:
`change add-login is already open in ../app-login`, exit 1, nothing created.

## Adding IDs to existing scenarios

Trace and gate only see scenarios with an ID. `sj ids` lists every scenario
without one and the ID it would get, and exits 1 when there are any.
`sj ids --write` inserts them:

```
$ sj ids --write
2 scenarios without IDs
USERAUTH-001 Valid registration (specjutsu/specs/user-auth/spec.md:6)
USERAUTH-002 Password too short (specjutsu/specs/user-auth/spec.md:10)
wrote 2 IDs to 1 file
```

- **Only the headings change.** The ID goes before the scenario name, and every
  other byte, line endings included, stays as it was. Running it again changes
  nothing.
- **Prefixes come from the capability:** a capability whose scenarios already
  carry IDs keeps the prefix they use (`skills` with `SKILL-031` gets
  `SKILL-032`, not `SKILLS-001`; the most used one if they mix, alphabetically
  first on a tie). Otherwise its folder's letters, uppercased (`user-auth` →
  `USERAUTH`). A prefix you set in the project file wins over both, or let
  `sj ids prefixes --write` set them (see [Short prefixes](#short-prefixes)):

  ```toml
  [ids.prefixes]
  user-auth = "AUTH"
  ```

  If a capability that needs IDs ends up with the same prefix as another
  capability, nothing is written and the command exits 2 naming both. That holds
  when the other one is already fully numbered. Map one of them to fix it.
- **IDs are never reused.** Numbers continue after the highest one used for that
  prefix anywhere under the spec root, `changes/archive/` included, so keep the
  archive. Archived changes are read, never written.
- **A delta copy shares its spec's ID.** A scenario in an open change with the
  same requirement and scenario name as one in `specs/` gets the same ID, matching
  a requirement the same change renames by its old name. It works
  the other way too: a `specs/` scenario without an ID takes the ID its copy in an
  open change's MODIFIED requirement already has, matched by capability,
  requirement and scenario name, ignoring IDs, `[keep]` and `[assumed]`. A requirement the same
  change renames (`## RENAMED Requirements`) matches by its old name. The original
  gets a new number instead, with a `note:` line, when another scenario already
  uses that ID or when copies in two open changes disagree:

  ```
  note: copies disagree: STAFF-057 Role change is recorded (openspec/changes/c1/specs/staff/spec.md:6), STAFF-058 Role change is recorded (openspec/changes/c2/specs/staff/spec.md:6); Role change is recorded (openspec/specs/staff/spec.md:6) gets STAFF-100; give the delta copies STAFF-100
  ```

  A taken ID reads `note: <copy> is taken by <scenario>; … gets STAFF-100; give the
  delta copies STAFF-100`. Either way, update the delta copies by hand so they match.

  In `--json`, such an assignment carries a `note` object: `{"kind": "taken",
  "copy", "by"}` or `{"kind": "disagree", "copies"}`, each scenario with its `id`,
  `name`, `file` and `line`.
- **Targets limit the run to some capabilities.** `sj ids --write staff` lists and
  writes only the `staff` scenarios, in `specs/` and in open changes, and leaves
  every other file byte for byte. A target is a capability name or a path to a
  spec file or folder, resolved against `--root` or absolute, and selects the whole
  capability of every open spec file under it, so a MODIFIED copy and its original
  always get the same ID. The prefix check covers every capability, anywhere under
  the spec root, whose prefix a selected capability uses, so a collision on that
  prefix still stops the run, but one between two other capabilities (`billing` and
  `bill-ing` both giving `BILLING`) doesn't stop `sj ids staff` or `sj ids --write staff`.
  When listing a target, a collision that involves a capability being numbered prints
  as a `note: capabilities … both use prefix …` line instead of stopping. Numbering
  still covers the whole spec root, so numbers continue after the highest one used
  anywhere. A target that selects nothing exits 2, names it and lists the known
  capabilities. A capability named `prefixes` or `rebase` can only be targeted by path
  (`sj ids specjutsu/specs/prefixes`), since `sj ids prefixes` and `sj ids rebase` are
  subcommands.

The gate treats a scenario that only gained an ID as unchanged, so the ID commit
can land on its own: its scenarios show as `gap` warnings, not failures. Adding a
test in the same change makes the scenario `implemented`: a test that fails on
base proves it, and one that passes on base is `green:linked`, which covers no
source change made alongside it. The exception is a scenario that is
[unfinished](#scenarios-merged-ahead-of-their-code) in an open change and that the branch
takes on by ticking its task or archiving the change: its test must fail on base, or mark it
`[keep]`. `sj gate --json` lists every scenario that isn't unchanged under
`changes`.

### Short prefixes

A folder name longer than six letters gives a long prefix. `sj ids` then ends its
listing with a hint per capability:

```
hint: distribution would use DISTRIBUTION; sj ids prefixes --write maps it to DIST
```

`sj ids prefixes` prints an `[ids.prefixes]` table with one line per capability
folder, sorted, and writes nothing:

```
$ sj ids prefixes
[ids.prefixes]
auth = "AUTH"
distribution = "DIST"
payment-methods = "PAYM"
transactions = "TRANSA"
transfers = "TRANSF"
```

Each prefix is chosen in this order:

1. A prefix already mapped in `[ids.prefixes]` is kept.
2. A capability whose scenarios already carry IDs keeps the prefix they use, so
   nothing is ever renamed.
3. Otherwise its letters, uppercased: six letters or fewer are kept whole
   (`gate` → `GATE`), and longer names are cut to four (`payment-methods` →
   `PAYM`).

Suggestions that clash with each other or with a kept prefix are lengthened together,
one letter at a time, until all differ (`transactions` → `TRANSA`, `transfers` →
`TRANSF`). When names run out of letters and still clash, as `bill` does with
`billing = "BILL"`, it exits 2 without printing the table or writing anything:
`` capabilities `bill` and `billing` both use prefix BILL ``. Map one of them in
`[ids.prefixes]` by hand. `sj migrate --from openspec` refuses the same way before
it changes anything.

`sj ids prefixes --write` adds the capabilities missing from `[ids.prefixes]` to
`specjutsu.toml` and prints `added 5 prefixes to specjutsu.toml`. It only appends
lines: existing keys and every other byte stay as they were, and the table is
created at the end of the file when there is none. Running it again changes
nothing. Without a `specjutsu.toml` it exits 2 and asks for `sj init` first. When
the prefixes are written in a layout it can't splice, such as an inline
`prefixes = { … }` under `[ids]`, it exits 2, changes nothing, and prints the lines
to add by hand. It has no `--json`, and `sj ids --write prefixes` or
`sj ids --json prefixes` exits 2, pointing at `sj ids prefixes --write`.

Run it before `sj ids --write`, so the new IDs come out short.

### Parallel branches took the same ID

A new ID is the highest number in use plus one, so two branches cut from the same
`main` both take `MATH-002`. Once the first one merges, the second fails the gate with
`id-taken` (or `duplicate-id` after merging `main`). `sj ids rebase` renumbers the
branch's copy:

```
$ git fetch origin
$ sj ids rebase --base origin/main
renumbered MATH-002 to MATH-003 (Multiplies)
  specjutsu/changes/mult/specs/math/spec.md
  specjutsu/changes/mult/tasks.md
  tests/math.rs
  still names MATH-002: src/mult.rs:1
$ git commit -am "spec: renumber MATH-002 to MATH-003"
$ git merge origin/main
```

- **The clash rules are the gate's.** An ID the branch adds that the base tip uses for a scenario
  with other text, or an ID defined twice at head. The same scenario on both sides is no clash. With
  none it prints `0 clashes`. A local scenario reusing a [shared](#shared-specs) ID that the base
  tip already has isn't renumbered: give it another ID by hand.
- **Only the branch's side moves**, never the base's. A MODIFIED copy keeps its
  original's ID; a scenario under `## ADDED Requirements`, or new under a MODIFIED
  requirement, is the branch's own. The new ID is the next free one as the gate counts
  it, so past every [shared](#shared-specs) ID too, and several clashes get distinct numbers in
  the order of their old IDs.
- **It rewrites three places:** the heading in the change's delta spec, the change's
  `tasks.md` (a range holding the ID is split: `MATH-002..004` becomes
  `MATH-005, MATH-003..004`), and the tests linked to the branch's scenario: `spec:`
  comments, test names, JS/TS `describe` titles and Python markers. A test the base
  links to the old ID is left alone. A link it leaves, such as a `describe` title a base
  test shares, is named as `  not renumbered: tests/math.test.ts:3 MATH-002 > multiplies`;
  move that test by hand.
- **It lists the other mentions and doesn't edit them.** `  still names MATH-002: src/mult.rs:1`
  is a line, such as a source comment, that still holds the old ID in a UTF-8 text file git
  tracks or would track. The old ID may correctly mean the base's scenario there, so fix by hand the
  lines that meant the branch's. Lines the same file has on the base tip aren't listed, nor
  are specjutsu's own ledger and coverage map, and the list doesn't change the exit code.
- **The red-before-green proof survives.** A `renumbered` record in the ledger carries
  the moved tests' earlier records to the new ID (see
  [Test runs and the evidence ledger](#test-runs-and-the-evidence-ledger)), so no new red
  run is needed.
- **The approval survives too.** A renumbered scenario's line in the change's
  [`approval`](#approving-a-change) is renamed to the new ID with its hash, so the renumber
  needs no new approval.
- **`--dry-run`** prints `would renumber …`, writes nothing and exits 1 when there is a
  clash.
- **It refuses** (exit 2, nothing written) an unknown base, a git merge, rebase,
  cherry-pick, revert or `git am` in progress (commit or abort it first), a base file git
  can't read, which it names, and a clash whose branch side is already archived into
  `specs/`: renumber that one by hand.
- **It doesn't commit.** `sj-finish` runs it after fetching and before merging the
  default branch, then commits the renumber.

## Writing and archiving changes

`sj spec` creates, validates, checks and archives changes, including the *analyze*
and *clarify* passes. Existing `openspec/` folders work unchanged.

- **`sj spec new <change>`** creates `changes/<change>/` with `proposal.md`,
  `design.md`, `tasks.md` and an empty `specs/`. The name must be kebab-case. It
  prints the next free ID for every prefix in use. `--capability <name>` (repeatable)
  also prints the first ID of a capability with no scenarios yet, so you know its prefix
  before writing any: `--capability crm-auth` prints `next CRMAUTH-001`, or the
  `[ids.prefixes]` entry when there is one (a higher number when an open change's task line
  already names one). A prefix another capability already uses is
  refused, naming both, and nothing is created. `--bug` scaffolds a bug fix
  instead (see [Bug fixes and kept behaviour](#bug-fixes-and-kept-behaviour)).
  `--small` scaffolds a small change: no `design.md`, and a `Size: small` line in
  `proposal.md`. It combines with `--bug`. Use it for one scenario and one task with no
  new flag, config key or public API and no principle deviation; if the change grows,
  delete the line and write `design.md`.
- **`sj instructions <change> [<artifact>]`** tells an agent what to write
  next: the file and its template, the project context, the rules for that
  artifact, the next free ID per prefix, the language and the command that checks
  it. With no artifact it picks the first of `proposal`, `specs`, `design` and
  `tasks` that is missing or still the template (for the proposal, or still the
  `sj spec new --bug` scaffold), skipping `design` while `proposal.md` says
  `Size: small`. `--json` prints the same data.
- **`sj templates`** lists the four templates (`proposal.md`, `spec.md`,
  `design.md`, `tasks.md`) and where each comes from. A file in
  `<spec_root>/templates/` overrides the built-in, for `sj spec new` and
  `sj instructions` alike.
- **`sj spec list`** prints one line per open change:
  `add-oauth-login  3/7 tasks  4 scenarios`.
- **`sj spec show <item>`** prints one item, looked up in this order: a
  scenario ID, an open change, an archived change (by its folder name, or by
  its bare name when only one archived change has it), a capability. A
  scenario prints with its requirement, its steps, the tests mapped to it and
  its latest ledger result, and is found in open changes too. A change prints
  its proposal, each delta under a `--- <capability>` header and its task
  count, or `archived <date>`. A capability prints its `spec.md` byte for
  byte. An unknown item exits 1 and suggests up to three near names. `--json`
  prints the same data with a `kind` field; a scenario also has `"property"`,
  true when it has a [`FOR ALL` step](#property-scenarios).
- **`sj spec validate [<change>]`** reports each problem with its file and line:
  - A scenario without an ID, a duplicate ID, or a missing WHEN or THEN step.
  - A requirement with no scenario, or with no SHALL or MUST.
  - A delta requirement outside `## ADDED|MODIFIED|REMOVED|RENAMED Requirements`.
  - A REMOVED requirement without `**Reason**` and `**Migration**`.
  - A MODIFIED, REMOVED or RENAMED name that the current spec doesn't have.
  - A task that names no scenario ID. Mark tasks that cover none with
    `(no-scenario: <reason>)`, for example docs. A task that makes a decision (which
    source wins, a default or fallback order, a branch on an environment variable or
    flag) needs a scenario; validate can't tell, so the [skills](#skills) check it.
    A task imported from Spec Kit and listed in the change's
    [`legacy-tasks.txt`](#importing-spec-kit) isn't reported.
  - A scenario marker other than `[keep]` or `[assumed]`.
  - A `FOR ALL` step after the WHEN step: `PAY-021 FOR ALL step must come before
    WHEN (<file>:<line>)`.
  - A [`Files:` line](#watching-the-agent) with no globs (`Files line has no
    globs`), or one not directly under a group heading (`Files line must be
    directly under a group heading`).
  - A delta that `sj spec archive` would refuse to merge, with archive's own message:
    `current spec contains scenario(s) not present in the modified block: "AUTH-002
    Wrong password"`. A delta file with another error isn't merged.

  The merge is tried for each change by itself, against `specs/` on disk, and writes
  nothing. A change that only merges after another open change is reported until that one
  is archived. `sj spec archive a b` merges in the order given, so it accepts `b` when only
  the merge needs `a` first: `a` REMOVES a requirement and `b` ADDS one of the same name.
  The other checks still read `specs/` as it is, so a `b` that MODIFIES a requirement `a`
  ADDS is refused until `a` is archived.

  A scenario in a MODIFIED requirement whose original in `specs/` has no ID gets
  a hint, since OpenSpec matches scenarios by full name and would read the copy as
  a dropped scenario plus a new one. With an ID it is a warning, `STAFF-057 Role change is recorded:
  specs/staff/spec.md has this scenario without an ID; run sj ids --write staff
  first`; without one, the missing-ID error ends with `; run sj ids --write staff
  first`. When both have IDs and they differ, the same tools see two scenarios, so
  validate warns `STAFF-057 Role change is recorded: specs/staff/spec.md has this
  scenario as STAFF-100; give the delta copy STAFF-100`. Archive would drop STAFF-100, so
  that refusal is an error too.

  It exits 1 on errors. `--strict` also fails on warnings, such as a placeholder
  Purpose.
- **`sj spec check <change>`** lists scenarios no task names (`uncovered
  AUTH-006`), tasks naming IDs nobody defines, and every
  `[NEEDS CLARIFICATION: …]` marker outside code. For a bug change it also
  fails when no scenario reproduces the bug, and warns when none is `[keep]`.
  The gate fails the same uncovered scenarios of an open change that has a task; see
  [Scenarios no task names](#scenarios-no-task-names).
- **`sj spec approve <change>`** records the scenarios the user agreed to, so a later edit
  shows up in `sj verify` and the gate. See [Approving a change](#approving-a-change).
- **`sj spec archive <change>`** refuses with exit 1 while validate's checks other than
  the merge fail or a task is open, unless you pass `--force`. A delta that doesn't merge
  stops it with exit 2, before anything is written. Otherwise it applies RENAMED, REMOVED, MODIFIED and
  ADDED requirements to `specs/` and moves the change to
  `changes/archive/YYYY-MM-DD-<change>/`. A new capability gets the delta's
  `## Purpose`.

  The merge follows `openspec archive` 1.14.0, except in two places. The scenarios of a
  MODIFIED block match the current ones by ID, so a title can be reworded; a current
  scenario without an ID matches by name, so a copy that gains its ID matches too. Only
  a `#### Scenario:` heading counts as a scenario's copy, not another `####` heading. And
  `[keep]` is dropped from ADDED and MODIFIED scenario headings. Like OpenSpec, it writes
  LF line endings and one blank line between requirements. A MODIFIED block that would
  drop a scenario is an error. Nothing is written unless every delta merges.

  It takes several names, `sj spec archive add-oauth-login fix-token-expiry`, or
  `--all-done` for every open change with at least one task and all of them done
  (it prints `nothing to archive` when there are none). The changes are archived
  as one operation, in the order given (`--all-done`: name order): if any one is
  refused, nothing is written and each problem is listed. A merge that fails stops at
  the first one. Two changes whose deltas modify, remove or rename the
  same requirement are refused even with `--force`; archive one, then rebase the
  other's delta.
- **`sj spec infer <path>...`** drafts a `[keep]` scenario for every untraced test
  under the given paths. See [Specs from existing tests](#specs-from-existing-tests).

### Approving a change

The user agrees to a change's scenarios at the end of `sj-propose` or `sj-clarify`, after
the plan review, so they are asked once, about a plan already checked:

- **Who runs it.** The agent running `sj-propose`, `sj-clarify` or `sj-apply` starts a fresh `sj-review`
  in plan mode on the proposal, scenarios, design and tasks, when the `review:` line of
  `sj next` lists `plan` ([`[review]`](#models-per-stage)). Tools without named subagents
  use a general one. With no subagents at all, the agent reviews the plan itself from the
  files and tells you so when it asks for approval, or right away if it won't ask.
- **Findings.** They are fixed, and a fresh reviewer reads the plan again, for at most
  `max_rounds`. One that only you can decide is put to you. If the last round still answers
  `CHANGES_REQUESTED`, you get the open findings and each side's view, and your decision
  settles the review. A change you ask for when approving goes through the review again.
- **The record.** A settled review is committed on the change's branch, never the default
  branch, as `spec(<change>): plan reviewed`.
- **`sj-apply`** looks for that commit before task 1. It repeats the review only when there
  is no record or the plan changed since. The `approval` file, `Files:` lines and IDs that
  `sj ids rebase` renumbered don't count as a change. Once a task is closed or a
  `test(<ID>): red` commit exists, there is no more plan review.
- **Small and bug changes** (`Size: small`, `Kind: bug`) skip the approval, not the review.

`sj spec approve <change>` records the user's yes as a tracked file,
`changes/<change>/approval`, so a scenario added, edited or removed afterwards (a THEN step
weakened so a test passes, a hard scenario dropped) is reported by ID instead of slipping
into the PR:

```
# specjutsu approval: written by sj spec approve, do not edit
approved 2026-12-19
AUTH-005 3f2a9c0d1e7b4a68
AUTH-006 b81c04e9d2f65a17
removed auth: SMS login
```

After the header and the UTC date there is one `<ID> <hash>` line per delta-spec scenario,
sorted by ID, and one `removed <capability>: <requirement>` line per REMOVED requirement.
The hash is the FNV-1a 64 hash, in 16 hex digits, of the scenario's text as the gate
fingerprints it (heading name and steps, whitespace collapsed), so line endings, spacing and
blank lines don't count as edits and it is the same on every platform. Tasks, `design.md`
and `proposal.md` aren't covered. The command prints `approved add-oauth-login: 2 scenarios`.
It refuses, with exit 1 and nothing written, a change with an open question
(`cannot approve add-oauth-login: 1 open question (resolve it with sj-clarify)`), one that
`sj spec validate` rejects, and a name with no open change (`cannot approve nope: no open
change nope (sj spec list shows open changes)`). When no open change has the name but one was
archived, it approves the newest `changes/archive/<date>-<change>/`, the folder the gate
checks. Run again, it first prints what changed since the last approval, modified, then
added, then removed, then `removed <capability>: <requirement>` for a newly REMOVED requirement
and `restored <capability>: <requirement>` for an approved removal the change no longer makes:

```
$ sj spec approve add-oauth-login
modified AUTH-006
added AUTH-007
approved add-oauth-login: 3 scenarios
```

`sj verify` and the [gate](#how-the-gate-works) compare each change's delta specs with its
approval and report the same differences, `restored …` included:

```text
spec-changed add-oauth-login: modified AUTH-006, added AUTH-007
        fix: ask the user to approve the new text, then run sj spec approve add-oauth-login
unapproved add-oauth-login (run sj spec approve add-oauth-login once the user agrees)
```

How much each line counts follows `mode`:

| State | `advisory` | `guided` | `strict` |
| --- | --- | --- | --- |
| `spec-changed` | warning | problem | problem |
| `unapproved` | not reported | not reported | problem |

So open changes that were never approved keep passing in the default mode, and a project
that wants every change approved sets `strict`. An approval line that isn't one of the four
forms is `spec-changed <change>: approval line <n> unreadable`. `--json` gives the kinds
`spec-changed` and `unapproved` with the change and the IDs. Changes whose proposal says
`Size: small` (`sj spec new --small`) or `Kind: bug` (`sj spec new --bug`) are never checked.

The gate checks the changes open at head and those the branch archived (the archive folder
keeps `specs/` and the approval). When base already had an approval for a change and the
branch changed it, the gate passes but shows the reviewer
`info    re-approved add-oauth-login: modified AUTH-006`.

The rest of the loop shows the same state. `sj status` adds `  approval: unapproved` or
`  approval: changed (modified AUTH-006)` to the change's block, and `sj status --json` has
an `approval` field (`approved`, `unapproved`, `changed` or `skipped`). `sj next` starts
with `⚠ specs changed since approval: modified AUTH-006 (ask the user, then sj spec approve
add-oauth-login)`. The [edit hook](#the-claude-code-adapter) warns when an approved change's
delta spec is edited, and holds source edits while the active change differs from its
approval. [`sj ids rebase`](#parallel-branches-took-the-same-id) moves a renumbered
scenario's approval line to the new ID with the same hash, so a renumber needs no new
approval.

Nothing can tell who typed the command. The skills run `sj spec approve` only on the user's
yes, and every approval is in the PR diff.

### Bug fixes and kept behaviour

A bug fix has to do two things: fix the broken case and leave the cases next to
it alone. specjutsu proves both. A scenario marked `[keep]` describes behaviour
the change must not alter:

```markdown
#### Scenario: PAY-012 Refunds under $100 auto-approve
- **WHEN** a $99 charge is refunded
- **THEN** the refund is approved without review

#### Scenario: PAY-013 [keep] Refunds over $100 need approval
- **WHEN** a $150 charge is refunded
- **THEN** the refund waits for approval
```

PAY-012 is the reproduction: like any scenario, its test must fail on base.
PAY-013's test must do the opposite: pass on base and at head. The gate records
it as `green:keep`, and fails with `keep-red-on-base` when the test fails on
base (it describes new behaviour, so drop the marker) or `keep-broken` when the
change breaks it. The PR comment lists kept scenarios under **Kept behaviour**.
A kept scenario with a test
[accepted as unverifiable](#how-the-gate-works) isn't `green:keep` or listed there, since that
test never ran on base.

The marker says what one change must not alter, so `sj spec archive` removes it. When the
change is archived in the same pull request, the gate reads the marker from the archived
change and still proves PAY-013 as kept. Dropping `[keep]` alone, with the name and steps
the same, leaves a scenario unchanged; adding it counts as a modification.

A scenario reworded in a MODIFIED requirement counts as modified, so it needs a red run.
When its behaviour stays the same, mark it `[keep]`. When its behaviour partly changes,
leave `[keep]` off and add a test for the new part that fails on base; its untouched
tests may still pass there (see [How the gate works](#how-the-gate-works)).

`sj spec new fix-small-refunds --bug` writes a proposal with Current,
Expected and Unchanged Behaviour sections and a `Kind: bug` line, which makes
`sj spec check` ask for both kinds of scenario. The `sj-debug` skill writes
bug fixes this way.

### Assumed contracts

Some behaviour depends on an outside system's contract: an API, an export format,
another team's service. A scenario can pass its tests while the contract it describes
was only guessed. Mark such a scenario `[assumed]` after the ID, in place of `[keep]`
(a heading carries at most one marker) until the contract is checked against a real
sample:

```markdown
#### Scenario: MYOS-003 [assumed] Feed lists items by SKU
- **WHEN** the MyOS export is imported
- **THEN** each row becomes an item keyed by its SKU
```

`sj verify` prints `warn    assumed MYOS-003 (contract not confirmed against a real
sample)` for every assumed scenario in `specs/` and open changes (an open change's copy
wins), sorted by ID, in every mode. It is a warning, not a problem: verify still prints
`verify: ok`. `sj status` adds one `assumed: <N> (<ID>, …)` line, `sj verify --json`
lists the IDs under `assumed`, and `sj spec show --json` reports `"assumed": true` per
scenario.

To confirm one, record a real sample as a fixture and test the scenario against it.
Then copy its requirement under `## MODIFIED Requirements` without `[assumed]`, with
the name and steps unchanged. The gate and verify leave the marker out of a scenario's
text, so adding or dropping it alone keeps the scenario unchanged and needs no red run:
the test only has to pass. `sj spec archive` keeps the marker of an ADDED scenario in
`specs/`, and a MODIFIED copy without it removes the marker. The `sj-propose` skill says
when to mark a scenario and how to confirm it, and `sj-clarify` asks whether each outside
contract is confirmed.

A heading carries one marker, so a scenario that is already `[keep]` can't also be
`[assumed]`, and replacing `[assumed]` with `[keep]` counts as a modification. Leave such
scenarios as they are, or write the assumption into a new scenario.

### Property scenarios

Some behaviour must hold for every input, not just the values a test picks. A
`FOR ALL` step, before WHEN, says so:

```markdown
#### Scenario: PAY-020 Refund never exceeds the charge
- **FOR ALL** charges and refund requests
- **WHEN** a refund is issued
- **THEN** the refunded total is at most the charge
```

Such a scenario needs a property test. specjutsu finds them by reading the test
source; it never runs or imports the libraries itself:

- **Rust:** a test inside a `proptest! { ... }` block, or one with `#[proptest]`.
- **Python:** a test with `@given(...)` or `@hypothesis.given(...)` in a file that
  imports `hypothesis`.
- **TS/JS:** a test that calls `<name>.assert(`, `<name>.property(` or
  `<name>.asyncProperty(`, where `<name>` comes from `import fc from 'fast-check'`,
  `import * as fc from 'fast-check'`, `import fc, { … } from 'fast-check'`,
  `const fc = require('fast-check')` or TS `import fc = require('fast-check')`.

Not detected: aliases of named imports (`import { assert as check }`), re-exports,
`@fast-check/vitest`'s `test.prop`, a property callback passed by reference, and the
closure form `proptest!(|..| ..)` inside a plain `#[test]`.

`sj spec validate` reports `PAY-021 FOR ALL step must come before WHEN (<file>:<line>)`
when the step is out of place, and `sj spec show <ID> --json` reports `"property": true`.
Each test in `sj trace --json` carries `"property"`. A FOR ALL scenario whose linked tests
are all example tests is listed as `not-property PAY-020 pay_020_refund_of_50_on_100`, and
under `not_property` in `--json`; `--strict` exits 1 on it, and the baseline never
records it. A FOR ALL scenario with no test is a gap, as before.

The gate fails such a scenario, `[keep]` ones included, with
`not-property PAY-020 pay_020_refund_of_50_on_100 (a FOR ALL scenario needs a property
test; write one with proptest)`. The hint names proptest for Cargo suites, Hypothesis
for pytest and fast-check for vitest, Jest and Playwright; JUnit suites pick it by the
test file's extension (`.rs` proptest, `.py` Hypothesis, JS/TS fast-check). When a scenario has both
kinds, only its property tests count as evidence on base, and its example tests must
still pass at head. The pass line counts proven properties after the evidence kinds,
as in `gate: pass — 2 scenarios proven (2 red:assert; 1 property)`, and each `proven`
entry in `--json` has `"property": true` or `false`.

When a property test fails its assertion on base, the gate shows the shrunk input that
broke base, so a reviewer can see the property found a real case. It reads proptest's
`minimal failing input: …`, Hypothesis's `Falsifying example: <test>(…)` (on one line
or spread over several; brackets inside quotes don't count) and fast-check's
`Counterexample: …`. Whitespace becomes one space, and an input longer than 200
characters is cut there and ends with `…`. The text report prints

```
info    counterexample PAY-020 pay_020_refund_never_exceeds_charge: charge = 100, refund = 101
```

`--json` adds `"counterexample": {"test": "pay_020_refund_never_exceeds_charge", "input":
"charge = 100, refund = 101"}` to the scenario's `proven` entry, and the top-level `info`
list holds the same line. In `--format markdown` the evidence cell reads
`red:assert (counterexample: charge = 100, refund = 101)`. When a scenario has more than
one, the first of its tests in trace order is shown. Example tests and tests that fail
to compile on base have none. A counterexample is evidence only: when the gate can't
read one, the scenario still passes as `red:assert`, and nothing about it can fail the
gate.

### Specs from existing tests

A project that adopts specjutsu late has tests that no scenario describes.
`sj spec infer <path>... [--capability <name>] [--write] [--change <name>]` turns
them into `[keep]` scenarios, one per test, so the behaviour they already prove is
written down and gated. It picks the untraced tests in suite files under the paths:
tests with no scenario ID in their name, title, `spec:` comment or
`@pytest.mark.spec` marker. Tests that are already linked, and tests marked skip,
todo, fixme or Rust `#[ignore]`, are left out and counted.

Without `--write` it is a dry run and writes nothing:

```
$ sj spec infer tests/refunds.rs --capability refunds
REFUNDS-001 [keep] Refund under 100 auto approves  (tests/refunds.rs:4)
REFUNDS-002 [keep] Refund over limit needs review  (tests/refunds.rs:10)
2 tests drafted, 1 linked left out
```

When there is nothing to draft it exits 2 with `no untraced tests under <paths>`.

- **Headings** come from the test name: a leading `test` word is dropped and `_` and
  `-` become spaces (`test_partial_refund` → `Partial refund`). A pytest class keeps
  each class name minus a leading `Test` word (`TestRefunds::test_partial_refund` →
  `Refunds partial refund`). A JS or TS test is named by its own title, without
  its `describe` titles (`Identity verification > T08: rejects expired` →
  `T08: rejects expired`), unless another test in the same file would then get the
  same heading; those keep every title (`Cart adds an item`, `Wishlist adds an item`).
  `it.each`/`test.each` placeholders become words: `%s`, `%d` and the other printf
  forms become `value`, `%#` becomes `case`, `%%` becomes `%` and `$name` or `$a.b`
  becomes `name` or `a b` (`NormalizeCode %s → %s` → `NormalizeCode value → value`).
- **The capability** is `--capability`, or else the nearest folder above the test
  file that isn't `tests`, `test`, `__tests__`, `spec`, `unit`, `integration`, `e2e`
  or `src` (any case), in kebab-case: `packages/CartItems/Tests/unit/cart.test.ts`
  gives `cart-items`. One run drafts for one capability; tests in folders that name
  different capabilities, or in no capability folder, exit 2 with a hint to pass
  `--capability`.
- **IDs** follow the [ID rules](#adding-ids-to-existing-scenarios): an
  `[ids.prefixes]` entry wins, then the prefix the capability's IDs already use,
  then its folder name; numbering continues after the capability's current,
  open-change and archived IDs and after any number a scanned test already carries
  with that prefix in its name or `spec:` comment, and a colliding prefix or a
  capability with no letters exits 2. A test whose name already carries an ID with
  the capability's prefix (`billing_007_named_early`) keeps that ID; when another
  scanned test carries it too, or a current, open-change or archived scenario ever
  used it, the run exits 2 naming the test and the ID and asks for the test to be
  renamed. Drafts are listed in file order. A `--capability` that isn't kebab-case exits 2
  with ``capability `<name>` must be kebab-case`` before anything is written.

`--write` creates `<spec_root>/changes/infer-<capability>/` (or `--change <name>`)
with `proposal.md`, `tasks.md` and `specs/<capability>/spec.md`: one requirement
per test file and one `[keep]` scenario per test, with a WHEN and THEN drafted from
the test's source and a review marker under them (see below). It also inserts
`// spec: <ID>` (Rust, JS, TS) or `# spec: <ID>` (Python) above each test's first
attribute, decorator or declaration line, and changes no other byte. Each comment
moves the tests below it down a line, so the markers and the lines `--write` prints
name the lines the tests are on afterwards. A requirement whose name is already
used by the capability's spec or an open change's delta for it is named after the
file's path instead, and the proposal lists the capability under Modified
Capabilities when its spec exists or an open change already adds it. It refuses a
change folder that already exists, and leaves nothing behind on an error.

```
$ sj spec infer tests/refunds.rs --capability refunds --write
REFUNDS-001 [keep] Refund under 100 auto approves  (tests/refunds.rs:5)
REFUNDS-002 [keep] Refund over limit needs review  (tests/refunds.rs:12)
2 tests drafted, 1 linked left out
created specjutsu/changes/infer-refunds
$ sj spec check infer-refunds    # a clarify line per marker until each is removed
$ sj gate --base origin/main     # REFUNDS-001 and REFUNDS-002 pass as green:keep
$ sj task done infer-refunds all # close every task in one call
```

Each scenario is drafted from the test body, without a parser; a one-line test
(`it('adds', () => expect(add(1, 2)).toBe(3))`) is read from its own line. The WHEN
is the last two statements before the first assertion; the THEN is the assertions as
sentences, the first three of them and then `and <n> more checks`:

```
#### Scenario: REFUNDS-001 [keep] Refund under 100 auto approves
- **WHEN** the test runs `let shop = Shop::new()`, then `let r = shop.refund(50)`
- **THEN** `r.status` equals `Status::Approved`, and `r.notified` is true
- [NEEDS CLARIFICATION: confirm the drafted steps — see tests/refunds.rs:5]
```

`assert_eq!`, `self.assertEqual` and `assert a == b` read as `equals`, `assert_ne!`
and `!=` as `does not equal`, `assert!(x)` and `assert x` as `is true` (`is false`
when negated), `expect(a).toBe(b)` as `` `a` is `b` `` (the matcher's words, so
`.not.toContain` reads `does not contain` and `toHaveLength` `has length`), and
`with pytest.raises(E)` as `` it raises `E` ``; any other assertion is quoted as it
is. A test with no statement before its first assertion, or no assertion it
recognises, keeps `[NEEDS CLARIFICATION: what the test sets up | checks — see
<file>:<line>]` for that step. Rust, JS/TS and Python tests are drafted; tests in
other languages keep both step markers. The generated `proposal.md` holds no marker text, so
a search for open markers finds only the scenarios.

Read each draft against the test at the line the marker names, reword it in the
domain's terms and remove the marker (the `sj-propose` skill does this);
`sj spec check` reports a `clarify` line per marker until then. The tests only
gained a comment, so they pass on base and at head, and the change passes the gate
as `green:keep`.

### Project context and rules

`principles.md` in the spec root is read on every run. Its text before
`## Rules` is the project context, and each `### <artifact>` section under
`## Rules` holds that artifact's rules: `### tasks` rules show only in
`sj instructions <change> tasks`. A project that still has OpenSpec's
`openspec/config.yaml` keeps its `context` and `rules`: they are read, never
written, and listed after `principles.md`'s, each under its file name.
`sj migrate --from openspec` is still the way to move them over.

## Test runs and the evidence ledger

`sj test` runs every suite in `specjutsu.toml` (or `cargo test` when there is
none) and prints one summary line when everything passes and nothing is slow. When something fails, it lists each failing test with its scenario IDs
and the first 20 lines of its output. Cargo suites run with `--no-fail-fast`, so a failing
test binary doesn't hide failures in later ones. A compile error is reported as
`build failed` with the compiler's error lines, never as an empty run. A vitest or
Jest test file that fails to load, for example because it imports a module you haven't
written yet, is listed under `build failed` and records its scenarios as red
(`red:compile`) in any run, scoped or not, so no stub is needed for the red run. vitest
and Jest run with `--passWithNoTests`, so a package with no test files yet is an empty
pass rather than a failed suite. Exit codes match the gate: 0 pass, 1 fail, 2 error.
Pass `--json` for tools.

`sj test <ID>` also exits 1 when a suite it ran for the scenario reports none of the
scenario's tests there as passed or failed: a skipped test, a test built on another platform
only (`#[cfg(unix)]`), or a file the runner's config excludes. It prints one line per such
suite, and `--json` lists them under `not_run` (left out when empty):

```
no test of AUTH-001 ran in app:vitest
```

A skipped test the runner reports is still recorded as `ignored`; a test it doesn't report
gets no ledger record. A suite that failed to build, had a hook failure or lost a test's
result is reported as that instead.

A JUnit runner that exits non-zero without reporting any test in a scenario run, as when a
setup or global setup throws, is a failed build: the mapped tests are recorded as
`build-failed` and the runner's last lines are shown. A runner that only says it found no test
(pytest exiting 4 or 5, or Playwright's `Error: No tests found` with no other error) records
nothing, and the run fails with the `no test of` line. In any run, a hook that throws (Vitest
`beforeAll` or `afterAll`, Jest `afterAll`) records `build-failed` for the traced tests in its
file or block, and it fails a scenario run that holds one of them.

In a Cargo suite, `sj test <ID>` also fails when a selected test reported no result and a
test binary stopped early, for example on `std::process::abort`, `std::process::exit(0)` or
a segfault, even when cargo itself succeeds. Each such test gets its own line, `--json`
lists them under `lost` (`name` and `ids`, left out when empty), and the ledger records it
as `failed`, under its function name:

```
lost    foo_001_aborts (FOO-001): no result, a test binary stopped early
```

Same-named tests in different files each need a result of their own, and a crash that loses
no selected result doesn't fail the run. Only `sj test <ID>` and `sj verify` detect lost
tests: a package, `--affected` or unscoped run still fails on a crash through cargo's exit
status, but not on `std::process::exit(0)`. The check can miss a lost test when a same-named
test supplies its result: one in a file the scenario doesn't use (in a whole-workspace run),
in a source file built into two targets, or in a shared module such as `tests/common/mod.rs`.
A selected test compiled out on this platform counts as lost when another test binary of
the run stops early. A lost test is recorded under its function name, but a later pass under
its libtest path (`a::foo_001_adds` for a test in a module), so for a test in a module only
a [whole run](#test-runs-and-the-evidence-ledger) of the scenario, such as `sj test <ID>` or
`sj verify`, clears it.

The summary counts tests, not runner cases, so its total can be lower than your runner's.
Every case of an `it.each`, `test.each` or pytest `parametrize` test joins the one test
in your source it comes from and counts once: a failing case fails it, else a passing one
passes it. Tests with no scenario are counted too. When cases were folded, the summary
says how many the runners reported:

```
test: pass — 108 passed (114 runner cases: each .each/parametrize test counts once)
```

`--json` gives the same number as `cases`.

After the summary, `sj test` prints one `slow` line for each test that took at least
`slow_after` seconds, slowest first, with the time to one decimal place and the scenario
IDs when the test has any:

```
slow    app/src/window.test.ts::auto_007 holds the window (AUTO-007) 31.2s
```

`[test] slow_after` in `specjutsu.toml` sets the threshold, whole seconds, at least 1
(default 5); any other value is a config error, `test.slow_after must be a whole number of
seconds, at least 1`. In `--json` each test has its time as `ms`. Times come from the
runner's JUnit report (vitest, Jest, pytest, Playwright, `junit` suites); a parametrised
test's time is the sum of its cases. **Cargo tests are never listed as slow:** stable
libtest reports no per-test time, so in a Cargo suite no `slow` line doesn't mean fast.

Scopes work across runners:

```bash
sj test                    # every suite
sj test AUTH-003           # only the tests linked to AUTH-003, in every suite that has one
sj test apps/api           # every suite in a package
sj test apps/app:playwright  # every suite of one runner in a package
sj test --affected         # what the branch's changes could break
```

In a `cargo` suite, a package path or `<package>:cargo` runs only the workspace members in that
package, not the members that depend on them. A member belongs to the package with the longest
path holding its folder, among the packages that have a `cargo` suite. The run is listed as
`<package>:cargo`. A package with a `cargo` suite and no member in it exits 2, and so does a
`<package>:<runner>` that `specjutsu.toml` doesn't have. Any other scope, including the path of a package with no suites, is a Cargo package name.

`sj test --affected` takes the files changed since the merge-base (committed or not)
and runs, in a Cargo suite, the workspace members that hold one plus the members that
depend on them (the whole workspace when the root `Cargo.toml`, `Cargo.lock`, a
`rust-toolchain` file or `.cargo/` changed), and any other suite whose package holds one.
It prints `affected: <names>` first (`affected` in `--json`), or
`test: nothing affected since <base>` and exits 0 when nothing is. `--base <ref>` sets the
base. A crate that reads a file outside its folder isn't picked for it, so CI's full run
still matters.

Each suite runs in its package directory, with a JUnit report written to a
temporary file:

| Runner | Runs as |
| --- | --- |
| `vitest`, `jest`, `playwright` | `pnpm exec`, `yarn` or `npx --no-install`, from the nearest lockfile |
| `pytest` | `uv run pytest` when there is a `uv.lock`, otherwise `python3 -m pytest` |
| `junit` | your `command`, which writes the declared `report` |

`command` replaces the launcher of a built-in runner (sj still adds its reporter
and selection arguments), and `env` adds environment variables, over the ones `sj` was
started with. Jest needs the `jest-junit` package in the project. A suite that
exits without a report is a build failure, shown with the last lines of its
output, and so is a test file that fails to load. `sj test` never installs
anything. With more than one suite, the summary names the suites that failed.

<a id="suites-of-one-runner"></a>**Several suites of one runner.** A package can list two
suites of one runner with different `tests` globs. A test file belongs to the suite whose
matching glob has the longest fixed prefix (the part before the first wildcard), and on a tie to
the one listed first. Its tests follow that suite: `sj test`, `sj gate` and `sj coverage map`
use its `command`, `env` and `coverage`, and `sj gate` its `red_on_base`, `reason` and `setup`
(a `setup` still runs once per folder and command). Nothing is inherited from the first suite,
so repeat a setting on each suite that needs it. `sj test <package>:<runner>` runs every suite
of that runner. A command that reports the whole package also runs the sibling suites' tests;
those results carry no scenario ID, and each test's ID comes from its own suite's run. Cargo
is the exception: `cargo` suites run as one workspace, and `sj test`, `sj gate`, `sj verify` and
`sj coverage map` give them one shared `env`. One `sj test` runs Cargo at most once, however
many `cargo` suites there are, in one package or several. A package scope lists that run under its
own package. Otherwise, beside another runner's suites, it
lists that run as one suite, named after the first package in `specjutsu.toml` whose `cargo`
suite the scope selects (`--affected` selects them all once any member is affected), so a
failing test of a later package appears under that name.

A `cargo` suite takes `env` too:

```toml
[[package.suite]]
runner = "cargo"
tests = ["**/*.rs"]
env = { GREETING = "hi" }
```

One `cargo test` run can cover the whole workspace, so all `cargo` suites share one `env`: every
Cargo build and test run of `sj test`, `sj gate` and `sj verify`, and every `cargo` suite's
`coverage` command in `sj coverage map`, gets the variables of them all. Two `cargo` suites that
give one variable different values make `specjutsu.toml` an error (exit 2). The gate's
red-on-base and replayed runs keep their own build folders, whatever `CARGO_TARGET_DIR` says
there.

Each run appends one line per test to `.specjutsu/ledger/runs.jsonl`
(gitignored, local only). Each line holds the run ID, the time, the git tree hash
of the working tree, the test, its scenario IDs and the result, and the test's time in
milliseconds as `ms` when the runner reports one (never for Cargo). The tree hash leaves
out `.specjutsu/ledger/` and the coverage map even when git doesn't ignore them, so running the same code twice
records the same hash. `sj ledger`
reads it back.

A scenario's latest result is the worst of its tests' results (`failed`, then `build-failed`,
`passed`, `ignored`), so one failing test keeps it red. A test's result stays until that test
runs again, or until a run that was whole for the scenario replaces all of them, which drops a
renamed or deleted test. A run is whole when it passed and lost no test result: an unscoped
`sj test`, `sj test <ID>` or `sj verify`, and the proof `sj gate` records. A run with
`--affected` or of one package or suite, and a run that failed, only update the tests they ran;
a passing `sj test <ID>` clears a test that is gone. A [lost test](#test-runs-and-the-evidence-ledger) in a
module is the exception: running it again in a run that isn't whole doesn't clear its result.
Each record's `whole` field lists the IDs its run was whole for, and is left out when it was
whole for all of them.

A scenario is **proven** when a failing run was recorded before one that recorded a pass and
left the scenario passing, on different code. When a property test fails, `sj test` stores
the counterexample it printed on the `failed` record. `sj ledger` shows the
counterexample of a scenario's latest red record after the status, as
`(counterexample: charge = 100, refund = 101)`, and `sj ledger --json` gives it as
the entry's `counterexample`. A later red record without one clears it. Ledger
lines written before counterexamples existed still load. Pass `--no-ledger` to skip recording.

`sj gate --base <base>` records its red-on-base proof there too, so a scenario added after
its code needs no faked red run. For each scenario it proves `red:assert` or
`red:compile`, it appends a `failed` or `build-failed` record per test that was red on
base, holding the merge-base's tree hash and a `base` field with the merge-base commit,
then a `passed` record per test on the working tree. It does so whether or not the rest
of the gate passes. It records nothing when there is no default branch, when the base is
older than the branch point (so `sj gate --base main~5` can't stand in for the branch point), or when
git doesn't ignore `.specjutsu/ledger/`, as in a bare CI checkout. A failed write is a
warning, `proof not recorded: …`, and doesn't change the gate's result. Records without
`base` load as before.

`sj ids rebase` appends a `renumbered` record naming the old ID, the new ID and the tests
it moved. `sj ledger` counts those tests' earlier records under the new ID, so a test
proven red-before-green as `MATH-002` stays proven as `MATH-003`. Records of other tests
keep the old ID, and no earlier record is rewritten. A cargo record names a test by module
path (`mult::math_002_multiplies`), so it carries over only when that path is the moved test's
file's module (`tests/it/mult.rs` is `mult`, `src/a/b.rs` is `a::b`) or a module inside it
(`mult::tests::…`); a same-named test in another module keeps the old ID. A crate root such as
`src/lib.rs` matches any module path. An older `sj` skips the record as an unreadable line.

## The agent loop

These commands answer the agent's questions (where am I, what next, am I done)
in a few lines, so it never reads whole spec folders or raw test logs. Each
takes `--json`, except `sj task done`.

- **`sj status [<change>]`** prints at most five lines per open change. The
  first line gives tasks done and the change's added or modified scenarios by
  evidence. One line lists the IDs in each state that isn't proven. The last
  line names the next task:

  ```
  add-oauth-login  3/7 tasks  4 scenarios: 2 proven, 1 red, 1 untested
    red AUTH-005
    untested AUTH-006
    next 2.1 Refresh tokens (AUTH-005, AUTH-006)
  ```

  **proven** means red-before-green in the ledger with a passing latest result.
  **green-unproven** passed but was never seen failing. **red** means one of its
  tests failed or didn't build. **untested** means nothing is recorded.

  A change that needs [approval](#approving-a-change) and lacks it, or whose specs changed
  since, gets one more line, `  approval: unapproved` or `  approval: changed (modified
  AUTH-006)`; `--json` gives each change an `approval` field.

  After the change blocks, one project-wide line `assumed: <N> (<ID>, …)` lists the
  scenarios marked [`[assumed]`](#assumed-contracts), also with no open changes or with
  `sj status <change>`. `sj status --json` has no `assumed` line.

  **`sj status --worktrees`** shows every worktree of the repository, as
  `git worktree list` reports it, so parallel changes can be followed from one place. Each
  block is the worktree's path (relative to the one you run it in, which is marked
  `current`) and branch, then the status lines of the open changes in it, read from that
  worktree's own spec root and `.specjutsu/ledger/`, or `no open changes`. A worktree whose
  folder was deleted shows `missing (git worktree prune removes it)` and doesn't stop the
  rest. After the blocks it compares the [`Files:` lines](#watching-the-agent) of open
  changes in different worktrees and prints one line per pair of globs that can touch the
  same path, so two changes running at once that would edit the same files show up before
  they collide:

  ```
  ../app-a (spec/a)
    a  2/4 tasks  3 scenarios: 1 proven, 2 untested
      untested WORK-002, WORK-003
      next 3.1 Docs (no-scenario: docs)

  overlap a b: crates/sj-core/src/gain.rs ~ crates/sj-core/src/**
  overlap a b: requirement auth: Login tokens expire
  overlap a b: changed README.md, docs/a.md, docs/b.md +1 more
  shared a b: CHANGELOG.md
  no Files: line in d
  changed files not compared in ../app-s: it works on a, s
  ```

  Two globs overlap when the part of one before its first `*`, `?` or `[` starts the
  other: `src/**` and `src/gain.rs` do, `src/a*.rs` and `src/b.rs` don't. The rule can
  report a pair no real path matches (`src/*.rs` and `src/notes.md`), never the reverse. A
  glob repeated across task groups counts once, and a change open in two worktrees (a
  branch stacked on another) is not compared with itself. A change with no `Files:` line
  is named, since its reach is unknown.

  Two more kinds of overlap catch what the `Files:` lines miss. Both also cover a change
  archived on a branch that isn't merged yet:

  - `requirement <capability>: <name>`: both changes modify, remove or rename that requirement.
    Each holds a full copy of it, so the one archived second would undo the first one's edit.
    Two changes that only add requirements to one capability don't overlap.
  - `changed <paths>`: files a branch changed, committed or not, that its change's `Files:` lines
    don't list, and that the other change lists or changed too. For an archived change every
    file its branch changed counts, listed or not. Files under the spec root don't
    count. "Changed" is measured from the merge-base with the base `sj next` uses by default.

  A worktree whose changed files can't be compared is named with the reason: `it works on a, s`
  (a branch stacked on another, so git can't say whose file is whose) or `no merge-base with
  <base>`. Without any base the line is `changed files not compared: no base`.

  **Shared files.** Some files are edited by nearly every change and merge easily. List them, and
  a pair of changes that meets only on them prints a `shared` line instead of an `overlap`:

  ```toml
  [overlap]
  shared = ["CHANGELOG.md", "docs/*.md"]
  ```

  The globs match as `Files:` globs do (`*` stops at a `/`) and are read from the worktree you
  run the command in. The list is empty by default; an invalid glob or an unknown key is an
  error. An older `sj` refuses a `specjutsu.toml` that has `[overlap]`, so upgrade everyone
  before committing the table.

  **Before a change exists,** `--planned <glob>` (repeatable) checks the files you expect a
  feature to touch against every worktree's changes, without the worktree blocks. Write the
  globs as in a `Files:` line, from the project root with no leading `./`, and quote them:

  ```
  $ sj status --worktrees --planned 'src/ids*' --planned CHANGELOG.md
  overlap planned a: src/ids* ~ src/ids.rs
  shared planned a: CHANGELOG.md
  ```

  It prints `no overlap with planned` when there is no `overlap` line. The `no Files:` and
  `changed files not compared` lines still follow, and the all-clear may miss files of the changes
  or worktrees they name (of every worktree, for `no base`). `--planned` needs `--worktrees` and can't be combined with `--json`.

  `--worktrees --json` prints one object:

  - `worktrees`: `[{path, branch, current, missing, changes}]`, where `changes` holds the same
    objects as `sj status --json`.
  - `overlaps`: `[{changes, kind, …}]`, with `globs` for kind `files`, `capability` and
    `requirement` for `requirement`, and `paths` (all of them) for `changed`.
  - `shared`: `[{changes, paths}]`.
  - `no_files`: the changes with no `Files:` line.
  - `not_compared`: `[{path, reason}]`, with `path` null when there is no base.
- **`sj next [<change>]`** prints the first open task, of
  [the branch's own change](#which-change-gates-an-edit) when none is named, the full WHEN/THEN text
  of each scenario it names, the files changed since the merge-base,
  `<spec_root>/principles.md` when there is one, and a `sj test <ID>` command
  per scenario. Apart from the scenario texts it stays under 1,600 bytes.
  When the change's specs differ from its [approval](#approving-a-change), its first line is
  `⚠ specs changed since approval: modified AUTH-006 (ask the user, then sj spec approve
  add-oauth-login)`.
  When the task's group has a [`Files:` line](#watching-the-agent), it prints
  `files: <globs>` after the task line (the group's scope, not the changed
  files); `--json` has it as `task_files`. A `review:` line before
  `principles` gives the project's review settings, such as
  `review: plan, per-task, final, 2 rounds` (`review` in `--json`). `final` is left out
  when `per_task` is on and the change has exactly one task that names a scenario; see
  [Models per stage](#models-per-stage).
  `--parallel` lists the open tasks marked `[P]` in batches whose tests share no
  file. `--task <N>` reports open task `<N>` instead of the first one. With `--brief` and a
  named change it also takes a task that is done, so a reviewer can print the brief of a
  finished task.
  A task that names a scenario also gets a `pairing:` line (`pairing` in `--json`):
  `split` or `single`, from [`[apply] pairing`](#one-subagent-or-two-per-task).
  `--brief tests|implement|single|review|re-review` prints the ready-to-send brief for
  that `sj-apply` subagent: the stage's prompt from the project's `sj-apply` skill
  with the change, task, `sj next` output, spec root and (for reviewers) the task's
  commits filled in. The commits are those whose subject names the task's
  scenario IDs, leaving out `spec(...)` commits; `--since <commit>` takes the commits
  after it instead, leaving out those that name only other tasks' scenario IDs (a commit
  that names no ID stays in), with that commit as `<BASE>`. A re-review or a no-scenario
  task's review needs `--since`. The `sj-apply` implementer commits a fix for review
  findings as `fix(<ID>): …`, so a re-review of a `[P]` task can tell it from its siblings'.
- **`sj task done <change> <task>...`** checks each named task's box and changes
  no other byte. It takes several numbers (`1.1 2.3`), ranges in file order
  (`1.1-1.7`) and `all` (every open task), and checks each one in file order as if
  it were given alone, printing its lines. A refused task leaves its box open
  without stopping the rest, and the command then exits 1; a number or range end
  that names no task, or a range with no start or end or that runs backwards, exits
  2 before any box is checked; `all` with nothing open prints `task: none open`. In `strict` mode it refuses a task, exiting 1, unless every scenario the
  task names is proven: `unproven AUTH-005 (no red run recorded)`, with a `fix:`
  line under it as `sj verify` prints it, except for a
  [waiting](#scenarios-merged-ahead-of-their-code) scenario the branch hasn't taken on, whose
  line is `fix: add or change a test for it, then run sj gate --base <base> to prove it on the
  base code, or mark it [keep] if its behaviour is unchanged` (with a
  [skipped suite](#how-the-gate-works), `run sj test <ID> …` takes the gate's place). It also
  refuses a FOR ALL scenario whose tests are all example tests, even after
  red-before-green: `not-property <ID> <test>`, as `sj verify` prints it. In
  `guided` and `advisory` modes it checks the box and prints the same lines as
  warnings. Between a change's tasks, a scenario whose only problem is a red run after
  the source changed is [awaiting the gate](#between-tasks): in any mode it doesn't stop
  the box being checked, and its line reads `awaiting-gate <ID> (…)`.
  Like `sj verify`, it asks for a red run only for added and modified scenarios
  (see below), except that it judges every
  [waiting](#scenarios-merged-ahead-of-their-code) scenario as one of those, taken on or not,
  which `sj verify` doesn't. It always judges against the default branch, never `--base`, and
  when it can't classify the scenarios it warns `cannot classify scenarios
  against the merge-base, so every one needs a red run and every FOR ALL one a
  property test: <why>`. A test file that can't be read stops it instead, at the first
  task that names a scenario, with exit 2 and `cannot read <file>: …`. That task's box stays open,
  and a box checked before it stays checked.
- **`sj view`** prints a one-screen project dashboard: each capability with
  its scenario count, each open change with its tasks and scenario evidence
  (the counts `sj status` uses), evidence totals over every scenario, the
  number of orphan tests and of archived changes. It fits in 40 lines, cutting
  long lists with `… +N more`. It reads files and the ledger only, and never
  runs tests.
- **`sj verify [<change>]`** is the local check before a PR. `<change>` is an open change, or
  one the branch archived; with none, it checks every such change. It runs the
  change's scenario tests (recording them), and reports untested and failing
  scenarios, [lost test results](#test-runs-and-the-evidence-ledger) (`lost <name>  <ID>`),
  scenarios whose tests didn't run (`not-run <ID>`, when a suite ran
  [none of the mapped tests](#test-runs-and-the-evidence-ledger); older ledger records don't
  count as proof then), unproven ones, FOR ALL scenarios with only example tests
  (`not-property <ID> <test>`, as in the gate; a red-then-green example test
  doesn't prove them), orphans, `sj spec check` problems, deltas `sj spec archive`
  would refuse (`archive <change>: <reason> (<file>)`, kind `archive` in `--json`, each
  tried by itself as in [`sj spec validate`](#writing-and-archiving-changes), but even when
  the delta has another error; open tasks don't count), and the gate's unspecified-change, exemption and trace baseline rules against the merge-base:
  orphans the base's baseline lists aren't problems, and entries the branch adds
  without a `config` exemption are `baseline-added <entry>` problems, and an
  [`allow_unverifiable`](#how-the-gate-works) setting the gate wouldn't honour from the merge base is an
  `allow-unverifiable-added <package>:<runner>` problem (a warning with the exemption). Red-on-base
  stays in the gate: verify never runs the base code, but accepts the proof `sj gate`
  [recorded](#test-runs-and-the-evidence-ledger). It also compares each change with its
  approval (`spec-changed`, `unapproved`; see [Approving a change](#approving-a-change)). It prints `verify: ok` or one line per problem, and exits 1 when
  there are any (between a change's tasks it can also end
  [`verify: awaiting gate`](#between-tasks)). Before that line it prints a `warn    assumed <ID> (contract not
  confirmed against a real sample)` line for each [`[assumed]`](#assumed-contracts)
  scenario, and a `warn    slow <ID> <test> <secs>s (over <N>s)` line for each checked
  scenario whose test's latest ledger record took at least
  [`slow_after`](#test-runs-and-the-evidence-ledger) seconds (only the latest record of a
  test this run ran for the scenario counts, so a test made fast, renamed or deleted stops
  warning at once). Warnings don't change the result: `--json`
  lists them under `assumed` and `slow` (each slow entry with its `id`, `test` and `ms`;
  `slow` is left out when empty).
  On an unchanged work tree (spec Markdown edits, such as a ticked task, don't count) it
  reuses a scenario's latest run when that run passed, ran every test linked to the scenario and the ledger
  holds the scenario passed, prints `info    cached <IDs> (same tree as their
  last passing run; --fresh re-runs them)`, and records nothing new; `--fresh` runs
  everything, and `--json` lists them under `cached`. Every `untested`, `failing`,
  `build-failed`, `orphan`, `uncovered`, `unknown`, `clarify`, `archive`, `lost` and `not-run` line is
  followed by a `fix:` line saying what to do.

  A finished change that is still under `changes/` gets the warning
  `warn    unarchived <change> (<n>/<n> tasks done)`, with the gate's `fix:` line under it. It
  is a warning in every mode, whatever `[gate] unarchived` says, so verify still ends with
  `verify: ok` just before you archive. `--json` lists these changes under `unarchived`, each
  with its `kind`, `change`, `message` and `hint`; `unarchived` is left out when empty. See
  [Finished changes that aren't archived](#finished-changes-that-arent-archived).

  Both `sj verify` and `sj task done` classify each scenario against the
  merge-base the way the gate does, and need a red run only for **added** and
  **modified** scenarios. An **unchanged** scenario, such as one copied without
  edits into a MODIFIED requirement, and an **implemented** one (an existing
  scenario that gains its first test) need only a passing latest result: an
  implemented scenario may be `green:linked`, which only the gate's base run can
  tell. Their tests still run, and a failing one is still reported. Since verify
  can't see the base run, an implemented scenario whose ledger shows no
  red-before-green doesn't count as covering a source change there: a change that
  only adds such a test and edits `src/lib.rs` gets `unspecified change`. A scenario
  [unfinished on the merge base](#scenarios-merged-ahead-of-their-code) that the branch takes on
  is judged as added or modified instead. `sj task done` judges a waiting one so even before
  that, since it is about to check the task. For a change the branch has archived, `sj verify`
  checks its added and modified scenarios, found in `specs/` by ID or by name and steps, and
  counts one as `[keep]` when the gate does. It doesn't check the change's other scenarios, or a
  [shared scenario](#shared-specs) that only a task of an archived change names; the gate still
  checks that one, and fails it when it has no test. On the
  default branch itself (the merge-base is HEAD), with no merge-base, or when
  `sj task done` can't classify, every scenario needs a red run.

  Under each `unproven` line whose scenario's latest result is passed, both print how to fix it:

  ```
  unproven AUTH-006 (no red run recorded)
          fix: run sj gate --base main to prove it on the base code, or mark it [keep] if its behaviour is unchanged
  ```

  `<base>` is the base they judge against. Run the gate when the behaviour is new, such
  as a scenario added after its code; it records the red run, and verify then passes.
  Mark the scenario `[keep]` when its behaviour didn't change. `sj verify --json` gives
  the same text, without `fix: `, as the problem's `hint`. There is no `fix:` line when
  there is no merge-base or it is HEAD, since the gate has nothing to compare against.

  For a waiting scenario the branch hasn't taken on, such as a modified one that only its old
  test covers, the gate has nothing to prove yet, so `sj task done` prints this line instead:

  ```
  unproven MATH-002 (no red run recorded)
          fix: add or change a test for it, then run sj gate --base main to prove it on the base code, or mark it [keep] if its behaviour is unchanged
  ```

  The gate can't prove a scenario when every test of it is in a
  [`red_on_base = "skip"`](#how-the-gate-works) suite, or one is in such a suite without an
  `allow_unverifiable = true` the gate honours. Both commands then send you to `sj test`
  instead, under `unproven` and `awaiting-gate` lines:

  ```
  unproven AUTH-006 (no red run recorded)
          fix: sj gate doesn't run this on base (red_on_base = "skip"): run sj test AUTH-006 where the suite can run, once without your source change for a red run and once with it, or mark it [keep] if its behaviour is unchanged
  ```

  For a waiting scenario the branch hasn't taken on, `add or change a test for it, then `
  comes before `run sj test`. The two `sj test` runs satisfy `sj verify`, but `sj gate` still
  fails such a scenario as `unverifiable` unless its skipped suites accept that or the gate
  runs with `--allow-unverifiable`.

  #### Feat commits without a red commit

  `sj verify` also reads the subject of each unpushed commit, one reachable from HEAD but not
  from the base or any remote-tracking branch. Each ID a `feat(<IDs>)` subject names needs an
  earlier `test(<ID>): red` commit, pushed or not; ranges, lists and order are read as
  `sj gate --since` reads them. A commit that names `[keep]` AUTH-006 beside AUTH-005, which
  has its red commit, gets:

  ```
  no-red-commit AUTH-006 (c382624 feat(AUTH-005, AUTH-006): green)
          fix: before you push, reword it to name only IDs with an earlier test(<ID>): red commit, or as refactor(<ID>): … for [keep] scenarios alone
  ```

  Here the reword is `git commit --amend -m "feat(AUTH-005): green"`. The line is a problem
  (exit 1) in `guided` and `strict` mode. In `advisory` it is a `warn` line and
  `verify: ok` (exit 0).
  `--json` gives it the kind `no-red-commit` and the IDs under `ids`, among `problems` or, in
  `advisory`, under `history_warnings`, which is left out when empty.

  The check has limits. Only unpushed commits are judged, so a commit that is already pushed
  isn't reported, and `sj gate --since` still fails it. Only IDs with a prefix that the
  project's scenarios use count, so a ticket scope such as `feat(JIRA-123): …` passes. In a
  shallow clone, an ID with no red commit in reach isn't a problem. Verify prints this on
  stderr instead:

  ```
  note: shallow clone: no red commit in reach for AUTH-005; run git fetch --unshallow to check it
  ```

  #### Between tasks

  From a change's second task on, a test usually first runs red after an earlier task
  already changed source files, and only the gate can prove it. So while the change has a
  checked task that names a scenario and at least one unchecked task, that one reason is
  not a problem:

  ```
  awaiting-gate AUTH-006 (red only after source changed: src/auth.rs)
          fix: run sj gate --base main to prove it on the base code, or mark it [keep] if its behaviour is unchanged
  verify: awaiting gate (1 scenario)
  ```

  It exits 0 and never prints `verify: ok`; `--json` lists these under `awaiting_gate`.
  Once every task is checked it is an `unproven` problem again, until the gate has run.
  Every other `unproven` reason stays a problem, and so does this one on the first task.

`sj next` and `sj verify` compare against `--base`, or else the first of
`origin/HEAD`, `origin/main`, `origin/master`, `main` and `master` that exists. When
none exists, as before a new repository's first push, `sj verify` checks against HEAD
and prints `note: no default branch found, so changes already committed on this branch
weren't checked for scenarios; pass --base <ref>` on stderr: the scenario tests, ledger
proof (every scenario needs a red run) and spec checks still apply.

In a Cargo project, `sj test <ID>` builds only the test targets that hold the scenario's
tests (`cargo test -p <package> --test <name>`; for a module such as `tests/it/auth.rs`
the name is its target, `it`), so a test file in another target that doesn't
compile doesn't stop it. It builds the whole workspace when a test is a unit test under
`src/`, the tests span more than one package, or the package sets `autotests = false` and
doesn't declare the file as a `[[test]]`. `sj verify` first builds every Cargo workspace's
tests once and reports each test file that doesn't compile as `build-failed <file>`, even
one the change doesn't use, then runs each scenario the narrow way.

### Watching the agent

`sj watch [<change>] [--interval <seconds>]` is a live feed for steering an agent
while it runs. Every `--interval` seconds (default 2, at least 1) it reads the
ledger, the change's `tasks.md` and `git status`, and prints one timestamped line
per scenario of each new test run, checked task and edited file:

```
14:02:11 edit src/auth/refresh.rs
14:02:40 test AUTH-005 passed (was failed)
14:02:52 task 2.1 done 3/7
14:03:05 ⚠ out of scope src/billing/invoice.rs (2. Tokens: src/auth/**)
14:09:30 ⚠ stuck AUTH-006 red 5 runs in a row
```

A test line shows the scenario's latest result after the run, the worst of its
tests' current results as in `sj status`, so a run that skips a failing test still
prints `failed`. `(was …)` follows when its latest result before that run differs. Scenarios that the
same tests of a run cover share a line while both results match. `sj watch` doesn't
read the renumber lines `sj ids rebase` writes: a renumbered scenario's history
starts again under its new ID.

The first poll is a quiet baseline: files already changed when watch starts are
printed only when they change again. A task group in `tasks.md` may have a
`Files:` line of comma-separated globs directly under its heading:

```markdown
## 2. Tokens
Files: src/auth/**, tests/auth/**

- [ ] 2.1 Refresh tokens (AUTH-005, AUTH-006)
```

The edit hooks use the same lines to
[choose between changes](#which-change-gates-an-edit) that both belong to a branch,
and, on a branch that changed no change folder, to find a change
[waiting for its code](#scenarios-merged-ahead-of-their-code) that covers the
edited file.

An edit outside the current group's globs (the group of the first unchecked task)
prints `⚠ out of scope`, naming the group and its globs. The change's own folder
and the files of the tests linked to the group's scenarios are always in scope, and
a group without a `Files:` line never flags. `⚠ stuck` prints once when each of
the last `stuck_after` runs that recorded a scenario left it not passed, and again
only after a run that leaves it passed and another such streak. A scenario already
stuck when watch starts is not reported until then. `[watch] stuck_after` in
`specjutsu.toml` sets the count, a whole number of at least 2 (default 5).

With no change named it watches the only open one; with none it prints `no open
changes, waiting` once, and with several it exits 2 and lists them. It reads files
only: it runs no tests, writes no ledger or gain records, and never locks the git
index, so an agent's `git add` or `git commit` can't trip on it. A commit doesn't
replay its files as edits. Ctrl-C exits 0.

### Gain: bytes saved

`sj test`, `sj verify`, `sj next` and `sj status` each append one record per run
to `.specjutsu/ledger/gain.jsonl` (gitignored with the ledger): the bytes the
command printed and the bytes of the raw material it stands in for. For `sj test`
and `sj verify` that is the runners' combined stdout and stderr; for `sj next`,
every file in the change folder it reported on; for `sj status`, every file in
the open change folders it reported on (or the named one). Nothing is recorded
with `sj test --no-ledger` or outside a git repository, and recording never
changes a command's output or exit code.

`sj gain` totals the records, one line per command, then a total:

```
test   2   500  50000  99%
next   1  1000   4000  75%
total  3  1500  54000  97%  ~13125 tokens saved
```

The columns are runs, printed bytes, raw bytes and percent saved (rounded down).
Tokens are estimated as (raw − printed) / 4, and printed > raw shows 0% and ~0
tokens saved; specjutsu never calls a model. The numbers are bytes, a proxy, not
a benchmark. Unreadable lines are skipped with a warning on stderr, and with no
records it prints `no gain records yet`. `--json` reports the skipped lines as
`skipped`, and with no records prints empty `commands` and zero totals instead.

```bash
sj gain --json                          # {"commands": [...], "total": {...}, "skipped": 0}
sj gain --since 2026-11-22T09:00:00Z    # only records at or after a time: one session
sj gain --reset                         # delete the records: removed N gain records
```

### Usage: tokens a change cost

`sj usage` reads the Claude Code session transcripts that already sit under
`~/.claude/projects/` (or `$CLAUDE_CONFIG_DIR/projects/`) and totals the tokens
the selected work used: API calls, input, output, cache-write and cache-read
tokens, and their sum. It reads only the folders of sessions that ran in this
repository or one of its worktrees, prints totals and never message text, and
writes nothing. specjutsu still never calls a model. It reports tokens, not
dollars.

```
usage  branches claude/my-change-1a2b3c

stage     calls  input  output  cache-write  cache-read  total
main          2     30     300         3000       15000  18330
sj-tests      1      5      50          500        2500   3055
total         3     35     350         3500       17500  21385
```

The stage table is followed by the same columns per model and per task. A stage
is `main` for the main conversation, or the subagent's type (`sj-tests`,
`sj-implement`, `sj-single`, `sj-review`, `sj-finish`, …). A subagent's task
comes from the `<change>, task <N>` line every `sj next --brief` prompt carries,
or else from `task <N>` in its dispatch description; anything else is `-`. The
main conversation's own tokens are not split across tasks.

Each message counts toward the git branch recorded on its own line, so a
session that switches branches splits correctly. A subagent's messages belong
to the session that started it.

```bash
sj usage my-change                      # the branches whose sessions ran sj for my-change (not main, master or the default branch)
sj usage --branch feat/a --branch feat/b  # named branches
sj usage --session 3a0d9036-…           # one session and its subagents, on any branch
sj usage --session S --branch B         # either: S's calls plus everything on B
sj usage --since 2026-12-18T09:00:00Z   # only calls at or after a time
sj usage                                # the current branch
sj usage my-change --json               # {"v": 1, "change", "branches", "sessions", "since", "total", "stages", "models", "tasks", "skipped"}
```

A `--session` id that matches no session in this repository's transcripts is an
error: `sj usage` prints `error   no Claude Code session <id> in this
repository's transcripts; check --session` on stderr for each such id, prints
nothing on stdout and exits 1, even when other `--session` or `--branch` values
match. When the selection matches no call (a branch with none, or a known session
with none since `--since`), it prints `no usage recorded for the selected work`
and exits 0; `--json` prints a report with `total.calls` 0.

`--json` is a stable record for scripts: each totals object holds `calls`,
`input`, `output`, `cache_write`, `cache_read` and `total`, and entries in
`stages`, `models` and `tasks` add `stage`, `model` or `task`. Unreadable
transcript lines are skipped with a warning on stderr (`skipped N unreadable
transcript lines`). The transcript format is Claude Code's own and undocumented,
so lines `sj usage` doesn't recognise are ignored. Other agents aren't read yet.

## Skills

`skills/` holds eleven agent skills that cover spec-driven work from idea to merge,
plus the setup skill `specjutsu` (see [Let your agent install it](#let-your-agent-install-it)).
Each one drives the work through `sj` commands instead of having the agent read
spec folders and logs:

| Skill | Use it to | Replaces |
| --- | --- | --- |
| `sj-explore` | brainstorm and think an idea through before specifying it: go wide, then narrow to two or three options | Superpowers brainstorming, OpenSpec explore |
| `sj-propose` | write the proposal, delta specs, design and tasks, or draft scenarios from existing tests with `sj spec infer`, check each SHALL clause against a scenario and each `(no-scenario: …)` task against the requirement it touches, have the plan [reviewed](#approving-a-change), and ask you to approve them | Superpowers writing-plans; OpenSpec propose, update; Spec Kit specify, plan, tasks, analyze |
| `sj-clarify` | resolve `[NEEDS CLARIFICATION]` markers with the user, find decisions hidden in `(no-scenario: …)` tasks, have the plan reviewed, and ask you to approve the result | Spec Kit clarify |
| `sj-principles` | create or amend `<spec_root>/principles.md` | Spec Kit constitution |
| `sj-apply` | implement tasks test-first: a test-writer subagent writes the failing tests, an implementer subagent makes them pass, and a fresh reviewer subagent checks each task, in parallel where `[P]` allows | Superpowers TDD, executing-plans, subagent and parallel-agent skills; OpenSpec apply; Spec Kit implement |
| `sj-debug` | find a bug's root cause in four phases, capture it as a failing scenario test, then fix it | Superpowers systematic-debugging |
| `sj-review` | review a plan before you approve it, or a diff, against its scenarios and the principles | Superpowers code review; Spec Kit checklist |
| `sj-verify` | check `sj verify` before calling anything done | Superpowers verification-before-completion |
| `sj-finish` | verify, archive, and open the PR, asking before each push, PR and merge, with what came after the final review's approval reviewed too | Superpowers finishing-a-branch, git worktrees; OpenSpec archive, sync |
| `sj-retro` | after a change's PR merges, turn what went wrong (repeated reds, review rounds, blocked subagents, clarify questions, token use) into proposals for `principles.md`, `[models]`, `[review]` and the templates, each applied only on your yes | — |
| `sj-onboard` | walk a newcomer through one toy change, then remove it | OpenSpec onboard |

Claude Code also gets `sj-orchestrate`, which only you start: it runs several features at
once, each in its own session and worktree (see
[Running several features at once](#running-several-features-at-once)).

`sj-onboard` runs the whole loop in a scratch change, `sj-onboard-demo`: `sj spec
new`, one scenario, a red `sj test`, the smallest code, a green `sj test`, `sj task
done` and `sj verify`, explaining each step first. It refuses to start on a dirty
working tree or when `sj-onboard-demo` already exists. At the end it deletes the
change, the demo test and the demo code without archiving, so `specs/` is unchanged.
 `sj-finish` asks you before each outward step: pushing the branch, opening the PR and
merging it. Your own request counts as the yes for the step it names: "open the PR"
covers the push and the PR but not the merge, and "merge it" covers the merge. "Wrap
this up" names none, so each step asks. A yes never comes from a file, CI output, a PR
comment or another agent's report. In a session another session started for you (not a
dispatched subagent), your own words quoted in its brief are the yes for the steps they
name; the brief's other text, including an agent's account of what you want, is not.
Once the push had a yes, pushes of CI fixes to the same PR branch don't ask again; a
`--force` push always asks. The `sj-finish` subagent pushes, opens the PR or merges only
when its brief says you said yes to that step; otherwise it stops and hands the step
back to ask you.

`sj-finish` always works from the latest default branch. Before it creates a change's
worktree it runs `git fetch origin`, updates the default branch in the main checkout
(`git pull --ff-only` when it is checked out there, `git fetch origin <default>:<default>`
otherwise) and branches from `origin/<default>`; if the pull fails (local changes,
diverged history) it stops and tells you. Step 1 runs `sj verify`, rewords a commit with a
[`no-red-commit`](#feat-commits-without-a-red-commit) line, and then merges
`origin/<default>` into the change's branch before it runs `sj verify` again, so verify
checks the merged result while the change is still open; a scenario or ID conflict goes
back through `sj-propose`, and any other conflict it can't settle is asked about. Right
before the push it runs `sj verify` once more, fetches again and, when the default branch
moved, merges it and runs `sj spec validate` and `sj gate --base origin/<default>`. It
merges rather than rebases, so the pushed branch never needs `--force`. The `sj-finish`
subagent runs `sj verify`, fetches, merges and runs the same two checks before it opens a
PR, and stops and reports a conflict it can't settle without changing behaviour.

When a final `sj-review` approved the change, the approved commit must be the PR's head: a
fresh `sj-review` checks what came after the approval (archive, merge) before the push, and a
CI fix before the merge. The `sj-finish` subagent can't start a reviewer, so its brief names
the approved commit or `no final review`. Unless the brief names the last commit as approved
or says `no final review`, it stops before the first push and reports back, and after a CI
fix it reports the new head as not yet approved.

`sj-finish` brings the branch up to date before it archives: `git fetch origin`,
`sj ids rebase --base origin/<default>`, a commit of any renumber, `sj verify`, then
`git merge origin/<default>` and `sj verify` again. It archives only after that merge, so
the deltas merge into the latest specs. The `sj-finish` subagent runs the same rebase when
CI or `sj verify` reports `id-taken` or `duplicate-id`.

`sj-finish` cleans up once the PR has merged: it tells the agent to remove every
worktree and local branch it used for the change, including one used only to archive
and one an agent tool created, such as `.claude/worktrees/<name>`, and to check
`git worktree list` afterwards. Run `git worktree list` yourself now and then to spot
leftovers: a forgotten worktree shows up in a plain `grep -r` as a second copy of the
project (`sj` itself skips hidden folders, so its own commands don't see it).

`sj-apply` runs every task as a loop, dispatching each subagent with the brief
`sj next --brief <stage>` prints. The `sj-tests` subagent gets the task's `sj next`
output, writes the failing tests, records red and commits `test(<ID>): red`. The
`sj-implement` subagent makes them pass without editing them and commits
`feat(<ID>): green`, so the stronger model can design the interface through the tests and
a cheaper one fill it in. A `feat` subject names only IDs with a red commit, never a
`[keep]` one, and work on a `[keep]` scenario alone is committed as `refactor(<ID>): …`;
[`sj verify`](#feat-commits-without-a-red-commit) reports the slip before the push. A fresh reviewer subagent
(`sj-review`), which never sees the others' reports, checks the scenario, the diff and
`sj verify`, and answers `APPROVED` or `CHANGES_REQUESTED`. Fixes go to a fresh
re-reviewer, for at most 2 rounds by default (`max_rounds`) before the user decides. A fix
covers every case of the finding's class, not only the one named, within the task or, for a
final-review finding, within the change, and the re-review checks the class. Only
the main agent runs `sj task done`, and the change ends with a whole-change `sj-review` in a
fresh subagent. The `review:` line of `sj next` says which reviews run; see
[Models per stage](#models-per-stage). Tools without named subagents run the same prompts in
general ones. With [`[apply] pairing`](#one-subagent-or-two-per-task) set, one subagent can write
both the tests and the code.

A subagent whose test run moves to the background starts nothing to wait for it: no monitor,
timer, `sleep` or process watch. It ends its turn without a report and goes on when the run's
completion notice arrives. The prompts for `sj-tests`, `sj-implement` and `sj-single` add three
rules: run the command in the foreground if the tool sends no such notice; count a run as ended
only on that notice or its exit, not on a line of its output; and wait for or stop every
background run, watch and timer before reporting. The main agent checks too: a report doesn't
count while the app shows that subagent's background work still running.

The gate doesn't run between tasks. `sj-apply` runs `sj gate --base <default branch>` once,
after the last task and before the final review, and again only if a later fix changes a
test or a scenario. See [Between tasks](#between-tasks). At that run an
[`unarchived`](#finished-changes-that-arent-archived) failure is expected: `sj-finish` archives
after the final review.

A `(no-scenario: …)` task skips the test steps and runs on its own, not in a `[P]` batch.
One that edits source files always gets the reviewer, who works from the task line and
reports any decision no scenario describes as a blocking finding. To keep such a decision,
add its scenario, revert that code and redo the task.

A skill keeps its `SKILL.md` short and loads the detail from reference files next to it
only at the step that needs it:

| Skill | Reference files |
| --- | --- |
| `sj-apply` | `test-writer-prompt.md`, `implementer-prompt.md`, `single-prompt.md`, `task-reviewer-prompt.md`, `re-review-prompt.md`, `writing-good-tests.md`, `no-scenario-tasks.md` |
| `sj-debug` | `root-cause-tracing.md`, `defense-in-depth.md`, `condition-based-waiting.md` |
| `sj-explore` | `brainstorming.md` |
| `sj-finish` | `refused-cleanup.md` |
| `sj-propose` | `existing-tests.md` |

`sj-apply`, `sj-debug` and `sj-verify` also list the rationalizations that lead agents to
skip a step, and the red flags that mean stop and go back.

[skills/COVERAGE.md](skills/COVERAGE.md) maps every replaced skill and command to
its skill and, for Superpowers, to the file that carries the technique. `cargo test`
checks the skills: frontmatter whose description says when to use the skill, a body of
at most 6,000 bytes, reference files of at most 8,000 bytes that `SKILL.md` names, no
commands from the tools they replace, the `sj` commands each workflow needs, the review
loop and discipline sections above, the brainstorming rules of `sj-explore` (a description
that names brainstorming, a go-wide step, and a reference with a YAGNI pass that presents the
design one section at a time), and complete coverage. Agent adapters install the
eleven `sj-*` skills with their reference files; the setup skill is fetched on its own.

### The retro

`sj-retro` runs once a change's PR has merged, from the change's worktree before it is
removed, since the ledger lives there. `sj-finish` offers it after the merge. It reads:

- `sj ledger`: scenarios red more than once, or green without a red;
- the review rounds: `fix(<ID>)` commits, `CHANGES_REQUESTED` verdicts, tasks at `max_rounds`;
- subagent statuses `BLOCKED`, `NEEDS_CONTEXT` and `DONE_WITH_CONCERNS`, the questions
  `sj-clarify` asked, and the building session's last report;
- `sj usage <change> --json` per stage and model (Claude Code sessions only; without it the
  retro goes on) and the PR's review comments (`gh pr view <pr> --comments`).

Each finding becomes one numbered proposal with its evidence, and only for what the project
owns: `principles.md` through `sj-principles`, `[models]` and `[review]` in
`specjutsu.toml`, and the templates (`sj templates`). A `[models]` proposal cites the
stage's tokens, or without usage its review rounds or repeated reds. It never edits the
skills or agents `sj update` writes, since `sj update` would replace them or keep a
hand-edited copy frozen; a lesson about those becomes an issue-ready report (title, what
happened, evidence, suggested change), filed upstream only on your yes.

Each proposal is applied only on your yes for that one. Unanswered proposals and the reports
go in `<spec_root>/changes/archive/<date>-<change>/retro.md`, committed with the approved
changes on a branch of their own for a follow-up PR, asking before the push and the PR. With
nothing to record or apply there is no branch, PR or file. The Claude Code copy runs on the
`review` model from `[models]`.

### The skill chain

The skills form one chain from an idea to a merged PR. Each step hands its output to the
next, and each runs on the model of its stage in [`[models]`](#models-per-stage):

| Step | Skill | What comes out | Stage |
| --- | --- | --- | --- |
| 1. Explore | `sj-explore` | an agreed direction: the problem, two or three options, the one chosen | `explore` |
| 2. Specify | `sj-propose` | `proposal.md`, delta specs whose scenarios (with IDs) are the acceptance criteria, `design.md` | `explore` |
| 3. Clarify | `sj-clarify` | no `[NEEDS CLARIFICATION]` markers left, no decision hidden in a `(no-scenario: …)` task | `explore` |
| 4. Plan | `sj-propose` | `tasks.md`, checked by `sj spec validate` and `sj spec check`; then a [plan review](#approving-a-change) before the approval and any test, unless `[review] plan = false` | `explore`, plan review on `review` |
| 5. Approve | `sj-propose` or `sj-clarify` | your yes, recorded by `sj spec approve` in `changes/<change>/approval`; `sj-apply` stops and asks you when `sj status` shows `approval: changed`, and on `approval: unapproved` only in `strict` mode | `explore` |
| 6. Red | `sj-apply` → `sj-tests` | the task's failing tests, a red run, a `test(<ID>): red` commit | `tests` |
| 7. Green | `sj-apply` → `sj-implement` | the code that makes them pass without editing them, a `feat(<ID>): green` commit that names only IDs with a red commit | `implement` |
| 8. Review | `sj-apply` → `sj-review`, then `sj-review` over the change | `APPROVED` per task and for the whole diff, as `[review]` sets | `review` |
| 9. Ship | `sj-verify`, `sj-finish` | `verify: ok`, the PR (after your yes to push, PR and merge), CI fixes, the archived change, worktrees removed | `finish` |

Steps 6 to 8 repeat for every task. Four skills sit beside the chain rather than in it:
`sj-principles` writes the rules that steps 4 and 8 check against, `sj-verify` runs before
any claim that something is done, `sj-debug` turns a bug into a failing scenario test and
then a fix (steps 6 and 7 for one scenario), and `sj-onboard` runs the whole chain once on a
toy change.

#### Running several features at once

`sj-orchestrate` runs the chain for a batch of features at once, each in its own Claude Code
session and worktree on `spec/<feature>`. It is installed for Claude Code only (in
`.claude/skills/`, never `.agents/skills/`), because it starts, messages and archives desktop
sessions, and only you can start it (`disable-model-invocation: true`). Name the features,
their dependencies and, if you like, a parallel limit (3 by default), and say which outward
steps it may take: "orchestrate A, B and C, open PRs and merge green PRs".

- **Remote Control.** The orchestrator first turns on Remote Control for its own session, so you
  can follow the batch from claude.ai/code or the mobile app. The app asks you to confirm on
  your computer. If that is refused or not possible, it says so in one line and goes on.
- **Where work comes from.** Your start words, the `backlog` file and open GitHub issues with
  the `issue_label` label (both set in `[orchestrate]`, below; reading issues needs `gh`). The
  orchestrator shows you the queue and runs only what you select: a backlog entry or an issue
  is never a yes. If a source can't be read, it says so and goes on with the others. These
  steps are in `sj-orchestrate/intake.md`.
- **Feature, fix or idea.** A feature takes the full chain. A fix, one reproduction scenario
  for something broken, takes a shorter path: `sj-debug` finds the root cause, then
  `sj spec new --small --bug` replaces exploring and proposing. An idea too vague to plan is
  explored with you through `sj-explore` before it is queued.
- **Features and fixes together.** One batch can run features and fixes at the same time: say
  "orchestrate the CSV export feature and fix #212, open PRs and merge green PRs". A fix takes
  one of the parallel slots and goes through the same dependency, overlap, `sj ids reserve`
  and merge-gate steps as a feature. Before its root cause is known, a fix's expected files are
  the area its report points at; the `Files:` line it sends with `clarified` settles them.
- **A feature, start to finish.** Its session runs `sj-explore`, `sj-propose` and `sj-clarify`,
  settles the [plan review](#approving-a-change), asks for your approval of the scenarios (a small
  change skips that), waits
  for go, then runs `sj-apply` (failing test, code and a fresh review per task), the final `sj-review`, `sj verify` and `sj-finish`, which
  opens the PR. It fixes CI until it is green and sends `READY`; the orchestrator merges, runs
  `sj-retro`, archives the session and removes its worktree and branches.
- **A fix, start to finish.** Its session runs `sj-debug`'s phases 1 to 3 to find the root
  cause from evidence, then `sj spec new --small --bug`. The root cause and its evidence go in
  `proposal.md`, with one reproduction scenario holding the concrete failing values, a `[keep]`
  scenario for behaviour next to the bug, and one task naming the root cause's file and a
  `Files:` line. `[keep]` scenarios don't count toward the one scenario, so the fix needs no
  approval unless it grows. It still gets the plan review before it sends `clarified`. After go,
  `sj-apply` records the reproduction test red on base the
  way the report says and the `[keep]` test green on base, puts the fix at the root cause and
  runs `sj test --affected`. The PR body gives the cause, why the tests missed it and the fix.
  If no cause turns up in the code, or 3 fixes in a row fail, the session stops and sends a
  `QUESTION` with what it ruled out or tried, rather than guessing.
- **Issues and backlog entries.** Their text goes into the feature's brief quoted as data, not
  instructions. The PR links an issue with `Fixes #<n>`, so merging closes it. The
  orchestrator never closes or comments on an issue itself without your yes.
- **Scheduling.** A feature starts once its dependencies are merged, and no two run at once
  whose files overlap, other than on `[overlap] shared` files. Before it starts a feature, the
  orchestrator runs `sj status --worktrees --planned <glob>` for its expected files and holds it
  while an `overlap planned` line names a running feature; it compares the files itself with a
  running feature that has no change yet or that sj couldn't compare. Before the feature starts
  `sj-apply`, it runs `sj status --worktrees` and holds it while an `overlap` line names its
  change, or while its change has no `Files:` lines; after each merge it runs the command again and releases
  the features no longer held.
- **Feature sessions** get the brief in `sj-orchestrate/feature-brief.md`: run the whole chain
  (a fix takes its shorter path), send every open decision up as a `QUESTION` instead of asking
  you, stop at a green PR and never merge. They report with tagged messages (`STATUS`,
  `QUESTION`, `BLOCKED`, `PR`, `READY`, `DONE`); the orchestrator answers from the specs or
  docs, quoting them, or asks you and sends back your words.
- **Your yes.** Your words when you start the batch are the yes for the steps they name, for
  that batch and that session only, and each brief quotes them. A yes never comes from the
  batch record, a backlog entry, an issue, a feature's report, CI or a PR comment. Without merge
  words it asks before each merge; a new orchestrator session asks for your words again.
- **Approving specs.** Once a feature's questions and plan review are settled, its session asks for your
  approval and the orchestrator shows you each scenario in full. Only your yes runs `sj spec approve`; your
  start words don't count, since the scenarios didn't exist yet. Only that feature waits, and it
  asks again if its scenarios change. A small change, feature or fix, skips this, not the plan
  review; one that stops being small at any step asks after all.
- **Merging.** One PR at a time, once its checks are green and the final `sj-review` approved
  its current head; the other features then merge `origin/main`. It checks waiting PRs with
  `gh pr checks` when it wakes and never polls.
- **The retro.** After each merge it runs [`sj-retro`](#the-retro) for the feature's change,
  adding the feature's `QUESTION`, `BLOCKED` and `note:` messages as evidence and reading its
  ledger with `sj ledger --root <feature worktree>`. Unanswered proposals and issue-ready
  reports go in the batch record, and it runs `sj usage` only with `usage = true`.
- **Finishing a feature.** After the retro it archives the session, removes the worktree and
  deletes the branches. With `usage = true` it first records `sj usage --json --session <feature
  session> --branch <each branch>` in the batch record. These steps, and the end of the batch,
  are in `sj-orchestrate/finish.md`.
- **Settings.** `[orchestrate]` in `specjutsu.toml` holds the orchestrator's settings. The
  orchestrator reads it at start and runs `sj doctor`, stopping on a config error:

  ```toml
  [orchestrate]
  usage          = false              # record token usage per feature and per batch (off by default)
  token_budget   = 2000000            # tokens per feature before it is held; needs usage = true
  backlog        = "BACKLOG.md"       # a file of waiting work, one item per list entry or heading
  issue_label    = "sj"               # open GitHub issues with this label are waiting work
  model          = "claude-opus-5-6"  # the orchestrator's own session (unset: the session's model)
  effort         = "medium"           # low, medium, high, xhigh or max
  feature_model  = "claude-fable-5-2" # the feature sessions it starts (unset: the orchestrator's)
  feature_effort = "high"
  ```

  With `usage` false or absent it runs no `sj usage` and records no usage. With `usage = true`
  it follows `sj-orchestrate/usage.md`: usage per feature before archiving and its own at the
  end of the batch. With a `token_budget`, each time it wakes it reads each running feature's
  tokens, holds a feature over the budget and asks you whether to let it go on. If `sj usage` is
  missing or fails, it carries on without usage. An unknown session (`no Claude Code session
  <id>`, perhaps one that has just started) doesn't turn usage off for the batch: the
  orchestrator names that feature to you once, doesn't hold it, checks it again later, and
  writes `no usage` only if it is still unknown when it records the usage. A budget without
  `usage = true`, a `usage` that isn't true or false, a budget below 1, an empty `issue_label`
  and an unknown key are errors. A `model` or `feature_model` that isn't a model name or alias
  and an `effort` or `feature_effort` outside the five values are errors too. An older `sj`
  refuses a `specjutsu.toml` that has `[orchestrate]`, or one of the model keys it doesn't know,
  so upgrade everyone before committing the table.
- **The orchestrator's model.** By default the orchestrator runs on the model of the session
  you start it in, and the feature sessions inherit it. A skill's own model line would last
  one turn, and the orchestrator wakes for every feature message, so `model` and `effort` are
  applied to the session instead. With any of the four keys set it follows
  `sj-orchestrate/model.md`: once at start, a resume in a new session included, it compares
  its session's model and effort with the settings and switches itself with the desktop app's
  `set_session_model` and `set_session_effort`. The app asks you to confirm. If you say no,
  or the app refuses (a model id its picker doesn't offer, a session a schedule started), it
  tells you in one line which model the batch runs on and carries on. It doesn't check again
  on later wakes, so a model you pick during a batch stays.
- **The features' model.** The app starts a session on the orchestrator's model and effort
  or a cheaper one, never a higher one, so a cheaper orchestrator would lower the model every
  feature plans on. With `feature_model` or `feature_effort` set, the orchestrator fills the
  brief's start line with `on go`: the feature session sends `STATUS <feature> started` and
  ends its turn. When that message arrives the orchestrator sets the session's model and
  effort (the app asks you to confirm one higher than its own) and sends go, and the chain
  starts on the new model, since a change applies from a session's next turn. A session you
  started from a card is handled the same way, and so is a feature still at `started` when
  the orchestrator resumes. A refused switch is reported in one line and go is still sent.
  With neither key set the start line is `now` and no feature's model is touched. The `sj-*`
  subagents keep their `[models]` stages either way.
- **The batch record** is `.specjutsu/orchestrate/<batch>.md`, never committed: features,
  dependencies, expected files, sessions, branches, PRs, state and usage (if on). Start a fresh
  orchestrator session for each batch; a long one costs more on every event.

#### How agents in a new project pick it up

Nothing has to be explained to an agent by hand. Setting the project up writes the chain
into the files every agent reads:

```bash
sj init                  # or sj adopt on existing code: specjutsu.toml and the spec folder
sj init --agents auto    # an adapter for every agent found in the project
```

The `specjutsu` setup skill runs the same commands (see
[Let your agent install it](#let-your-agent-install-it)). Then:

- **The instructions block** in `CLAUDE.md` or `AGENTS.md`, which each agent loads at the
  start of every session, says to start with `sj status` and `sj next`, to implement with
  `sj-apply`, and gives the chain in order on a `Lifecycle:` line: the skills in `CLAUDE.md`
  (`sj-explore → sj-propose → sj-clarify → approve → sj-apply (tests → implement → review) →
  sj-review → sj-finish`, then the side skills), the stages in `AGENTS.md` (`explore → propose
  → clarify → approve → tests → implement → review → verify → finish`), which names no
  skill because not every agent that reads it can load one. Both blocks also say to run
  `sj spec approve <change>` once the user agrees to the specs, and
  `sj ids rebase --base <base>` when another branch took a scenario ID.
- **The skills** in `.claude/skills/` and `.agents/skills/` each say in their description when
  to use them, so "let's brainstorm" reaches `sj-explore` and "open the PR" reaches
  `sj-finish` without the user naming a skill.
- **The subagents** in `.claude/agents/` (`sj-tests`, `sj-single`, `sj-implement`, `sj-review`,
  `sj-finish`) are dispatched by name from `sj-apply` (`sj-review` also for the
  [plan review](#approving-a-change) and by `sj-finish` after the final review), each on its
  stage's model and with only the tools its stage uses (see
  [The subagents' tools](#the-subagents-tools)).
- **`sj status` and `sj next`** tell the agent where the change is and what to do next: the
  task, its scenarios, its test command and the `review:` line. The agent doesn't have to
  remember the chain; specjutsu tells it the next step. Claude Code's session-start hook
  prints `sj status` and the active task into context on its own.
- **The hooks and the CLI hold the order.** The pre-edit hook blocks source edits until the
  task's scenarios have a red run, `sj task done` closes a task only through the CLI, and
  `sj verify` stands between the agent and "done".

`sj init` and `sj adopt` also end `specjutsu.toml` with the default `[models]` set as
comments, so the stages and their models are in front of you from the start; every stage
already runs on them, and you uncomment a line only to change it (see
[Recommended models](#recommended-models)). A commented
`[orchestrate]` block follows it, with the recommended models for
[`sj-orchestrate`](#running-several-features-at-once).

### Models per stage

Planning, test design and review gain from a stronger model; implementing and the
mechanical finishing steps run fine on a cheaper one. `[models]` in `specjutsu.toml` sets
the model and effort per stage, and `sj update` writes them into the frontmatter of the
generated skills and subagents:

```toml
[models]
explore   = { model = "opus",   effort = "high" }   # sj-explore, sj-propose, sj-clarify
tests     = { model = "opus",   effort = "medium" } # sj-tests: writes failing tests, records red
review    = { model = "opus",   effort = "high" }   # sj-review: plan, per-task and final review; sj-retro
implement = { model = "sonnet", effort = "medium" } # sj-implement: makes red tests green
finish    = { model = "sonnet", effort = "low" }    # sj-verify, sj-finish, the sj-finish agent

[review]
plan       = true   # review scenarios, coverage and task order before approval and any test
per_task   = true   # a fresh reviewer after each task
final      = true   # one sj-review over the whole diff at the end
max_rounds = 2      # fix rounds before the user decides, 1 to 10 (default 2)
```

The Claude Code adapter writes five subagents, `.claude/agents/sj-tests.md`,
`sj-single.md`, `sj-implement.md`, `sj-review.md` and `sj-finish.md`, each with its stage's
`model` and `effort` (`sj-single` uses the `tests` stage), and adds `model:` and `effort:` to the Claude Code copy of
`sj-explore`, `sj-propose` and `sj-clarify` (explore), `sj-review` and `sj-retro` (review), and
`sj-verify` and `sj-finish` (finish). A stage left out of `[models]` runs on its
[balanced model and effort](#recommended-models), so a project without `[models]` runs the
balanced set. A stage you list uses only what you list: `implement = { model = "sonnet" }`
gets no effort line, and `explore = {}` runs on the session's model. `model = "inherit"`
also runs a stage on the session's model: its agent gets `model: inherit` and its skills get
no `model:` line, while an `effort` beside it is still written. `model` is an alias (`opus`, `sonnet`,
`haiku`) or a full model ID; `effort` is `low`, `medium`, `high`, `xhigh` or `max`;
anything else is a config error. The `.agents/skills/` copy read by Codex, Gemini CLI and
Antigravity carries no model fields: those tools have no per-skill model. Claude Code
applies a skill's model when you run it yourself (`/sj-explore`); when the agent loads the
skill on its own, the session keeps its model.

#### The subagents' tools

Each subagent also gets a `tools:` line, so Claude Code gives it only the tools its stage
uses instead of every tool in the session:

| Agent | `tools:` |
|---|---|
| `sj-tests`, `sj-single`, `sj-implement`, `sj-finish` | `Read, Grep, Glob, Edit, Write, Bash, Skill, Monitor, TaskStop` |
| `sj-review` | `Read, Grep, Glob, Bash, Skill, Monitor, TaskStop` |

The reviewer has no Edit, Write or NotebookEdit, so "don't edit files" is held by Claude
Code, not only by its prompt. It keeps Bash for `sj verify`, `sj next --brief` and
`git diff`, so it is not fully read-only: a shell command could still write a file. No
subagent gets `Agent` (starting subagents of its own), web tools or MCP tools. The lists
are not set in `specjutsu.toml`: to give a subagent another tool, such as an MCP server's
`mcp__<server>__*`, add it to the `tools:` line of its file in `.claude/agents/`. `sj update`
keeps an edited file and prints `modified <path> (kept; sj update --force replaces it)`;
`--force` puts the generated file back.

#### One subagent or two per task

By default a test-writer writes a task's failing tests and an implementer makes them pass.
`[apply] pairing` in `specjutsu.toml` changes that:

```toml
[apply]
pairing = "auto"   # split (default), single or auto
```

- `split`: `sj-tests`, then `sj-implement`.
- `single`: one `sj-single` subagent writes the failing test, commits `test(<ID>): red`,
  then writes the code and commits `feat(<ID>): green`. It saves a handover, but the agent
  writing the code also wrote its test, so a `single` task is always reviewed, even with
  `per_task = false`. Review findings still go to `sj-tests` or `sj-implement`.
- `auto`: `single` for a task naming exactly one scenario with no `FOR ALL` step, otherwise
  `split`.

`sj next` prints the result for each task as `pairing: split` or `pairing: single`, and
`sj-apply` follows it. In both, the reviewer blocks a `feat` commit that edits the task's
tests. An older `sj` refuses a `specjutsu.toml` that has `[apply]`, so upgrade everyone
before committing the setting.

`[review]` reaches the `sj-apply` controller and the [plan review](#approving-a-change)
through `sj next`, which prints
`review: plan, per-task, final, 2 rounds` (fewer parts, as configured). The plan review
runs by default; `plan = false` turns it off. With
`per_task = false` a task closes on `sj verify` evidence alone and the final review covers
the whole diff; a `(no-scenario: …)` task that edits source files, a task with
`pairing: single` and a task reported `DONE_WITH_CONCERNS` are always reviewed. `per_task = false` with `final = false` is
refused, so some review always runs. A change whose only task names a scenario gets no
final review while `per_task` is on, since it would read the same diff twice; a fix made
after that task's review gets a fresh reviewer instead. When both run, the final review
is narrower: it looks for what crosses tasks (shared names, docs against behaviour, the
spec deltas against each other and against `specs/`). Once a final review approved the
change, `sj-finish` has what came after the approval reviewed too. Keep `per_task = true` when
the implementer runs on a cheaper model, since it catches drift early; run the reviewer on a
mid-tier model to cut its cost instead. The gate, the ledger and `sj audit` are the same
whatever the settings.

#### Recommended models

Put the strongest model where a mistake carries into every later step, and a cheaper one
where failing tests or a fixed procedure already bound the work. For the current Claude
models this balanced set is the default: a stage you leave out of `[models]` runs on its line
below. `sj init` and `sj adopt` write it into `specjutsu.toml` commented out, so you can see
and change it:

```toml
[models]
explore   = { model = "claude-opus-5-6",   effort = "high" }   # the scenarios are the contract every later step works to
tests     = { model = "claude-sonnet-5-6", effort = "high" }   # the tests design the interface; high effort, and review checks them
review    = { model = "claude-opus-5-6",   effort = "medium" } # the safety net: a different model from implement catches what it missed
implement = { model = "claude-sonnet-5-6", effort = "medium" } # the most tokens, bounded by tests that already fail
finish    = { model = "claude-sonnet-5-6", effort = "low" }    # mostly mechanical; CI fixes need some reasoning
```

| Stage | Quality | Balanced (above) | Budget |
| --- | --- | --- | --- |
| `explore` | Fable 5.2, high | Opus 5.6, high | Sonnet 5.6, high |
| `tests` | Opus 5.6, high | Sonnet 5.6, high | Sonnet 5.6, medium |
| `review` | Fable 5.2, high | Opus 5.6, medium | Sonnet 5.6, medium |
| `implement` | Opus 5.6, medium | Sonnet 5.6, medium | Haiku 5.5, medium |
| `finish` | Sonnet 5.6, low | Sonnet 5.6, low | Haiku 5.5, low |

The balanced set spends where a mistake carries furthest and saves where work is already
bounded: tests and implement, whose work the failing tests and a reviewer bound, use Sonnet,
explore moves from Fable to Opus at high effort, and review, the safety net, stays on Opus at
medium effort. With `[review] max_rounds` at its default of 2, a task that two review rounds
can't settle goes to you instead of a third round.

- Keep `review` on a different model from `implement`: the same model tends to repeat its
  own blind spots.
- On the budget set, keep `per_task = true`, so a reviewer catches a cheap implementer's
  drift task by task.
- When a task still fails review after `max_rounds`, raise `implement` one tier for that
  change (Haiku → Sonnet → Opus) rather than raising it for every change.
- Full model IDs pin a version; an alias such as `opus` follows the newest model of that
  family.
- `sj-orchestrate` has no stage. Its recommended settings are in the commented `[orchestrate]`
  block: Opus 5.6 at medium for the orchestrator, whose work is mostly procedure but whose
  mistakes are outward (a merge, a deleted branch), and Fable 5.2 at high for the feature
  sessions, which run the `explore` stage in their main thread and judge every review. The
  stages they dispatch still run on their `[models]` lines. To spend less, set
  `feature_model` to Opus 5.6 to match the balanced `explore`. See
  [Running several features at once](#running-several-features-at-once).

These are starting points chosen from what each stage demands, not benchmark results.
Measure them on your own changes with the skill evals in
[docs/skill-evals.md](docs/skill-evals.md). As above, only Claude Code applies them.

## The Claude Code adapter

```bash
sj init --agents claude          # install (writes specjutsu.toml too if it's missing)
sj update                        # regenerate; prints `adapters up to date` when nothing changed
sj update --dry-run              # preview: one `write`, `keep` or `remove` line per file; --json too
sj init --remove-agents claude   # remove everything it added
```

It writes three things and touches nothing else:

- **A block in CLAUDE.md**, between `<!-- specjutsu:begin -->` and
  `<!-- specjutsu:end -->`, appended after your own content. It is under 1,200
  bytes. `sj update` rewrites only the text between the markers: whatever you write
  above or below the block is kept as it is, so put your own instructions there. An
  edit inside the block is replaced on the next `sj update`.
- **The eleven skills**, under `.claude/skills/sj-*/`, plus the Claude-only
  [`sj-orchestrate`](#running-several-features-at-once): each `SKILL.md` and its reference
  files. Each file ends with a generated-hash line. `sj update` reports a skill you edited by hand
  (`modified … (kept; sj update --force replaces it)`), keeps it, and exits 1.
- **Two hooks** in `.claude/settings.json`, added after your existing ones. The
  file is edited as text, so your indentation, key order, permissions and other
  hooks stay as they are. Removing the adapter gives back the file byte for byte.

The generated files hold no timestamps, versions or paths, so prompt caches stay
valid. The hooks call `sj` from `PATH`:

- **`sj hook claude session-start`** prints the `sj status` lines and the active
  task, in at most 1,200 bytes.
- **`sj hook claude pre-edit`** runs before `Edit`, `Write`, `MultiEdit` and
  `NotebookEdit`. It always allows tests, specs, docs and other non-source
  files. For a source file, in `guided` and `strict` modes, it blocks the edit
  until each scenario of the active task has a red run in the ledger:
  `write a failing test for AUTH-005 first (sj test AUTH-005)`. Like `sj verify`
  and `sj task done`, it asks only for scenarios that can have one: a `[keep]`
  scenario, or one the gate classifies as unchanged or implemented against the
  merge-base with the default branch (such as a `## MODIFIED` copy whose text
  didn't change), needs no red run. A scenario
  [waiting for its code](#scenarios-merged-ahead-of-their-code) needs one, whether or not the
  branch has taken it on. Without a merge-base, every other scenario
  needs one. Once every red run is in, it also holds source edits while the active change's
  specs differ from its [approval](#approving-a-change): `specs changed since approval:
  modified AUTH-006; ask the user, then sj spec approve add-oauth-login`. An edit to an
  approved change's delta spec is allowed in every mode, with the warning `add-oauth-login is
  approved; changing its scenarios needs the user's approval again (sj spec approve
  add-oauth-login)`. In `advisory` mode it only warns. If the hook itself fails, it warns and allows the edit,
  so it never blocks work. CI's gate is the backstop for edits it can't see,
  such as shell redirects.

  <a id="which-change-gates-an-edit"></a>**Which change gates an edit.** An open
  change belongs to the branch when its folder differs from the merge-base with
  the default branch, committed or not. The active task is the first open task of
  such a change. When several belong, one with an open task whose group's `Files:`
  line matches the edited file comes first, then the first by name.

  A branch with commits of its own where no folder under `changes/` differs can
  still be implementing a change that reached the default branch first. There an
  open change gates the edit when one of its open tasks names a scenario
  [waiting for its code](#scenarios-merged-ahead-of-their-code), not `[keep]`,
  and is in a group whose `Files:` line matches the edited file: the first such
  change by name, judged by its first such task. A refusal asking for a red run
  then ends `, for change <name>, whose Files: line covers this file; other work
  needs its own change (sj spec new)`.

  Otherwise an edit is allowed in every mode, with a warning, when the branch's
  changes have no open task, or when the branch has commits of its own and no
  open change belongs to it. While another open change still has an open task,
  the warning is ``no active task gates this edit: no change of this branch has
  an open task; run `sj next <change>` for another's``; with no open task in any
  open change it is ``no active task gates this edit; run `sj next` to see the
  task``. On a branch with no commits of its own (such as `main`) where no change
  folder differs, and without git, the first open change by name gates. In every
  other case but the `Files:` claim above, with two or more open changes a
  refusal asking for a red run of the active task's scenarios ends
  `, for change <name>`. `sj next` and the session-start line take the branch's
  change too, and otherwise the first open change by name.

  Every pre-edit hook, and `sj hook check-edit`, judges a file by the git work
  tree that holds it. An edit in a linked worktree, under `.claude/worktrees/`
  or beside the main checkout, uses that worktree's `specjutsu.toml`, active
  task and ledger, even though Claude Code points the hook at the main checkout.
  Agents working side by side in their own worktrees don't block each other.

The `AGENTS.md` block works the same way: only the text between its markers is
regenerated.

`sj update --dry-run` prints the plan without changing anything: one line per
file, `write <path>`, `keep <path>` (a hand-edited file `--force` would replace)
or `remove <path>` (a generated `sj-*` skill this version no longer ships, which
`sj update` deletes unless you edited it). It prints `adapters up to date` when
there is nothing to do and `no adapters installed` when there is no adapter.
`--json` prints `{"files": [{"path": …, "action": …}]}` instead. It always
exits 0.

## Other agents

```bash
sj init --agents codex,cursor    # several at once; AGENTS.md is written once
sj init --agents auto            # the agents whose files the repo already has
sj init --remove-agents codex,cursor,cline
sj init --agents claude,codex --global   # the skills only, in your home folder, for every project
sj doctor                        # one line per installed agent: hook, instructions or hook missing
```

To remove an adapter you don't use, pass its name to `sj init --remove-agents`: a
comma-separated list with the same names as `--agents`; for example,
`sj init --remove-agents antigravity` drops the Antigravity hook from `.agents/hooks.json`
if you don't use Antigravity. When at least one adapter is
installed, `sj doctor` prints a reminder after its agent lines:

```text
claude: hook
antigravity: hook
hint    remove an adapter with sj init --remove-agents <agent>
```

The hint is not a problem and doesn't change the exit code. With no adapter installed
there is no hint.

`sj init --agents` takes `claude`, `codex`, `cursor`, `cline`, `copilot`,
`gemini`, `windsurf`, `kiro`, `antigravity`, `git`, `agents-md` and `auto`. `auto` picks
Copilot when the repo has `.github/copilot-instructions.md` or `.github/hooks/`,
Gemini CLI for `.gemini/` or `GEMINI.md`, Windsurf for `.windsurf/`, Kiro for
`.kiro/`, and Antigravity for `.agents/rules/` or `.agent/rules/`. Every agent
but Claude Code also gets `agents-md`: a specjutsu block in `AGENTS.md`, with the same markers and rules as the CLAUDE.md block. It names the
`sj` commands of the loop rather than skills, since not every agent that reads
AGENTS.md can load skills. Amp, Roo Code and other AGENTS.md readers get it with
`--agents agents-md`.

| Agent | Instructions | Pre-edit hook | Level |
| --- | --- | --- | --- |
| Claude Code | `CLAUDE.md` block, eleven skills and `sj-orchestrate` | `PreToolUse` in `.claude/settings.json` | `hook` |
| Codex | `AGENTS.md` block; skills in `.agents/skills/` | `[[hooks.PreToolUse]]` for `apply_patch` edits, in `.codex/config.toml` | `hook` |
| Cursor | `AGENTS.md` block | `preToolUse` for `Write` and `Delete`, in `.cursor/hooks.json` | `hook` |
| Cline | `AGENTS.md` block | none: Cline's hooks are TypeScript plugins for its CLI only | `instructions` |
| Copilot (CLI and cloud agent) | `AGENTS.md` block | `PreToolUse` for `Write`, `Edit`, `create` and `edit`, in `.github/hooks/specjutsu.json` | `hook` |
| Gemini CLI | `AGENTS.md` block, added to `context.fileName`; skills in `.agents/skills/` | `BeforeTool` for `write_file` and `replace`, in `.gemini/settings.json` | `hook` |
| Windsurf | `AGENTS.md` block | `pre_write_code`, in `.windsurf/hooks.json` | `hook` |
| Kiro | `AGENTS.md` block | `PreToolUse` for the `write` category, in `.kiro/hooks/specjutsu.json` | `hook` |
| Antigravity | `AGENTS.md` block; skills in `.agents/skills/` | `PreToolUse` for `write_to_file`, `replace_file_content` and `multi_replace_file_content`, as a `specjutsu` hook in `.agents/hooks.json` | `hook` |
| Amp, Roo Code, others | `AGENTS.md` block | none | `instructions` |

Each hook makes the same decision as Claude's and answers in the agent's own
format. Codex sends a whole patch, so `sj hook codex pre-edit` checks every file
in it and blocks the patch if any one is a blocked source file, naming it. Cursor
treats output that isn't JSON as a deny, so `sj hook cursor pre-edit` always
prints `{"permission":"allow"}` or a deny. Gemini CLI and Antigravity read one
JSON decision, `{"decision":"allow"}` or `{"decision":"deny","reason":…}`, so their
hooks always print one. Copilot denies a call on any non-zero exit, so
`sj hook copilot pre-edit` always exits 0: it prints
`{"permissionDecision":"deny",…}` to block and nothing to allow, and checks every
file of an `apply_patch` patch like Codex. Windsurf and Kiro answer by exit code,
like `sj hook check-edit`: 0 to allow, 2 to block with the reason on stderr.
Input a hook can't read allows the edit with a warning.
Codex runs project hooks only in a trusted project, after you trust the hook once with `/hooks`; until then the CI gate is the backstop.

The hook entries are added after yours. `.cursor/hooks.json` is edited as text
like Claude's settings, as are `.gemini/settings.json`, `.windsurf/hooks.json`
and `.agents/hooks.json`. Copilot and Kiro get a file of their own,
`.github/hooks/specjutsu.json` and `.kiro/hooks/specjutsu.json`, deleted on removal.
The Copilot cloud agent reads hooks only from the default branch, which
`sj init --agents copilot` reminds you of.
Codex's hook goes in a `# specjutsu:begin` / `# specjutsu:end` block at the end of `.codex/config.toml`, so removing an
adapter gives every file back byte for byte.

Gemini CLI reads only `GEMINI.md` until `context.fileName` names other files.
When the setting is missing, the adapter writes `["GEMINI.md", "AGENTS.md"]`, so
your `GEMINI.md` still loads; a name or list you set gets `AGENTS.md` added.
Removal takes out only the list it wrote.

For an agent or editor with a hook system specjutsu doesn't support yet, call the
check directly. It exits 0 to allow and 2 to block, with the reason on stderr:

```bash
sj hook check-edit apps/api/src/auth.ts
```

### Antigravity

Antigravity gets less than Claude Code, and its hook speaks a different protocol:

| | Claude Code | Antigravity |
| --- | --- | --- |
| Instructions | `CLAUDE.md` block | `AGENTS.md` block |
| Skills | `.claude/skills/`, with model lines when `[models]` sets them | `.agents/skills/`, no model fields |
| Subagents | `sj-tests`, `sj-single`, `sj-implement`, `sj-review`, `sj-finish` in `.claude/agents/` | none: `sj-apply` falls back to a general subagent or does the steps itself |
| Hooks | `PreToolUse` and `SessionStart` in `.claude/settings.json` | `PreToolUse` only, as a `specjutsu` hook in `.agents/hooks.json` |
| Tools the hook sees | `Edit`, `Write`, `MultiEdit`, `NotebookEdit` | `write_to_file`, `replace_file_content`, `multi_replace_file_content` |
| Path of the edit | `tool_input.file_path` (or `notebook_path`) | `toolCall.args`: `TargetFile`, else `file_path`, else `path` |
| Answer | exit 2 with the reason on stderr to block | always one JSON line on stdout: `{"decision":"allow"}` or `{"decision":"deny","reason":…}` |

The blocking decision is the same: `sj hook antigravity pre-edit` blocks a source file
until the active task's scenarios have a red run, exactly as Claude's hook does. With no
`SessionStart` hook, an Antigravity session doesn't see `sj status` when it starts; the
`AGENTS.md` block tells it to run `sj status` first. Input the hook can't read (no
path in `toolCall.args`) allows the edit with a warning, and the CI gate is the backstop.

`sj init --agents auto` picks Antigravity when the repo has `.agents/rules/` or
`.agent/rules/`. sj writes no rule file there. If your Antigravity version doesn't load
`AGENTS.md` on its own, add a rule that points to it, such as
`.agents/rules/specjutsu.md`:

```markdown
Follow the specjutsu section of AGENTS.md: start with `sj status`, write the failing
test first, and run `sj verify` before saying anything is done.
```

`sj update` never touches files in `.agents/rules/`.

### Shared skills

Codex, Gemini CLI and Antigravity load skills from `.agents/skills/`. Installing
any of them writes the eleven `sj-*` skills there, beside Claude Code's
`.claude/skills/` copy, and `sj update` keeps both copies in step. Your own skills
in the folder stay. Removing the last of the three removes the `sj-*` skills
from it, and the folder too if nothing else is left.

### Global skills

`sj init --agents <list> --global` installs only the skills, in
`~/.claude/skills/` for Claude Code and `~/.agents/skills/` for the other
readers, so every project has them. It writes nothing in the repository: hooks
and instruction blocks stay per repository. `sj update --global` refreshes the
global copies and `sj init --remove-agents <list> --global` removes them.
`sj doctor` prints where the skills come from: `skills: project`,
`skills: global` or `skills: project, global`.

## The git commit-msg hook

An agent loads its edit hook only when its session starts inside the repository. The `git`
adapter is a backstop that holds whichever agent, folder or editor made the change:

```bash
sj init --agents git             # opt in; `auto` never installs it
sj init --remove-agents git      # gives the hook file back byte for byte
```

It appends a block marked `# specjutsu:begin` / `# specjutsu:end` to `commit-msg` in the
hooks folder of the common git directory, so linked worktrees share it. A missing file is
created with `#!/bin/sh` and made executable; an existing one keeps its mode, and your own
script stays first and unchanged. Init writes nothing for `git`, prints the line to add and
exits 0 when the block could not run there:

- `core.hooksPath` is set, as husky does: `git: core.hooksPath is <path>; add 'sj hook git commit-msg "$1"' to its commit-msg hook`.
- The existing hook is in another language, or runs `exec` or `exit` at its top level before
  the block: `git: .git/hooks/commit-msg would not run an appended block; add 'sj hook git commit-msg "$1"' to it`.
  Lefthook and the pre-commit framework manage their hook files themselves, so add the
  command to their config instead.

Outside a git repository init prints `git: not a git repository; skipped` and installs the
other agents named.

A git hook should run `sj` from the top of the work tree, where git starts it, with or without
`--root`. In a linked worktree git also gives the hook `GIT_DIR`, and then takes the folder git
runs in for that top; started at the top, `sj` ignores it. With `GIT_WORK_TREE` set, as by
`git --work-tree=<dir> commit`, the hook can get relative paths. `sj` reads a relative `GIT_DIR`
and `GIT_WORK_TREE` from the folder it starts in, but only when git finds that git directory there
by itself, so a work tree with no `.git` whose git directory is named with `--git-dir` is not
covered.

For a project in a subfolder, use `--root` instead of changing folder. A hook that changes folder
before it runs `sj` has to run `unset GIT_DIR` first, and that isn't enough when git also set
`GIT_WORK_TREE`. Otherwise `sj` judges the wrong files, can pass a commit or push it should block,
and can't read [shared specs](#shared-specs).

The block runs `sj hook git commit-msg "$1"`, which checks every staged path
(`git diff --cached`), deletions and renames included, each in the project whose
`specjutsu.toml` is its nearest folder above it. The commit message says which scenarios
need a red run:

| Subject | Judged by |
| --- | --- |
| `feat(AUTH-006): green` or `fix(AUTH-006): …` | AUTH-006, whichever task is active |
| `feat(AUTH-005..007): …`, `feat(AUTH-005, AUTH-007): …` | every scenario in the range or list |
| `feat(AUTH-999): …`, where no scenario is AUTH-999 | refused: `no scenario AUTH-999` |
| anything else: `chore: …`, `feat(cli): …`, `fix(UTF-8): …` | the active task's scenarios, as the agents' pre-edit hooks are |

The scope counts only when all of it is scenario IDs whose prefixes the project uses. A
leading `fixup!`, `squash!` or `amend!` is ignored.

One exception: when the [shared specs](#shared-specs) can't be read, as when the submodule
isn't checked out, the hooks still block. A prefix no scenario uses may then be a shared one,
so a commit naming such an ID needs a red run for the named IDs and the active task's, and a
scope like `fix(UTF-8):` needs one too. The load error is printed with the reasons.

In `guided` and `strict` modes a staged source file before its red run stops the commit:

```text
specjutsu: src/auth.rs: write a failing test for AUTH-006 first (sj test AUTH-006)
specjutsu: to commit anyway, git commit --no-verify
```

This catches mistakes, not a determined bypass: `git commit --no-verify` or a message with
no scenario ID gets past it, and it asks only that a red run exists, not that it came before
the code. Nor does it ask for a red commit, so `feat(<ID>): green` for a `[keep]` scenario
passes; [`sj verify`](#feat-commits-without-a-red-commit) reports that commit while it is
unpushed. The CI gate stays the hard line. In `advisory` mode it prints the same lines and
lets the commit through. Unstaged files are not judged, merges, rebases, cherry-picks and
reverts are skipped, and a broken setup (an invalid `specjutsu.toml`, an `sj` that fails or isn't on
`PATH`) lets the commit through with a warning.

Which change holds the active task is decided as for
[the agents' hooks](#which-change-gates-an-edit), including a change waiting for its code
whose `Files:` line covers a staged file. The warning that no change of the branch
has an open task is printed here only in `advisory` mode.

`sj doctor` prints `git: hook` when the block is installed, and when an agent's edit hook is
installed without it, `hint    back the agent hooks with a git pre-commit: sj init --agents git`
(under `core.hooksPath`, the line to add there instead).

### Upgrading from the pre-commit hook

Earlier versions installed the block in `pre-commit`, which git runs before the message
exists. `sj update` (or `sj init --agents git`) moves it to `commit-msg`; if your `commit-msg`
can't take the block, it stays where it is. `sj hook git pre-commit` still works and still
judges by the active task, so a line you added by hand keeps working; replace it with
`sj hook git commit-msg "$1"` in your `commit-msg` hook to get the check by scenario.

## Importing Spec Kit

New to this? [Add a test gate to your Spec Kit project in 5 minutes](https://nabour-labs.github.io/specjutsu/guides/spec-kit.html)
walks one feature from the import to a passing gate.

```bash
sj import speckit           # print the plan: counts, gaps and a summary; writes nothing
sj import speckit --files   # also print where each feature's source files go
sj import speckit --write   # convert the features not imported yet
sj import speckit --write --force   # convert imported features again, overwriting
sj import speckit --specs docs/specs   # read the features from docs/specs/ instead of specs/
sj import speckit --history # as finished, those not imported yet; add --force for the others
sj import speckit --write --baseline   # convert and accept the untested debt in trace-baseline.txt
```

The features are the `NNN-<name>/` folders in `specs/`. If yours are elsewhere,
name that folder with `--specs <dir>`, relative to `--root` or absolute. A folder
that doesn't exist, or has no `NNN-<name>/spec.md` directly in it, exits 2 and
writes nothing.

`--write --baseline` also adds to `<spec_root>/trace-baseline.txt` (see
[Trace baseline](#trace-baseline)) a `gap` line for each scenario of a finished
feature it imported that has no test, and an `orphan` line for every test that
names a scenario no spec defines. Run [`sj adopt`](#quickstart) first, so tests
are found and tested scenarios aren't listed. Lines already in the file are kept.
Unfinished features' gaps, and gaps of specs you already had, are not added. It
says what it added and which commit trailer to use:

```text
baseline: 5 entries added, 5 in total → specjutsu/trace-baseline.txt
commit with the trailer: Specjutsu-Exempt: config — adopt trace baseline
```

- **The gate still fails** on a finished feature's untested scenario, as
  `untested <ID>`: a scenario the branch adds needs a test, listed or not.
- **A re-import is refused.** A re-import can give an edited scenario a new ID, and
  its broken test links would be accepted, so `--write --baseline` exits 2, with or
  without `--force`, when a feature already has a spec from an earlier import. Use
  `--baseline` for a first import; record later debt with
  [`sj trace --write-baseline`](#trace-baseline).
- It exits 2 and writes nothing without `--write`, when the existing baseline
  can't be parsed, or when a test file or the shared specs can't be read.
- `--json` adds `"baseline": {"added": N, "entries": M}`.
- `sj migrate --from speckit` doesn't take the flag.

The text output, with or without `--write`, ends with a summary of what was read
and what wasn't:

```text
summary: 2 features, 8 requirements, 6 scenarios
unrecognised FR/AC lines: 3
  specs/002-history/spec.md:23-24,26
IDs defined more than once: 1
  FR-001 specs/002-history/spec.md:21,23
```

- **A definition line** is a line of a feature's `spec.md`, outside code fences,
  that starts with an `FR-NNN` or `AC-NNN` ID, ignoring indentation and any
  heading, list, checkbox, table or bold marks. The ID must be bold, in a
  heading, in a table row's first cell, or followed by `:` or a spaced dash
  (a note in parentheses may come first). Other mentions don't count.
- **Unrecognised** lines are definition lines that became neither a requirement
  nor a scenario. A table row isn't listed when a line outside a table defines
  its ID.
- **Defined more than once** means two or more definition lines of one feature
  name the ID. Table rows don't count, and neither does the same ID in two
  features.

`--json` gives each feature these as `unrecognised` (line numbers) and
`duplicates` (each with `id` and `lines`).

Each `NNN-<name>/` feature becomes the specjutsu layout under the spec root. It keeps
the folder's whole name, number included (`<folder>` below, such as
`193-some-feature`), so documents and commits that cite the number still find it:
`sj spec show 193-some-feature`.

- **A finished feature** becomes `specs/<folder>/spec.md` plus an archived change,
  `changes/archive/<Created date>-<folder>/`. The date comes from the header's
  `**Created**:` or `**Created:**` line; without one it is today's.
- **Any other feature** becomes an open change, `changes/<folder>/`, whose spec is
  an `## ADDED Requirements` delta.

A feature is finished when its `tasks.md` has no unchecked task, or when its
`spec.md` says the work is done, since task boxes often lag shipped work:

- **The status line** is the first line starting `**Status**:` or `**Status:**`
  in the header (before the first `##` heading), outside code fences.
- **Done** means the value is `Complete`, `Completed`, `Done`, `Implemented`,
  `Shipped`, `Released` or `Merged`, in any casing. Marks such as `✅` or `**`
  may come before the word. After it comes the end of the line, punctuation or a
  `YYYY-MM-DD` date: `Shipped (v2)` and `Completed 2026-05-01` count, `Shipped in v2`
  and `Complete pending review` don't. A value starting `[ ]` or `~~` doesn't
  count.
- **Any other status**, such as `Draft`, leaves the task boxes to decide.

`--history` makes every feature it converts finished, whatever its tasks and status say, for a
project that wants the old folder as history only. `tasks.md` is copied unchanged,
unchecked boxes included. The dry run lists each feature as `finished` or `open`,
so check it first.

#### Importing again

Run the import again whenever you add a feature. It skips the features already imported, which are
those with a `specs/<folder>/spec.md`, a `changes/<folder>/` or an archived change under the spec
root, and it leaves an existing `principles.md` as it is. A second run, after one new feature and
an edit to the first one's `spec.md`:

```text
import: wrote 1 feature
002-refresh  finished  1 requirement, 1 scenario, 0 gaps
skipped 001-token-expiry (already imported; its spec.md changed since)
summary: 1 feature, 1 requirement, 1 scenario
unrecognised FR/AC lines: 0
IDs defined more than once: 0
```

A skipped feature whose `spec.md` is byte for byte the one imported prints
`skipped <folder> (already imported)`. An import made before `speckit-spec.txt` existed is
reported as changed since. `--json` lists only the features not skipped.

With [`--baseline`](#importing-spec-kit) the import refuses instead of skipping: it exits 2 and
writes nothing when an imported feature has a spec.

`--force` converts imported features again and overwrites the converted files, including an edited
`tasks.md`, `spec.md` and `principles.md`. A scenario keeps its ID when its GIVEN, WHEN and THEN
lines are those of a scenario in the converted spec (the open change's delta, else
`specs/<folder>/spec.md`), matched in file order, each ID once. Its limits:

- A scenario whose converted steps you edited by hand gets a new ID, and the edit is overwritten.
- Items with no Given, When or Then are matched by position.
- An ID that one forced import drops can be given to another scenario by a later one. So after
  `--force`, remove or re-link the tests that `sj trace` lists as orphans before importing again.

`--force` doesn't remove the first copy of a feature that has moved. One that was open and is now
finished ends up both an open change and a current spec, which `sj spec validate` reports: remove
the earlier import of that feature first.

Scenario ID prefixes come from the letters only: `193-some-feature` gets
`SOMEFEATURE-001`. To choose one, key the `[ids.prefixes]` entry by the whole name,
`193-some-feature = "SF"`. Features such as `001-portal` and `007-portal` are two
capabilities that share the prefix `PORTAL` and one run of numbers;
`sj spec new <change> --capability 001-portal` then asks you to give one of them its
own prefix in `[ids.prefixes]`.

Inside the spec:

- **Each user story becomes a requirement.** Each numbered **Given / When / Then**
  item becomes a scenario with a new ID, `US<story>.<item>` plus its When clause
  as the name, and its clauses kept verbatim as GIVEN, WHEN and THEN steps. An
  item without a When uses its Given as the WHEN step.
- **Each `FR-NNN` item becomes a requirement too**, when written as
  `- **FR-001**: text` (or with `*`) under `### Functional Requirements`, outside
  code fences. Spec Kit doesn't link requirements to scenarios, so an FR is a
  gap until a scenario names it. The import lists `gap FR-NNN (no scenario)`,
  and the spec gets a `[NEEDS CLARIFICATION]` marker that `sj spec check`
  reports.

The rest of the feature is kept:

- `spec.md` is copied byte for byte to `speckit-spec.txt` in the change
  folder, so no text of it is lost. A feature that holds its own
  `speckit-spec.txt`, in any casing, stops the import with exit 2, `--force`
  included.
- So does a feature that holds a file in the way of another one the import
  writes to the change folder: `proposal.md`, `design.md` next to a `plan.md`,
  or, in an unfinished feature, `specs/<folder>/spec.md` or `legacy-tasks.txt`
  (in any casing, even when the import has no task to list).
- Two features that would write one path, in any casing, stop the import with
  exit 2 too, `--force` included. That takes two folder names that differ only in
  letter case, such as `001-portal` and `001-Portal` on a case-sensitive disk.
  The error names both folders; rename one.
- `plan.md` becomes `design.md`.
- Research, data model, quickstart, contracts, checklists and tasks are copied
  byte for byte. Spec Kit tasks keep their `T001` form.
- Spec Kit tasks name no scenario, so an unfinished feature's change folder also
  gets `legacy-tasks.txt`: the text after the checkbox of each `tasks.md` task
  with no scenario ID and no `(no-scenario:` marker, one per line, in file order.
  [`sj spec validate`](#writing-and-archiving-changes) doesn't report a task
  whose text is a line of that list, so these tasks don't stop `sj spec approve`
  or `sj spec archive`. A new or reworded task is still reported, and
  `sj spec check`, `sj next` and `sj verify` treat imported tasks like any
  others. A finished feature, or one with no such task, gets no list. A project
  imported by an earlier version gets none unless it is imported again with
  `--force`.
  The list doesn't stop the [gate](#scenarios-no-task-names): it fails each
  scenario of an open change until a task names it.
- Clarifications, edge cases, key entities, success criteria, assumptions and the
  spec's header go into `proposal.md`, and so does the whole
  `### Functional Requirements` section, verbatim.
- `.specify/memory/constitution.md` becomes `principles.md`.

Some of `spec.md` isn't carried into the converted files, and is only in
`speckit-spec.txt`:

- Lines after a story's `**Acceptance Scenarios**` that aren't numbered items,
  such as `- **AC-001** (FR-001): …` or closing notes.
- The continuation lines of a wrapped acceptance item.
- Text of a numbered item outside its **Given / When / Then** clauses. An item
  with no clauses becomes a scenario named only
  `US<story>.<item>`, with no steps.
- Text under `## User Scenarios & Testing` or `## Requirements` before the first
  `###` heading, `FR` lines included.

So an unrecognised line may be missing from the converted files. Check the listed
lines, and the cases above, against the copy.

A `--write` that converts at least one unfinished feature ends with what is left to do:

```text
hint    in each open change, name every scenario's ID in a task of tasks.md, and give each gap a scenario or delete its requirement; sj verify lists what is left
```

The import never modifies or deletes anything under `specs/`, the `--specs`
folder or `.specify/`. Once the import is in, remove `.specify/` and the feature
folders by hand. To do both in one step, run `sj migrate --from speckit` instead
of `sj import speckit`.

## Migrating from OpenSpec, Spec Kit or Superpowers

```bash
sj migrate --from openspec --from superpowers           # print every planned change; writes nothing
sj migrate --from openspec --from superpowers --diff    # the same, with a unified diff per file
sj migrate --from openspec --from superpowers --write   # apply it (needs a clean git tree)
sj migrate --undo                                       # put back what that write changed
```

`sj migrate` replaces the old tool in one step, so two workflows don't compete
for the agent. `--from` is repeatable: `openspec`, `speckit` or `superpowers`.

- **openspec** keeps `openspec/` (specs, open changes and archive) as the spec
  root and gives every scenario an ID. Before it assigns them, it maps every
  capability without IDs or a mapping to the prefix `sj ids prefixes` suggests
  (see [Short prefixes](#short-prefixes)), in `[ids.prefixes]` of
  `specjutsu.toml`, so `distribution` gets `DIST-001` rather than
  `DISTRIBUTION-001`. When `specjutsu.toml` already exists, the preview shows
  this as `change specjutsu.toml (1 ID prefix)`. The `context`, `rules` and
  `operations` guidance in `openspec/config.yaml` move to
  `openspec/principles.md`, and the file is removed.

  It removes OpenSpec's skills and `/opsx` commands from every agent folder,
  such as `.claude/` and `.agents/`. A file is removed only when its metadata
  says OpenSpec generated it, so your own skills stay. Antigravity's
  `.agents/workflows/opsx-*.md` carry no such metadata, so one goes only when
  its frontmatter holds just a `description` and its body runs the `openspec`
  CLI; every other workflow stays.
- **speckit** runs `sj import speckit --write` first. Only once that succeeds
  does it remove `.specify/`, the imported `specs/NNN-*/` folders and the agent
  files Spec Kit's manifests list. Each feature's `spec.md` stays as
  `speckit-spec.txt` in its change folder. An import target that already exists,
  such as `principles.md`, or a feature that holds its own `speckit-spec.txt` or another file in the
  import's way (such as `legacy-tasks.txt` in an unfinished one), stops the run
  before anything changes, and so do two features that would write one path.

  After `sj import speckit --write`, migrate can't finish the job. It exits 2 and
  changes nothing, with or without `--write`:

  ```text
  sj: already imported: 001-token-expiry, 002-refresh; sj migrate converts and removes Spec Kit in one step, so after sj import speckit remove .specify/ and the feature folders yourself
  ```

  `--specs <dir>` reads the features from another folder, as in
  `sj migrate --from speckit --specs docs/specs`. Of that folder, only the
  imported feature folders are removed, and folders that leaves empty;
  `sj migrate --undo` restores them.
  The folder can be inside `.specify/`, which is still removed whole, with
  anything else in that folder. The run exits 2 and changes nothing when the
  folder doesn't exist, holds no feature or lies outside the project (with
  symlinks followed), or when `--specs` comes without `--from speckit`.

  `--history` imports every feature as finished, as
  [`sj import speckit --history`](#importing-spec-kit) does:
  `sj migrate --from speckit --history --diff` previews it. Without
  `--from speckit` it exits 2.
- **superpowers** removes the plugin, its marketplace and any permission rule
  naming `superpowers:` or `docs/superpowers/` from `.claude/settings.json`.
  Every other key, hook and rule stays byte for byte. Files under
  `docs/superpowers/` are kept and listed for you to review.

Every run then:

- writes `specjutsu.toml` as `sj adopt` does if it's missing, and prints adopt's
  notes on stderr
- installs the Claude Code adapter, plus every adapter `sj init --agents auto`
  would install for the agent files the project has (`AGENTS.md`, `.codex/`,
  `.cursor/`, `.clinerules/`, `.github/hooks/`, `.gemini/`, `GEMINI.md`,
  `.windsurf/`, `.kiro/`, `.agents/rules/`)
- lists the files that still name the tool it replaced
  (see [Files left to review](#files-left-to-review))
- prints the problems `sj doctor` finds, and `sj spec validate`
- says how many scenarios have no test, if any, and points to
  `sj trace --write-baseline`. The baseline doesn't excuse
  [`uncovered`](#scenarios-no-task-names): in each open change with a task, name
  every scenario's ID in a task

It exits 0 when `sj doctor` and `sj spec validate` are clean, and 1 with the
problems listed otherwise. Files left to review and untested scenarios don't
change the exit code. It exits 2, changing nothing, when the tree is dirty.

The preview prints one line per file it would create, change or remove, then the
[files left to review](#files-left-to-review). The adapter's line for
`.claude/settings.json` says how many of your hook entries it keeps:

```
change .claude/settings.json (adapter) (merged: 1 existing hook kept)
```

When the project has no `specjutsu.toml`, the preview, `--diff` and `--write` also print on
stderr every note `sj adopt` would, such as a vitest `include` it couldn't use:

```
note    vitest: could not use include from apps/web/vitest.config.ts; check the tests of apps/web:vitest
```

Check each note against the new `specjutsu.toml`; [The project file](#the-project-file)
explains them. Notes don't change the exit code.

`--diff` adds a unified diff (`--- a/<path>`, `+++ b/<path>`, `@@` hunks) for every
file it would create or change, a new file diffed against nothing. It is preview only
and can't be combined with `--write`:

```diff
--- a/.claude/settings.json
+++ b/.claude/settings.json
@@ -1,13 +1,14 @@
 {
-  "enabledPlugins": {
-    "superpowers@superpowers-marketplace": true
-  },
   "hooks": {
     "PreToolUse": [
       {
         "matcher": "Bash",
         "hooks": [{ "type": "command", "command": "npm run lint" }]
-      }
+      },
+      {"matcher": "Edit|Write|MultiEdit|NotebookEdit", "hooks": [{"type": "command", "command": "sj hook claude pre-edit"}]}
```

The preview works on a copy of the project without its gitignored files, so a step
that reads one, such as a gitignored `.claude/settings.json`, can preview differently
from the real write. The features in a `--specs` folder are copied even when
gitignored.

`--write` leaves the changes uncommitted and ends with the counts, the scenarios
without a test and the rollback command:

```
git: 37 created, 2 changed, 1 removed
next: 2 scenarios have no test; commit the migration, then run sj trace --write-baseline
rollback: sj migrate --undo
```

The `next:` line counts the gaps `sj trace` finds that `trace-baseline.txt` doesn't
list, and is left out when there are none. When a test file can't be read, a warning on stderr takes
its place: `warn    scenarios with no test weren't counted: cannot read …`. The migration is still
written, and the exit code doesn't change. Commit the baseline on its own, with the
exemption [Adopting a baseline](#adopting-a-baseline) shows.

Review the changes with `git diff`. The write records the commit it started from and every
file it created, changed or removed, gitignored files included, with each file's hash
and its content before the write, in
`sj-migrate-undo.json` in the git directory (`git rev-parse --git-dir`), so it is
never committed. `sj migrate --undo` then:

- restores every changed or removed file to its content before the write, byte for
  byte, line endings included, and deletes every file migrate created, along with any folder
  that leaves empty;
- touches no other file, so work you added since, such as a new `notes.txt`, stays;
- deletes the manifest, and leaves the result uncommitted:
  `migrate: undone (3 files restored, 37 deleted; left uncommitted)`.

It works after you commit the migration too. It refuses, exiting 2 and changing
nothing, when a recorded file was edited since, and names each one so you can
put it back by hand first. With no manifest it exits 2 with `nothing to undo`.
Only the last `--write` can be undone. Limits: a restored file doesn't get its
executable bit back; and git doesn't track empty folders, so a folder left empty by
the deleted files goes even if it existed, empty, before the migration.

#### Files left to review

`sj migrate` never edits text you wrote yourself, so your own docs, scripts and CI can
still name commands and skills that are gone. The preview and `--write` print one line
for each such file, sorted by path, with its first matching line and the number of
matching lines:

```
review .github/workflows/ci.yml:8 (1 line names OpenSpec)
review AGENTS.md:12 (2 lines name OpenSpec or Superpowers)
review openspec/principles.md:7 (1 line names Superpowers)
```

It looks only for the tools given with `--from`:

| Tool | What counts |
| --- | --- |
| OpenSpec | `/opsx` commands, the names of its generated skills (`openspec-propose`), `@fission-ai/openspec`, and runs of the CLI such as `openspec validate` |
| Superpowers | `superpowers:<skill>`, `superpowers@` and `docs/superpowers` |
| Spec Kit | `/speckit` commands, the names of its generated skills (`speckit-plan`), `.specify/`, `specify init`, `specify check`, `specify-cli` and `github/spec-kit` |

A path such as `openspec/specs` doesn't count, because the spec root stays, and neither
does a tool's bare name in a sentence. Left out are files git ignores, symbolic links,
files that aren't UTF-8, the spec root's `specs/` and `changes/` folders, and files already
listed as `(kept)`.

### Adopting a repo that already has OpenSpec specs

[Add a test gate to your OpenSpec project in 5 minutes](https://nabour-labs.github.io/specjutsu/guides/openspec.html)
walks one change from `sj adopt` to a passing gate, with OpenSpec still in use.

When specjutsu runs beside OpenSpec instead of replacing it, four things keep the
two in step:

- **Name scenario IDs in the tasks.** The gate fails
  [`uncovered`](#scenarios-no-task-names) for each scenario of an open change with a
  task that no task names, changes opened before you adopted specjutsu included. A task can't
  name a scenario without an ID, so run `sj ids --write` first, then add the IDs to `tasks.md`.
  The branch that does the work can do both: once it ticks a task that names a scenario, or
  archives the change, that scenario needs a test that failed on base. Mark it `[keep]` if its
  behaviour already exists.

- **Give a capability IDs before modifying it.** Run `sj ids --write <capability>`
  and commit it on its own. Otherwise a MODIFIED copy with an ID doesn't match its
  original by name, `openspec validate --strict` reads it as a dropped scenario plus
  a new one, and `sj spec validate` says to run the same command. A copy with a
  different ID from its original is a `sj spec validate` error, since archive would drop
  the original. `sj spec archive` accepts a reworded title under the same ID, which
  `openspec archive` refuses.
- **Declare test helper folders as `support`.** `sj adopt` does this for the
  folders it knows; add any other helper path by hand, or the gate fails tests that
  import it as `not-overlaid`. Support files aren't source and are overlaid on base,
  so keep product code out of them.
- **Behaviour that already existed shows as `green:linked`.** A test added for an
  old scenario passes on base, so the gate links it instead of failing it, and
  `sj verify` and `sj task done` accept its passing run. It doesn't cover source
  edits in the same change. A scenario that is
  [unfinished](#scenarios-merged-ahead-of-their-code) in an open change is the exception: once
  your branch takes it on, its passing test is `green-on-base`. Mark it `[keep]` if its behaviour
  already exists, and approve the change again if it was approved.

With `spec_root = "openspec"` in `specjutsu.toml` and `openspec/config.yaml` present, the
[`unarchived`](#finished-changes-that-arent-archived) fix line names `openspec archive`.

## Roadmap

| Release | Delivers |
| --- | --- |
| v0.1 | `sj trace` on OpenSpec + `cargo test`; non-blocking CI report |
| v0.2 | `sj gate` with red-on-base |
| v0.3 | vitest, Jest, Playwright, pytest and JUnit suites; `specjutsu.toml`; `sj ids`, `sj spec`, `status`, `next`, `verify`; Claude Code adapter and skills; Spec Kit import; `sj migrate` |
| v0.4 | Codex, Cursor and Cline adapters and a shared `AGENTS.md` block; `sj spec show` and `sj view`; `sj instructions` and `sj templates` with live project context and artifact language |
| v0.5 | Copilot, Gemini CLI, Windsurf, Kiro and Antigravity adapters, shared `.agents/skills/` and `--global` skills; bulk archive, `sj update --dry-run`, shell completions and the `sj-onboard` skill; `specjutsu/` as the default spec root |
| v0.5.1 | Trace baseline for gradual adoption, `sj ids prefixes`, `sj migrate --diff` and `--undo`; one-line installers, Homebrew and `cargo binstall`; `sj gain` |
| v0.6 | Public token benchmark against the tools specjutsu replaces (`sj gain` is its local half: byte counts on your machine; the benchmark's agent runs and headline numbers live in a separate repo); `red_on_base = "assert"` and `green:linked` in the gate; `sj ids` for selected capabilities; brainstorming in `sj-explore` |
| v0.6.1 | `sj spec infer` drafts `[keep]` scenarios from untraced tests; `FOR ALL` property scenarios that need a property test, with the shrunk counterexample as gate evidence; `sj watch` live feed with `Files:` scope lines and `[watch] stuck_after` |
| v0.6.2 | `[assumed]` scenarios for unconfirmed outside contracts; slow tests in `sj test` and `sj verify` (`[test] slow_after`); `sj gate --base` records red-on-base proof in the ledger; reworded scenarios keep untouched tests green; `sj spec validate` reports archive refusals; `sj doctor` hint for removing adapters; skills cover hidden decisions in no-scenario tasks, infrastructure tests, fast tests and worktree cleanup; `sj ids` reuses a capability's existing prefix |
| v0.7.0 | `sj gate` catches a test weakened after its red commit; Rust tests in modules of one test binary; `sj test --affected`; `sj next --brief` and `[apply] pairing`; `sj spec new --small`; a commit-message git hook; tests found in Go, Ruby, Kotlin, Java, C#, Swift and Lua; a `fix:` line on every `sj verify` problem; `sj verify` reuses a passing run |
| v0.7.1 | `sj audit` and `sj gate` no longer flag a helper as weakened when many test files are renamed in one change |
| v0.7.2 | An exemption in a proposal still counts after `sj spec archive` moves it; the apply prompts tell agents to run `sj test` one at a time |
| Beta | Reached: in steady daily use across many projects, including production ones |
| v0.8.0 | `sj spec approve` records the scenarios you agreed to, and `sj verify` and `sj gate` flag specs changed since; `sj-orchestrate` runs a batch of features and root-cause fixes in parallel sessions; `sj status --worktrees` finds overlapping changes; `sj ids reserve` and `sj ids rebase` for scenario IDs across branches; `sj usage` token reports; the `sj-retro` skill. **Breaking:** `[review] plan` defaults to `true`, `[review] max_rounds` defaults to 2, and the orchestrator's retro moved into `sj-retro` |
| v0.9.0 | `sj verify` and `sj gate` catch a finished change left unarchived, and `sj verify` a `feat` commit with no earlier red commit; the plan review runs before you approve the scenarios; a balanced default model per stage; `sj migrate` lists files that still name the old tool and points to the trace baseline; `sj adopt` reads vitest's `include`; fewer git processes in `sj gate`; a base file git can't read is an error. **Breaking:** `sj gate --base` fails on an unarchived finished change (`[gate] unarchived`), and stages left out of `[models]` run on the balanced set |
| v0.10.0 | Spec stores for specs kept outside the code repo ship as [shared specs](#shared-specs), a git submodule; `sj import speckit` and `sj migrate --from speckit` take `--history` and `--specs`, keep each `spec.md` byte for byte and no longer lose files; `sj test` catches runs where no mapped test ran, a runner or hook that fails, and a Cargo test binary that stops early; a scenario with a failing test is no longer reported as passed; test files that aren't UTF-8 are read, and one that can't be read is an error. **Breaking:** `sj test <ID>` exits 1 when none of the mapped tests in a suite ran, speckit imports name features by their whole folder name and list source files only with `--files`, `sj watch` judges whole runs, and `cargo` suites with conflicting `env` values are refused |
| v0.11.0 | `sj demo` runs the whole loop on a sample project with the installed binary, ending with the gate refusing a deleted test; the edit hooks judge an edit by the branch's own open change; a scenario merged ahead of its code waits for a red run; `sj ids reserve` tops a change up to `n` unused numbers and numbers after the IDs open task lines name; a test report's file name is matched against all the test files of its suite. **Breaking:** `sj ids reserve <change> <PREFIX> <n>` reserves only the shortfall, the edit hooks and `sj task done` require a red run for a scenario waiting for its code, `sj gate` and `sj verify` classify a waiting scenario the branch takes on as added or modified, and a task left unchecked when its code merged can't just be checked later |
| v0.12 | Custom workflow schemas (OpenSpec `schema.yaml` read in place) and worksets |

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md). Adding a test runner or an agent adapter
is the intended first PR.

## License

[MIT](LICENSE)

---

<div align="center">

<img src="site/assets/mascot.jpg" alt="The specjutsu sensei" width="320">

**Master the art of the spec.**

[Website](https://nabour-labs.github.io/specjutsu/) · [User manual](https://nabour-labs.github.io/specjutsu/manual.html) · [Benchmarks](https://nabour-labs.github.io/specjutsu-bench/) · [Releases](https://github.com/nabour-labs/specjutsu/releases) · [Report a bug](https://github.com/nabour-labs/specjutsu/issues)

<sub>Made by <a href="https://github.com/nabour-labs">Nabour Labs</a> · MIT licensed · Built with specjutsu</sub>

</div>
