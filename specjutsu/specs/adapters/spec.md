# adapters Specification

## Purpose
Install and maintain the files that connect an agent tool to specjutsu (instructions, skills and hooks), so enforcement runs through the binary in every agent session.

## Requirements

### Requirement: sj init --agents claude installs the Claude Code adapter
`sj init --agents claude` SHALL write a specjutsu block into `CLAUDE.md` between `<!-- specjutsu:begin -->` and `<!-- specjutsu:end -->`, the `sj-*` skills under `.claude/skills/`, and `SessionStart` and `PreToolUse` hook entries in `.claude/settings.json`, each running `sj hook claude <event>`. It SHALL create files that don't exist and SHALL NOT remove or reorder content it did not write.

#### Scenario: ADAPT-001 Existing hooks and permissions survive
- **WHEN** `.claude/settings.json` already has a `PreToolUse` hook running `node scripts/hooks/require-worktree.mjs`, a `SessionStart` hook and three `permissions.deny` rules
- **THEN** after `sj init --agents claude` those entries are unchanged and in their original order, and the specjutsu hooks are added after them

#### Scenario: ADAPT-002 CLAUDE.md content outside the block is kept
- **WHEN** CLAUDE.md has 40 lines of project rules and no specjutsu block
- **THEN** the block is appended and the 40 lines are byte-identical

### Requirement: Generated files are stable
Generated content SHALL contain no timestamps, absolute paths or machine-specific values. Running `sj update` with no version change SHALL change no file. The CLAUDE.md block SHALL be at most 1,200 bytes.

#### Scenario: ADAPT-003 Update is idempotent
- **WHEN** `sj update` runs twice in a row
- **THEN** the second run changes no file and prints `adapters up to date`

#### Scenario: ADAPT-004 A hand-edited generated skill is reported, not overwritten
- **WHEN** a user edited `.claude/skills/sj-apply/SKILL.md` and runs `sj update`
- **THEN** the file is left unchanged, the output names it as modified, and `sj update --force` replaces it

### Requirement: The session-start hook prints the bootstrap
`sj hook claude session-start` SHALL print to stdout the `sj status` summary and one line naming the active change and next task, at most 1,200 bytes in total, and exit 0 even when there is no open change.

#### Scenario: ADAPT-005 Bootstrap is small
- **WHEN** a session starts in a repository with two open changes
- **THEN** the hook prints at most 1,200 bytes, including both change names and the next task

### Requirement: The pre-edit hook enforces red before implementation
`sj hook claude pre-edit` SHALL read the Claude Code hook JSON from stdin and decide on the target file. Test files, files under the spec root, and non-source files SHALL always be allowed. For an implementation file, in `guided` and `strict` modes, it SHALL block (exit 2, reason on stderr) unless the active task has no scenarios or each of its scenarios has a `failed` or `build-failed` ledger record. In `advisory` mode it SHALL allow and print the same reason as a warning. When there is no active task at all, it SHALL allow an implementation file in every mode and print a warning that no active task gates the edit and that `sj next` shows the task. Any internal error SHALL allow the edit and print a warning, never block.

#### Scenario: ADAPT-006 Editing source before a red test is blocked
- **WHEN** mode is `guided`, the active task names AUTH-005, the ledger has no red record for AUTH-005, and the agent edits `apps/api/src/auth.ts`
- **THEN** the hook exits 2 with `write a failing test for AUTH-005 first (sj test AUTH-005)`

#### Scenario: ADAPT-007 Writing the test is always allowed
- **WHEN** the same agent edits `apps/api/src/auth.test.ts`
- **THEN** the hook exits 0

#### Scenario: ADAPT-008 After a red run, source edits are allowed
- **WHEN** `sj test AUTH-005` recorded a `failed` result, and the agent then edits `apps/api/src/auth.ts`
- **THEN** the hook exits 0

#### Scenario: ADAPT-009 A hook failure never blocks work
- **WHEN** the ledger file is unreadable
- **THEN** the hook exits 0 and prints a warning naming the problem

#### Scenario: ADAPT-052 Editing source with no active task warns
- **WHEN** mode is `guided`, no change has an open task, and the agent edits `apps/api/src/auth.ts`
- **THEN** the hook exits 0 and prints a warning that contains `no active task` and `sj next`

#### Scenario: ADAPT-053 Test and spec files do not warn without a task
- **WHEN** mode is `guided`, no change has an open task, and the agent edits `apps/api/src/auth.test.ts` and then a file under the spec root
- **THEN** the hook exits 0 for both and prints no warning

### Requirement: The adapter can be removed cleanly
`sj init --remove-agents claude` SHALL remove the CLAUDE.md block, the `sj-*` skills it generated and the hook entries it added, and SHALL leave every other byte as it was before installation.

#### Scenario: ADAPT-010 Install then remove restores the files
- **WHEN** `sj init --agents claude` and then `sj init --remove-agents claude` run in a repository with existing CLAUDE.md and settings
- **THEN** CLAUDE.md and `.claude/settings.json` are byte-identical to before the install

### Requirement: Several agents install in one command
`sj init --agents <list>` SHALL accept a comma-separated list of `claude`, `codex`, `cursor`, `cline`, `copilot`, `gemini`, `windsurf`, `kiro`, `antigravity` and `agents-md`, and SHALL install each one with the same rules as the Claude Code adapter: create missing files, never remove or reorder content it did not write. An unknown name SHALL be a usage error listing the supported names, and nothing SHALL be written. Every agent but `claude` SHALL imply `agents-md`. `sj init --remove-agents <list>` SHALL remove each one and restore every other byte.

#### Scenario: ADAPT-011 Installing two agents writes AGENTS.md once
- **WHEN** `sj init --agents codex,cursor` runs in a repository whose `AGENTS.md` has 30 lines of project rules
- **THEN** `AGENTS.md` holds exactly one specjutsu block after the 30 unchanged lines, and the Codex and Cursor hook files are written

#### Scenario: ADAPT-012 An unknown agent writes nothing
- **WHEN** `sj init --agents claude,zed` runs
- **THEN** it exits 2 with an error that starts `unknown agent zed (supported: claude, codex, cursor, cline, `, names `copilot`, `windsurf`, `kiro` and `antigravity`, ends `agents-md, auto)`, and no file changes

#### Scenario: ADAPT-013 Install then remove restores AGENTS.md and the hook files
- **WHEN** `sj init --agents codex,cursor,cline` and then `sj init --remove-agents codex,cursor,cline` run in a repository with an existing `AGENTS.md`, `.codex/config.toml` and `.cursor/hooks.json`
- **THEN** those three files are byte-identical to before the install, and no other file was created or left behind

### Requirement: auto installs the agents a repository already uses
`sj init --agents auto` SHALL install `claude` when `.claude/` or `CLAUDE.md` exists, `codex` when `.codex/` exists, `cursor` when `.cursor/` exists, `cline` when `.clinerules` exists, and `agents-md` when `AGENTS.md` exists. It SHALL print the agents it chose. When it detects none, it SHALL install `agents-md` and say so.

#### Scenario: ADAPT-014 auto picks the configured agents
- **WHEN** a repository has `.cursor/rules/`, `.clinerules/` and no other agent files, and `sj init --agents auto` runs
- **THEN** it prints `agents: cursor, cline, agents-md` and installs those three

### Requirement: The AGENTS.md block follows the CLAUDE.md block's rules
The `agents-md` adapter SHALL write the specjutsu block into `AGENTS.md` between `<!-- specjutsu:begin -->` and `<!-- specjutsu:end -->`, at most 1,200 bytes, with no timestamps or machine-specific values. The block SHALL name the `sj` commands of the agent loop (`sj status`, `sj next`, `sj test <ID>`, `sj task done`, `sj verify`) and SHALL NOT name skills, which not every agent that reads AGENTS.md can load. `sj update` with no version change SHALL change no file.

#### Scenario: ADAPT-015 The AGENTS.md block is small and stable
- **WHEN** `sj init --agents agents-md` runs and then `sj update` runs twice
- **THEN** the block is at most 1,200 bytes, names `sj next` and `sj verify`, and the second update prints `adapters up to date`

### Requirement: Codex and Cursor get a pre-edit hook
The `codex` adapter SHALL add a `[[hooks.PreToolUse]]` group to `.codex/config.toml` with `matcher = "^(apply_patch|Edit|Write)$"`, and the `cursor` adapter a `preToolUse` entry to `.cursor/hooks.json` with `"matcher": "Write|Delete"`. Each runs `sj hook <agent> pre-edit`. `sj hook <agent> pre-edit` SHALL read the agent's hook input from stdin, take the target file paths, make the pre-edit decision of ADAPT-006..009 for each, and answer in the agent's own format:

- Codex: the paths are every `*** Add File: `, `*** Update File: `, `*** Delete File: ` and `*** Move to: ` line in `tool_input.command`. The edit SHALL be denied when any one path is blocked, with the reason naming that path. A deny is `{"hookSpecificOutput":{"hookEventName":"PreToolUse","permissionDecision":"deny","permissionDecisionReason":"<reason>"}}`; an allow prints nothing and exits 0.
- Cursor: the path is the first of `tool_input.file_path`, `tool_input.path` and `tool_input.target_file` that is a string. A deny is `{"permission":"deny","user_message":"<reason>","agent_message":"<reason>"}`; an allow is `{"permission":"allow"}`. Cursor blocks on output that isn't valid JSON, so the Cursor protocol SHALL always print one of these two objects.

An input it cannot parse, or one with no path, SHALL allow the edit in the agent's format, with a warning on stderr naming the problem.

The `cline` adapter SHALL install no hook. Cline's current hooks are TypeScript plugins that run only in the Cline CLI and SDK, so `cline` is `instructions` level: it installs `agents-md` and nothing else.

#### Scenario: ADAPT-016 Cursor's hook blocks source edits before red
- **WHEN** mode is `guided`, the active task names AUTH-005 with no red record, and Cursor's `preToolUse` input is `{"tool_name":"Write","tool_input":{"file_path":"apps/api/src/auth.ts"}}`
- **THEN** `sj hook cursor pre-edit` prints `{"permission":"deny",…}` whose `agent_message` is `write a failing test for AUTH-005 first (sj test AUTH-005)`, and the same input with `"path"` or `"target_file"` instead of `"file_path"` gets the same answer

#### Scenario: ADAPT-021 Codex's hook denies a patch that touches one source file
- **WHEN** the same state, and Codex's `PreToolUse` input has `tool_name` `apply_patch` and a `tool_input.command` patch with `*** Update File: apps/api/src/auth.test.ts` and `*** Update File: apps/api/src/auth.ts`
- **THEN** `sj hook codex pre-edit` prints a `permissionDecision` `deny` whose reason names `apps/api/src/auth.ts`, and a patch with only `*** Add File: apps/api/src/auth.test.ts` prints nothing and exits 0

#### Scenario: ADAPT-022 Cline installs instructions only
- **WHEN** `sj init --agents cline` runs in a repository with `.clinerules/`
- **THEN** `AGENTS.md` holds the specjutsu block, no file under `.clinerules/` or `.cline/` changes, and `sj doctor` prints `cline: instructions`

#### Scenario: ADAPT-018 An unreadable hook input never blocks
- **WHEN** `sj hook codex pre-edit` receives input that is not valid JSON, and `sj hook cursor pre-edit` receives `{"tool_name":"Write","tool_input":{}}`
- **THEN** Codex's prints nothing on stdout and exits 0, Cursor's prints `{"permission":"allow"}`, and each prints a warning on stderr naming the problem

### Requirement: A generic edit check serves any other agent
`sj hook check-edit <path>` SHALL make the pre-edit decision for the given path and SHALL exit 0 to allow or 2 to block, printing the reason on stderr, with no agent-specific input or output.

#### Scenario: ADAPT-019 The generic check blocks and allows by exit code
- **WHEN** the active task names AUTH-005 with no red record, and `sj hook check-edit apps/api/src/auth.ts` and `sj hook check-edit apps/api/src/auth.test.ts` run
- **THEN** the first exits 2 with the reason on stderr, and the second exits 0

### Requirement: sj doctor reports each agent's enforcement level
`sj doctor` SHALL print one line per installed agent: `<agent>: hook` when its pre-edit hook is installed and points at `sj hook`, `<agent>: instructions` when only instructions are installed, and `<agent>: hook missing` when the adapter was installed but its hook entry has been removed.

#### Scenario: ADAPT-020 Doctor shows how strongly each agent is held
- **WHEN** `claude`, `cursor` and `agents-md` are installed, and the Cursor hook entry was deleted by hand
- **THEN** `sj doctor` prints `claude: hook`, `cursor: hook missing` and `agents-md: instructions`

### Requirement: The pre-edit decision uses the work tree that holds the file
Every pre-edit hook and `sj hook check-edit` SHALL decide with the git work tree that holds the target file: the nearest folder at or above the file's folder with a `.git` folder or file. They SHALL read that work tree's `specjutsu.toml`, spec root, active task and ledger, whatever root the hook was given. When no folder above the file has a `.git` entry, they SHALL use the given root.

#### Scenario: ADAPT-040 A worktree inside the project is judged by its own change
- **WHEN** the main checkout's active task names AUTH-005 with no red record, a worktree at `.claude/worktrees/fix` has an active task naming AUTH-006 with a `failed` record in its own ledger, and the Claude hook runs with `CLAUDE_PROJECT_DIR` set to the main checkout for an edit to `.claude/worktrees/fix/src/auth.rs`
- **THEN** the hook exits 0, and once the worktree's ledger has no red record for AUTH-006 it exits 2 naming AUTH-006 and not AUTH-005

#### Scenario: ADAPT-041 A worktree outside the project root is still checked
- **WHEN** a worktree at `../demo-fix`, beside the main checkout, has an active task naming AUTH-006 with no red record, and `sj hook check-edit` runs with `--root` set to the main checkout for `../demo-fix/src/auth.rs`
- **THEN** it exits 2 with `write a failing test for AUTH-006 first (sj test AUTH-006)`

### Requirement: sj update --dry-run previews the update
`sj update --dry-run` SHALL print one line per adapter file it would touch, marked `write` (new or changed generated content), `keep` (hand-edited, left as is without `--force`) or `remove` (generated by an older version and no longer generated), and SHALL write, change or delete no file. With nothing to do it SHALL print `adapters up to date`. `--json` SHALL print the same plan as `{"files": [{"path", "action"}]}` with paths relative to the repository root. Combined with `--force`, hand-edited files SHALL be listed as `write`. The exit code SHALL be 0 whether or not changes are planned.

#### Scenario: ADAPT-036 Dry run lists planned writes and writes nothing
- **WHEN** the installed adapter is from an older version whose `sj-apply` skill text differs, and `sj update --dry-run` runs
- **THEN** the output has `write .claude/skills/sj-apply/SKILL.md`, and every file under `.claude/` and `CLAUDE.md` is byte-identical afterwards

#### Scenario: ADAPT-037 Dry run marks hand-edited files as kept
- **WHEN** a user edited `.claude/skills/sj-apply/SKILL.md` and runs `sj update --dry-run`, then `sj update --dry-run --force`
- **THEN** the first lists it as `keep` and the second as `write`, and the file is unchanged after both

#### Scenario: ADAPT-038 Dry run lists files an update would remove
- **WHEN** the installed adapter has a generated skill `.claude/skills/sj-old/SKILL.md` that the current version no longer ships, and `sj update --dry-run` runs
- **THEN** the output has `remove .claude/skills/sj-old/SKILL.md` and the file still exists

#### Scenario: ADAPT-039 Dry run as JSON
- **WHEN** `sj update --dry-run --json` runs with one file to write and one hand-edited file
- **THEN** stdout is valid JSON with a `files` array of two objects, actions `write` and `keep`, and repository-relative paths using `/`

### Requirement: Gemini CLI and Antigravity install by name
`sj init --agents <list>` SHALL also accept `gemini` and `antigravity`, with the rules of the first wave: create missing files, never remove or reorder content it did not write, and imply `agents-md`. `auto` SHALL install `gemini` when `.gemini/` or `GEMINI.md` exists and `antigravity` when `.agents/rules/` or `.agent/rules/` exists. `sj init --remove-agents` SHALL remove each one and restore every other byte.

#### Scenario: ADAPT-042 auto detects Gemini CLI and Antigravity
- **WHEN** a repository has `.gemini/settings.json` and `.agents/rules/`, and `sj init --agents auto` runs
- **THEN** it prints `agents: gemini, antigravity, agents-md` and installs those three

### Requirement: Gemini CLI gets a BeforeTool hook
The `gemini` adapter SHALL add a `BeforeTool` hook with `"matcher": "write_file|replace"` to `hooks` in `.gemini/settings.json`, running `sj hook gemini pre-edit`, and SHALL add `AGENTS.md` to `context.fileName` so that Gemini CLI reads the specjutsu block, keeping any names already there (a string value becomes a list that also holds `GEMINI.md`). `sj hook gemini pre-edit` SHALL take the path from `tool_input.file_path`, make the pre-edit decision of ADAPT-006..009, and print `{"decision":"deny","reason":"<reason>"}` to block or `{"decision":"allow"}` to allow, exiting 0 in both cases.

#### Scenario: ADAPT-025 Gemini's hook blocks source edits before red
- **WHEN** mode is `guided`, the active task names AUTH-005 with no red record, and Gemini's `BeforeTool` input is `{"tool_name":"write_file","tool_input":{"file_path":"apps/api/src/auth.ts"}}`
- **THEN** `sj hook gemini pre-edit` prints `{"decision":"deny","reason":"write a failing test for AUTH-005 first (sj test AUTH-005)"}` and exits 0, and the same input for `apps/api/src/auth.test.ts` prints `{"decision":"allow"}`

### Requirement: Antigravity gets a PreToolUse hook
The `antigravity` adapter SHALL install `agents-md` and add a hook named `specjutsu` to `.agents/hooks.json`. Its top-level keys are hook names, each holding event keys, so the hook is `"specjutsu": {"PreToolUse": [...]}` with one entry matching `write_to_file|replace_file_content|multi_replace_file_content` and running `sj hook antigravity pre-edit`, keeping every hook already in that file. The protocol SHALL take the path from the first string among `toolCall.args.TargetFile`, `toolCall.args.file_path` and `toolCall.args.path`, print `{"decision":"deny","reason":"<reason>"}` to block and `{"decision":"allow"}` to allow, and exit 0 in both cases; an input it cannot parse, or one with no path, SHALL print `{"decision":"allow"}` and a warning on stderr. `sj doctor` SHALL print `antigravity: hook`.

#### Scenario: ADAPT-030 Antigravity's hook blocks source edits before red
- **WHEN** the active task names AUTH-005 with no red record, `.agents/hooks.json` already holds one user hook, `sj init --agents antigravity` runs, and Antigravity's input is `{"toolCall":{"name":"write_to_file","args":{"TargetFile":"apps/api/src/auth.ts"}}}`
- **THEN** the user hook is unchanged, `.agents/hooks.json` holds a `specjutsu` hook beside it, `sj hook antigravity pre-edit` prints `{"decision":"deny","reason":"write a failing test for AUTH-005 first (sj test AUTH-005)"}` and exits 0, and `sj doctor` prints `antigravity: hook`

### Requirement: Skills are shared through .agents/skills
When an installed agent other than Claude Code reads skills from `.agents/skills/`, `sj init` SHALL write the shared `sj-*` skills there with the same content rules as `.claude/skills/`. Claude Code SHALL keep its copy under `.claude/skills/`, which also holds the Claude-only skills; skills SHALL be written as files, not symbolic links. `sj update` SHALL keep both copies in step, keep hand-edited skills unless `--force`, and `sj init --remove-agents` SHALL delete `.agents/skills/sj-*` once no installed agent reads that folder.

#### Scenario: ADAPT-032 Codex and Gemini share one skills folder
- **WHEN** `sj init --agents claude,codex,gemini` runs
- **THEN** each shared `sj-*` skill exists once under `.agents/skills/` and once under `.claude/skills/`, and the two copies of `sj-apply/SKILL.md` are byte-identical

#### Scenario: ADAPT-033 Removing the last reader removes the shared skills
- **WHEN** `codex` and `gemini` are installed, `sj init --remove-agents codex` runs, then `sj init --remove-agents gemini` runs
- **THEN** `.agents/skills/sj-apply/SKILL.md` still exists after the first removal and is gone after the second, and any non-`sj-` skill in `.agents/skills/` is untouched

### Requirement: Skills can be installed globally
`sj init --agents <list> --global` SHALL write the `sj-*` skills into the user's home folders (`~/.agents/skills/` and, for Claude Code, `~/.claude/skills/`) and SHALL NOT write any instruction block or hook, which belong to a repository. `sj update --global` and `sj init --remove-agents <list> --global` SHALL act on those folders only. `sj doctor` SHALL print `skills: project`, `skills: global` or `skills: project, global` for the current repository.

#### Scenario: ADAPT-034 A global install writes skills only
- **WHEN** `sj init --agents claude,codex --global` runs with `HOME` set to an empty temporary folder, inside a repository
- **THEN** `$HOME/.agents/skills/sj-apply/SKILL.md` and `$HOME/.claude/skills/sj-apply/SKILL.md` exist, and no file in the repository changed

#### Scenario: ADAPT-035 Doctor shows where the skills come from
- **WHEN** the skills are installed globally and not in the repository, and `sj doctor` runs in it
- **THEN** it prints `skills: global`

### Requirement: The pre-edit hook needs no red run for a keep scenario
The pre-edit hook SHALL NOT require a red ledger record for a `[keep]` scenario named by the active task, since such a scenario must pass on base and so never has a red run. Every other scenario the task names SHALL still need one.

#### Scenario: ADAPT-043 A task naming only a keep scenario allows source edits
- **WHEN** mode is `guided`, the active task names AUTH-005 `[keep]`, the ledger has no red record for AUTH-005, and the agent edits `apps/api/src/auth.ts`
- **THEN** the hook exits 0, and when the task also names AUTH-006 with no red record, the block names only AUTH-006

#### Scenario: ADAPT-044 [keep] A non-keep scenario without a red run still blocks
- **WHEN** mode is `guided`, the active task names AUTH-005 `[keep]` and AUTH-006, the ledger has no red record for either, and the agent edits `apps/api/src/auth.ts`
- **THEN** the hook exits 2 with `write a failing test for AUTH-006 first (sj test AUTH-006)`

### Requirement: Copilot, Windsurf and Kiro install by name
`sj init --agents <list>` SHALL also accept `copilot`, `windsurf` and `kiro`, with the rules of the first wave: create missing files, never remove or reorder content it did not write, and imply `agents-md`. `auto` SHALL install `copilot` when `.github/copilot-instructions.md` or `.github/hooks/` exists, `windsurf` when `.windsurf/` exists and `kiro` when `.kiro/` exists. `sj init --remove-agents` SHALL remove each one and restore every other byte.

#### Scenario: ADAPT-023 auto detects the new agents
- **WHEN** a repository has `.gemini/settings.json`, `.windsurf/` and `.kiro/steering/`, and `sj init --agents auto` runs
- **THEN** it prints `agents: gemini, windsurf, kiro, agents-md` and installs those four

#### Scenario: ADAPT-024 Install then remove restores the new agents' files
- **WHEN** `sj init --agents copilot,gemini,windsurf,kiro,antigravity` and then `sj init --remove-agents copilot,gemini,windsurf,kiro,antigravity` run in a repository with an existing `.gemini/settings.json` holding a `theme` key and an existing `.windsurf/hooks.json` holding one user hook
- **THEN** both files are byte-identical to before the install, and no file under `.github/hooks/`, `.kiro/hooks/` or `.agents/` is left behind

### Requirement: GitHub Copilot gets a preToolUse hook
The `copilot` adapter SHALL write `.github/hooks/specjutsu.json` with `"version": 1` and one `PreToolUse` entry (the PascalCase key, which gives Claude-shaped input) of `"type": "command"`, `"bash": "sj hook copilot pre-edit"` and `"matcher": "^(Write|Edit|create|edit)$"`. `sj hook copilot pre-edit` SHALL read `tool_input` from stdin and take the path from the first string among `file_path` and `path`; when `tool_input` holds an `apply_patch` patch it SHALL collect every path in it as ADAPT-021 does. To block it SHALL print `{"permissionDecision":"deny","permissionDecisionReason":"<reason>"}` and exit 0; to allow it SHALL print nothing and exit 0. It SHALL never exit non-zero, because Copilot denies the call on any non-zero exit: an input it cannot parse, or one with no path, SHALL print nothing to stdout, a warning to stderr, and exit 0. `sj init --agents copilot` SHALL print that the Copilot cloud agent only reads hooks from the default branch.

#### Scenario: ADAPT-026 Copilot's hook denies a source edit before red
- **WHEN** the active task names AUTH-005 with no red record, and Copilot's input is `{"hook_event_name":"PreToolUse","tool_name":"Write","tool_input":{"file_path":"apps/api/src/auth.ts"}}`
- **THEN** `sj hook copilot pre-edit` prints `{"permissionDecision":"deny","permissionDecisionReason":"write a failing test for AUTH-005 first (sj test AUTH-005)"}` and exits 0, and the same input for `apps/api/src/auth.test.ts` prints nothing and exits 0

#### Scenario: ADAPT-027 Copilot install warns about the default branch
- **WHEN** `sj init --agents copilot` runs on branch `feature/x`
- **THEN** it writes `.github/hooks/specjutsu.json` and prints `copilot: hooks take effect for the cloud agent once .github/hooks/ is on the default branch`

### Requirement: Windsurf and Kiro get an exit-code hook
The `windsurf` adapter SHALL add a `pre_write_code` entry to `.windsurf/hooks.json`, and the `kiro` adapter SHALL write `.kiro/hooks/specjutsu.json` in Kiro's hook file schema, `{"version": "v1", "hooks": [...]}`, with one hook named `specjutsu-pre-edit` whose `trigger` is `PreToolUse`, whose `matcher` is Kiro's `write` category (all built-in file-write tools) and whose `action` is a `command`, each running `sj hook <agent> pre-edit`. Windsurf's protocol SHALL take the path from `tool_info.file_path`. Kiro's SHALL take the first string among `tool_input.path` and `tool_input.file_path`. Both protocols SHALL answer by exit code: 0 to allow, and 2 to block with the reason on stderr. An input either protocol cannot parse, or one with no path, SHALL exit 0 with a warning on stderr.

#### Scenario: ADAPT-028 Windsurf's hook blocks with exit code 2
- **WHEN** the active task names AUTH-005 with no red record, and Windsurf's input is `{"agent_action_name":"pre_write_code","tool_info":{"file_path":"apps/api/src/auth.ts"}}`
- **THEN** `sj hook windsurf pre-edit` exits 2 and stderr is `write a failing test for AUTH-005 first (sj test AUTH-005)`

#### Scenario: ADAPT-029 Kiro's hook blocks with exit code 2
- **WHEN** the same state, and Kiro's input is `{"hook_event_name":"PreToolUse","tool_name":"fs_write","tool_input":{"path":"apps/api/src/auth.ts"}}`
- **THEN** `sj hook kiro pre-edit` exits 2 with the same reason on stderr, an input targeting `apps/api/src/auth.test.ts` exits 0, and `.kiro/hooks/specjutsu.json` holds `{"name": "specjutsu-pre-edit", "trigger": "PreToolUse", "matcher": "write", "action": {"type": "command", "command": "sj hook kiro pre-edit"}}` in its `hooks` list

#### Scenario: ADAPT-031 An unreadable exit-code hook input never blocks
- **WHEN** `sj hook windsurf pre-edit` and `sj hook kiro pre-edit` each receive input that is not valid JSON
- **THEN** each exits 0 and prints a warning on stderr naming the problem

### Requirement: Adapters ship a skill's reference files
Every adapter that installs the `sj-*` skills SHALL install each skill's reference files next to its `SKILL.md`, with the same generated marker. `sj update` SHALL treat a reference file like `SKILL.md`: rewrite it when unmodified, report and keep it when hand-edited unless `--force`, and delete an unmodified reference that the new version no longer ships. `sj init --remove-agents` SHALL remove unmodified reference files and the skill folder when it is left empty.

#### Scenario: ADAPT-045 Init installs the reference files
- **WHEN** `sj init --agents claude,codex` runs in an empty repository
- **THEN** `.claude/skills/sj-apply/task-reviewer-prompt.md` and `.agents/skills/sj-apply/task-reviewer-prompt.md` exist, each byte-identical to the shipped reference plus the generated marker, and a second `sj update` prints `adapters up to date`

#### Scenario: ADAPT-046 A hand-edited reference is kept on update
- **WHEN** a user edited `.claude/skills/sj-apply/task-reviewer-prompt.md` and runs `sj update`
- **THEN** the file is unchanged and the output names it as modified, and `sj update --force` replaces it

#### Scenario: ADAPT-047 A reference no longer shipped is removed
- **WHEN** `.claude/skills/sj-debug/old-technique.md` carries the generated marker, is unmodified, and the new version doesn't ship it, and `sj update` runs
- **THEN** the file is deleted and the output names it as removed; after `sj init --remove-agents claude` no `.claude/skills/sj-*` folder remains

### Requirement: The pre-edit hook needs no red run for an unchanged scenario
The pre-edit hook SHALL NOT require a red ledger record for a scenario named by the active task that the gate classifies as `unchanged` or `implemented` against the merge-base with the default branch, since such a scenario never has a red run. Added and modified scenarios, and every waiting scenario (GATE-246) whether or not the branch has taken it on, SHALL still need one, and without a classification every non-`[keep]` scenario SHALL need one.

#### Scenario: ADAPT-048 A task naming an unchanged scenario allows source edits
- **WHEN** mode is `strict`, base `main` has AUTH-002, branch `feature` commits a change that copies AUTH-002 with the same text under `## MODIFIED Requirements`, its active task names AUTH-002, the ledger has no red record for AUTH-002, and the agent edits `src/lib.rs`
- **THEN** the hook exits 0, and when the task also names AUTH-003, added by the change with no red record, the block names only AUTH-003

#### Scenario: ADAPT-049 An added scenario without a red run still blocks beside an unchanged one
- **WHEN** mode is `strict`, the change copies AUTH-002 unchanged and adds AUTH-003, the active task names AUTH-002 and AUTH-003, the ledger has no red record for either, and the agent edits `src/lib.rs`
- **THEN** the hook exits 2 with `write a failing test for AUTH-003 first (sj test AUTH-003)`

#### Scenario: ADAPT-138 A waiting scenario blocks source edits until it has a red run
- **WHEN** mode is `strict`, `main` holds open change `add-math` adding `MATH-001` with unchecked task 1.1 naming it, branch `feature` commits an edit to `add-math`'s `design.md`, the ledger has no red record for `MATH-001`, and the agent edits `src/lib.rs`
- **THEN** the hook exits 2 with `write a failing test for MATH-001 first (sj test MATH-001)`

#### Scenario: ADAPT-139 A waiting modified scenario blocks source edits too
- **WHEN** mode is `strict`, `main`'s `specs/` has `MATH-002` with a passing test, `main` holds open change `triple` modifying it with unchecked task 1.1 naming it, `feature` commits an edit to `triple`'s `design.md`, the ledger has no red record for `MATH-002`, and the agent edits `src/lib.rs`
- **THEN** the hook exits 2 with `write a failing test for MATH-002 first (sj test MATH-002)`

### Requirement: sj doctor says how to remove an adapter
When at least one agent adapter is installed, `sj doctor` SHALL print `hint    remove an adapter
with sj init --remove-agents <agent>` once, after its agent lines. With no adapter installed it
SHALL print no such line. The hint SHALL NOT be a problem and SHALL NOT change the exit code.

#### Scenario: ADAPT-050 Doctor names the command that removes an adapter
- **WHEN** `claude` and `antigravity` are installed and `sj doctor` runs with no other problem
- **THEN** it prints `claude: hook`, then `antigravity: hook`, then `hint    remove an adapter with sj init --remove-agents <agent>`, and exits 0

#### Scenario: ADAPT-051 [keep] No hint without an adapter
- **WHEN** no agent adapter is installed and `sj doctor` runs
- **THEN** it prints no line starting with `hint`

### Requirement: The claude pre-edit hook reports warnings to the model
When `sj hook claude pre-edit` allows an edit with one or more warnings (advisory mode, or no active
task), it SHALL print on stdout one JSON object of the form
`{"hookSpecificOutput":{"hookEventName":"PreToolUse","additionalContext":"<text>"}}` and exit 0,
where `<text>` holds every warning, one per line, each prefixed `specjutsu: `. It SHALL omit
`permissionDecision`, and SHALL truncate `<text>` to at most 10,000 characters. It SHALL print no
plain-text warning on stdout. Block decisions (exit 2, reason on stderr) and edits with no warning
SHALL be unchanged: a block prints no JSON, and a clean allow prints nothing.

#### Scenario: ADAPT-054 An advisory warning reaches the model as additionalContext
- **WHEN** mode is `advisory`, the active task names AUTH-005 with no red run, and the agent edits `apps/api/src/auth.ts`
- **THEN** the hook exits 0 and stdout is one JSON object whose `hookSpecificOutput.hookEventName` is `PreToolUse` and whose `additionalContext` is `specjutsu: write a failing test for AUTH-005 first (sj test AUTH-005)`, with no `permissionDecision` key

#### Scenario: ADAPT-055 The no-active-task warning reaches the model as additionalContext
- **WHEN** mode is `guided`, no change has an open task, and the agent edits `apps/api/src/auth.ts`
- **THEN** the hook exits 0 and stdout is a JSON object whose `hookSpecificOutput.additionalContext` contains `no active task` and `sj next`

#### Scenario: ADAPT-056 A block and a clean allow print no additionalContext
- **WHEN** the hook blocks an edit in `guided` mode, and separately allows a test-file edit with no warning
- **THEN** the block exits 2 with the reason on stderr and nothing on stdout, and the clean allow exits 0 with empty stdout

#### Scenario: ADAPT-057 The context is capped at 10,000 characters
- **FOR ALL** warning lists of any length
- **WHEN** the hook renders them as `additionalContext`
- **THEN** the string is at most 10,000 characters and stdout is still valid JSON

### Requirement: The codex pre-edit hook reports warnings to the model
When `sj hook codex pre-edit` allows a patch and at least one file in it has a warning (advisory
mode, or no active task), it SHALL print on stdout one JSON object
`{"hookSpecificOutput":{"hookEventName":"PreToolUse","additionalContext":"<text>"}}` and exit 0,
where `<text>` is built as for the claude hook (one `specjutsu: ` line per reason, at most 10,000
characters) and each reason is prefixed with the file it is about, `<path>: `. It SHALL omit
`permissionDecision` and SHALL print no warning on stderr. When any file in the patch is blocked
it SHALL print only the deny object, as before. A patch with no warnings prints nothing. The
`copilot` hook SHALL keep printing its warnings on stderr and nothing on stdout.

#### Scenario: ADAPT-058 An advisory warning reaches Codex as additionalContext
- **WHEN** mode is `advisory`, the active task names AUTH-005 with no red run, and Codex's `PreToolUse` input is an `apply_patch` with `*** Update File: apps/api/src/auth.ts`
- **THEN** `sj hook codex pre-edit` exits 0 and stdout is one JSON object whose `hookSpecificOutput.additionalContext` is `specjutsu: apps/api/src/auth.ts: write a failing test for AUTH-005 first (sj test AUTH-005)`, with no `permissionDecision` key, and stderr has no warning

#### Scenario: ADAPT-059 The no-active-task warning reaches Codex as additionalContext
- **WHEN** mode is `guided`, no change has an open task, and the patch updates `apps/api/src/auth.ts`
- **THEN** stdout is a JSON object whose `hookSpecificOutput.additionalContext` contains `apps/api/src/auth.ts`, `no active task` and `sj next`, and the exit code is 0

#### Scenario: ADAPT-060 A blocked file wins over warnings
- **WHEN** a patch updates one file that is blocked (`apps/api/src/auth.ts`, AUTH-005 with no red run, in a `guided` project) and, by absolute path, one in a second work tree whose mode is `advisory` and which only warns
- **THEN** stdout is only the `permissionDecision` `deny` object naming `apps/api/src/auth.ts`, with no `additionalContext`

#### Scenario: ADAPT-061 Copilot and clean allows are unchanged
- **WHEN** `sj hook codex pre-edit` allows a patch with only `*** Add File: apps/api/src/auth.test.ts`, and `sj hook copilot pre-edit` allows a source edit with a warning
- **THEN** Codex prints nothing on stdout, and Copilot prints nothing on stdout and the warning on stderr

### Requirement: The pre-edit decision records the source files it judged
Every pre-edit hook and `sj hook check-edit` SHALL append one line, the path relative to the work
tree, to `<git-dir>/specjutsu/edits` for each implementation file it decides on, whether it
allows, warns or blocks. `<git-dir>` is the git directory of the work tree that judged the file
(ADAPT-040), so a linked worktree keeps its own trace. Test files, files under the spec root and
non-source files SHALL NOT be recorded. A trace that cannot be written SHALL NOT change the
decision, its output or its exit code.

#### Scenario: ADAPT-062 The edit check records a source file and skips a test file
- **WHEN** `sj hook check-edit src/auth.rs` blocks for AUTH-005 and `sj hook check-edit tests/auth.rs` allows
- **THEN** `.git/specjutsu/edits` holds exactly one line, `src/auth.rs`

#### Scenario: ADAPT-063 An edit in a linked worktree is recorded in that worktree
- **WHEN** the Claude hook runs with `CLAUDE_PROJECT_DIR` set to the main checkout for an edit to `.claude/worktrees/fix/src/auth.rs`
- **THEN** the worktree's git directory gains `specjutsu/edits` with the line `src/auth.rs`, and the main checkout's `.git/specjutsu/edits` is unchanged

#### Scenario: ADAPT-064 An unwritable trace changes nothing
- **WHEN** `.git/specjutsu` is a file, so the trace cannot be created, and `sj hook check-edit src/auth.rs` runs with AUTH-005 red in the ledger
- **THEN** it exits 0 and prints nothing, as it does with a writable trace
- **AND** once that file is removed, the same check exits 0 and `.git/specjutsu/edits` holds `src/auth.rs`

### Requirement: sj init --agents git installs an opt-in git pre-commit hook
`sj init --agents git` SHALL add a block marked `# specjutsu:begin` / `# specjutsu:end` that runs
`sj hook git commit-msg "$1"` to the `commit-msg` file in the hooks folder of the repository's common
git directory, so linked worktrees share it. A missing file SHALL be created with a `#!/bin/sh`
line and made executable; an existing file SHALL keep every byte, with the block appended.
When `pre-commit` holds a marked block, `sj init --agents git` and `sj update` SHALL remove it as
`--remove-agents` does, but only once the block is in `commit-msg`.
The block SHALL NOT move, and both files SHALL be left as they are with a line saying why, when
`commit-msg` is not executable on Unix or is the same file as `pre-commit`. A `commit-msg` that is
not UTF-8 text is one that could not run an appended block, and `--remove-agents` SHALL leave it as
it is and still remove the block from `pre-commit`.
`sj init --remove-agents git` SHALL remove the block from `commit-msg` and from `pre-commit`, byte
for byte, and delete a file left with only the shebang. When `core.hooksPath` is set, init SHALL
write nothing for `git`, SHALL print
`git: core.hooksPath is <path>; add 'sj hook git commit-msg "$1"' to its commit-msg hook`, and SHALL
still exit 0. When an existing `commit-msg` could not run an appended `sh` block (its first line
names an interpreter other than `sh`, `bash`, `dash`, `ksh` or `zsh`, or a line before the block
starts with the `exec` or `exit` command at its first column), init SHALL write nothing for `git`, SHALL print
`git: <path> would not run an appended block; add 'sj hook git commit-msg "$1"' to it`, and SHALL
still exit 0. An existing file's mode SHALL be kept. Outside a git repository, init SHALL skip
`git`, print `git: not a git repository; skipped`, install the other agents named and exit 0; `sj init --remove-agents git` there SHALL remove
nothing and exit 0. A failure to run `git` at all SHALL still be an error.
`--agents auto` SHALL NOT install `git`.

#### Scenario: ADAPT-065 Init creates an executable commit-msg with the block
- **WHEN** the repository has no `.git/hooks/commit-msg` and `sj init --agents git` runs
- **THEN** `.git/hooks/commit-msg` starts with `#!/bin/sh`, holds the marked block running `sj hook git commit-msg "$1"`, and is executable on Unix

#### Scenario: ADAPT-066 An existing commit-msg is kept and restored on removal
- **WHEN** `.git/hooks/commit-msg` holds `#!/bin/sh` and `npm run commitlint`, then `sj init --agents git` and `sj init --remove-agents git` run
- **THEN** after init the block follows `npm run commitlint`, and after removal the file is byte for byte what it was

#### Scenario: ADAPT-067 A hooks path set by another tool is left alone
- **WHEN** `git config core.hooksPath .husky` is set and `sj init --agents git` runs
- **THEN** no file under `.husky` or `.git/hooks` changes, it prints `git: core.hooksPath is .husky; add 'sj hook git commit-msg "$1"' to its commit-msg hook`, and it exits 0

#### Scenario: ADAPT-068 Auto never installs the git hook
- **WHEN** the repository has `.claude/` and `sj init --agents auto` runs
- **THEN** neither `.git/hooks/commit-msg` nor `.git/hooks/pre-commit` is created

#### Scenario: ADAPT-075 A hook that would not run the block is left alone
- **WHEN** `.git/hooks/commit-msg` starts with `#!/usr/bin/env python3`, or holds `#!/bin/sh` and `exec npx commitlint`, and `sj init --agents git` runs
- **THEN** the file is unchanged, it prints `git: .git/hooks/commit-msg would not run an appended block; add 'sj hook git commit-msg "$1"' to it`, and it exits 0

#### Scenario: ADAPT-076 An existing hook keeps its mode
- **WHEN** `.git/hooks/commit-msg` holds `#!/bin/sh` and `npm run commitlint` with mode 0644, then `sj init --agents git` and `sj init --remove-agents git` run
- **THEN** the file's mode is 0644 after each

#### Scenario: ADAPT-077 Outside a git repository git is skipped
- **WHEN** a folder that is not in a git repository has `.claude/` and `sj init --agents claude,git` runs
- **THEN** the claude adapter is installed, it prints `git: not a git repository; skipped`, and it exits 0; a following `sj init --remove-agents git` prints `no adapter files to remove` and exits 0

#### Scenario: ADAPT-079 A git that cannot run is an error
- **WHEN** the repository has the block installed and `git` is not on `PATH`, and `sj init --agents git` and `sj init --remove-agents git` run
- **THEN** each exits 2 with `cannot run git` on stderr, and `.git/hooks/commit-msg` is unchanged

#### Scenario: ADAPT-101 Update moves an installed pre-commit block
- **WHEN** `.git/hooks/pre-commit` holds `#!/bin/sh`, `npm run lint` and the old marked block, and `sj update` runs
- **THEN** `.git/hooks/pre-commit` holds `#!/bin/sh` and `npm run lint` with no block, and `.git/hooks/commit-msg` holds the block

#### Scenario: ADAPT-102 A block that cannot move stays
- **WHEN** `.git/hooks/pre-commit` holds the old marked block, `.git/hooks/commit-msg` starts with `#!/usr/bin/env python3`, and `sj update` runs
- **THEN** both files are unchanged and it prints the `would not run an appended block` line for `commit-msg`

#### Scenario: ADAPT-103 A block does not move into a hook git would not run
- **WHEN** `.git/hooks/pre-commit` holds the old marked block, `.git/hooks/commit-msg` holds `#!/bin/sh` with mode 0644, and `sj update` runs on Unix
- **THEN** both files and their modes are unchanged, it prints `git: .git/hooks/commit-msg is not executable; make it executable and run sj update`, and it exits 0

#### Scenario: ADAPT-104 A block does not move into its own file
- **WHEN** `.git/hooks/commit-msg` is a symlink to `pre-commit`, which holds the old marked block, and `sj update` runs on Unix
- **THEN** the symlink and `pre-commit` are unchanged, it prints `git: .git/hooks/commit-msg and .git/hooks/pre-commit are the same file; give commit-msg its own file and run sj update`, and it exits 0

#### Scenario: ADAPT-105 A commit-msg that is not text is left alone
- **WHEN** `.git/hooks/commit-msg` holds bytes that are not UTF-8, `.git/hooks/pre-commit` holds the old marked block, and `sj update` then `sj init --remove-agents git` run
- **THEN** update prints the `would not run an appended block` line for `commit-msg`, changes neither file and exits 0; removal exits 0, removes the block from `pre-commit` and leaves `commit-msg` byte for byte

### Requirement: sj hook git pre-commit checks the staged files
`sj hook git pre-commit` SHALL make the pre-edit decision (ADAPT-006) for every path in
`git diff --cached --name-only --no-renames --diff-filter=ACMRTD`, each in the project whose
`specjutsu.toml` is its nearest ancestor in the work tree; a path under no project is not judged. In `guided` and `strict` modes, when any
file is blocked, it SHALL print `specjutsu: <path>: <reason>` on stderr for each blocked file, then
`specjutsu: to commit anyway, git commit --no-verify`, and exit 1. In `advisory` mode it SHALL
print the same lines for warned files and exit 0. Unstaged and untracked files SHALL NOT be
judged. During a merge, rebase, cherry-pick or revert (`MERGE_HEAD`, `CHERRY_PICK_HEAD`, `REVERT_HEAD`,
`rebase-merge/` or `rebase-apply/` in the git directory) it SHALL exit 0 without judging. Any internal error SHALL
exit 0 with a warning; the installed block SHALL let the commit through with a warning when `sj`
is not on `PATH`.

#### Scenario: ADAPT-069 A staged source file before red blocks the commit
- **WHEN** mode is `guided`, the active task names AUTH-005 with no red record, and `src/auth.rs` is staged
- **THEN** `sj hook git pre-commit` prints `specjutsu: src/auth.rs: write a failing test for AUTH-005 first (sj test AUTH-005)` and `specjutsu: to commit anyway, git commit --no-verify` on stderr and exits 1

#### Scenario: ADAPT-070 Only staged files are judged
- **WHEN** the same `src/auth.rs` is modified but not staged and only `tests/auth.rs` is staged
- **THEN** `sj hook git pre-commit` exits 0

#### Scenario: ADAPT-078 A project in a subfolder is judged
- **WHEN** `specjutsu.toml` is in `pkg/` with mode `guided`, the active task names AUTH-005 with no red record, and `pkg/src/auth.rs` is staged
- **THEN** `sj hook git pre-commit`, run from the top of the work tree, prints `specjutsu: pkg/src/auth.rs: write a failing test for AUTH-005 first (sj test AUTH-005)` and exits 1

#### Scenario: ADAPT-071 Advisory mode warns and lets the commit through
- **WHEN** mode is `advisory` and `src/auth.rs` is staged with AUTH-005 unproven
- **THEN** it prints the same `specjutsu: src/auth.rs: …` line and exits 0

#### Scenario: ADAPT-072 A merge in progress is not judged
- **WHEN** `.git/MERGE_HEAD` exists and `src/auth.rs` is staged with AUTH-005 unproven
- **THEN** `sj hook git pre-commit` exits 0 and prints nothing

#### Scenario: ADAPT-073 A broken setup never blocks a commit
- **WHEN** `specjutsu.toml` is not valid TOML and `src/auth.rs` is staged, and separately `git commit` runs the installed hook with no `sj` on `PATH`
- **THEN** both let the commit through, each printing a warning

#### Scenario: ADAPT-120 A revert in progress is not judged
- **WHEN** `REVERT_HEAD` exists in the git directory and `src/auth.rs` is staged with AUTH-005 unproven
- **THEN** `sj hook git pre-commit` exits 0 and prints nothing

### Requirement: sj doctor reports the git hook
`sj doctor` SHALL print `git: hook` when the block is installed, among the agent lines. When at
least one agent has a pre-edit hook installed and the git hook is not installed, it SHALL print
`hint    back the agent hooks with a git pre-commit: sj init --agents git` once. The hint SHALL
NOT be a problem and SHALL NOT change the exit code.

#### Scenario: ADAPT-074 Doctor shows the git hook or suggests it
- **WHEN** `claude` is installed without the git hook and `sj doctor` runs, then `sj init --agents git` runs and `sj doctor` runs again
- **THEN** the first prints `claude: hook` and the `sj init --agents git` hint and exits 0; the second prints `git: hook` and no such hint

### Requirement: The Claude Code adapter writes a subagent per dispatched stage
The Claude Code adapter SHALL write `.claude/agents/sj-tests.md`, `sj-single.md`, `sj-implement.md`,
`sj-review.md` and `sj-finish.md`, each with `name` set to its file name, a `description`, a
`tools` line naming the tools the agent may use, and `model` set to its stage's model from
`[models]`, which for a stage left out is its balanced model, or `inherit` when a listed stage
sets none, and an `effort` line only when the stage has one.
`sj-single` SHALL take the `tests` stage's model and effort. The `tools` line SHALL come right
after `description` and SHALL be, for `sj-review`,
`tools: Read, Grep, Glob, Bash, Skill, Monitor, TaskStop`, and for each of the other four,
`tools: Read, Grep, Glob, Edit, Write, Bash, Skill, Monitor, TaskStop`. No agent's `tools`
line SHALL name `Agent`, `Task`, `NotebookEdit` or any tool starting `mcp__`. They SHALL carry
the generated-file marker, be kept when edited by hand (unless `--force`), and be removed with
the adapter when unedited.

#### Scenario: ADAPT-080 Each stage gets an agent with its model
- **WHEN** `specjutsu.toml` has `[models]` with `tests = { model = "opus", effort = "medium" }` and `implement = { model = "sonnet" }`, and `sj init --agents claude` runs
- **THEN** `.claude/agents/sj-tests.md` has the frontmatter lines `name: sj-tests`, `model: opus` and `effort: medium`, `.claude/agents/sj-implement.md` has `model: sonnet` and no `effort:` line, and `.claude/agents/sj-review.md` and `.claude/agents/sj-finish.md` exist

#### Scenario: ADAPT-081 A stage left out runs on its balanced model
- **WHEN** `specjutsu.toml` has no `[models]` table and `sj init --agents claude` runs
- **THEN** `.claude/agents/sj-implement.md` has `model: claude-sonnet-5-6` and `effort: medium`, `.claude/agents/sj-review.md` has `model: claude-opus-5-6` and `effort: medium`

#### Scenario: ADAPT-127 A stage set to inherit runs on the session's model
- **WHEN** `specjutsu.toml` has `[models]` with `review = { model = "inherit" }`, and `sj init --agents claude` runs
- **THEN** `.claude/agents/sj-review.md` has `model: inherit` and no `effort:` line, and `.claude/agents/sj-implement.md`, whose stage is left out, has `model: claude-sonnet-5-6` and `effort: medium`

#### Scenario: ADAPT-082 Removing the adapter removes unedited agents
- **WHEN** `sj init --agents claude` ran, `.claude/agents/sj-tests.md` was then edited by hand, and `sj init --remove-agents claude` runs
- **THEN** `.claude/agents/sj-implement.md` is gone and `.claude/agents/sj-tests.md` is kept with its edit

#### Scenario: ADAPT-106 The single agent runs on the tests model
- **WHEN** `specjutsu.toml` has `[models]` with `tests = { model = "opus", effort = "medium" }` and `implement = { model = "sonnet" }`, and `sj init --agents claude` runs
- **THEN** `.claude/agents/sj-single.md` has the frontmatter lines `name: sj-single`, `model: opus` and `effort: medium`

#### Scenario: ADAPT-107 The reviewer gets no edit tools
- **WHEN** `sj init --agents claude` runs
- **THEN** the frontmatter of `.claude/agents/sj-review.md` has the line `tools: Read, Grep, Glob, Bash, Skill, Monitor, TaskStop`, and that line names none of `Edit`, `Write` and `NotebookEdit`

#### Scenario: ADAPT-108 The writers get edit tools
- **WHEN** `sj init --agents claude` runs
- **THEN** the frontmatter of each of `.claude/agents/sj-tests.md`, `sj-single.md`, `sj-implement.md` and `sj-finish.md` has the line `tools: Read, Grep, Glob, Edit, Write, Bash, Skill, Monitor, TaskStop`

#### Scenario: ADAPT-109 No agent can start subagents or call MCP tools
- **WHEN** `specjutsu.toml` has `[models]` with `review = { model = "opus", effort = "high" }`, and `sj init --agents claude` runs
- **THEN** each of the five agents has exactly one `tools:` frontmatter line, it is the line right after `description:`, and it names neither `Agent` nor `Task` and nothing starting `mcp__`; in `.claude/agents/sj-review.md` it is followed by `model: opus` and then `effort: high`

#### Scenario: ADAPT-110 sj update adds the tools line and keeps hand-edited agents
- **WHEN** `sj init --agents claude` ran, then the `tools:` line was taken out of `.claude/agents/sj-review.md` and its generated-file marker rewritten to match, as an older `sj` wrote it, `.claude/agents/sj-tests.md` was edited by hand to add `mcp__github__*` to its `tools:` line, and `sj update` runs twice
- **THEN** the first run prints `updated .claude/agents/sj-review.md` and `modified .claude/agents/sj-tests.md (kept; sj update --force replaces it)`, `sj-review.md` has `tools: Read, Grep, Glob, Bash, Skill, Monitor, TaskStop` again, `sj-tests.md` keeps `mcp__github__*`, and the second run changes no file

### Requirement: Claude Code skills carry their stage's model
The Claude Code copy of a skill SHALL have `model:` and `effort:` frontmatter lines, after
`description`, for each one its stage has, a stage left out of `[models]` having its balanced
model and effort, except that `model = "inherit"` SHALL write no `model:` line while an effort
set beside it is still written: explore for `sj-explore`, `sj-propose` and
`sj-clarify`; review for `sj-review` and, as ADAPT-126 says, `sj-retro`; finish for `sj-verify`
and `sj-finish`. The copy under `.agents/skills/` SHALL have neither. `sj update` SHALL rewrite
unedited skills and agents when `[models]` changes, and an invalid `specjutsu.toml` SHALL stop it
before anything is written.

#### Scenario: ADAPT-083 The explore model goes on the planning skills
- **WHEN** `specjutsu.toml` has `[models]` with `explore = { model = "opus", effort = "high" }`, and `sj init --agents claude,codex` runs
- **THEN** `.claude/skills/sj-explore/SKILL.md`, `.claude/skills/sj-propose/SKILL.md` and `.claude/skills/sj-clarify/SKILL.md` have the lines `model: opus` and `effort: high`, `.claude/skills/sj-apply/SKILL.md` has neither, and `.agents/skills/sj-explore/SKILL.md` has neither

#### Scenario: ADAPT-084 sj update follows a model change
- **WHEN** after ADAPT-083 the `explore` model is changed to `sonnet` and `sj update` runs twice
- **THEN** the first run prints `updated .claude/skills/sj-explore/SKILL.md` and the file has `model: sonnet`, and the second prints `adapters up to date`

#### Scenario: ADAPT-085 An invalid config stops sj update
- **WHEN** the Claude adapter is installed and `specjutsu.toml` gets `[review]` with `per_task = false` and `final = false`, and `sj update` runs
- **THEN** it exits non-zero, prints `[review] per_task and final cannot both be false`, and no file under `.claude/` changes

#### Scenario: ADAPT-128 A stage left out puts its balanced model on its skills
- **WHEN** `specjutsu.toml` has no `[models]` table and `sj init --agents claude` runs
- **THEN** `.claude/skills/sj-explore/SKILL.md` has the frontmatter lines `model: claude-opus-5-6` and `effort: high`, and `.claude/skills/sj-verify/SKILL.md` has `model: claude-sonnet-5-6` and `effort: low`

#### Scenario: ADAPT-129 A stage set to inherit writes no skill model line
- **WHEN** `specjutsu.toml` has `[models]` with `explore = { model = "inherit", effort = "high" }` and `review = { model = "inherit" }`, and `sj init --agents claude` runs
- **THEN** `.claude/skills/sj-explore/SKILL.md` has the frontmatter line `effort: high` and no `model:` line, and `.claude/skills/sj-review/SKILL.md` has no `model:` or `effort:` line

### Requirement: The instructions blocks state the skill chain's order
The CLAUDE.md block SHALL have a line starting `Lifecycle:` that names `sj-explore`,
`sj-propose`, `sj-clarify`, `sj-apply`, `sj-review` and `sj-finish` in that order, with the
`sj-apply` stages `tests → implement → review` after it, and a line naming the side skills
`sj-verify`, `sj-debug`, `sj-principles` and `sj-onboard`. The AGENTS.md block SHALL have a
line starting `Lifecycle:` that names the stages `explore`, `propose`, `clarify`, `tests`,
`implement`, `review`, `verify` and `finish` in that order and names no `sj-` skill. Both
blocks SHALL stay at most 1,200 bytes.

#### Scenario: ADAPT-086 The CLAUDE.md block gives the chain in order
- **WHEN** `sj init --agents claude` runs in an empty repository
- **THEN** the CLAUDE.md block has a line starting `Lifecycle:` in which `sj-explore`, `sj-propose`, `sj-clarify`, `sj-apply`, `tests → implement → review`, `sj-review` and `sj-finish` appear in that order, another line names `sj-verify`, `sj-debug`, `sj-principles` and `sj-onboard`, and the block is at most 1,200 bytes

#### Scenario: ADAPT-087 The AGENTS.md block gives the chain as stages
- **WHEN** `sj init --agents agents-md` runs in an empty repository
- **THEN** the AGENTS.md block has a line starting `Lifecycle:` in which `explore`, `propose`, `clarify`, `tests`, `implement`, `review`, `verify` and `finish` appear in that order, the block contains no `sj-` followed by a letter, and it is at most 1,200 bytes

### Requirement: The Claude Code subagents work from the brief
The `sj-tests`, `sj-implement` and `sj-review` agents the Claude Code adapter writes SHALL say
that the brief the controller sends (from `sj next --brief`) is complete, so they open no
prompt file and read no change folder beyond it, and SHALL say never to wait on a command with
`sleep`: run it in the foreground with a timeout long enough, or in the background, waiting
for it as ADAPT-130 says.

#### Scenario: ADAPT-088 The agents name the brief and forbid sleep-polling
- **WHEN** `sj init --agents claude` runs
- **THEN** `.claude/agents/sj-tests.md`, `sj-implement.md` and `sj-review.md` each name `sj next --brief` and `sleep`, and none names a file ending in `-prompt.md`

### Requirement: sj hook git commit-msg judges a commit by the scenarios its message names
`sj hook git commit-msg <file>` SHALL read the subject, the first line of `<file>` that is neither
blank nor a `#` comment, less any leading `fixup! `, `squash! ` or `amend! `. When the subject
starts with `feat(<scope>)` or `fix(<scope>)`, an optional `!` and `:`, and `<scope>` is a
comma-separated list of scenario IDs or ranges whose prefixes are each used by a scenario in the
project's specs or open changes, every staged source file SHALL be judged by those IDs in place of
the active task's: each ID needs a red run, with the exemptions of the pre-edit decision, and an
ID that no scenario has SHALL be refused as `no scenario <ID>`. Any other subject SHALL get the
decision `sj hook git pre-commit` makes. Modes, project lookup, output lines, exit codes, the
merge, rebase, cherry-pick and revert skip and the handling of internal errors SHALL be those of
`sj hook git pre-commit`.

#### Scenario: ADAPT-089 A named scenario with no red run is refused
- **WHEN** mode is `guided`, the active task names AUTH-005 which has a red run, AUTH-006 has none, `src/auth.rs` is staged and the message is `feat(AUTH-006): green`
- **THEN** it prints `specjutsu: src/auth.rs: write a failing test for AUTH-006 first (sj test AUTH-006)` and `specjutsu: to commit anyway, git commit --no-verify` on stderr and exits 1

#### Scenario: ADAPT-090 A later task's commit passes on its own red run
- **WHEN** mode is `guided`, the active task names AUTH-005 which has no red run, AUTH-006 has one, `src/auth.rs` is staged and the message is `feat(AUTH-006): green`
- **THEN** it exits 0 and prints nothing

#### Scenario: ADAPT-091 A fix is judged like a feat
- **WHEN** the state is that of ADAPT-089 and the message is `fix(AUTH-006): refresh twice`
- **THEN** it exits 1 naming AUTH-006

#### Scenario: ADAPT-092 Every scenario in a range or list is needed
- **WHEN** AUTH-005 and AUTH-007 have red runs, AUTH-006 has none, `src/auth.rs` is staged and the message is `feat(AUTH-005..007): green`
- **THEN** it exits 1 naming AUTH-006 and neither AUTH-005 nor AUTH-007, and `feat(AUTH-005, AUTH-007): green` exits 0

#### Scenario: ADAPT-093 A scope that is not scenario IDs gets the active-task check
- **WHEN** mode is `guided`, the active task names AUTH-005 with no red run and `src/auth.rs` is staged
- **THEN** each of `feat(cli): flag`, `fix(UTF-8): decode` and `chore: tidy` exits 1 naming AUTH-005

#### Scenario: ADAPT-094 An ID no scenario has is refused
- **WHEN** mode is `guided`, the prefix AUTH is in use, no scenario is AUTH-999, `src/auth.rs` is staged and the message is `feat(AUTH-999): green`
- **THEN** it prints `specjutsu: src/auth.rs: no scenario AUTH-999` on stderr and exits 1

#### Scenario: ADAPT-095 A commit with no staged source file passes
- **WHEN** AUTH-006 has no red run, only `README.md` is staged and the message is `feat(AUTH-006): document refresh`
- **THEN** it exits 0 and prints nothing

#### Scenario: ADAPT-096 A keep scenario needs no red run
- **WHEN** AUTH-006 is marked `[keep]` and has no red run, `src/auth.rs` is staged and the message is `feat(AUTH-006): move`
- **THEN** it exits 0 and prints nothing

#### Scenario: ADAPT-097 A clean merge is not refused
- **WHEN** the block is installed, mode is `guided`, the active task names AUTH-005 with no red run, and `git merge --no-ff` merges a branch that changes `src/auth.rs` without conflicts
- **THEN** `.git/hooks/commit-msg` holds the block and the merge commit is created

#### Scenario: ADAPT-098 The subject is read past comments and autosquash prefixes
- **WHEN** the state is that of ADAPT-090 and the message file holds `# comment`, a blank line, then `fixup! feat(AUTH-006): green`
- **THEN** it exits 0 and prints nothing

#### Scenario: ADAPT-099 Advisory mode warns and lets the commit through
- **WHEN** the state is that of ADAPT-089 with mode `advisory`
- **THEN** it prints the AUTH-006 line and exits 0

#### Scenario: ADAPT-100 An unreadable message file never blocks
- **WHEN** `sj hook git commit-msg missing.txt` runs and `missing.txt` does not exist
- **THEN** it prints a `specjutsu: hook error:` line naming `missing.txt` and exits 0

### Requirement: Claude-only skills are installed for Claude Code alone
The Claude Code adapter SHALL install the Claude-only skill `sj-orchestrate` and its reference
`feature-brief.md` into `.claude/skills/` wherever it installs the `sj-*` skills, in the project
and in the home folder, with the same rules: `sj update` brings an unedited copy up to date and
keeps a hand-edited one unless `--force`, and removing the adapter removes an unedited copy and
keeps a hand-edited one. No other adapter, and not the shared `.agents/skills/` folder, SHALL
receive it.

#### Scenario: ADAPT-115 The Claude adapter installs sj-orchestrate
- **WHEN** a project with the Claude Code adapter runs `sj update`
- **THEN** `.claude/skills/sj-orchestrate/SKILL.md` and `.claude/skills/sj-orchestrate/feature-brief.md` exist and match the embedded copies byte for byte

#### Scenario: ADAPT-116 Shared skills and other tools never get sj-orchestrate
- **WHEN** a project installs the Codex, Gemini CLI, Antigravity, Cursor, Copilot, Windsurf and Kiro adapters alongside Claude Code and runs `sj update`
- **THEN** `.agents/skills/` holds the eleven `sj-*` skills, `sj-retro` among them, and no `sj-orchestrate`, and no file outside `.claude/` and the `CLAUDE.md` block (ADAPT-119) names `sj-orchestrate`

#### Scenario: ADAPT-117 The global Claude install has it too
- **WHEN** the user installs the Claude Code adapter in the home folder
- **THEN** `~/.claude/skills/sj-orchestrate/SKILL.md` exists and `~/.agents/skills/` has no `sj-orchestrate`

#### Scenario: ADAPT-118 A hand-edited sj-orchestrate is kept, an unedited one removed
- **WHEN** `.claude/skills/sj-orchestrate/SKILL.md` was edited by hand and the user runs `sj update`, and later removes the Claude Code adapter
- **THEN** `sj update` keeps the edited file and names it as kept, `sj update --force` replaces it, and removing the adapter keeps the edited file and removes the unedited `feature-brief.md`

### Requirement: The CLAUDE.md block names sj-orchestrate
The Claude Code `CLAUDE.md` block's `Also:` line SHALL name `sj-orchestrate` for running several
features at once. The `AGENTS.md` block SHALL NOT name it.

#### Scenario: ADAPT-119 Only the CLAUDE.md block names sj-orchestrate
- **WHEN** `sj update` writes the `CLAUDE.md` block and the `AGENTS.md` block
- **THEN** the `CLAUDE.md` block's `Also:` line names `sj-orchestrate` and the `AGENTS.md` block does not

### Requirement: The edit hook guards an approved change's specs
The pre-edit hook SHALL allow, with the warning
`<change> is approved; changing its scenarios needs the user's approval again (sj spec approve <change>)`,
an edit to a file under `<spec_root>/changes/<change>/specs/` when that change has an `approval`
file, in every mode. When the active change's specs differ from its approval, the hook SHALL
hold source edits with the reason
`specs changed since approval: <differences>; ask the user, then sj spec approve <change>`:
a block in `guided` and `strict`, a warning in `advisory`. An unreadable approval file SHALL
count as differing, with `approval line <n> unreadable` as its difference. Changes with `Size: small` or
`Kind: bug` SHALL be skipped.

#### Scenario: ADAPT-122 Editing an approved delta spec warns
- **WHEN** mode is `guided`, change `add-oauth-login` has an `approval` file, and the agent
  edits `specjutsu/changes/add-oauth-login/specs/auth/spec.md`
- **THEN** the hook exits 0 and its `additionalContext` has
  `specjutsu: add-oauth-login is approved; changing its scenarios needs the user's approval again (sj spec approve add-oauth-login)`

#### Scenario: ADAPT-123 Source edits are held while the specs differ from the approval
- **WHEN** mode is `guided`, the active change `add-oauth-login` has a red run for every scenario
  of its active task, AUTH-006 was edited after approval, and the agent edits `src/auth.rs`
- **THEN** the hook blocks the edit with
  `specs changed since approval: modified AUTH-006; ask the user, then sj spec approve add-oauth-login`
- **AND** in mode `advisory` the same edit is allowed with that line as a warning

#### Scenario: ADAPT-124 An unreadable approval holds source edits too
- **WHEN** mode is `guided`, the active change `add-oauth-login` has a red run for every scenario
  of its active task, line 3 of its `approval` file is `not a valid line`, and the agent edits
  `src/auth.rs`
- **THEN** the hook blocks the edit with
  `specs changed since approval: approval line 3 unreadable; ask the user, then sj spec approve add-oauth-login`

### Requirement: Every skills adapter installs sj-retro
Every adapter that installs the `sj-*` skills SHALL install `sj-retro/SKILL.md` with them: in
`.claude/skills/` for Claude Code and in the shared `.agents/skills/` copy, in the project and in
the home folder, with the same `sj update` rules as the other `sj-*` skills.

#### Scenario: ADAPT-125 sj-retro is installed for Claude Code and the shared copy
- **WHEN** `sj init --agents claude,codex` runs in an empty repository
- **THEN** `.claude/skills/sj-retro/SKILL.md` and `.agents/skills/sj-retro/SKILL.md` exist, and each matches the embedded `sj-retro/SKILL.md` apart from the generated marker and Claude Code's model lines

### Requirement: sj-retro carries a stage's model
The Claude Code copy of `sj-retro` SHALL carry the `model:` and `effort:` lines of the `review`
stage in `[models]`, as `sj-review` does. The copy under `.agents/skills/` SHALL have neither.

#### Scenario: ADAPT-126 The retro skill takes its stage's model
- **WHEN** `specjutsu.toml` has `[models]` with `review = { model = "opus", effort = "high" }`, and `sj init --agents claude,codex` runs
- **THEN** `.claude/skills/sj-retro/SKILL.md` has the lines `model: opus` and `effort: high`, and `.agents/skills/sj-retro/SKILL.md` has neither

### Requirement: The agent files say how to wait for a run
The Claude Code adapter SHALL write `.claude/agents/sj-tests.md`, `sj-implement.md`, `sj-single.md`
and `sj-review.md` so that each tells the subagent to start nothing to wait for a run, and to end
its turn without a report until the run's completion notice arrives. Each SHALL keep telling it that
it can run a command in the foreground with a timeout long enough.

#### Scenario: ADAPT-130 The agent files say how to wait
- **WHEN** `sj init --agents claude` runs and `.claude/agents/sj-tests.md`, `sj-implement.md`, `sj-single.md` and `sj-review.md` are read
- **THEN** each says "Start nothing to wait for a run: no monitor, timer, `sleep` or process watch. End your turn without a report and go on when the run's completion notice arrives", and still says to run a command "in the foreground with a timeout long enough"

### Requirement: The reviewer agent names the skills that dispatch it
The `description` of the `.claude/agents/sj-review.md` that the Claude Code adapter writes SHALL
name `sj-propose`, `sj-clarify`, `sj-apply` and `sj-finish` as the skills that dispatch it, since the
plan review runs before `sj-apply` and the check of the last commit after it.

#### Scenario: ADAPT-131 The reviewer's description names its four callers
- **WHEN** `sj init --agents claude` runs and `.claude/agents/sj-review.md` is read
- **THEN** its `description:` line ends with `Dispatched by sj-propose, sj-clarify, sj-apply and sj-finish.`

### Requirement: The pre-edit hook says why it can't compare scenarios
When the pre-edit hook refuses an edit for want of a red run and couldn't compare the scenarios with
the merge-base because a test file can't be read, its reasons SHALL name that file.

#### Scenario: ADAPT-132 The pre-edit hook names a test file it can't read
- **WHEN** the active task's scenario has no red run, a test file the scan matches can't be read, and `sj hook check-edit` runs on a source file in `guided` mode
- **THEN** it still refuses the edit, and its reasons say `cannot read` and name the file

### Requirement: The edit hooks judge an edit by the branch's own change
An open change belongs to the branch when the work tree, untracked files included, differs under
`<spec_root>/changes/<change>/` from the merge-base of the default branch and `HEAD`. Every
pre-edit hook, `sj hook check-edit`, `sj hook git pre-commit` and `sj hook git commit-msg` for a
message that names no scenario ID SHALL judge an edit by one open task of one open change,
chosen as follows. Where changes belong to the branch, it SHALL be one of them with an open
task: first one with any open task whose group has a `Files:` glob matching the edited file,
then the first by name, judged by its first open task. Where none belongs and `HEAD` is the
merge-base, or there is no git or merge-base, it SHALL be the first open task of the first change
by name with an open task. Where `HEAD` is not the merge-base and no folder under
`<spec_root>/changes/` differs from it, an open change SHALL gate the edit when one of its open
tasks names a scenario that is waiting for its code (GATE-246) and not `[keep]`, and is in a
group with a `Files:` glob matching the edited file: the first such change by name, judged by its
first such task. Each reason asking for a red run of that task's scenarios SHALL then end
`, for change <name>, whose Files: line covers this file; other work needs its own change
(sj spec new)`. In the other cases where an open change has an open task, no change SHALL gate
the edit: it SHALL be allowed with a `no active task` warning in every mode, which `sj hook git`
prints, as other warnings, only in `advisory` mode. In every other case where a change gates
the edit, with two or more open changes each reason asking for a red run of the chosen task's
scenarios SHALL end `, for change <name>`; with one, the reason SHALL be unchanged.

#### Scenario: ADAPT-133 The branch's own change gates the edit, not an older one
- **WHEN** mode is `guided`, `main` holds the open change `add-api`, whose next task names AUTH-005, branch `feature` commits the change `fix-token`, whose next task names AUTH-006, neither has a red record, and `sj hook check-edit src/auth.rs` runs
- **THEN** it exits 2 and stderr is `write a failing test for AUTH-006 first (sj test AUTH-006), for change fix-token`
- **AND** with `src/auth.rs` staged and the commit message `chore: tidy`, `sj hook git commit-msg` blocks with `specjutsu: src/auth.rs: write a failing test for AUTH-006 first (sj test AUTH-006), for change fix-token`
- **AND** once AUTH-006 has a `failed` record, `sj hook check-edit src/auth.rs` exits 0 and prints nothing

#### Scenario: ADAPT-134 An uncommitted change belongs to the branch
- **WHEN** mode is `guided`, `HEAD` is `main`, which holds `add-api` with its next task naming AUTH-005, the untracked change `tidy-token` has the next task `1.1 split the parser (no-scenario: refactor)`, and `sj hook check-edit src/auth.rs` runs
- **THEN** it exits 0 and prints nothing

#### Scenario: ADAPT-135 A Files line decides between two of the branch's changes
- **WHEN** mode is `guided`, branch `feature` commits `add-api`, one group with `Files: src/api/**` naming AUTH-005, and `fix-token`, whose first group has `Files: src/parse/**` naming AUTH-006 and second `Files: src/token/**` naming AUTH-007, no scenario has a red record, and `sj hook check-edit` runs on `src/token/refresh.rs` and then on `src/lib.rs`
- **THEN** the first refusal is `write a failing test for AUTH-006 first (sj test AUTH-006), for change fix-token`, and the second, which no `Files:` line matches, is `write a failing test for AUTH-005 first (sj test AUTH-005), for change add-api`

#### Scenario: ADAPT-136 A branch with no open change of its own is warned where no Files line matches
- **WHEN** mode is `strict`, `main` holds the open change `add-api` with its next task naming AUTH-005 and `Files: src/api/**`, branch `feature` has one commit that touches no change folder, and `sj hook check-edit src/auth.rs` runs
- **THEN** it exits 0 and stderr is ``specjutsu: no active task gates this edit: no change of this branch has an open task; run `sj next <change>` for another's``
- **AND** with `src/auth.rs` staged, `sj hook git pre-commit` exits 0 and prints nothing
- **AND** the same `check-edit` output appears once the branch also has its own change with every task done

#### Scenario: ADAPT-137 With nothing to tell changes apart the first by name gates
- **WHEN** mode is `guided`, `HEAD` is `main`, which holds the open changes `add-api`, naming AUTH-005, and `fix-token`, naming AUTH-006, and `sj hook check-edit src/auth.rs` runs
- **THEN** it exits 2 and stderr is `write a failing test for AUTH-005 first (sj test AUTH-005), for change add-api`
- **AND** in the same project with no git repository, it prints the same
- **AND** with git again and an untracked change folder `new-idea` that has no `tasks.md`, it exits 0 with the `no active task` warning

#### Scenario: ADAPT-140 A waiting change's Files line gates another branch's edit
- **WHEN** mode is `guided`, `main` holds the open change `add-api`, which adds AUTH-005 and has one group with `Files: src/api/**` and an unchecked task naming it, branch `feature` has one commit that touches nothing under `specjutsu/changes/`, AUTH-005 has no red record, and `sj hook check-edit src/api/auth.rs` runs
- **THEN** it exits 2 and stderr is `write a failing test for AUTH-005 first (sj test AUTH-005), for change add-api, whose Files: line covers this file; other work needs its own change (sj spec new)`
- **AND** with `src/api/auth.rs` staged, `sj hook git pre-commit` blocks with `specjutsu: src/api/auth.rs:` followed by the same reason
- **AND** once AUTH-005 has a `failed` record, `sj hook check-edit src/api/auth.rs` exits 0 and prints nothing
- **AND** without that record, the edit instead gets the `no change of this branch` warning once the branch has its own change with every task done, or when its only difference under `specjutsu/changes/` is a new folder in `archive/`
- **AND** it gets that warning too where AUTH-005 is a `[keep]` rewording of a scenario already in `specs/`

#### Scenario: ADAPT-141 The first task waiting in that file gates, not the change's first
- **WHEN** mode is `guided`, `main` holds the open change `add-api`, with the unchecked tasks `1.1 move the parser (no-scenario: refactor)` in a group with `Files: src/**`, `2.1` naming AUTH-005 in one with `Files: src/api/**` and `3.1` naming AUTH-006 in one with `Files: src/token/**`, and the open change `fix-token`, whose task names AUTH-007 with `Files: src/token/**`, all three scenarios added and with no red record, branch `feature` has one commit that touches no change folder, and `sj hook check-edit src/token/refresh.rs` runs
- **THEN** it exits 2 and stderr is `write a failing test for AUTH-006 first (sj test AUTH-006), for change add-api, whose Files: line covers this file; other work needs its own change (sj spec new)`
- **AND** `sj hook check-edit src/lib.rs`, which only the group with no scenario matches, exits 0 with the `no change of this branch` warning

### Requirement: A git hook in a linked worktree reads the repository as outside the hook
When `GIT_DIR` is set, `GIT_WORK_TREE` is not, and git run without `GIT_DIR` in the folder `sj` starts in
finds that same git directory, with that folder as the top of its work tree, `sj` SHALL run as though `GIT_DIR` were unset. Otherwise it SHALL keep `GIT_DIR`.

#### Scenario: ADAPT-142 The commit hook checks a subfolder project named by --root
- **WHEN** a linked worktree stages `app/src/auth.rs`, the project in `app`, with `sources = ["src/**"]`, has a task for `AUTH-002` with no red run, and the `commit-msg` hook runs `sj hook git commit-msg --root app "$1"`
- **THEN** the commit is refused with `specjutsu: app/src/auth.rs: write a failing test for AUTH-002 first (sj test AUTH-002)`

#### Scenario: ADAPT-143 The installed hook needs no red run for a subfolder's unchanged scenario
- **WHEN** a branch in a linked worktree has committed a change in `app` whose task names `AUTH-001`, unchanged from `main`, and `AUTH-002`, new, neither with a red run, and then commits `app/src/auth.rs` through the installed hook with the subject `chore: lock`
- **THEN** the refusal asks for a failing test for `AUTH-002` and none for `AUTH-001`

#### Scenario: ADAPT-144 A gate run by a hook reads a subfolder project's shared specs
- **WHEN** `sj gate --base main --root app` runs at the top of a linked worktree with `GIT_DIR` naming the worktree's git directory and `GIT_WORK_TREE` unset, for a project whose shared specs it passes outside a hook
- **THEN** it prints `gate: pass`

#### Scenario: ADAPT-145 A GIT_DIR is kept where the start folder isn't the top of its work tree
- **WHEN** `GIT_DIR` names `o/.git`, whose work tree `o/b` has no `.git` of its own, and the `commit-msg` hook run in `o/b` commits source for `AUTH-002`, which has no red run
- **THEN** the commit is refused, asking for a failing test for `AUTH-002`

### Requirement: A relative GIT_DIR or GIT_WORK_TREE is read from the folder sj starts in
When `GIT_WORK_TREE` is set, and git run without it and `GIT_DIR` in the folder it names, read from
the folder `sj` starts in, finds the git directory `GIT_DIR` names with that folder as the top of its
work tree, `sj` SHALL read a relative `GIT_DIR` and `GIT_WORK_TREE` against the folder it starts in,
whichever folder it then runs git in.

#### Scenario: ADAPT-146 The commit hook holds a commit made with a relative GIT_DIR and GIT_WORK_TREE
- **WHEN** a main checkout stages `app/src/auth.rs`, the project in `app`, with `sources = ["src/**"]`, has a task for `AUTH-002` with no red run, the `commit-msg` hook runs `sj hook git commit-msg --root app "$1"`, and `git --work-tree=. commit` gives it `GIT_DIR=.git` and `GIT_WORK_TREE=.`
- **THEN** the commit is refused with `specjutsu: app/src/auth.rs: write a failing test for AUTH-002 first (sj test AUTH-002)`

#### Scenario: ADAPT-147 The commit hook holds a commit made with a relative GIT_WORK_TREE and an absolute GIT_DIR
- **WHEN** the same staged `app/src/auth.rs` and hook meet `git --git-dir=<top>/.git --work-tree=<top> commit`, which gives the hook an absolute `GIT_DIR` and `GIT_WORK_TREE=.`
- **THEN** the commit is refused with the same line

#### Scenario: ADAPT-148 A file outside the project is not judged under a relative GIT_WORK_TREE
- **WHEN** the project of ADAPT-146, with no red run for `AUTH-002`, has only `src/build.rs` staged, at the top of the repository and outside `app`, and `git --git-dir=<top>/.git --work-tree=<top> commit` runs the same hook
- **THEN** the commit is made
