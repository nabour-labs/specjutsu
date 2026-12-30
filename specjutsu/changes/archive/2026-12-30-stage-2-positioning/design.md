## Context

`site/` is plain HTML: `index.html`, `manual.html`, `assets/site.css` and `sitemap.xml`. The
`pages` workflow uploads the whole folder on a push to `main`, so a new subfolder needs no
workflow change. `manual.html` keeps its article styles in an inline `<style>` block.

### The runs

Everything the guides show was run first. The evidence is in this change folder:

- `runs/spec-kit.sh` and `runs/openspec.sh` build each example project from nothing and run
  every command. Usage: `<script> <new-folder> <folder-holding-sj>`.
- `runs/spec-kit.v0.11.0.txt` and `runs/openspec.v0.11.0.txt` are their output with the
  released v0.11.0 (df2f162), which came out while this change was written. The pages copy
  from these.
- `runs/spec-kit.v0.10.0.txt` and `runs/openspec.v0.10.0.txt` are the same runs with the
  released v0.10.0 (c54f540). Apart from the version and seconds lines they differ in one
  place, the refusal: v0.10.0 only warns about a scenario that was already on `main` and has
  no test, where v0.11.0 fails it as `untested` once its task is ticked. So the guides ask for
  v0.11.0.

A reviewer of a guide checks each output block on the page against the transcript, or runs the
script again. What the runs show:

- **Spec Kit 1.5.1** (`specify init --integration claude`), one feature `001-token-expiry`
  written from the spec template, a vitest project. `sj adopt`, `sj import speckit`,
  `sj import speckit --write`, `sj doctor`, tests first (`sj test` fails), code (`sj test`
  passes), `sj gate --base main` → `gate: pass — 2 scenarios proven (2 red:assert)`, under a
  minute of machine time from `sj adopt`. A branch with the code and no tests → `gate: fail — 1
  problem`, `unspecified change: src/auth.js`. `git diff` shows `specs/` and `.specify/`
  unchanged.
- **OpenSpec 2.5.0** (`openspec init --tools none`), one spec `auth` and one open change
  `add-token-expiry`, a vitest project. `sj adopt` (spec root `openspec`), `sj ids --write`,
  `openspec validate --all --strict` still passes, test first, code, `sj gate --base main` →
  `gate: pass — 1 scenario proven (1 red:assert)`, under a minute from `sj adopt`.
  `openspec archive add-token-expiry --yes` works and the gate still passes after it. A second
  change written the OpenSpec way fails the gate as `unidentified Revoked token` until
  `sj ids --write` gives its scenario `AUTH-003`.

## Goals / Non-Goals

**Goals**

- A reader with a Spec Kit or OpenSpec project reaches `gate: pass` by copying commands, and
  every output block on the page is copied from a transcript in `runs/`.
- The comparison copy says you keep your tool and add the gate, only where the runs show it.
- One benchmark page a post can link to, with every figure traceable to
  `nabour-labs/specjutsu-bench` (`results/results.md`, `results/results.json`, `pins.json`,
  `README.md`).

**Non-Goals**

- No change to `sj`. What the runs found rough is reported to the user, not fixed here.
- No claim about running beside Superpowers: it was not tested.
- No blog index, feed or navigation redesign.
- No posting to outside services.

## Decisions

1. **Pages in `site/guides/` and `site/blog/`.** The user chose this over three flat files
   next to `manual.html`: it leaves room for later guides and posts. Pages in a subfolder
   link assets as `../assets/…`.
2. **A shared `site/assets/article.css`.** The three pages need the manual's article styles
   (prose, callout, table, numbered steps). Rejected: copying the manual's inline block into
   three pages, which triples what a later restyle has to touch. `manual.html` keeps its own
   block; moving it is not this change.
3. **The guides use `sj adopt`, not `sj init`.** In the Spec Kit run `sj init` wrote a config
   with `0 packages` in the same vitest project where `sj adopt` detected the vitest suite. The
   guides need the suite for `sj test` and the gate.
4. **The OpenSpec guide is "run beside"; the Spec Kit guide is "import once".**
   - OpenSpec's folder is read in place and its CLI keeps working, so the copy says keep using
     it. The guide shows the one extra step each later change needs: a scenario OpenSpec
     writes has no ID, the gate fails it as `unidentified`, and `sj ids --write` fixes it.
   - For Spec Kit the gate reads a converted copy under `specjutsu/`. The Spec Kit files are
     untouched. Importing the same `specs/` folder again refuses because the targets exist,
     and with `--force` it gave the imported scenarios new IDs (`TOKENEXPIRY-001` became
     `-003`), which unlinks their tests. Importing only a later feature from a separate folder
     (`--specs <dir>`) refuses as well, because `specjutsu/principles.md` exists. Getting past
     that needs a copy of the feature in a second folder and a file moved out of the way: a
     workaround, not a step to teach, so it stays off the page. `sj migrate --from speckit`
     refuses after the import for the same reason, and the guide says so. The guide tells the reader to import once and write
     later changes with `sj spec new`, and names the limit.
   - Rejected: describing Spec Kit as a tool you keep authoring in.
5. **Each guide ties the tasks to the scenarios before the commit to `main`.** The final
   review found that the gate proves what a branch adds or changes; a scenario already on
   `main` is only a warning unless a task names its ID, and then it fails as `untested` once
   the task is ticked (v0.11.0). The guides commit the imported feature, or the open OpenSpec
   change, to `main` first, so without this step a branch that tests one of two scenarios
   passes. The Spec Kit guide's step 4 names the IDs in the tasks and resolves the FR
   requirements (a scenario each, or delete one the acceptance scenarios already cover, as in
   the example; the script's `perl` line that deletes them is described, not shown as a step
   to copy). The OpenSpec guide's step 3 names `AUTH-002` in the open change's task. Both
   guides then show the change finished: tasks ticked, the gate failing as `unarchived`, the
   archive (`sj spec archive`, or `openspec archive` beside OpenSpec), and the gate passing.
6. **The guides show the refusal that matches their promise.** A branch with the code, the
   tasks ticked and a scenario left without a test fails as `untested <ID>`. Each guide says
   this needs v0.11.0 and what v0.10.0 prints instead. The Spec Kit guide also shows a branch
   with no tests and open tasks, which fails as `unspecified change`, and says that an
   untested scenario already on `main` is a warning while its task is open.
7. **The GitHub Action block is an npm workflow, and the guides say it was not run.** A
   scratch folder has no pull request. The block follows the README's Action section, with
   `actions/setup-node` (`cache: npm`), `npm ci`, `npm test` and `fetch-depth: 0`; no pnpm,
   services or `DATABASE_URL`, which the example projects don't have.
8. **"In 5 minutes" states its starting point.** Each guide says what the reader starts with
   (`sj` installable, a git repository on `main`, a detected test runner, one feature or
   change), includes the install command, and says the commands themselves ran in under a
   minute (19 to 48 seconds in the four committed transcripts).
9. **The post leads with "less than half" (54%), as a total.** It is the smaller total saving,
   true against both stacks. The post shows every task: against OpenSpec + Superpowers the
   feature saves 39% and the change 43%, and only the bug fix (79%) is under half; against Spec
   Kit + Superpowers they are 53%, 59% and 70% (all rounded down, as the bench's own headline is). It gives the per-kind byte sums from
   `results.json` (loaded files 80,896 against 265,073 and 289,641; command output 36,934
   against 8,199 and 8,452), which show the gap is in loaded skill and template files and that
   specjutsu spends more on command output than the rivals, whose CLIs the replay does not
   run. It carries the bench's limits: tokens are context bytes / 4, an estimate; the replay
   is scripted steps, not live agent runs; one small TypeScript app and three tasks; pinned
   specjutsu 0.5.1, Spec Kit 1.4.3, OpenSpec 2.1.1 and Superpowers 7.0.2, older than what the
   guides ran; the benchmark is written by specjutsu's author.
10. **`sj migrate` stays in the copy.** It is real and the README documents it. The wording
    puts "add the gate to what you have" first and migrate second.

### Every "replace" line, and what happens to it

| Where | Today | After |
| --- | --- | --- |
| `README.md:46` | "Migrations: `sj migrate` replaces OpenSpec, Spec Kit and Superpowers…" | changes: keep your specs and add the gate, with the guide links; migrate second |
| `README.md:313-314` | "…it replaces the OpenSpec, Spec Kit and Superpowers stack with one binary" | changes: the per-tool wording, migrate second |
| `README.md` "How specjutsu compares" | no word on keeping a tool | gains a paragraph linking both guides |
| `README.md` "Importing Spec Kit", "Adopting a repo that already has OpenSpec specs" | no guide link | each links its guide |
| `README.md:599-600`, `:4042-4090` (command reference, the migrate section) | describe what `sj migrate` does | stay: they document the command |
| `site/index.html:67` | "Bring your OpenSpec folders; specjutsu takes it from there." | changes: keep your specs, add enforcement, with guide links |
| `site/index.html:202` | "built to replace the stack with one binary" | changes: keep using OpenSpec and add the gate, import Spec Kit features once, or replace the stack |
| `site/index.html:277` | "One-command migration… replaces OpenSpec, Spec Kit or Superpowers in one step" | changes: keep your specs first, migrate second |
| `site/index.html:288` | "on every task: less than half of…" | changes: lowest on every task, less than half in total |
| `site/index.html:462` (quickstart) | `sj migrate --from openspec --write` | stays, with a line under the block linking the guides |
| `site/manual.html:141` | "go from an `openspec/` folder, a Spec Kit project or a Superpowers setup to pull requests that can't merge…" | stays: true of both paths |
| `site/manual.html:158` | "Replace OpenSpec, Spec Kit or Superpowers in one step." | changes: says what each command does |
| `site/manual.html:166` | "against the tools specjutsu replaces" | changes: names the stacks compared |
| `site/manual.html:178` | "You don't need OpenSpec, Spec Kit or Superpowers alongside it…" | changes: adds that you can keep using OpenSpec with the gate, or import Spec Kit features once and leave its files untouched, with guide links |
| `site/manual.html:261-264` (setup) | migrate commands | stay, with a line linking the guides |
| `site/manual.html:1110-1160` (migrate reference) | describe `sj migrate` | stay |
| `site/manual.html:1170` | "Your specs don't move." | stays: true |
| `site/manual.html:1178` (FAQ) | adopt or migrate; "Keeping OpenSpec alongside?" | gains the guide links |
| `docs/competitive-analysis.md:57` | "No lock-in… `sj migrate` replaces…" | changes: adds that OpenSpec can stay, with the gate added |
| `README.md:61`, `:69-70`, `:333` (benchmark mentions) | link the benchmark site or the home page's section | `:61` and `:333` gain a link to the post; `:69-70` stays (it links the home page section, which links the post) |
| `README.md:4253` (roadmap, v0.6) | "Public token benchmark against the tools specjutsu replaces" | stays: a roadmap row about what shipped then |
| `README.md:3088` (skills table, "Replaces" column), `:4222` | say which skill stands in for which, and "beside OpenSpec instead of replacing it" | stay: both are accurate |
| `site/index.html:56` (hero), `:265`, `:279` | "less than half the token cost…", "54–59% fewer tokens" | stay: totals, and they link `#benchmark`, which gains the link to the post |
| `site/manual.html:155` | "`sj spec …` replaces the OpenSpec CLI and Spec Kit clarify/analyze" | stays: says what the commands stand in for |

## Principles

- **P3 (a docs task runs every command and example it shows).** Two blocks are shown without
  being run as shown:
  - The GitHub Action workflow. A local folder has no pull request, so it cannot run. The
    guides mark it "not run for this guide" and point to the README's Action section.
  - The install line. The guides show `curl … | sh`, which installs to `~/.local/bin`. The
    scripts run the same installer with `SJ_INSTALL_DIR` set to a scratch folder, so the run
    does not replace the `sj` on the machine, and print that binary's version.

## Risks / Trade-offs

- The guides name tool versions that will age. Each page says which versions it was run on.
- The benchmark pins specjutsu 0.5.1; the post says so and does not claim the figure for
  the current version.
- v0.11.0 was released during this change. The guides were run on it and on v0.10.0, and ask
  for v0.11.0.
