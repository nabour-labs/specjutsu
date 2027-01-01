use std::path::{Path, PathBuf};
use std::process::ExitCode;

use anyhow::{Context, Result};
use clap::{ArgMatches, CommandFactory, FromArgMatches, Parser, Subcommand};
use sj_core::usage;

/// `std`'s `print!`, but a reader that has closed the pipe ends `sj` quietly.
macro_rules! print {
    ($($arg:tt)*) => {
        crate::write_stdout(format_args!($($arg)*))
    };
}

/// `std`'s `println!`, through `print!` above.
macro_rules! println {
    () => {
        print!("\n")
    };
    ($($arg:tt)*) => {
        print!("{}\n", format_args!($($arg)*))
    };
}

mod demo;

/// The unwind payload for a closed stdout pipe.
struct ReaderGone;

/// Exit code when the reader closes stdout: 128 + SIGPIPE, on every OS.
const READER_GONE_EXIT: u8 = 141;

/// Writes to stdout. A closed pipe unwinds to `main` with `ReaderGone`, running destructors but
/// not the panic hook; any other error panics as `std`'s `print!` does.
fn write_stdout(args: std::fmt::Arguments) {
    use std::io::Write as _;
    if let Err(e) = std::io::stdout().write_fmt(args) {
        if e.kind() == std::io::ErrorKind::BrokenPipe {
            std::panic::resume_unwind(Box::new(ReaderGone));
        }
        panic!("failed printing to stdout: {e}");
    }
}

/// specjutsu — make AI coding agents prove their work.
#[derive(Parser)]
#[command(name = "sj", version = env!("SJ_VERSION"), about)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Map spec scenario IDs to tests; list gaps and orphans.
    Trace {
        /// Repository root (defaults to the current directory).
        #[arg(long, default_value = ".")]
        root: PathBuf,
        /// Spec root relative to the repository root (overrides specjutsu.toml; default specjutsu, or openspec when only that folder exists).
        #[arg(long)]
        spec_root: Option<PathBuf>,
        /// Print JSON instead of the compact report.
        #[arg(long)]
        json: bool,
        /// Exit 1 on gaps or orphans the baseline doesn't list, stale baseline entries, or FOR ALL scenarios with no property test.
        #[arg(long)]
        strict: bool,
        /// Write every current gap and orphan to <spec root>/trace-baseline.txt (never not-property entries).
        #[arg(long, conflicts_with_all = ["json", "strict"])]
        write_baseline: bool,
    },
    /// Check the change's tests for removals, skips, focus and lost assertions; works without specs.
    Audit {
        /// Base ref to compare against, e.g. origin/main.
        #[arg(long)]
        base: String,
        #[arg(long, default_value = ".")]
        root: PathBuf,
        #[arg(long, conflicts_with = "format")]
        json: bool,
        /// Output format: text (default), json, or markdown (a PR comment body).
        #[arg(long, value_enum)]
        format: Option<GateFormat>,
        /// Look up added dependencies on crates.io, npm and PyPI (makes network requests).
        #[arg(long)]
        registry: bool,
        /// Also write one GitHub `::error` workflow command per failure to this file.
        #[arg(long, value_name = "FILE")]
        annotations: Option<PathBuf>,
    },
    /// Find scenarios whose code changed while their spec and tests did not, and the reverse.
    Drift {
        /// Base ref to compare against, e.g. origin/main.
        #[arg(long)]
        base: String,
        #[arg(long, default_value = ".")]
        root: PathBuf,
        #[arg(long)]
        spec_root: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// Coverage per scenario, for spec drift detection.
    Coverage {
        #[command(subcommand)]
        command: CoverageCommand,
    },
    /// Write a shields.io endpoint badge with the share of tested scenarios.
    Badge {
        #[arg(long, default_value = ".")]
        root: PathBuf,
        #[arg(long)]
        spec_root: Option<PathBuf>,
        /// Where to write the JSON (default .specjutsu/badge.json under the root).
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// CI check: every changed scenario tested, red on base, green on head.
    #[command(after_help = EXEMPTIONS_HELP)]
    Gate {
        /// Base ref to compare against, e.g. origin/main.
        #[arg(long, required_unless_present = "since")]
        base: Option<String>,
        /// Only check commit history: red commit before green, since this commit.
        #[arg(long, conflicts_with = "base")]
        since: Option<String>,
        #[arg(long, default_value = ".")]
        root: PathBuf,
        #[arg(long)]
        spec_root: Option<PathBuf>,
        /// Warn instead of failing when a test cannot be overlaid on base.
        #[arg(long)]
        allow_unverifiable: bool,
        #[arg(long, conflicts_with = "format")]
        json: bool,
        /// Output format: text (default), json, or markdown (a PR comment body).
        #[arg(long, value_enum)]
        format: Option<GateFormat>,
        /// Also write one GitHub `::error` workflow command per failure to this file.
        #[arg(long, value_name = "FILE")]
        annotations: Option<PathBuf>,
    },
    /// Run the tests (all, one package, or one scenario's); print failures only; record the run.
    Test {
        /// A scenario ID (e.g. GATE-004), a package path from specjutsu.toml, `<path>:<runner>`
        /// for one runner's suites in it, or a Cargo package name. Omit to run everything.
        scope: Option<String>,
        #[arg(long, default_value = ".")]
        root: PathBuf,
        #[arg(long)]
        spec_root: Option<PathBuf>,
        #[arg(long)]
        json: bool,
        /// Do not write the run to the evidence ledger.
        #[arg(long)]
        no_ledger: bool,
        /// Print the whole failure output of each failing test, not an excerpt.
        #[arg(long)]
        verbose: bool,
        /// Run only what the files changed since the merge-base with the base branch could break.
        #[arg(long, conflicts_with = "scope")]
        affected: bool,
        /// The base branch for `--affected` (default: the one `sj next` uses).
        #[arg(long, requires = "affected")]
        base: Option<String>,
    },
    /// Start a project: write specjutsu.toml and create the spec folders.
    Init {
        #[arg(long, default_value = ".")]
        root: PathBuf,
        /// Replace an existing specjutsu.toml.
        #[arg(long)]
        force: bool,
        /// Install agent adapters (comma-separated: claude, codex, cursor, cline, copilot, gemini, windsurf, kiro, antigravity, git, agents-md, auto).
        #[arg(long, value_delimiter = ',')]
        agents: Vec<String>,
        /// Remove agent adapters (comma-separated, as for --agents).
        #[arg(long, value_delimiter = ',', conflicts_with = "agents")]
        remove_agents: Vec<String>,
        /// Install or remove only the skills, in ~/.claude/skills and ~/.agents/skills, for
        /// every project. Hooks and instruction blocks stay per repository.
        #[arg(long)]
        global: bool,
    },
    /// Hook entrypoint for agent tools: `sj hook claude session-start|pre-edit`,
    /// `sj hook codex|cursor|copilot|gemini|windsurf|kiro|antigravity pre-edit`, or
    /// `sj hook check-edit <path>` (exit 0 allows, 2 blocks) for any other tool.
    Hook {
        /// The agent tool (claude, codex, cursor, copilot, gemini, windsurf, kiro, antigravity),
        /// or check-edit.
        agent: String,
        /// The hook event (session-start or pre-edit; pre-commit or commit-msg for git), or the
        /// path for check-edit.
        event: String,
        /// The commit message file, for `git commit-msg`.
        file: Option<PathBuf>,
        /// Project root (default: $CLAUDE_PROJECT_DIR, else the current directory).
        #[arg(long)]
        root: Option<PathBuf>,
    },
    /// Regenerate installed agent adapters; hand-edited files are kept unless --force.
    Update {
        #[arg(long, default_value = ".")]
        root: PathBuf,
        /// Replace generated files even when they were edited by hand.
        #[arg(long)]
        force: bool,
        /// Print the files the update would write, keep or remove, and change nothing.
        #[arg(long)]
        dry_run: bool,
        /// With --dry-run: print the plan as `{"files": [{"path", "action"}]}`.
        #[arg(long, requires = "dry_run")]
        json: bool,
        /// Refresh the skills installed with `sj init --global` instead of the repository's.
        #[arg(long)]
        global: bool,
    },
    /// Detect an existing project's packages and runners and write specjutsu.toml.
    Adopt {
        #[arg(long, default_value = ".")]
        root: PathBuf,
        /// Print the config instead of writing it.
        #[arg(long)]
        dry_run: bool,
        /// Replace an existing specjutsu.toml.
        #[arg(long)]
        force: bool,
    },
    /// Check the setup: project file, packages, runner executables and spec folders.
    Doctor {
        #[arg(long, default_value = ".")]
        root: PathBuf,
    },
    /// Create, list, validate, check and archive spec changes.
    Spec {
        #[command(subcommand)]
        command: SpecCommand,
    },
    /// List scenarios without IDs and the IDs they would get; --write assigns them in place.
    Ids {
        #[command(subcommand)]
        command: Option<IdsCommand>,
        /// Insert the IDs into the spec files.
        #[arg(long)]
        write: bool,
        #[arg(long, default_value = ".", global = true)]
        root: PathBuf,
        #[arg(long, global = true)]
        spec_root: Option<PathBuf>,
        #[arg(long)]
        json: bool,
        /// Capabilities, or paths to spec files or folders, to limit the run to; all when none.
        /// A path is resolved against --root (or is absolute) and selects the capability of
        /// every open spec file under it. A capability named `prefixes` or `rebase` can only be
        /// named by path, since `sj ids prefixes` and `sj ids rebase` are subcommands.
        targets: Vec<String>,
    },
    /// Convert another tool's spec folders into the specjutsu layout (dry run unless --write).
    Import {
        #[command(subcommand)]
        command: ImportCommand,
    },
    /// Replace OpenSpec, Spec Kit or Superpowers with specjutsu (dry run unless --write).
    Migrate {
        /// The tool to migrate from: openspec, speckit or superpowers. Repeatable.
        #[arg(long = "from", required_unless_present = "undo", value_parser = ["openspec", "speckit", "superpowers"])]
        from: Vec<String>,
        /// With --from speckit, read the features from this folder instead of specs/. It is
        /// relative to --root, or absolute, and must be inside the project.
        #[arg(long, value_name = "DIR")]
        specs: Option<PathBuf>,
        /// With --from speckit, import every feature as finished: current specs plus an archived
        /// change, whatever its status and tasks say.
        #[arg(long)]
        history: bool,
        /// Apply the plan. Needs a clean git working tree.
        #[arg(long)]
        write: bool,
        /// With the preview, print a unified diff of every file it would create or change.
        #[arg(long, conflicts_with = "write")]
        diff: bool,
        /// Put back what the last --write changed, from its undo manifest.
        #[arg(long, conflicts_with_all = ["from", "write", "diff"])]
        undo: bool,
        #[arg(long, default_value = ".")]
        root: PathBuf,
    },
    /// Where each open change stands: tasks, scenario evidence and the next task.
    Status {
        /// Only this change (default: every open change).
        change: Option<String>,
        #[command(flatten)]
        args: SpecArgs,
        #[arg(long)]
        json: bool,
        /// One block per git worktree, each read from its own changes and ledger.
        #[arg(long, conflicts_with = "change")]
        worktrees: bool,
        /// Only compare this glob of a feature that has no change yet with every worktree's
        /// changes (repeatable).
        #[arg(
            long,
            value_name = "GLOB",
            requires = "worktrees",
            conflicts_with = "json"
        )]
        planned: Vec<String>,
    },
    /// One-screen project dashboard: capabilities, open changes, evidence totals, orphans.
    View {
        #[command(flatten)]
        args: SpecArgs,
        #[arg(long)]
        json: bool,
    },
    /// The next task's context: its scenarios, changed files and test commands.
    Next {
        /// Only this change (default: the first open change with an open task, the branch's own
        /// changes first).
        change: Option<String>,
        #[command(flatten)]
        args: SpecArgs,
        /// List open [P] tasks in batches that share no test file.
        #[arg(long)]
        parallel: bool,
        /// The open task with this number (e.g. 1.2) instead of the first open one.
        #[arg(
            long,
            value_name = "N",
            requires = "change",
            conflicts_with = "parallel"
        )]
        task: Option<String>,
        /// Print the task's filled-in sj-apply prompt for this stage.
        #[arg(long, value_name = "STAGE", conflicts_with_all = ["parallel", "json"])]
        brief: Option<BriefStage>,
        /// With --brief review or re-review: the task's commits are <REV>..HEAD.
        #[arg(long, value_name = "REV", requires = "brief")]
        since: Option<String>,
        /// Base ref for changed files (default: origin/HEAD, origin/main, main, ...).
        #[arg(long)]
        base: Option<String>,
        #[arg(long)]
        json: bool,
    },
    /// What to write next for one artifact of a change: template, context, rules, next IDs.
    Instructions {
        change: String,
        /// proposal, specs, design or tasks (default: the first one not yet written).
        artifact: Option<String>,
        #[command(flatten)]
        args: SpecArgs,
        #[arg(long)]
        json: bool,
    },
    /// List the templates and where each resolves from: the project or the built-in.
    Templates {
        #[command(flatten)]
        args: SpecArgs,
        #[arg(long)]
        json: bool,
    },
    /// Local check before a PR: the gate's checks without red-on-base.
    Verify {
        /// Only this change, open or archived by the branch (default: every such change).
        change: Option<String>,
        #[command(flatten)]
        args: SpecArgs,
        /// Base ref (default: origin/HEAD, origin/main, origin/master, main, master).
        #[arg(long)]
        base: Option<String>,
        /// Run every scenario's tests, even those whose last run passed on the same tree.
        #[arg(long)]
        fresh: bool,
        #[arg(long)]
        json: bool,
    },
    /// Check off tasks in a change's tasks.md.
    Task {
        #[command(subcommand)]
        command: TaskCommand,
    },
    /// Live feed of the agent's work: test results, checked tasks and edited files.
    Watch {
        /// The change to watch (default: the only open change; waits when none is open).
        change: Option<String>,
        #[command(flatten)]
        args: SpecArgs,
        /// Seconds between polls.
        #[arg(long, default_value = "2", value_name = "SECONDS", value_parser = parse_interval)]
        interval: u64,
        /// Stop after this many polls (for tests).
        #[arg(long, hide = true)]
        polls: Option<u64>,
    },
    /// Per-scenario evidence from recorded runs: latest result and red-before-green.
    Ledger {
        /// Report only this scenario ID.
        id: Option<String>,
        #[arg(long, default_value = ".")]
        root: PathBuf,
        #[arg(long)]
        json: bool,
    },
    /// Bytes the agent-loop commands printed against the raw output they replaced.
    Gain {
        #[arg(long, default_value = ".")]
        root: PathBuf,
        #[arg(long)]
        json: bool,
        /// Count only records at or after this RFC 3339 time, e.g. 2026-11-22T11:00:00Z.
        #[arg(long, value_parser = parse_rfc3339)]
        since: Option<chrono::DateTime<chrono::FixedOffset>>,
        /// Delete the records and print how many were removed.
        #[arg(long, conflicts_with_all = ["since", "json"])]
        reset: bool,
    },
    /// Tokens the coding agent spent, per stage, from its session transcripts.
    Usage {
        /// Count calls made on the branches whose Claude Code sessions ran `sj` naming this
        /// change.
        change: Option<String>,
        /// Count calls made on this branch (repeatable); the current branch when no change,
        /// branch or session is given.
        #[arg(long = "branch")]
        branches: Vec<String>,
        /// Count calls of this session and its subagents (repeatable).
        #[arg(long = "session")]
        sessions: Vec<String>,
        /// Count only calls at or after this RFC 3339 time, e.g. 2026-12-01T11:00:00Z.
        #[arg(long, value_parser = parse_rfc3339)]
        since: Option<chrono::DateTime<chrono::FixedOffset>>,
        #[arg(long, default_value = ".")]
        root: PathBuf,
        #[arg(long)]
        json: bool,
    },
    /// Print a shell completion script to stdout, e.g. `sj completions zsh > ~/.zfunc/_sj`.
    Completions {
        #[arg(value_enum)]
        shell: CompletionShell,
    },
    /// Run the loop on a small project written to a new temporary folder.
    Demo {
        /// The test runner the project uses.
        #[arg(long, value_enum)]
        runner: Option<demo::Runner>,
        /// The folder for the project: absent or empty.
        #[arg(long)]
        dir: Option<PathBuf>,
    },
}

#[derive(clap::Args)]
struct SpecArgs {
    #[arg(long, default_value = ".")]
    root: PathBuf,
    /// Spec root relative to the repository root (overrides specjutsu.toml; default specjutsu, or openspec when only that folder exists).
    #[arg(long)]
    spec_root: Option<PathBuf>,
}

#[derive(Subcommand)]
enum SpecCommand {
    /// Scaffold changes/<change>/ with proposal, design, tasks and specs/.
    New {
        /// Kebab-case change name.
        change: String,
        /// Scaffold a bug fix: current, expected and unchanged behaviour, and `Kind: bug`.
        #[arg(long)]
        bug: bool,
        /// Scaffold a small change: no design.md, and `Size: small` in the proposal.
        #[arg(long)]
        small: bool,
        /// Also print the first ID of this new capability; repeatable.
        #[arg(long = "capability", value_name = "NAME")]
        capability: Vec<String>,
        #[command(flatten)]
        args: SpecArgs,
    },
    /// Print one capability spec, change (open or archived) or scenario with its evidence.
    Show {
        /// A scenario ID, change name, archived change or capability.
        item: String,
        #[command(flatten)]
        args: SpecArgs,
        #[arg(long)]
        json: bool,
    },
    /// Open changes with task progress and scenario counts.
    List {
        #[command(flatten)]
        args: SpecArgs,
        #[arg(long)]
        json: bool,
    },
    /// Check spec format, delta structure and that every new task names its scenarios.
    Validate {
        /// Only this change (default: specs/ and every open change).
        change: Option<String>,
        #[command(flatten)]
        args: SpecArgs,
        /// Fail on warnings too.
        #[arg(long)]
        strict: bool,
        #[arg(long)]
        json: bool,
    },
    /// Scenarios no task covers, tasks naming unknown IDs, and open questions.
    Check {
        change: String,
        #[command(flatten)]
        args: SpecArgs,
        #[arg(long)]
        json: bool,
    },
    /// Record the change's scenarios as approved: writes changes/<change>/approval.
    Approve {
        change: String,
        #[command(flatten)]
        args: SpecArgs,
    },
    /// Draft `[keep]` scenarios from the untraced tests under the given paths (dry run).
    Infer {
        /// Test files or folders, relative to --root or absolute.
        #[arg(required = true, num_args = 1..)]
        paths: Vec<PathBuf>,
        /// The capability the drafts belong to; its prefix numbers them.
        #[arg(long)]
        capability: Option<String>,
        /// Write the drafts as a change and link each test with a `spec:` comment.
        #[arg(long)]
        write: bool,
        /// The change to write (default `infer-<capability>`).
        #[arg(long, requires = "write")]
        change: Option<String>,
        #[command(flatten)]
        args: SpecArgs,
    },
    /// Apply each change's deltas to specs/ and move it to changes/archive/. With several
    /// changes, all are checked and merged first; one failure archives none.
    Archive {
        #[arg(required_unless_present = "all_done", num_args = 1..)]
        changes: Vec<String>,
        /// Archive every open change whose tasks are all checked, in name order.
        #[arg(long, conflicts_with = "changes")]
        all_done: bool,
        #[command(flatten)]
        args: SpecArgs,
        /// Archive despite validation errors and open tasks.
        #[arg(long)]
        force: bool,
    },
}

#[derive(Subcommand)]
enum IdsCommand {
    /// Print an [ids.prefixes] table with a short prefix for every capability folder.
    Prefixes {
        /// Add the capabilities missing from [ids.prefixes] to specjutsu.toml.
        #[arg(long)]
        write: bool,
    },
    /// Give <change> <n> unused numbers of <PREFIX>, reserving only those it doesn't already
    /// hold, shared by every worktree.
    Reserve {
        change: String,
        prefix: String,
        n: u64,
    },
    /// Release every number reserved for <change>.
    Release { change: String },
    /// Renumber the IDs an open change took that the base branch also took.
    Rebase {
        /// The branch or commit to rebase the change's IDs onto.
        #[arg(long)]
        base: String,
        /// Print the renumbers without writing a file; exit 1 when there is a clash.
        #[arg(long)]
        dry_run: bool,
    },
}

#[derive(Subcommand)]
enum ImportCommand {
    /// Spec Kit features (`NNN-<name>/`, in specs/ by default) and the constitution.
    Speckit {
        #[command(flatten)]
        args: SpecArgs,
        /// Folder holding the `NNN-<name>/` features, relative to --root or absolute (default: specs).
        #[arg(long, value_name = "DIR")]
        specs: Option<PathBuf>,
        /// Import every feature not imported yet as finished (with --force, the others too):
        /// current specs plus an archived change, whatever its status and tasks say.
        #[arg(long)]
        history: bool,
        /// Write the files (default: print the plan).
        #[arg(long)]
        write: bool,
        /// Convert already imported features again, overwriting the converted files, including
        /// an edited tasks.md and principles.md.
        #[arg(long)]
        force: bool,
        /// Add the gaps of finished features and every orphan test to
        /// <spec root>/trace-baseline.txt, keeping its lines; refuses to re-import a feature.
        #[arg(long, requires = "write")]
        baseline: bool,
        /// Also print where each feature's source files go.
        #[arg(long)]
        files: bool,
        #[arg(long)]
        json: bool,
    },
}

/// The `sj-apply` stages `sj next --brief` prints a prompt for.
#[derive(Clone, Copy, Debug, clap::ValueEnum)]
enum BriefStage {
    Tests,
    Implement,
    Single,
    Review,
    ReReview,
}

impl From<BriefStage> for sj_core::agent_loop::brief::Stage {
    fn from(s: BriefStage) -> Self {
        use sj_core::agent_loop::brief::Stage;
        match s {
            BriefStage::Tests => Stage::Tests,
            BriefStage::Implement => Stage::Implement,
            BriefStage::Single => Stage::Single,
            BriefStage::Review => Stage::Review,
            BriefStage::ReReview => Stage::ReReview,
        }
    }
}

/// Shells `sj completions` supports, in the order the error message lists them.
#[derive(Clone, Copy, Debug, clap::ValueEnum)]
enum CompletionShell {
    Bash,
    Zsh,
    Fish,
    #[value(name = "powershell")]
    PowerShell,
    Elvish,
}

impl From<CompletionShell> for clap_complete::Shell {
    fn from(s: CompletionShell) -> Self {
        match s {
            CompletionShell::Bash => Self::Bash,
            CompletionShell::Zsh => Self::Zsh,
            CompletionShell::Fish => Self::Fish,
            CompletionShell::PowerShell => Self::PowerShell,
            CompletionShell::Elvish => Self::Elvish,
        }
    }
}

#[derive(Subcommand)]
enum TaskCommand {
    /// Check tasks' boxes; strict mode requires red-before-green for their scenarios.
    Done {
        change: String,
        /// Task numbers (2.1), ranges in file order (1.1-1.3), or `all` for every open task.
        #[arg(required = true, allow_negative_numbers = true)]
        tasks: Vec<String>,
        #[command(flatten)]
        args: SpecArgs,
    },
}

/// Stack for the thread `sj` runs on. Unoptimised builds of the command dispatch need more than
/// the 1 MiB main-thread stack Windows gives, and overflowed it in `sj init`.
const STACK_BYTES: usize = 8 * 1024 * 1024;

fn main() -> ExitCode {
    // Once, before any git or test process starts, and while there is only this thread.
    if sj_core::git::git_dir_is_discoverable() {
        std::env::remove_var("GIT_DIR");
    }
    if let Some((git_dir, work_tree)) = sj_core::git::absolute_git_paths() {
        std::env::set_var("GIT_DIR", git_dir);
        std::env::set_var("GIT_WORK_TREE", work_tree);
    }
    let worker = std::thread::Builder::new()
        .name("sj".into())
        .stack_size(STACK_BYTES)
        .spawn(|| match run() {
            Ok(code) => code,
            Err(e) => {
                eprintln!("sj: {e:#}");
                ExitCode::from(2)
            }
        });
    match worker {
        Ok(handle) => handle.join().unwrap_or_else(|panic| {
            if panic.is::<ReaderGone>() {
                ExitCode::from(READER_GONE_EXIT)
            } else {
                std::panic::resume_unwind(panic)
            }
        }),
        Err(e) => {
            eprintln!("sj: starting: {e}");
            ExitCode::from(2)
        }
    }
}

/// Refuse, before any command runs, a spec root in effect that overlaps the `[shared]` folder
/// (CONF-106..109). Every command with a `--root` comes through here, except those that write a
/// new project file (`init`, `adopt`), the hooks, which don't fail a tool call on setup, and
/// `doctor`, which lists the overlap with its other problems.
fn check_spec_root(matches: &ArgMatches) -> Result<()> {
    if matches!(
        matches.subcommand_name(),
        Some("init" | "adopt" | "hook" | "doctor")
    ) {
        return Ok(());
    }
    let mut args = matches;
    while let Some((_, sub)) = args.subcommand() {
        args = sub;
    }
    let path = |id| args.try_get_one::<PathBuf>(id).ok().flatten();
    let Some(root) = path("root") else {
        return Ok(());
    };
    // A project file that can't be read is the command's to report.
    let Ok(config) = sj_core::config::load(root) else {
        return Ok(());
    };
    let spec_root = path("spec_root").map_or(Path::new(&config.spec_root), PathBuf::as_path);
    config.check_spec_root(root, spec_root)
}

fn run() -> Result<ExitCode> {
    let matches = Cli::command().get_matches();
    check_spec_root(&matches)?;
    match Cli::from_arg_matches(&matches)?.command {
        Command::Gate {
            base,
            since,
            root,
            spec_root,
            allow_unverifiable,
            json,
            format,
            annotations,
        } => {
            let spec_root = spec_root_for(&root, spec_root)?;
            let format = format.unwrap_or(if json {
                GateFormat::Json
            } else {
                GateFormat::Text
            });
            let shown_base = base.clone().unwrap_or_default();
            let report = match (base, since) {
                (_, Some(since)) => sj_core::gate::history(&root, &since)?,
                (Some(base), None) => sj_core::gate::run(&sj_core::gate::Options {
                    root,
                    spec_root,
                    base,
                    allow_unverifiable,
                })?,
                (None, None) => anyhow::bail!("pass --base <ref> or --since <commit>"),
            };
            if let Some(path) = &annotations {
                std::fs::write(path, sj_core::ci::gate_annotations(&report))?;
            }
            if format == GateFormat::Json {
                println!("{}", serde_json::to_string_pretty(&report)?);
            } else if format == GateFormat::Markdown {
                print!("{}", sj_core::ci::render_markdown(&report, &shown_base));
            } else {
                println!("{}", report.summary);
                for f in &report.failures {
                    println!("fail    {f}");
                    if let Some(fix) = report.fixes.get(f) {
                        if !fix.hint.is_empty() {
                            println!("        fix: {}", fix.hint);
                        }
                        if !fix.allow.is_empty() {
                            println!("        {}", fix.allow);
                        }
                    }
                }
                for w in &report.warnings {
                    println!("warn    {w}");
                    if let Some(fix) = report.fixes.get(w).filter(|f| !f.hint.is_empty()) {
                        println!("        fix: {}", fix.hint);
                    }
                }
                for i in &report.info {
                    println!("info    {i}");
                }
                if let Some(line) = sj_core::gate::excluded_line(&report.excluded) {
                    println!("info    {line}");
                }
                for e in &report.exemptions {
                    println!("exempt  {e}");
                }
            }
            Ok(if report.pass {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(1)
            })
        }
        Command::Test {
            scope,
            root,
            spec_root,
            json,
            no_ledger,
            verbose,
            affected,
            base,
        } => {
            let (config, spec_root) = config_and_spec_root(&root, spec_root)?;
            let scope = if affected {
                let a = sj_core::run::affected::affected(&root, &config, base.as_deref())?;
                let names = a.names();
                if names.is_empty() {
                    // Nothing to run, so nothing to record.
                    if json {
                        println!("{}", serde_json::json!({ "affected": names }));
                    } else {
                        println!("test: nothing affected since {}", a.base);
                    }
                    return Ok(ExitCode::SUCCESS);
                }
                // Under --json the names go in the document instead (RUN-057).
                if !json {
                    println!("affected: {}", names.join(", "));
                }
                sj_core::run::Scope::Affected(a)
            } else {
                sj_core::run::Scope::parse(scope.as_deref())
            };
            test_cmd(scope, root, spec_root, &config, json, no_ledger, verbose)
        }
        Command::Init {
            root,
            force,
            agents,
            remove_agents,
            global,
        } => {
            if global {
                return global_init_cmd(&root, &agents, &remove_agents, force);
            }
            if !remove_agents.is_empty() {
                return remove_agents_cmd(&root, &remove_agents);
            }
            if agents.is_empty() {
                return init_cmd(&root, force);
            }
            sj_adapters::agents::check(&agents)?;
            let auto = agents.iter().any(|a| a == "auto");
            let (agents, found) = sj_adapters::agents::resolve(&root, &agents);
            if auto {
                let note = if found { "" } else { " (no agent files found)" };
                println!("agents: {}{note}", agents.join(", "));
            }
            if force || !root.join(sj_core::config::FILE).exists() {
                // Its exit code is always success; errors come back as `Err`.
                let _ = init_cmd(&root, force)?;
            }
            let git_notice = git_notice(&root, &agents);
            let code = agents_cmd(&root, &agents, false, false, git_notice.is_none())?;
            if agents.iter().any(|a| a == "copilot") {
                println!("{}", sj_adapters::copilot::NOTICE);
            }
            if let Some(notice) = git_notice {
                println!("{notice}");
            }
            Ok(code)
        }
        Command::Hook {
            agent,
            event,
            file,
            root,
        } => Ok(hook_cmd(&agent, &event, file, root)),
        Command::Demo { runner, dir } => demo::run(runner, dir.as_deref()),
        Command::Completions { shell } => {
            let shell: clap_complete::Shell = shell.into();
            // `generate` panics on a write error, so it writes to a buffer.
            let mut script = Vec::new();
            clap_complete::generate(shell, &mut Cli::command(), "sj", &mut script);
            print!("{}", String::from_utf8(script)?);
            Ok(ExitCode::SUCCESS)
        }
        Command::Update {
            root,
            force,
            dry_run,
            json,
            global,
        } => {
            if global {
                return global_update_cmd(force, dry_run, json);
            }
            let installed = sj_adapters::agents::installed(&root);
            if dry_run {
                let steps = if installed.is_empty() {
                    Vec::new()
                } else {
                    sj_adapters::agents::plan(&root, &installed, force)?
                };
                if json {
                    let files: Vec<_> = steps
                        .iter()
                        .map(|s| serde_json::json!({"path": s.path(), "action": s.action()}))
                        .collect();
                    let v = serde_json::json!({ "files": files });
                    println!("{}", serde_json::to_string_pretty(&v)?);
                    return Ok(ExitCode::SUCCESS);
                }
                if installed.is_empty() {
                    println!("no adapters installed");
                    return Ok(ExitCode::SUCCESS);
                }
                let notice = git_notice(&root, &installed);
                if steps.is_empty() && notice.is_none() {
                    println!("adapters up to date");
                }
                for s in &steps {
                    println!("{} {}", s.action(), s.path());
                }
                if let Some(notice) = notice {
                    println!("{notice}");
                }
                return Ok(ExitCode::SUCCESS);
            }
            if installed.is_empty() {
                println!("no adapters installed");
                return Ok(ExitCode::SUCCESS);
            }
            let notice = git_notice(&root, &installed);
            let code = agents_cmd(&root, &installed, force, true, notice.is_none())?;
            if let Some(notice) = notice {
                println!("{notice}");
            }
            Ok(code)
        }
        Command::Doctor { root } => {
            let problems = sj_core::doctor::check(&root);
            if problems.is_empty() {
                println!("doctor: ok");
            } else {
                println!("doctor: {}", plural(problems.len(), "problem"));
            }
            for p in &problems {
                println!("{p}");
            }
            for (setup, suites) in &sj_core::doctor::setup_hints(&root) {
                println!(
                    "hint    dependencies are not installed: run {setup} ({})",
                    plural(*suites, "suite")
                );
            }
            let levels = sj_adapters::enforcement::levels(&root);
            for (agent, level) in &levels {
                println!("{agent}: {level}");
            }
            if !levels.is_empty() {
                println!("hint    remove an adapter with sj init --remove-agents <agent>");
            }
            let agent_hook = levels.iter().any(|&(a, l)| a != "git" && l == "hook");
            let git_hint = agent_hook
                && !levels.iter().any(|&(a, _)| a == "git")
                && sj_adapters::git::is_repo(&root);
            if git_hint {
                if let Some(notice) = sj_adapters::git::notice(&root) {
                    println!("hint    {notice}");
                } else {
                    println!(
                        "hint    back the agent hooks with a git pre-commit: sj init --agents git"
                    );
                }
            }
            let mut skills = Vec::new();
            if sj_adapters::global::has_skills(&root) {
                skills.push("project");
            }
            if sj_adapters::global::home().is_some_and(|h| sj_adapters::global::has_skills(&h)) {
                skills.push("global");
            }
            if !skills.is_empty() {
                println!("skills: {}", skills.join(", "));
            }
            Ok(if problems.is_empty() {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(1)
            })
        }
        Command::Adopt {
            root,
            dry_run,
            force,
        } => adopt_cmd(&root, dry_run, force),
        Command::Spec { command } => spec_cmd(command),
        Command::Ids {
            command: Some(IdsCommand::Prefixes { .. }),
            write: true,
            ..
        }
        | Command::Ids {
            command: Some(IdsCommand::Prefixes { .. }),
            json: true,
            ..
        } => {
            anyhow::bail!(
                "`sj ids --write` and `--json` do not apply to `prefixes`; \
                 use `sj ids prefixes --write`"
            )
        }
        Command::Ids {
            command: Some(IdsCommand::Prefixes { write }),
            root,
            spec_root,
            ..
        } => ids_prefixes_cmd(&root, spec_root, write),
        Command::Ids {
            command: Some(IdsCommand::Reserve { change, prefix, n }),
            root,
            spec_root,
            ..
        } => {
            let (_, spec_root) = config_and_spec_root(&root, spec_root)?;
            let runs =
                sj_core::ids::reserve::reserve(&root, &root.join(spec_root), &change, &prefix, n)?;
            for (from, to) in runs {
                println!("reserved {prefix}-{from:03}..{to:03} for {change}");
            }
            Ok(ExitCode::SUCCESS)
        }
        Command::Ids {
            command: Some(IdsCommand::Release { change }),
            root,
            ..
        } => {
            let n = sj_core::ids::reserve::release(&root, &change)?;
            println!("released {n} reserved IDs for {change}");
            Ok(ExitCode::SUCCESS)
        }
        Command::Ids {
            command: Some(IdsCommand::Rebase { base, dry_run }),
            root,
            spec_root,
            ..
        } => ids_rebase_cmd(&root, spec_root, &base, dry_run),
        Command::Ids {
            command: None,
            write,
            root,
            spec_root,
            json,
            targets,
        } => ids_cmd(write, &root, spec_root, json, &targets),
        Command::Import {
            command:
                ImportCommand::Speckit {
                    args,
                    specs,
                    history,
                    write,
                    force,
                    baseline,
                    files,
                    json,
                },
        } => import_speckit_cmd(
            &args,
            specs.as_deref(),
            history,
            write,
            force,
            baseline,
            files,
            json,
        ),
        Command::Migrate {
            from,
            specs,
            history,
            write,
            diff,
            undo,
            root,
        } => {
            // `--undo` takes no `--from`, so this refuses it too.
            if specs.is_some() && !from.iter().any(|f| f == "speckit") {
                anyhow::bail!("`--specs` needs `--from speckit`");
            }
            if history && !from.iter().any(|f| f == "speckit") {
                anyhow::bail!("`--history` needs `--from speckit`");
            }
            if undo {
                migrate_undo_cmd(&root)
            } else {
                let specs = specs.as_deref();
                let speckit = sj_core::migrate::SpecKit { specs, history };
                migrate_cmd(&root, &from, speckit, write, diff)
            }
        }
        Command::Status {
            change,
            args,
            json,
            worktrees,
            planned,
        } => {
            if worktrees {
                status_worktrees_cmd(&args, json, &planned)
            } else {
                status_cmd(change, &args, json)
            }
        }
        Command::View { args, json } => view_cmd(&args, json),
        Command::Task {
            command:
                TaskCommand::Done {
                    change,
                    tasks,
                    args,
                },
        } => task_done_cmd(&change, &tasks, &args),
        Command::Next {
            change,
            args,
            parallel,
            task,
            brief,
            since,
            base,
            json,
        } => match brief {
            Some(stage) => brief_cmd(change, &args, task, stage, since, base),
            None => next_cmd(change, &args, parallel, task, base, json),
        },
        Command::Verify {
            change,
            args,
            base,
            fresh,
            json,
        } => verify_cmd(change, &args, base, fresh, json),
        Command::Instructions {
            change,
            artifact,
            args,
            json,
        } => instructions_cmd(&change, artifact.as_deref(), &args, json),
        Command::Templates { args, json } => templates_cmd(&args, json),
        Command::Watch {
            change,
            args,
            interval,
            polls,
        } => watch_cmd(change, &args, interval, polls),
        Command::Ledger { id, root, json } => {
            sj_core::config::load(&root)?;
            ledger_cmd(id, root, json)
        }
        Command::Gain {
            root,
            json,
            since,
            reset,
        } => {
            sj_core::config::load(&root)?;
            if reset {
                let n = sj_core::gain::reset(&root)?;
                println!(
                    "removed {n} gain {}",
                    if n == 1 { "record" } else { "records" }
                );
                return Ok(ExitCode::SUCCESS);
            }
            gain_cmd(&root, json, since)
        }
        Command::Usage {
            change,
            branches,
            sessions,
            since,
            root,
            json,
        } => {
            sj_core::config::load(&root)?;
            let branches = if change.is_none() && branches.is_empty() && sessions.is_empty() {
                match usage::current_branch(&root) {
                    Ok(b) => vec![b],
                    Err(e) => {
                        eprintln!("error   {e:#}");
                        return Ok(ExitCode::from(1));
                    }
                }
            } else {
                branches
            };
            let sel = usage::Selection {
                branches,
                sessions,
                since,
            };
            usage_cmd(&root, change.as_deref(), sel, json)
        }
        Command::Audit {
            base,
            root,
            json,
            format,
            registry,
            annotations,
        } => {
            let report = sj_core::audit::run(&sj_core::audit::Options {
                root,
                base: base.clone(),
                registry,
            })?;
            if let Some(path) = &annotations {
                std::fs::write(path, sj_core::ci::audit_annotations(&report))?;
            }
            match format.unwrap_or(if json {
                GateFormat::Json
            } else {
                GateFormat::Text
            }) {
                GateFormat::Json => println!("{}", serde_json::to_string_pretty(&report)?),
                GateFormat::Markdown => {
                    print!("{}", sj_core::ci::render_audit_markdown(&report, &base))
                }
                GateFormat::Text => print!("{}", report.render()),
            }
            Ok(if report.pass {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(1)
            })
        }
        Command::Drift {
            base,
            root,
            spec_root,
            json,
        } => {
            let spec_root = spec_root_for(&root, spec_root)?;
            let report = sj_core::drift::run(&sj_core::drift::Options {
                root,
                spec_root,
                base,
            })?;
            if json {
                println!("{}", serde_json::to_string_pretty(&report)?);
            } else {
                print!("{}", report.render());
            }
            Ok(if report.pass {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(1)
            })
        }
        Command::Coverage {
            command: CoverageCommand::Map { root, spec_root },
        } => {
            let spec_root = spec_root_for(&root, spec_root)?;
            match sj_core::drift::build_map(&root, &spec_root)? {
                sj_core::drift::MapOutcome::UpToDate => println!("coverage map up to date"),
                sj_core::drift::MapOutcome::Built {
                    scenarios,
                    files,
                    shared_lines,
                } => {
                    println!(
                        "coverage map: {} over {} → {}",
                        plural(scenarios, "scenario"),
                        plural(files, "file"),
                        sj_core::drift::MAP_PATH
                    );
                    if shared_lines > 0 {
                        println!("{} dropped", plural(shared_lines, "shared line"));
                    }
                }
            }
            Ok(ExitCode::SUCCESS)
        }
        Command::Badge {
            root,
            spec_root,
            out,
        } => {
            let config = sj_core::config::load(&root)?;
            let spec_root = spec_root.unwrap_or_else(|| PathBuf::from(&config.spec_root));
            let spec_dir = root.join(&spec_root);
            let scenarios = sj_core::spec::load_scenarios(&spec_dir)?;
            let scan = sj_core::testscan::scan_project(&root, &config)?;
            let report = sj_core::trace::build_report(&scenarios, &scan.tests);
            let badge = sj_core::ci::badge(&spec_dir, &scenarios, &report);
            let out = out.unwrap_or_else(|| root.join(".specjutsu/badge.json"));
            if let Some(dir) = out.parent() {
                std::fs::create_dir_all(dir)?;
            }
            std::fs::write(&out, format!("{}\n", serde_json::to_string(&badge)?))?;
            println!("badge: {} → {}", badge.message, out.display());
            Ok(ExitCode::SUCCESS)
        }
        Command::Trace {
            root,
            spec_root,
            json,
            strict,
            write_baseline,
        } => {
            let config = sj_core::config::load(&root)?;
            let spec_root = spec_root.unwrap_or_else(|| PathBuf::from(&config.spec_root));
            let loaded = sj_core::spec::load_with_shared(&root, &root.join(&spec_root), &config)?;
            let scan = sj_core::testscan::scan_project(&root, &config)?;
            let mut report = sj_core::trace::build_report_knowing(
                &loaded.scenarios(),
                &loaded.unowned,
                &scan.tests,
            );
            report.warnings = scan
                .unsuited
                .iter()
                .map(|p| format!("no test suite: {p}"))
                .collect();
            if write_baseline {
                let baseline = sj_core::trace::Baseline::from_report(&report);
                let file = root.join(&spec_root).join(sj_core::trace::BASELINE_FILE);
                std::fs::write(&file, baseline.render())?;
                println!(
                    "baseline: {} {} → {}",
                    baseline.entries.len(),
                    if baseline.entries.len() == 1 {
                        "entry"
                    } else {
                        "entries"
                    },
                    file.display()
                );
                return Ok(ExitCode::SUCCESS);
            }
            let baseline_file = root.join(&spec_root).join(sj_core::trace::BASELINE_FILE);
            let baseline = if baseline_file.exists() {
                let text = std::fs::read_to_string(&baseline_file)
                    .with_context(|| baseline_file.display().to_string())?;
                Some(
                    sj_core::trace::Baseline::parse(&text)
                        .with_context(|| baseline_file.display().to_string())?,
                )
            } else {
                None
            };
            let known = Known::new(&report, baseline.as_ref());
            if json && baseline.is_some() {
                let view = KnownReport::new(&report, &known);
                println!("{}", serde_json::to_string_pretty(&view)?);
            } else if json {
                println!("{}", serde_json::to_string_pretty(&report)?);
            } else {
                print_compact(&report, &root, &known, baseline.is_some());
            }
            Ok(
                if strict && (known.fails_strict() || !report.not_property.is_empty()) {
                    ExitCode::from(1)
                } else {
                    ExitCode::SUCCESS
                },
            )
        }
    }
}

fn init_cmd(root: &Path, force: bool) -> Result<ExitCode> {
    use sj_core::config::{Config, FILE};

    let file = root.join(FILE);
    if file.exists() && !force {
        anyhow::bail!("{FILE} already exists; pass --force to replace it");
    }
    let config = Config::default_for(root);
    std::fs::write(&file, config.to_toml())?;
    sj_core::config::ignore_ledger(root)?;
    let spec_root = root.join(&config.spec_root);
    for dir in ["specs", "changes"] {
        std::fs::create_dir_all(spec_root.join(dir))?;
    }
    println!(
        "init: wrote {FILE} (spec root {}, mode {}, {})",
        config.spec_root,
        config.mode.as_str(),
        plural(config.packages.len(), "package")
    );
    Ok(ExitCode::SUCCESS)
}

/// Agent hooks never fail the tool call on an internal error: they warn and allow.
fn hook_cmd(agent: &str, event: &str, file: Option<PathBuf>, root: Option<PathBuf>) -> ExitCode {
    use sj_core::hook::{self, Decision};
    // Git runs the hook in the repository being committed; CLAUDE_PROJECT_DIR may name
    // another checkout, whose index git's environment doesn't point at.
    if agent == "git" && event == "pre-commit" {
        return git_pre_commit(&root.unwrap_or_else(|| PathBuf::from(".")), None);
    }
    if agent == "git" && event == "commit-msg" {
        return git_commit_msg(&root.unwrap_or_else(|| PathBuf::from(".")), file);
    }
    let root = root
        .or_else(|| std::env::var_os("CLAUDE_PROJECT_DIR").map(PathBuf::from))
        .unwrap_or_else(|| PathBuf::from("."));
    if agent == "check-edit" {
        return check_edit(&root, event);
    }
    if agent == "cursor" && event == "pre-edit" {
        return cursor_pre_edit(&root);
    }
    if agent == "codex" && event == "pre-edit" {
        return patch_pre_edit(
            &root,
            sj_adapters::codex::targets,
            sj_adapters::codex::deny,
            true,
            Some(hook::warn_output),
        );
    }
    if agent == "copilot" && event == "pre-edit" {
        return patch_pre_edit(
            &root,
            sj_adapters::copilot::targets,
            sj_adapters::copilot::deny,
            false,
            None,
        );
    }
    if agent == "windsurf" && event == "pre-edit" {
        return exit_code_pre_edit(&root, sj_adapters::windsurf::target);
    }
    if agent == "kiro" && event == "pre-edit" {
        return exit_code_pre_edit(&root, sj_adapters::kiro::target);
    }
    if agent == "antigravity" && event == "pre-edit" {
        return decision_pre_edit(&root, sj_adapters::antigravity::target);
    }
    if agent == "gemini" && event == "pre-edit" {
        return decision_pre_edit(&root, sj_adapters::gemini::target);
    }
    if agent != "claude" {
        eprintln!("specjutsu: hook error: unknown agent `{agent}`");
        return ExitCode::SUCCESS;
    }
    match event {
        "session-start" => match hook::session_start(&root) {
            Ok(text) => print!("{text}"),
            Err(e) => println!("specjutsu: {e:#}"),
        },
        "pre-edit" => {
            let mut payload = String::new();
            let decided = std::io::Read::read_to_string(&mut std::io::stdin(), &mut payload)
                .map_err(anyhow::Error::from)
                .and_then(|_| hook::pre_edit(&root, &payload));
            match decided {
                Ok(Decision::Allow) => {}
                Ok(Decision::Warn(reasons)) => {
                    println!("{}", hook::warn_output(&reasons));
                }
                Ok(Decision::Block(reasons)) => {
                    for r in reasons {
                        eprintln!("{r}");
                    }
                    return ExitCode::from(2);
                }
                Err(e) => eprintln!("specjutsu: hook error: {e:#}"),
            }
        }
        _ => eprintln!("specjutsu: hook error: unknown event `{event}`"),
    }
    ExitCode::SUCCESS
}

/// `sj hook cursor pre-edit`: always one JSON answer on stdout, since Cursor blocks on
/// anything else. Unreadable input and internal errors allow, with a warning on stderr.
fn cursor_pre_edit(root: &Path) -> ExitCode {
    use sj_adapters::cursor;
    use sj_core::hook::{self, Decision};
    let mut input = String::new();
    let decided = std::io::Read::read_to_string(&mut std::io::stdin(), &mut input)
        .map_err(anyhow::Error::from)
        .and_then(|_| cursor::target(&input))
        .and_then(|path| hook::decide(root, &path));
    match decided {
        Ok(Decision::Block(reasons)) => print!("{}", cursor::deny(&reasons)),
        Ok(Decision::Warn(reasons)) => {
            for r in reasons {
                eprintln!("specjutsu: {r}");
            }
            print!("{}", cursor::allow());
        }
        Ok(Decision::Allow) => print!("{}", cursor::allow()),
        Err(e) => {
            eprintln!("specjutsu: hook error: {e:#}");
            print!("{}", cursor::allow());
        }
    }
    ExitCode::SUCCESS
}

/// `sj hook antigravity|gemini pre-edit`: always one JSON decision on stdout, the edited path
/// read by `target`. Unreadable input and internal errors allow, with a warning on stderr.
fn decision_pre_edit(root: &Path, target: fn(&str) -> Result<String>) -> ExitCode {
    use sj_adapters::antigravity;
    use sj_core::hook::{self, Decision};
    let mut input = String::new();
    let decided = std::io::Read::read_to_string(&mut std::io::stdin(), &mut input)
        .map_err(anyhow::Error::from)
        .and_then(|_| target(&input))
        .and_then(|path| hook::decide(root, &path));
    match decided {
        Ok(Decision::Block(reasons)) => print!("{}", antigravity::deny(&reasons)),
        Ok(Decision::Warn(reasons)) => {
            for r in reasons {
                eprintln!("specjutsu: {r}");
            }
            print!("{}", antigravity::allow());
        }
        Ok(Decision::Allow) => print!("{}", antigravity::allow()),
        Err(e) => {
            eprintln!("specjutsu: hook error: {e:#}");
            print!("{}", antigravity::allow());
        }
    }
    ExitCode::SUCCESS
}

/// `sj hook codex|copilot pre-edit`: print `deny` when any file the call touches is
/// blocked; print nothing to allow. Each reason names its file when `name_files` is set or
/// the call touches several files. Always exits 0. Unreadable input and
/// internal errors allow, with a warning on stderr. With `warn_json` set, warnings from an
/// otherwise allowed call print as that JSON instead of on stderr.
fn patch_pre_edit(
    root: &Path,
    targets: fn(&str) -> Result<Vec<String>>,
    deny: fn(&[String]) -> String,
    name_files: bool,
    warn_json: Option<fn(&[String]) -> String>,
) -> ExitCode {
    use sj_core::hook::{self, Decision};
    let mut input = String::new();
    let paths = std::io::Read::read_to_string(&mut std::io::stdin(), &mut input)
        .map_err(anyhow::Error::from)
        .and_then(|_| targets(&input));
    let paths = match paths {
        Ok(p) => p,
        Err(e) => {
            eprintln!("specjutsu: hook error: {e:#}");
            return ExitCode::SUCCESS;
        }
    };
    let mut blocked = Vec::new();
    let mut warnings = Vec::new();
    for path in &paths {
        match hook::decide(root, path) {
            Ok(Decision::Allow) => {}
            Ok(Decision::Warn(reasons)) => {
                for r in reasons {
                    if warn_json.is_some() {
                        warnings.push(format!("{path}: {r}"));
                    } else {
                        eprintln!("specjutsu: {path}: {r}");
                    }
                }
            }
            Ok(Decision::Block(reasons)) => {
                if name_files || paths.len() > 1 {
                    blocked.extend(reasons.into_iter().map(|r| format!("{path}: {r}")));
                } else {
                    blocked.extend(reasons);
                }
            }
            Err(e) => eprintln!("specjutsu: hook error: {path}: {e:#}"),
        }
    }
    if !blocked.is_empty() {
        print!("{}", deny(&blocked));
    } else if let Some(render) = warn_json.filter(|_| !warnings.is_empty()) {
        println!("{}", render(&warnings));
    }
    ExitCode::SUCCESS
}

/// `sj hook windsurf|kiro pre-edit`: the path read by `target`, then the answer of
/// `sj hook check-edit`. Unreadable input allows, with a warning on stderr.
fn exit_code_pre_edit(root: &Path, target: fn(&str) -> Result<String>) -> ExitCode {
    let mut input = String::new();
    let path = std::io::Read::read_to_string(&mut std::io::stdin(), &mut input)
        .map_err(anyhow::Error::from)
        .and_then(|_| target(&input));
    match path {
        Ok(path) => check_edit(root, &path),
        Err(e) => {
            eprintln!("specjutsu: hook error: {e:#}");
            ExitCode::SUCCESS
        }
    }
}

/// `sj hook check-edit <path>`: exit 0 to allow, 2 to block, reasons on stderr. Like the
/// agent hooks, an internal error warns and allows.
fn check_edit(root: &Path, path: &str) -> ExitCode {
    use sj_core::hook::{self, Decision};
    match hook::decide(root, path) {
        Ok(Decision::Allow) => {}
        Ok(Decision::Warn(reasons)) => {
            for r in reasons {
                eprintln!("specjutsu: {r}");
            }
        }
        Ok(Decision::Block(reasons)) => {
            for r in reasons {
                eprintln!("{r}");
            }
            return ExitCode::from(2);
        }
        Err(e) => eprintln!("specjutsu: hook error: {e:#}"),
    }
    ExitCode::SUCCESS
}

/// The pre-edit decision for every staged path; exit 1 when any is blocked. Called by
/// `sj hook git pre-commit` with no `named`, judging the active task's scenarios, and by
/// `sj hook git commit-msg` with `named` the scenario IDs the commit subject's scope names,
/// when it names any, judged in their place. Like the agent hooks, an internal error warns
/// and allows.
fn git_pre_commit(root: &Path, named: Option<&[String]>) -> ExitCode {
    use sj_core::hook::{self, Decision};
    let (top, staged) = match staged_paths(root) {
        Ok(found) => found,
        Err(e) => {
            eprintln!("specjutsu: hook error: {e:#}");
            return ExitCode::SUCCESS;
        }
    };
    // Each project's mode, by its folder relative to `top`: `None` when its config is broken,
    // reported once.
    let mut modes: std::collections::BTreeMap<PathBuf, Option<sj_core::config::Mode>> =
        std::collections::BTreeMap::new();
    let mut branches = hook::Branches::default();
    let mut blocked = false;
    for path in staged {
        // The project whose `specjutsu.toml` is the path's nearest ancestor; none, not judged.
        let Some(dir) = Path::new(&path)
            .ancestors()
            .skip(1)
            .find(|d| top.join(d).join(sj_core::config::FILE).is_file())
        else {
            continue;
        };
        let project = top.join(dir);
        let mode = *modes.entry(dir.to_path_buf()).or_insert_with(|| {
            match sj_core::config::load(&project) {
                Ok(c) => Some(c.mode),
                Err(e) => {
                    eprintln!("specjutsu: hook error: {}: {e:#}", project.display());
                    None
                }
            }
        });
        let Some(mode) = mode else {
            continue;
        };
        // Only advisory mode prints warnings: guided and strict print just what they block.
        let advisory = mode == sj_core::config::Mode::Advisory;
        let rel = Path::new(&path)
            .strip_prefix(dir)
            .expect("dir is an ancestor of path");
        let rel = rel.to_string_lossy();
        let decided = match named {
            Some(ids) => hook::decide_named(&project, &rel, ids, &mut branches),
            None => hook::decide_untraced(&project, &rel, &mut branches),
        };
        let (reasons, block) = match decided {
            Ok(Decision::Allow) => continue,
            Ok(Decision::Warn(_)) if !advisory => continue,
            Ok(Decision::Warn(reasons)) => (reasons, false),
            Ok(Decision::Block(reasons)) => (reasons, true),
            Err(e) => {
                eprintln!("specjutsu: hook error: {path}: {e:#}");
                continue;
            }
        };
        blocked |= block;
        for r in reasons {
            eprintln!("specjutsu: {path}: {r}");
        }
    }
    if !blocked {
        return ExitCode::SUCCESS;
    }
    eprintln!("specjutsu: to commit anyway, git commit --no-verify");
    ExitCode::from(1)
}

/// `sj hook git commit-msg <file>`: [`git_pre_commit`], judging the scenarios the message
/// names when it names any. An unreadable message file warns and allows.
fn git_commit_msg(root: &Path, file: Option<PathBuf>) -> ExitCode {
    let Some(file) = file else {
        eprintln!("specjutsu: hook error: commit-msg needs the message file");
        return ExitCode::SUCCESS;
    };
    match std::fs::read(&file) {
        Ok(bytes) => {
            let ids = sj_core::hook::message_ids(&String::from_utf8_lossy(&bytes));
            git_pre_commit(root, ids.as_deref())
        }
        Err(e) => {
            eprintln!("specjutsu: hook error: {}: {e}", file.display());
            ExitCode::SUCCESS
        }
    }
}

/// The top level of the repository holding `root`, and its staged paths relative to it,
/// renames split into a deletion and an addition so the old path is judged too. No paths
/// while a merge, rebase, cherry-pick or revert is in progress.
fn staged_paths(root: &Path) -> Result<(PathBuf, Vec<String>)> {
    let git = |args: &[&str]| -> Result<String> {
        let out = std::process::Command::new("git")
            .current_dir(root)
            .args(args)
            .output()?;
        anyhow::ensure!(
            out.status.success(),
            "git {}: {}",
            args.join(" "),
            String::from_utf8_lossy(&out.stderr).trim()
        );
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    };
    let top = PathBuf::from(git(&["rev-parse", "--show-toplevel"])?.trim_end());
    // A merge, rebase, cherry-pick or revert is not judged. Its markers live in the
    // per-worktree git dir, which git reports relative to where it runs.
    let git_dir = root.join(git(&["rev-parse", "--git-dir"])?.trim_end());
    let replaying = [
        "MERGE_HEAD",
        "CHERRY_PICK_HEAD",
        "REVERT_HEAD",
        "rebase-merge",
        "rebase-apply",
    ]
    .iter()
    .any(|m| git_dir.join(m).exists());
    if replaying {
        return Ok((top, Vec::new()));
    }
    let names = git(&[
        "diff",
        "--cached",
        "--name-only",
        "--no-renames",
        "--diff-filter=ACMRTD",
        "-z",
    ])?;
    let staged = names
        .split('\0')
        .filter(|p| !p.is_empty())
        .map(str::to_string)
        .collect();
    Ok((top, staged))
}

/// The home folder for `--global`, or an error saying how to set it.
fn home_dir() -> Result<PathBuf> {
    sj_adapters::global::home()
        .ok_or_else(|| anyhow::anyhow!("--global needs HOME (or USERPROFILE) to be set"))
}

/// A path under the home folder as `--global` prints it.
fn home_path(p: &str) -> String {
    format!("~/{p}")
}

fn print_home_changes(changes: &[sj_adapters::claude::Change], none: &str) {
    use sj_adapters::claude::Change;
    if changes.is_empty() {
        println!("{none}");
    }
    for c in changes {
        let c = match c {
            Change::Created(p) => Change::Created(home_path(p)),
            Change::Updated(p) => Change::Updated(home_path(p)),
            Change::Removed(p) => Change::Removed(home_path(p)),
            Change::Kept(p) => Change::Kept(home_path(p)),
        };
        println!("{c}");
    }
}

/// `sj init --agents|--remove-agents <list> --global`: skills only, in the home folders.
fn global_init_cmd(
    root: &Path,
    agents: &[String],
    remove: &[String],
    force: bool,
) -> Result<ExitCode> {
    use sj_adapters::global;
    let home = home_dir()?;
    if !remove.is_empty() {
        sj_adapters::agents::check(remove)?;
        let (remove, _) = sj_adapters::agents::resolve(root, remove);
        print_home_changes(&global::remove(&home, &remove)?, "no skills to remove");
        return Ok(ExitCode::SUCCESS);
    }
    if agents.is_empty() {
        anyhow::bail!("--global needs --agents or --remove-agents");
    }
    sj_adapters::agents::check(agents)?;
    let (agents, _) = sj_adapters::agents::resolve(root, agents);
    let changes = sj_adapters::plan::apply(global::plan(&home, &agents, force)?)?;
    print_home_changes(&changes, "skills up to date");
    Ok(ExitCode::SUCCESS)
}

/// `sj update --global`: refresh the skill folders in the home folder that hold `sj-*`
/// skills. Like `sj update`, a kept hand-edited skill exits 1.
fn global_update_cmd(force: bool, dry_run: bool, json: bool) -> Result<ExitCode> {
    use sj_adapters::claude::Change;
    use sj_adapters::global;
    let home = home_dir()?;
    if !global::has_skills(&home) {
        println!("no global skills installed");
        return Ok(ExitCode::SUCCESS);
    }
    let steps = global::update_plan(&home, force)?;
    if dry_run {
        if json {
            let files: Vec<_> = steps
                .iter()
                .map(|s| serde_json::json!({"path": home_path(s.path()), "action": s.action()}))
                .collect();
            println!(
                "{}",
                serde_json::to_string_pretty(&serde_json::json!({ "files": files }))?
            );
        } else {
            if steps.is_empty() {
                println!("skills up to date");
            }
            for s in &steps {
                println!("{} {}", s.action(), home_path(s.path()));
            }
        }
        return Ok(ExitCode::SUCCESS);
    }
    let changes = sj_adapters::plan::apply(steps)?;
    print_home_changes(&changes, "skills up to date");
    let kept = changes.iter().any(|c| matches!(c, Change::Kept(_)));
    Ok(if kept {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    })
}

/// Why nothing is written for `git`, when it is among `agents` and something stops it.
fn git_notice(root: &Path, agents: &[String]) -> Option<String> {
    agents
        .iter()
        .any(|a| a == "git")
        .then(|| sj_adapters::git::notice(root))
        .flatten()
}

/// Install or refresh each named adapter and print what changed. `agents` is resolved:
/// no `auto`, and `agents-md` listed where it is implied. `up_to_date` is false when a
/// notice explains why nothing was written, so "adapters up to date" would contradict it.
fn agents_cmd(
    root: &Path,
    agents: &[String],
    force: bool,
    update: bool,
    up_to_date: bool,
) -> Result<ExitCode> {
    use sj_adapters::claude::Change;
    let changes = sj_adapters::plan::apply(sj_adapters::agents::plan(root, agents, force)?)?;
    if changes.is_empty() && up_to_date {
        println!("adapters up to date");
    }
    for c in &changes {
        println!("{c}");
    }
    let kept = changes.iter().any(|c| matches!(c, Change::Kept(_)));
    Ok(if kept && update {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    })
}

/// Remove each named adapter. The AGENTS.md block goes when `agents-md` is named, or when
/// an agent that reads it is removed and no Codex or Cursor hook is left that needs it.
fn remove_agents_cmd(root: &Path, agents: &[String]) -> Result<ExitCode> {
    use sj_adapters::{
        agents_md, antigravity, claude, codex, copilot, cursor, gemini, git, kiro, windsurf,
    };
    sj_adapters::agents::check(agents)?;
    let agents: Vec<String> = if agents.iter().any(|a| a == "auto") {
        sj_adapters::agents::installed(root)
    } else {
        agents.to_vec()
    };
    let mut changes = Vec::new();
    for a in &agents {
        match a.as_str() {
            "claude" => changes.extend(claude::remove(root)?),
            "codex" => changes.extend(codex::remove(root)?),
            "cursor" => changes.extend(cursor::remove(root)?),
            "copilot" => changes.extend(copilot::remove(root)?),
            "gemini" => changes.extend(gemini::remove(root)?),
            "windsurf" => changes.extend(windsurf::remove(root)?),
            "kiro" => changes.extend(kiro::remove(root)?),
            "antigravity" => changes.extend(antigravity::remove(root)?),
            "git" => changes.extend(git::remove(root)?),
            _ => {}
        }
    }
    let readers = agents.iter().any(|a| {
        matches!(
            a.as_str(),
            "codex"
                | "cursor"
                | "cline"
                | "copilot"
                | "gemini"
                | "windsurf"
                | "kiro"
                | "antigravity"
        )
    });
    let still_needed = codex::is_installed(root)
        || cursor::is_installed(root)
        || copilot::is_installed(root)
        || gemini::is_installed(root)
        || windsurf::is_installed(root)
        || kiro::is_installed(root)
        || antigravity::is_installed(root);
    if agents.iter().any(|a| a == "agents-md") || (readers && !still_needed) {
        changes.extend(agents_md::remove(root)?);
    }
    let skill_readers =
        codex::is_installed(root) || gemini::is_installed(root) || antigravity::is_installed(root);
    if !skill_readers && sj_adapters::shared_skills::is_installed(root) {
        changes.extend(sj_adapters::shared_skills::remove(root)?);
    }
    if changes.is_empty() {
        println!("no adapter files to remove");
    }
    for c in &changes {
        println!("{c}");
    }
    Ok(ExitCode::SUCCESS)
}

fn adopt_cmd(root: &Path, dry_run: bool, force: bool) -> Result<ExitCode> {
    use sj_core::config::FILE;

    let file = root.join(FILE);
    if !dry_run && file.exists() && !force {
        anyhow::bail!("{FILE} already exists; pass --force to replace it, or --dry-run to compare");
    }
    let detected = sj_core::adopt::detect(root)?;
    let config = &detected.config;
    if dry_run {
        print!("{}", config.to_toml());
    } else {
        std::fs::write(&file, config.to_toml())?;
        sj_core::config::ignore_ledger(root)?;
        let spec_root = root.join(&config.spec_root);
        for dir in ["specs", "changes"] {
            std::fs::create_dir_all(spec_root.join(dir))?;
        }
        println!(
            "adopt: wrote {FILE} (spec root {}, {})",
            config.spec_root,
            plural(config.packages.len(), "package")
        );
        for p in &config.packages {
            let runners: Vec<_> = p.suites.iter().map(|s| s.runner.as_str()).collect();
            let runners = if runners.is_empty() {
                "-".to_string()
            } else {
                runners.join(", ")
            };
            println!("package {}  {runners}", p.path);
        }
    }
    print_notes(&detected.notes);
    Ok(ExitCode::SUCCESS)
}

/// Adopt's notes, on stderr.
fn print_notes(notes: &[String]) {
    for n in notes {
        eprintln!("note    {n}");
    }
}

/// Load the project file (failing on a bad one) and pick the spec root: the flag, then the file.
fn spec_root_for(root: &Path, flag: Option<PathBuf>) -> Result<PathBuf> {
    Ok(config_and_spec_root(root, flag)?.1)
}

/// The project file, loaded as [`spec_root_for`] loads it, and the spec root it picks.
fn config_and_spec_root(
    root: &Path,
    flag: Option<PathBuf>,
) -> Result<(sj_core::config::Config, PathBuf)> {
    let config = sj_core::config::load(root)?;
    let spec_root = flag.unwrap_or_else(|| PathBuf::from(&config.spec_root));
    Ok((config, spec_root))
}

fn test_cmd(
    scope: sj_core::run::Scope,
    root: PathBuf,
    spec_root: PathBuf,
    config: &sj_core::config::Config,
    json: bool,
    no_ledger: bool,
    verbose: bool,
) -> Result<ExitCode> {
    use sj_core::ledger::{self, Recorded};
    use sj_core::run::{run_tests_limited, Scope};
    use std::fmt::Write as _;

    let limit = if verbose {
        usize::MAX
    } else {
        sj_core::run::EXCERPT_LINES
    };
    // The tree is hashed when the run starts, so a file edited during it isn't recorded as
    // passing. `None`: not in a git repository.
    let git = sj_core::git::Git::new(&root);
    let started = (!no_ledger && git.is_repo()).then(|| git.worktree_tree_hash());
    let run = run_tests_limited(&root, &spec_root, &scope, limit)?;
    // The ledger's answer settles "in a git repository" for the gain record too.
    let record_gain = !no_ledger
        && match started.map_or(Ok(Recorded::NotGit), |tree| {
            tree.and_then(|tree| ledger::record_with_tree(&root, &run, &tree))
        }) {
            Ok(Recorded::Records(_)) => true,
            Ok(Recorded::NotGit) => {
                eprintln!("warn    not a git repository; run not recorded");
                false
            }
            Err(e) => {
                eprintln!("warn    run not recorded: {e:#}");
                true
            }
        };
    // Built in full first so the bytes printed can be counted for the gain record.
    let mut out = String::new();
    if json {
        let mut doc = serde_json::to_value(&run)?;
        if let Scope::Affected(a) = &scope {
            doc["affected"] = serde_json::json!(a.names());
        }
        writeln!(out, "{}", serde_json::to_string_pretty(&doc)?)?;
    } else if run.build_failed {
        if run.suites.len() > 1 {
            let names: Vec<&str> = run.suites.iter().map(|s| s.name.as_str()).collect();
            writeln!(out, "test: fail — build failed ({})", names.join(", "))?;
        } else {
            writeln!(out, "test: fail — build failed")?;
        }
        for l in &run.build_errors {
            writeln!(out, "        {l}")?;
        }
    } else {
        let mut counts = Vec::new();
        if run.failed > 0 {
            counts.push(format!("{} failed", run.failed));
        }
        counts.push(format!("{} passed", run.passed));
        if run.ignored > 0 {
            counts.push(format!("{} ignored", run.ignored));
        }
        let verdict = if run.pass { "pass" } else { "fail" };
        let failed: Vec<&str> = run
            .suites
            .iter()
            .filter(|s| !s.pass)
            .map(|s| s.name.as_str())
            .collect();
        let mut suffix = String::new();
        if run.cases > run.passed + run.failed + run.ignored {
            suffix.push_str(&format!(
                " ({} runner cases: each .each/parametrize test counts once)",
                run.cases
            ));
        }
        if run.suites.len() > 1 && !failed.is_empty() {
            suffix.push_str(&format!(" (failed: {})", failed.join(", ")));
        }
        writeln!(out, "test: {verdict} — {}{suffix}", counts.join(", "))?;
        let mut slow: Vec<(&sj_core::run::TestCase, u64)> = run
            .tests
            .iter()
            .filter_map(|t| t.ms.filter(|&ms| config.is_slow(ms)).map(|ms| (t, ms)))
            .collect();
        slow.sort_by_key(|a| std::cmp::Reverse(a.1));
        for (t, ms) in slow {
            let secs = sj_core::run::format_secs(ms);
            if t.ids.is_empty() {
                writeln!(out, "slow    {} {secs}s", t.path)?;
            } else {
                writeln!(out, "slow    {} ({}) {secs}s", t.path, t.ids.join(", "))?;
            }
        }
        for t in run
            .tests
            .iter()
            .filter(|t| t.result == sj_core::run::Outcome::Failed)
        {
            if t.ids.is_empty() {
                writeln!(out, "fail    {}", t.path)?;
            } else {
                writeln!(out, "fail    {}  {}", t.path, t.ids.join(", "))?;
            }
            if let Some(ex) = &t.excerpt {
                for l in &ex.lines {
                    writeln!(out, "        {l}")?;
                }
                if ex.omitted > 0 {
                    writeln!(out, "        … {} more", plural(ex.omitted, "line"))?;
                }
            }
        }
        for t in &run.lost {
            writeln!(
                out,
                "lost    {} ({}): no result, a test binary stopped early",
                t.name,
                t.ids.join(", ")
            )?;
        }
        for s in run.suites.iter().filter(|s| !s.build_errors.is_empty()) {
            writeln!(out, "build failed ({})", s.name)?;
            for l in &s.build_errors {
                writeln!(out, "        {l}")?;
            }
        }
        if let Scope::Scenario(id) = &scope {
            for name in &run.not_run {
                writeln!(out, "no test of {id} ran in {name}")?;
            }
        }
    }
    print_and_record_gain(&root, record_gain, "test", &out, run.raw_bytes);
    Ok(if run.pass {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    })
}

/// Print `out` to stdout as is, then, if `record`, record its length against `raw` in the gain
/// records (`sj_core::gain::enabled` decides `record` for commands without a ledger). A record
/// that can't be written warns on stderr and the command carries on.
fn print_and_record_gain(root: &Path, record: bool, command: &str, out: &str, raw: u64) {
    use std::io::Write as _;
    print!("{out}");
    let _ = std::io::stdout().flush();
    if !record {
        return;
    }
    let r = sj_core::gain::Record::now(command, out.len() as u64, raw);
    if let Err(e) = sj_core::gain::append(root, &r) {
        eprintln!("warn    gain not recorded: {e:#}");
    }
}

fn ledger_cmd(id: Option<String>, root: PathBuf, json: bool) -> Result<ExitCode> {
    let loaded = sj_core::ledger::load(&root)?;
    if loaded.skipped > 0 {
        eprintln!(
            "warn    skipped {} unreadable ledger {}",
            loaded.skipped,
            if loaded.skipped == 1 { "line" } else { "lines" }
        );
    }
    let mut report = sj_core::ledger::report(&loaded.records);
    if let Some(id) = &id {
        report.retain(|s| &s.id == id);
    }
    if json {
        let v = serde_json::json!({ "scenarios": report, "skipped": loaded.skipped });
        println!("{}", serde_json::to_string_pretty(&v)?);
    } else if let (Some(id), true) = (&id, report.is_empty()) {
        println!("ledger: no records for {id}");
    } else {
        let proven = report.iter().filter(|s| s.proven).count();
        println!(
            "ledger: {}, {proven} proven red-before-green",
            plural(report.len(), "scenario")
        );
        for s in &report {
            let tag = if s.proven { "proven" } else { "open" };
            let cx = s
                .counterexample
                .as_ref()
                .map(|c| format!(" (counterexample: {c})"))
                .unwrap_or_default();
            println!("{tag:<8}{}  latest {}{cx}", s.id, s.latest.as_str());
        }
    }
    Ok(ExitCode::SUCCESS)
}

fn parse_rfc3339(s: &str) -> Result<chrono::DateTime<chrono::FixedOffset>, String> {
    chrono::DateTime::parse_from_rfc3339(s)
        .map_err(|e| format!("not an RFC 3339 time, e.g. 2026-11-22T11:00:00Z ({e})"))
}

fn gain_cmd(
    root: &Path,
    json: bool,
    since: Option<chrono::DateTime<chrono::FixedOffset>>,
) -> Result<ExitCode> {
    let mut loaded = sj_core::gain::load(root)?;
    if let Some(t) = since {
        loaded = sj_core::gain::since(loaded, t);
    }
    if loaded.skipped > 0 {
        eprintln!(
            "warn    skipped {} unreadable gain {}",
            loaded.skipped,
            if loaded.skipped == 1 {
                "record"
            } else {
                "records"
            }
        );
    }
    let summary = sj_core::gain::summarize(&loaded.records);
    if json {
        let totals = |t: &sj_core::gain::Totals| {
            serde_json::json!({
                "runs": t.runs,
                "printed": t.printed,
                "raw": t.raw,
                "saved_pct": t.saved_percent(),
            })
        };
        let commands: Vec<serde_json::Value> = summary
            .commands
            .iter()
            .map(|(c, t)| {
                let mut v = totals(t);
                v["command"] = c.as_str().into();
                v
            })
            .collect();
        let mut total = totals(&summary.total);
        total["tokens_saved"] = summary.total.tokens_saved().into();
        let report = serde_json::json!({
            "commands": commands,
            "total": total,
            "skipped": loaded.skipped,
        });
        println!("{}", serde_json::to_string_pretty(&report)?);
        return Ok(ExitCode::SUCCESS);
    }
    if loaded.records.is_empty() {
        println!("no gain records yet");
        return Ok(ExitCode::SUCCESS);
    }
    let rows: Vec<(&str, &sj_core::gain::Totals)> = summary
        .commands
        .iter()
        .map(|(c, t)| (c.as_str(), t))
        .chain([("total", &summary.total)])
        .collect();
    let width = |f: fn(&sj_core::gain::Totals) -> String| {
        rows.iter().map(|(_, t)| f(t).len()).max().unwrap_or(0)
    };
    let name_w = rows.iter().map(|(c, _)| c.len()).max().unwrap_or(0);
    let runs_w = width(|t| t.runs.to_string());
    let printed_w = width(|t| t.printed.to_string());
    let raw_w = width(|t| t.raw.to_string());
    let pct_w = width(|t| format!("{}%", t.saved_percent()));
    for (i, (name, t)) in rows.iter().enumerate() {
        let mut line = format!(
            "{name:<name_w$}  {:>runs_w$}  {:>printed_w$}  {:>raw_w$}  {:>pct_w$}",
            t.runs,
            t.printed,
            t.raw,
            format!("{}%", t.saved_percent()),
        );
        if i == rows.len() - 1 {
            line.push_str(&format!("  ~{} tokens saved", t.tokens_saved()));
        }
        println!("{line}");
    }
    Ok(ExitCode::SUCCESS)
}

fn usage_cmd(
    root: &Path,
    change: Option<&str>,
    mut sel: usage::Selection,
    json: bool,
) -> Result<ExitCode> {
    use usage::Source;
    let source = usage::claude::ClaudeCode::from_env().ok_or_else(|| {
        anyhow::anyhow!("no Claude Code folder: set CLAUDE_CONFIG_DIR or HOME (or USERPROFILE)")
    })?;
    let loaded = source.load(root)?;
    if loaded.skipped > 0 {
        eprintln!(
            "warn    skipped {} unreadable transcript {}",
            loaded.skipped,
            if loaded.skipped == 1 { "line" } else { "lines" }
        );
    }
    let unknown: std::collections::BTreeSet<&String> = sel
        .sessions
        .iter()
        .filter(|s| !loaded.sessions.contains(*s))
        .collect();
    if !unknown.is_empty() {
        for id in unknown {
            eprintln!(
                "error   no Claude Code session {id} in this repository's transcripts; check --session"
            );
        }
        return Ok(ExitCode::from(1));
    }
    if let Some(change) = change {
        let found = usage::change_branches(&loaded, root, change);
        if found.is_empty() && sel.branches.is_empty() && sel.sessions.is_empty() {
            eprintln!("error   no Claude Code session ran sj for change {change}; pass --branch");
            return Ok(ExitCode::from(1));
        }
        sel.branches.extend(found);
    }
    sel.branches.sort();
    sel.branches.dedup();
    let sel = &sel;
    let calls = usage::select(loaded.calls, sel);
    let total = usage::total(&calls);
    let tables = [
        ("stage", usage::by_stage(&calls)),
        ("model", usage::by_model(&calls)),
        ("task", usage::by_task(&calls)),
    ];
    if json {
        let totals = |t: &usage::Totals| {
            serde_json::json!({
                "calls": t.calls,
                "input": t.tokens.input,
                "output": t.tokens.output,
                "cache_write": t.tokens.cache_write,
                "cache_read": t.tokens.cache_read,
                "total": t.tokens.total(),
            })
        };
        let sessions: std::collections::BTreeSet<&str> =
            calls.iter().map(|c| c.session.as_str()).collect();
        let mut report = serde_json::json!({
            "v": 1,
            "change": change,
            "branches": sel.branches,
            "sessions": sessions,
            "since": sel.since.map(|t| t.to_rfc3339_opts(chrono::SecondsFormat::AutoSi, true)),
            "total": totals(&total),
        });
        for (first, rows) in &tables {
            let entries: Vec<serde_json::Value> = rows
                .iter()
                .map(|(n, t)| {
                    let mut v = totals(t);
                    v[*first] = n.as_str().into();
                    v
                })
                .collect();
            report[format!("{first}s")] = entries.into();
        }
        report["skipped"] = loaded.skipped.into();
        println!("{}", serde_json::to_string_pretty(&report)?);
        return Ok(ExitCode::SUCCESS);
    }
    if calls.is_empty() {
        println!("no usage recorded for the selected work");
        return Ok(ExitCode::SUCCESS);
    }
    let mut header = vec!["usage".to_string()];
    if !sel.branches.is_empty() {
        header.push(format!("branches {}", sel.branches.join(", ")));
    }
    if !sel.sessions.is_empty() {
        header.push(format!("sessions {}", sel.sessions.join(", ")));
    }
    if let Some(t) = sel.since {
        header.push(format!(
            "since {}",
            t.to_rfc3339_opts(chrono::SecondsFormat::AutoSi, true)
        ));
    }
    println!("{}", header.join("  "));
    for (first, rows) in tables {
        println!();
        print_usage_table(first, &rows, &total);
    }
    Ok(ExitCode::SUCCESS)
}

/// One usage table: a header whose first column is `first`, a row per group, then `total`.
fn print_usage_table(first: &str, rows: &[(String, usage::Totals)], total: &usage::Totals) {
    let cells = |name: &str, t: &usage::Totals| -> [String; 7] {
        [
            name.to_string(),
            t.calls.to_string(),
            t.tokens.input.to_string(),
            t.tokens.output.to_string(),
            t.tokens.cache_write.to_string(),
            t.tokens.cache_read.to_string(),
            t.tokens.total().to_string(),
        ]
    };
    let header = [
        first,
        "calls",
        "input",
        "output",
        "cache-write",
        "cache-read",
        "total",
    ]
    .map(String::from);
    let table: Vec<[String; 7]> = std::iter::once(header)
        .chain(rows.iter().map(|(n, t)| cells(n, t)))
        .chain([cells("total", total)])
        .collect();
    let widths: Vec<usize> = (0..7)
        .map(|i| table.iter().map(|r| r[i].len()).max().unwrap_or(0))
        .collect();
    for r in &table {
        let mut line = format!("{:<w$}", r[0], w = widths[0]);
        for i in 1..7 {
            line.push_str(&format!("  {:>w$}", r[i], w = widths[i]));
        }
        println!("{line}");
    }
}

fn spec_paths(args: &SpecArgs) -> Result<(PathBuf, PathBuf)> {
    let spec_root = spec_root_for(&args.root, args.spec_root.clone())?;
    Ok((args.root.clone(), args.root.join(spec_root)))
}

fn location(p: &sj_core::authoring::validate::Problem, root: &Path) -> String {
    if p.line == 0 {
        format!("{} ({})", p.message, rel(&p.file, root))
    } else {
        format!("{} ({}:{})", p.message, rel(&p.file, root), p.line)
    }
}

fn spec_cmd(command: SpecCommand) -> Result<ExitCode> {
    use sj_core::authoring::{self, archive, check, validate};
    match command {
        SpecCommand::New {
            change,
            bug,
            small,
            capability,
            args,
        } => {
            let (config, spec_root) = config_and_spec_root(&args.root, args.spec_root.clone())?;
            let (root, spec_root) = (args.root.clone(), args.root.join(spec_root));
            authoring::check_new_change(&spec_root, &change)?;
            if let Some(at) = sj_core::ids::change_open_in_other_worktree(&root, &change)? {
                eprintln!("error   change {change} is already open in {at}");
                return Ok(ExitCode::from(1));
            }
            // Check each new capability's prefix before creating anything (SPEC-100..102).
            let prefixes = if capability.is_empty() {
                Default::default()
            } else {
                sj_core::ids::effective_prefixes(&spec_root, &config.id_prefixes)?
            };
            let mut new_prefixes: Vec<String> = Vec::new();
            for cap in &capability {
                sj_core::ids::check_prefix_free(&spec_root, &prefixes, cap)?;
                let prefix = sj_core::ids::prefix_for(&prefixes, cap);
                if prefix.is_empty() {
                    anyhow::bail!(
                        "capability `{cap}` has no letters to make a prefix; \
                         map it in [ids.prefixes] in specjutsu.toml"
                    );
                }
                if !new_prefixes.contains(&prefix) {
                    new_prefixes.push(prefix);
                }
            }
            let dir = authoring::new_change(&spec_root, &change, bug, small)?;
            println!("created {}", rel(&dir, &root));
            let next = sj_core::ids::next_ids_for(&root, &spec_root, &change)?;
            for (id, reserved) in &next {
                if *reserved {
                    println!("next {id} (reserved)");
                } else {
                    println!("next {id}");
                }
            }
            new_prefixes.retain(|prefix| {
                !next
                    .iter()
                    .any(|(id, _)| id.rsplit_once('-').is_some_and(|(p, _)| p == prefix))
            });
            if !new_prefixes.is_empty() {
                // A task line may already name a new prefix (IDS-074).
                let highest = sj_core::ids::highest_numbers_across_worktrees(&root, &spec_root)?;
                for prefix in new_prefixes {
                    let n = highest.get(&prefix).map_or(1, |n| n + 1);
                    println!("next {prefix}-{n:03}");
                }
            }
            Ok(ExitCode::SUCCESS)
        }
        SpecCommand::List { args, json } => {
            let (_, spec_root) = spec_paths(&args)?;
            let rows = authoring::list(&spec_root)?;
            if json {
                println!("{}", serde_json::to_string_pretty(&rows)?);
            } else if rows.is_empty() {
                println!("no open changes");
            } else {
                let width = rows.iter().map(|r| r.name.len()).max().unwrap_or(0);
                for r in &rows {
                    println!(
                        "{:<width$}  {}/{} tasks  {}",
                        r.name,
                        r.tasks_done,
                        r.tasks_total,
                        plural(r.scenarios, "scenario")
                    );
                }
            }
            Ok(ExitCode::SUCCESS)
        }
        SpecCommand::Validate {
            change,
            args,
            strict,
            json,
        } => {
            let (root, spec_root) = spec_paths(&args)?;
            let r = validate::validate(&spec_root, change.as_deref())?;
            if json {
                println!("{}", serde_json::to_string_pretty(&r)?);
            } else {
                if r.errors.is_empty() && r.warnings.is_empty() {
                    println!("validate: ok");
                } else {
                    println!(
                        "validate: {}, {}",
                        plural(r.errors.len(), "error"),
                        plural(r.warnings.len(), "warning")
                    );
                }
                for p in &r.errors {
                    println!("fail    {}", location(p, &root));
                }
                for p in &r.warnings {
                    println!("warn    {}", location(p, &root));
                }
            }
            let failed = !r.errors.is_empty() || (strict && !r.warnings.is_empty());
            Ok(if failed {
                ExitCode::from(1)
            } else {
                ExitCode::SUCCESS
            })
        }
        SpecCommand::Check { change, args, json } => {
            let (root, spec_root) = spec_paths(&args)?;
            let config = sj_core::config::load(&root)?;
            let shared = sj_core::spec::load_shared(&root, &config)?.shared_ids();
            let r = check::check_knowing(&spec_root, &change, &shared)?;
            if json {
                println!("{}", serde_json::to_string_pretty(&r)?);
            } else {
                if r.is_clean() {
                    println!("check: ok");
                } else {
                    println!("check: {}", plural(r.problems(), "problem"));
                }
                for id in &r.uncovered {
                    println!("uncovered {id}");
                }
                for u in &r.unknown {
                    println!(
                        "unknown {} ({}:{})",
                        u.id,
                        rel(&u.file, Path::new("")),
                        u.line
                    );
                }
                for c in &r.clarify {
                    println!(
                        "clarify {} ({}:{})",
                        c.question,
                        rel(&c.file, Path::new("")),
                        c.line
                    );
                }
                for e in &r.errors {
                    println!("fail    {e}");
                }
                for w in &r.warnings {
                    if w.starts_with("overlap: ") {
                        println!("{w}");
                    } else {
                        println!("warn    {w}");
                    }
                }
            }
            Ok(if r.is_clean() {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(1)
            })
        }
        SpecCommand::Approve { change, args } => {
            let (_, spec_root) = spec_paths(&args)?;
            let c = match authoring::find_change(&spec_root, &change) {
                Ok(c) => {
                    // Open questions and validate errors are checked for open changes only:
                    // an archived change was checked when it was archived (SPEC-117).
                    if let Some(why) = authoring::approval::refusal(&spec_root, &c)? {
                        println!("cannot approve {change}: {why}");
                        return Ok(ExitCode::from(1));
                    }
                    c
                }
                Err(_) => match authoring::find_archived_change(&spec_root, &change)? {
                    Some(c) => c,
                    None => {
                        println!(
                            "cannot approve {change}: no open change {change} \
                             (sj spec list shows open changes)"
                        );
                        return Ok(ExitCode::from(1));
                    }
                },
            };
            let a = authoring::approval::approve(&c, authoring::approval::today())?;
            for line in &a.differences {
                println!("{line}");
            }
            println!(
                "approved {change}: {}",
                plural(a.approval.scenarios.len(), "scenario")
            );
            Ok(ExitCode::SUCCESS)
        }
        SpecCommand::Show { item, args, json } => show_cmd(&item, &args, json),
        SpecCommand::Infer {
            paths,
            capability,
            write,
            change,
            args,
        } => {
            let (root, spec_root) = spec_paths(&args)?;
            let config = sj_core::config::load(&root)?;
            let run = authoring::infer::dry_run(
                &root,
                &config,
                &spec_root,
                &paths,
                capability.as_deref(),
            )?;
            let (created, drafts) = if write {
                let change = change.unwrap_or_else(|| format!("infer-{}", run.capability));
                let (dir, drafts) = authoring::infer::write(&root, &spec_root, &change, &run)?;
                (Some(dir), drafts)
            } else {
                (None, run.drafts.clone())
            };
            for d in &drafts {
                println!(
                    "{} [keep] {}  ({}:{})",
                    d.id,
                    d.heading,
                    rel(&d.file, Path::new("")),
                    d.line
                );
            }
            let left: Vec<String> = [(run.linked, "linked"), (run.skipped, "skipped")]
                .into_iter()
                .filter(|(n, _)| *n > 0)
                .map(|(n, what)| format!("{n} {what}"))
                .collect();
            let mut count = format!("{} drafted", plural(run.drafts.len(), "test"));
            if !left.is_empty() {
                count.push_str(&format!(", {} left out", left.join(" and ")));
            }
            println!("{count}");
            if let Some(dir) = created {
                println!("created {}", rel(&dir, &root));
            }
            Ok(ExitCode::SUCCESS)
        }
        SpecCommand::Archive {
            changes,
            all_done,
            args,
            force,
        } => {
            let (root, spec_root) = spec_paths(&args)?;
            let opts = archive::Options {
                force,
                date: chrono::Local::now().format("%Y-%m-%d").to_string(),
            };
            let changes = if all_done {
                archive::finished(&spec_root)?
            } else {
                changes
            };
            if changes.is_empty() {
                println!("nothing to archive");
                return Ok(ExitCode::SUCCESS);
            }
            let names: Vec<&str> = changes.iter().map(String::as_str).collect();
            match archive::plan(&spec_root, &names, &opts)? {
                archive::Planned::Refused(reasons) => {
                    println!("archive: refused");
                    for p in &reasons {
                        println!("fail    {}", location(p, &root));
                    }
                    Ok(ExitCode::from(1))
                }
                archive::Planned::Ready(plan) => {
                    for a in archive::apply(plan)? {
                        print_archived(&a, &root);
                        if let Err(e) = sj_core::ids::reserve::release_archived(&root, &a.change) {
                            eprintln!(
                                "warn    could not release reserved IDs for {}: {e:#}; run sj ids release {}",
                                a.change, a.change
                            );
                        }
                    }
                    Ok(ExitCode::SUCCESS)
                }
            }
        }
    }
}

/// The lines for one archived change: each spec it wrote, then where it moved.
fn print_archived(a: &sj_core::authoring::archive::Archived, root: &Path) {
    for s in &a.specs {
        let file = rel(&s.file, root);
        if s.created {
            println!("created {file} (+{})", s.added);
        } else {
            println!(
                "updated {file} (+{} ~{} -{} →{})",
                s.added, s.modified, s.removed, s.renamed
            );
        }
    }
    println!("archived {} → {}", a.change, rel(&a.dest, root));
}

#[allow(clippy::too_many_arguments)] // one per flag
fn import_speckit_cmd(
    args: &SpecArgs,
    specs: Option<&Path>,
    history: bool,
    write: bool,
    force: bool,
    baseline: bool,
    files: bool,
    json: bool,
) -> Result<ExitCode> {
    use sj_core::import::baseline as debt;
    use sj_core::import::speckit::{self, Content};
    let config = sj_core::config::load(&args.root)?;
    let (root, spec_root) = spec_paths(args)?;
    let today = chrono::Local::now().format("%Y-%m-%d").to_string();
    let prefixes = &config.id_prefixes;
    let specs = match specs {
        Some(dir) => speckit::specs_folder(&root, dir)?,
        None => root.join("specs"),
    };
    let plan = speckit::plan_from(&root, &specs, &spec_root, prefixes, &today, history, !force)?;
    let before = baseline
        .then(|| debt::before(&root, &spec_root, &config, &plan))
        .transpose()?;
    if write {
        speckit::write(&plan, force)?;
    }
    let counts = before
        .map(|b| debt::add(&root, &spec_root, &config, &plan, b))
        .transpose()?;
    if json {
        let mut v = serde_json::json!({
            "features": plan.features,
            "principles": plan.principles,
            "written": write,
        });
        if let Some(counts) = counts {
            v["baseline"] = serde_json::json!(counts);
        }
        println!("{}", serde_json::to_string_pretty(&v)?);
        return Ok(ExitCode::SUCCESS);
    }
    let n = plural(plan.features.len(), "feature");
    if write {
        println!("import: wrote {n}");
    } else {
        println!("import: {n} (dry run; --write converts them)");
    }
    for f in &plan.features {
        println!(
            "{}  {}  {}, {}, {}",
            f.name,
            if f.finished { "finished" } else { "open" },
            plural(f.requirements, "requirement"),
            plural(f.scenarios, "scenario"),
            plural(f.gaps.len(), "gap")
        );
        for o in f.outputs.iter().filter(|_| files) {
            match &o.content {
                Content::Copy(src) => {
                    println!("  {} → {}", rel(src, &root), rel(&o.path, &root))
                }
                Content::Text(_) => println!("  → {}", rel(&o.path, &root)),
            }
        }
        for g in &f.gaps {
            println!("gap {g} (no scenario)");
        }
    }
    for s in &plan.skipped {
        let changed = if s.changed {
            "; its spec.md changed since"
        } else {
            ""
        };
        println!("skipped {} (already imported{changed})", s.name);
    }
    if let Some(p) = &plan.principles {
        if let Content::Copy(src) = &p.content {
            println!("principles {} → {}", rel(src, &root), rel(&p.path, &root));
        }
    }
    match counts {
        Some(c) if c.added > 0 => {
            let file = spec_root.join(sj_core::trace::BASELINE_FILE);
            println!(
                "baseline: {} {} added, {} in total → {}",
                c.added,
                if c.added == 1 { "entry" } else { "entries" },
                c.entries,
                rel(&file, &root)
            );
            println!("commit with the trailer: Specjutsu-Exempt: config — adopt trace baseline");
        }
        Some(_) => println!("baseline: nothing to add"),
        None => {}
    }
    print_import_summary(&plan, &root);
    // Only what this write converted: a skipped feature's change was hinted when it was written.
    if write && plan.features.iter().any(|f| !f.finished) {
        println!(
            "hint    in each open change, name every scenario's ID in a task of tasks.md, \
             and give each gap a scenario or delete its requirement; sj verify lists what is left"
        );
    }
    Ok(ExitCode::SUCCESS)
}

/// What an import read, and what in the specs it did not.
fn print_import_summary(plan: &sj_core::import::speckit::Plan, root: &Path) {
    let features = &plan.features;
    println!(
        "summary: {}, {}, {}",
        plural(features.len(), "feature"),
        plural(features.iter().map(|f| f.requirements).sum(), "requirement"),
        plural(features.iter().map(|f| f.scenarios).sum(), "scenario")
    );
    let spec = |folder: &Path| rel(&folder.join("spec.md"), root);
    let unrecognised: usize = features.iter().map(|f| f.unrecognised.len()).sum();
    println!("unrecognised FR/AC lines: {unrecognised}");
    for f in features.iter().filter(|f| !f.unrecognised.is_empty()) {
        println!("  {}:{}", spec(&f.folder), line_ranges(&f.unrecognised));
    }
    let duplicates: usize = features.iter().map(|f| f.duplicates.len()).sum();
    println!("IDs defined more than once: {duplicates}");
    for f in features {
        for d in &f.duplicates {
            println!("  {} {}:{}", d.id, spec(&f.folder), line_ranges(&d.lines));
        }
    }
}

/// Ascending line numbers, consecutive ones joined as `<first>-<last>`.
fn line_ranges(lines: &[usize]) -> String {
    lines
        .chunk_by(|a, b| a + 1 == *b)
        .map(|run| match run {
            [one] => one.to_string(),
            _ => format!("{}-{}", run[0], run[run.len() - 1]),
        })
        .collect::<Vec<_>>()
        .join(",")
}

fn migrate_undo_cmd(root: &Path) -> Result<ExitCode> {
    let done = sj_core::migrate::undo(root)?;
    println!(
        "migrate: undone ({} restored, {} deleted; left uncommitted)",
        plural(done.restored, "file"),
        done.deleted
    );
    Ok(ExitCode::SUCCESS)
}

fn migrate_cmd(
    root: &Path,
    from: &[String],
    speckit: sj_core::migrate::SpecKit,
    write: bool,
    diff: bool,
) -> Result<ExitCode> {
    use sj_core::migrate::{self, Tool};
    let tools: Vec<Tool> = from.iter().filter_map(|f| Tool::parse(f)).collect();
    let today = chrono::Local::now().format("%Y-%m-%d").to_string();
    let plan = migrate::plan_with(root, &tools, &today, speckit)?;
    let names: Vec<&str> = plan.tools.iter().map(|t| t.as_str()).collect();
    if write {
        migrate::apply(root, &plan)?;
        println!("migrate: wrote {}", names.join(", "));
    } else {
        println!(
            "migrate: {} (dry run; --write applies it)",
            names.join(", ")
        );
    }
    for l in &plan.lines {
        println!("{l}");
    }
    print_notes(&plan.notes);
    let leftovers = if write {
        migrate::leftovers(root, &plan)
    } else {
        migrate::preview_leftovers(root, &plan)
    };
    for l in leftovers {
        println!("{l}");
    }
    if diff {
        print!("{}", migrate::diff_with(root, &tools, &today, speckit)?);
    }
    if !write {
        return Ok(ExitCode::SUCCESS);
    }
    let f = migrate::finish(root, &plan)?;
    if f.doctor.is_empty() {
        println!("doctor  ok");
    }
    for p in &f.doctor {
        println!("doctor  {p}");
    }
    let r = &f.validate;
    if r.errors.is_empty() && r.warnings.is_empty() {
        println!("validate ok");
    } else {
        println!(
            "validate {}, {}",
            plural(r.errors.len(), "error"),
            plural(r.warnings.len(), "warning")
        );
    }
    for p in &r.errors {
        println!("fail    {}", location(p, root));
    }
    for p in &r.warnings {
        println!("warn    {}", location(p, root));
    }
    println!(
        "git: {} created, {} changed, {} removed",
        f.created, f.changed, f.removed
    );
    match &f.untested {
        Ok(0) => {}
        Ok(n) => {
            let have = if *n == 1 { "has" } else { "have" };
            println!(
                "next: {} {have} no test; commit the migration, then run sj trace --write-baseline",
                plural(*n, "scenario")
            );
        }
        // The migration is written, so this doesn't fail it (MIG-028).
        Err(e) => eprintln!("warn    scenarios with no test weren't counted: {e:#}"),
    }
    println!("rollback: sj migrate --undo");
    Ok(if f.is_clean() {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    })
}

fn instructions_cmd(
    change: &str,
    artifact: Option<&str>,
    args: &SpecArgs,
    json: bool,
) -> Result<ExitCode> {
    use sj_core::agent_loop::instructions::{instructions, Outcome};
    let (root, spec_root) = spec_paths(args)?;
    let config = sj_core::config::load(&root)?;
    match instructions(&root, &spec_root, &config, change, artifact)? {
        Outcome::Artifact(i) => {
            for w in &i.warnings {
                eprintln!("warn    {w}");
            }
            if json {
                println!("{}", serde_json::to_string_pretty(&i)?);
            } else {
                print!("{}", i.render());
            }
        }
        Outcome::AllWritten { change } => {
            let message = format!("all artifacts written; run sj next {change}");
            if json {
                let v =
                    serde_json::json!({ "change": change, "artifact": null, "message": message });
                println!("{}", serde_json::to_string_pretty(&v)?);
            } else {
                println!("{message}");
            }
        }
    }
    Ok(ExitCode::SUCCESS)
}

fn templates_cmd(args: &SpecArgs, json: bool) -> Result<ExitCode> {
    let (root, spec_root) = spec_paths(args)?;
    let all = sj_core::authoring::templates(&root, &spec_root);
    if json {
        println!("{}", serde_json::to_string_pretty(&all)?);
    } else {
        let width = all.iter().map(|t| t.name.len()).max().unwrap_or(0);
        for t in &all {
            println!("{:<width$}  {}", t.name, t.path);
        }
    }
    Ok(ExitCode::SUCCESS)
}

fn parse_interval(s: &str) -> std::result::Result<u64, String> {
    match s.parse::<u64>() {
        Ok(n) if n >= 1 => Ok(n),
        _ => Err("--interval must be a whole number of seconds, at least 1".to_string()),
    }
}

/// Poll every `interval` seconds and print each line after the local time. A failed poll is
/// printed as a line and the next poll goes ahead; only several open changes stop it (exit 2).
/// With `polls`, it exits 0 after that many polls.
fn watch_cmd(
    change: Option<String>,
    args: &SpecArgs,
    interval: u64,
    polls: Option<u64>,
) -> Result<ExitCode> {
    use sj_core::agent_loop::watch::{SeveralOpen, Watch};
    let (root, spec_root) = spec_paths(args)?;
    let config = sj_core::config::load(&root)?;
    let mut watch = Watch::start(
        &root,
        &spec_root,
        change.as_deref(),
        config.watch_stuck_after,
    )?;
    exit_0_on_interrupt();
    let mut done = 0u64;
    loop {
        let now = || chrono::Local::now().format("%H:%M:%S");
        match watch.poll() {
            Ok(lines) => {
                for l in lines {
                    println!("{} {l}", now());
                }
            }
            Err(e) if e.is::<SeveralOpen>() => return Err(e),
            Err(e) => println!("{} error: {e:#}", now()),
        }
        done += 1;
        if polls.is_some_and(|n| done >= n) {
            return Ok(ExitCode::SUCCESS);
        }
        std::thread::sleep(std::time::Duration::from_secs(interval));
    }
}

/// Ctrl-C ends `sj watch` with exit 0 instead of the default death by signal.
#[cfg(unix)]
fn exit_0_on_interrupt() {
    extern "C" fn on_interrupt(_: libc::c_int) {
        // SAFETY: `_exit` is async-signal-safe; stdout is line-buffered, so no line is lost.
        unsafe { libc::_exit(0) }
    }
    // SAFETY: installs a handler that only calls an async-signal-safe function.
    unsafe {
        libc::signal(
            libc::SIGINT,
            on_interrupt as extern "C" fn(libc::c_int) as libc::sighandler_t,
        );
    }
}

/// Ctrl-C or Ctrl-Break ends `sj watch` with exit 0 instead of the console's default code.
#[cfg(windows)]
fn exit_0_on_interrupt() {
    use windows_sys::Win32::System::Console::{
        SetConsoleCtrlHandler, CTRL_BREAK_EVENT, CTRL_C_EVENT,
    };
    unsafe extern "system" fn on_interrupt(event: u32) -> windows_sys::core::BOOL {
        if event == CTRL_C_EVENT || event == CTRL_BREAK_EVENT {
            // The handler runs on its own thread; exiting from it is allowed.
            std::process::exit(0);
        }
        0
    }
    // SAFETY: registers a handler with the signature the console expects.
    unsafe {
        SetConsoleCtrlHandler(Some(on_interrupt), 1);
    }
}

#[cfg(not(any(unix, windows)))]
fn exit_0_on_interrupt() {}

fn status_cmd(change: Option<String>, args: &SpecArgs, json: bool) -> Result<ExitCode> {
    use sj_core::agent_loop::status;
    use std::fmt::Write as _;
    let (root, spec_root) = spec_paths(args)?;
    let changes = status::changes(&spec_root, change.as_deref())?;
    let rows = status::status_of_changes(&root, &changes)?;
    // Built in full first so the bytes printed can be counted against the change folders read.
    let mut out = String::new();
    if json {
        writeln!(out, "{}", serde_json::to_string_pretty(&rows)?)?;
    } else {
        if rows.is_empty() {
            writeln!(out, "no open changes")?;
        }
        for r in &rows {
            for l in status::render(r) {
                writeln!(out, "{l}")?;
            }
        }
        // Project-wide, after the changes, even with none open (LOOP-057). An unreadable spec
        // costs only this line: status never needed the spec files before.
        match status::assumed(&spec_root) {
            Ok(ids) => {
                if let Some(l) = status::render_assumed(&ids) {
                    writeln!(out, "{l}")?;
                }
            }
            Err(e) => eprintln!("warn    could not read specs for assumed scenarios: {e:#}"),
        }
        if let Some(l) = sj_core::hook::unchecked_notice(&root, &spec_root, None) {
            writeln!(out, "{l}")?;
        }
    }
    let raw = changes
        .iter()
        .map(|c| sj_core::gain::dir_bytes(&c.dir))
        .sum();
    let record = sj_core::gain::enabled(&root, false);
    print_and_record_gain(&root, record, "status", &out, raw);
    Ok(ExitCode::SUCCESS)
}

fn status_worktrees_cmd(args: &SpecArgs, json: bool, planned: &[String]) -> Result<ExitCode> {
    use sj_core::agent_loop::{default_base, status};
    let base = default_base(&args.root, None);
    let worktrees = status::worktrees(&args.root, args.spec_root.as_deref(), base.as_deref())?;
    let config = sj_core::config::load(&args.root)?;
    let (overlaps, shared) = if planned.is_empty() {
        status::overlaps(&worktrees, &config.overlap.shared)?
    } else {
        status::planned_overlaps(&worktrees, planned, &config.overlap.shared)?
    };
    let not_compared = status::not_compared(&worktrees, base.as_deref());
    let no_files = status::without_files(&worktrees);
    if json {
        // One object, so more top-level keys can join `worktrees`.
        let report = serde_json::json!({
            "worktrees": worktrees,
            "overlaps": overlaps,
            "shared": shared,
            "no_files": no_files,
            "not_compared": not_compared,
        });
        println!("{}", serde_json::to_string_pretty(&report)?);
        return Ok(ExitCode::SUCCESS);
    }
    if planned.is_empty() {
        for (i, w) in worktrees.iter().enumerate() {
            if i > 0 {
                println!();
            }
            for l in status::render_worktree(w) {
                println!("{l}");
            }
        }
    }
    let mut lines: Vec<String> = overlaps.iter().map(status::render_overlap).collect();
    lines.extend(shared.iter().map(status::render_shared));
    if !planned.is_empty() && overlaps.is_empty() {
        lines.push("no overlap with planned".to_string());
    }
    lines.extend(
        no_files
            .iter()
            .map(|name| format!("no Files: line in {name}")),
    );
    lines.extend(not_compared.iter().map(status::render_not_compared));
    if planned.is_empty() && !lines.is_empty() {
        println!();
    }
    for l in lines {
        println!("{l}");
    }
    Ok(ExitCode::SUCCESS)
}

fn brief_cmd(
    change: Option<String>,
    args: &SpecArgs,
    task: Option<String>,
    stage: BriefStage,
    since: Option<String>,
    base: Option<String>,
) -> Result<ExitCode> {
    use sj_core::agent_loop::brief;
    let (root, spec_root) = spec_paths(args)?;
    let out = brief::brief(
        &root,
        &spec_root,
        change.as_deref(),
        task.as_deref(),
        stage.into(),
        since.as_deref(),
        base.as_deref(),
    )?
    .unwrap_or_else(|| "next: no open tasks\n".to_string());
    print!("{out}");
    Ok(ExitCode::SUCCESS)
}

fn next_cmd(
    change: Option<String>,
    args: &SpecArgs,
    parallel: bool,
    task: Option<String>,
    base: Option<String>,
    json: bool,
) -> Result<ExitCode> {
    use sj_core::agent_loop::next;
    use std::fmt::Write as _;
    let (root, spec_root) = spec_paths(args)?;
    // Built in full first so the bytes printed can be counted against the change folder read.
    let mut out = String::new();
    let name = if parallel {
        match next::parallel_change(&root, &spec_root, change.as_deref())? {
            None => {
                writeln!(out, "next: no open tasks")?;
                None
            }
            Some(name) => {
                let batches = next::parallel(&root, &spec_root, &name)?;
                if json {
                    let v = serde_json::json!({ "change": name, "batches": batches });
                    writeln!(out, "{}", serde_json::to_string_pretty(&v)?)?;
                } else if batches.is_empty() {
                    writeln!(out, "next: no parallel tasks")?;
                } else {
                    for (i, b) in batches.iter().enumerate() {
                        writeln!(out, "batch {}", i + 1)?;
                        for t in b {
                            writeln!(out, "  {t}")?;
                        }
                    }
                }
                Some(name)
            }
        }
    } else {
        match next::next_task(
            &root,
            &spec_root,
            change.as_deref(),
            task.as_deref(),
            base.as_deref(),
        )? {
            None => {
                writeln!(out, "{}", if json { "null" } else { "next: no open tasks" })?;
                None
            }
            Some(n) => {
                if json {
                    writeln!(out, "{}", serde_json::to_string_pretty(&n)?)?;
                } else {
                    out.push_str(&next::render(&n));
                }
                Some(n.change)
            }
        }
    };
    if !json {
        if let Some(l) = sj_core::hook::unchecked_notice(&root, &spec_root, base.as_deref()) {
            writeln!(out, "{l}")?;
        }
    }
    // Raw is the change folder reported on; with no open task none was, so 0. A failed
    // lookup also counts 0, so recording never changes the output or the exit code.
    let raw = name
        .and_then(|name| sj_core::authoring::find_change(&spec_root, &name).ok())
        .map_or(0, |c| sj_core::gain::dir_bytes(&c.dir));
    let record = sj_core::gain::enabled(&root, false);
    print_and_record_gain(&root, record, "next", &out, raw);
    Ok(ExitCode::SUCCESS)
}

fn verify_cmd(
    change: Option<String>,
    args: &SpecArgs,
    base: Option<String>,
    fresh: bool,
    json: bool,
) -> Result<ExitCode> {
    use sj_core::agent_loop::verify;
    use std::fmt::Write as _;
    let spec_root = spec_root_for(&args.root, args.spec_root.clone())?;
    let r = verify::verify(&verify::Options {
        root: args.root.clone(),
        spec_root,
        change,
        base,
        fresh,
    })?;
    for w in &r.warnings {
        eprintln!("warn    {w}");
    }
    for n in &r.notes {
        eprintln!("note: {n}");
    }
    // Built in full first so the bytes printed can be counted for the gain record.
    let mut out = String::new();
    if json {
        writeln!(out, "{}", serde_json::to_string_pretty(&r)?)?;
    } else {
        // On stdout, unlike the warnings above: they belong to the result and must come
        // before the `verify:` line (LOOP-055).
        for w in &r.gate_warnings {
            writeln!(out, "warn    {w}")?;
        }
        for w in &r.approval_warnings {
            writeln!(out, "warn    {}", w.message)?;
        }
        for w in r.history_warnings.iter().chain(&r.unarchived) {
            writeln!(out, "warn    {}", w.message)?;
            if let Some(hint) = &w.hint {
                writeln!(out, "        fix: {hint}")?;
            }
        }
        for id in &r.assumed {
            writeln!(
                out,
                "warn    assumed {id} (contract not confirmed against a real sample)"
            )?;
        }
        for s in &r.slow {
            writeln!(
                out,
                "warn    slow {} {} {}s (over {}s)",
                s.id,
                s.test,
                sj_core::run::format_secs(s.ms),
                r.slow_after
            )?;
        }
        for n in &r.notices {
            writeln!(out, "notice  {n}")?;
        }
        if let Some(line) = sj_core::gate::excluded_line(&r.excluded) {
            writeln!(out, "info    {line}")?;
        }
        if !r.cached.is_empty() {
            writeln!(
                out,
                "info    cached {} (same tree as their last passing run; --fresh re-runs them)",
                r.cached.join(", ")
            )?;
        }
        if r.ok && r.awaiting_gate.is_empty() {
            writeln!(out, "verify: ok")?;
        } else {
            if !r.ok {
                writeln!(out, "verify: {}", plural(r.problems.len(), "problem"))?;
            }
            for p in r.problems.iter().chain(&r.awaiting_gate) {
                writeln!(out, "{}", p.message)?;
                if let Some(h) = &p.hint {
                    writeln!(out, "        fix: {h}")?;
                }
                if let Some(a) = &p.allow {
                    writeln!(out, "        {a}")?;
                }
            }
            // Not `verify: ok`: the change isn't done until the gate has run (LOOP-137).
            if r.ok {
                writeln!(
                    out,
                    "verify: awaiting gate ({})",
                    plural(r.awaiting_gate.len(), "scenario")
                )?;
            }
        }
    }
    // `verify` has already refused to run outside a git repository.
    print_and_record_gain(&args.root, true, "verify", &out, r.raw_bytes);
    Ok(if r.ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    })
}

fn task_done_cmd(change: &str, tasks: &[String], args: &SpecArgs) -> Result<ExitCode> {
    use sj_core::agent_loop::task;
    let config = sj_core::config::load(&args.root)?;
    let (root, spec_root) = spec_paths(args)?;
    // Every number is resolved before any box is checked; a refusal doesn't stop the rest.
    let mut refused = false;
    let numbers = task::select(&spec_root, change, tasks)?;
    if numbers.is_empty() {
        // Only `all` selects nothing: every task is already checked.
        println!("task: none open");
    }
    for number in numbers {
        refused |=
            !print_task_outcome(task::done(&spec_root, &root, change, &number, config.mode)?);
    }
    Ok(if refused {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    })
}

/// Print one task's `sj task done` lines; false when it was refused.
fn print_task_outcome(outcome: sj_core::agent_loop::task::Outcome) -> bool {
    use sj_core::agent_loop::task::Outcome;
    match outcome {
        Outcome::AlreadyDone { text } => println!("task: already done {text}"),
        Outcome::Done {
            text,
            warnings,
            awaiting_gate,
            not_property,
            notes,
        } => {
            println!("task: done {text}");
            for n in &notes {
                println!("warn    {n}");
            }
            for u in &warnings {
                println!("warn    unproven {} ({})", u.id, u.why);
                if let Some(h) = &u.hint {
                    println!("        fix: {h}");
                }
            }
            for u in &awaiting_gate {
                println!("awaiting-gate {} ({})", u.id, u.why);
                if let Some(h) = &u.hint {
                    println!("        fix: {h}");
                }
            }
            for l in &not_property {
                println!("warn    {l}");
            }
        }
        Outcome::Refused {
            unproven,
            not_property,
            notes,
        } => {
            let mut why = Vec::new();
            if !unproven.is_empty() {
                why.push(format!("{} unproven", unproven.len()));
            }
            if !not_property.is_empty() {
                why.push(format!("{} not-property", not_property.len()));
            }
            println!("task: refused — {}", why.join(", "));
            for n in &notes {
                println!("warn    {n}");
            }
            for u in &unproven {
                println!("unproven {} ({})", u.id, u.why);
                if let Some(h) = &u.hint {
                    println!("        fix: {h}");
                }
            }
            for l in &not_property {
                println!("{l}");
            }
            return false;
        }
    }
    true
}

fn ids_rebase_cmd(
    root: &Path,
    spec_root: Option<PathBuf>,
    base: &str,
    dry_run: bool,
) -> Result<ExitCode> {
    let config = sj_core::config::load(root)?;
    let spec_root = spec_root.unwrap_or_else(|| PathBuf::from(&config.spec_root));
    let plan = sj_core::ids::rebase(root, &config, &spec_root, base)?;
    if !dry_run {
        plan.write()?;
    }
    let renumbered = &plan.renumbered;
    if renumbered.is_empty() {
        println!("0 clashes");
    }
    let verb = if dry_run {
        "would renumber"
    } else {
        "renumbered"
    };
    for r in renumbered {
        println!("{verb} {} to {} ({})", r.from, r.to, r.name);
        for f in &r.changed {
            let shown = f.strip_prefix(root).unwrap_or(f);
            println!("  {}", shown.display().to_string().replace('\\', "/"));
        }
        for (file, line, test) in &r.not_renumbered {
            let shown = file.display().to_string().replace('\\', "/");
            println!("  not renumbered: {shown}:{line} {test}");
        }
        for (file, line) in &r.still_names {
            println!("  still names {}: {file}:{line}", r.from);
        }
    }
    if dry_run && !renumbered.is_empty() {
        return Ok(ExitCode::FAILURE);
    }
    Ok(ExitCode::SUCCESS)
}

fn ids_prefixes_cmd(root: &Path, spec_root: Option<PathBuf>, write: bool) -> Result<ExitCode> {
    let path = root.join("specjutsu.toml");
    if write && !path.exists() {
        anyhow::bail!(
            "specjutsu.toml not found; run `sj init` first, then `sj ids prefixes --write`"
        );
    }
    let config = sj_core::config::load(root)?;
    let spec_root = spec_root.unwrap_or_else(|| PathBuf::from(&config.spec_root));
    let table = sj_core::ids::prefix_table(&root.join(&spec_root), &config.id_prefixes)?;
    println!("[ids.prefixes]");
    for (cap, prefix) in &table {
        println!("{cap} = \"{prefix}\"");
    }
    if write {
        let missing: std::collections::BTreeMap<String, String> = table
            .into_iter()
            .filter(|(cap, _)| !config.id_prefixes.contains_key(cap))
            .collect();
        if missing.is_empty() {
            return Ok(ExitCode::SUCCESS);
        }
        let before = std::fs::read_to_string(&path)
            .with_context(|| format!("reading {}", path.display()))?;
        let after = sj_core::ids::add_prefix_lines(&before, &missing);
        // Write only when the result parses and holds exactly the old and new prefixes.
        let mut expected = config.id_prefixes.clone();
        expected.extend(missing.clone());
        let spliced = sj_core::config::Config::parse(&after).map(|c| c.id_prefixes);
        if !matches!(&spliced, Ok(p) if *p == expected) {
            let lines: Vec<String> = missing
                .iter()
                .map(|(cap, prefix)| format!("{cap} = \"{prefix}\""))
                .collect();
            anyhow::bail!(
                "specjutsu.toml: cannot find an `[ids.prefixes]` table to add to; \
                 add these lines to it by hand:\n{}",
                lines.join("\n")
            );
        }
        std::fs::write(&path, after).with_context(|| format!("writing {}", path.display()))?;
        let n = missing.len();
        println!(
            "added {n} {} to specjutsu.toml",
            if n == 1 { "prefix" } else { "prefixes" }
        );
    }
    Ok(ExitCode::SUCCESS)
}

fn ids_cmd(
    write: bool,
    root: &Path,
    spec_root: Option<PathBuf>,
    json: bool,
    targets: &[String],
) -> Result<ExitCode> {
    let config = sj_core::config::load(root)?;
    let spec_root = spec_root.unwrap_or_else(|| PathBuf::from(&config.spec_root));
    let only = if targets.is_empty() {
        None
    } else {
        Some(sj_core::ids::resolve_targets(
            root,
            &root.join(&spec_root),
            targets,
        )?)
    };
    let plan = sj_core::ids::plan_for(
        &root.join(&spec_root),
        &config.id_prefixes,
        only.as_deref(),
        &sj_core::ids::shared_ids(root)?,
    )?;
    let files = if write {
        sj_core::ids::check_prefixes_free(&root.join(&spec_root), &config.id_prefixes, &plan)?;
        sj_core::ids::write(&plan)?
    } else {
        0
    };
    if json {
        let assignments: Vec<serde_json::Value> = plan
            .iter()
            .map(|a| {
                let mut v = serde_json::json!({
                    "id": a.id,
                    "name": a.name,
                    "file": rel(&a.file, root),
                    "line": a.line,
                });
                // `note` is absent unless the original gets a new number instead of its
                // MODIFIED copies' ID (IDS-018/019). Its `kind` is `taken` (with `copy`, and
                // `by`, the scenario that holds the ID) or `disagree` (with `copies`); each
                // scenario is `{id, name, file, line}`.
                if let Some(note) = &a.note {
                    let scn = |s: &sj_core::ids::Scenario| {
                        serde_json::json!({
                            "id": s.id,
                            "name": s.name,
                            "file": rel(&s.file, root),
                            "line": s.line,
                        })
                    };
                    v["note"] = match note {
                        sj_core::ids::Note::Taken { copy, by } => serde_json::json!({
                            "kind": "taken",
                            "copy": scn(copy),
                            "by": scn(by),
                        }),
                        sj_core::ids::Note::Disagree { copies } => serde_json::json!({
                            "kind": "disagree",
                            "copies": copies.iter().map(scn).collect::<Vec<_>>(),
                        }),
                    };
                }
                v
            })
            .collect();
        let v = serde_json::json!({
            "missing": plan.len(),
            "written": write && !plan.is_empty(),
            "assignments": assignments,
        });
        println!("{}", serde_json::to_string_pretty(&v)?);
    } else {
        if plan.len() == 1 {
            println!("1 scenario without an ID");
        } else {
            println!("{} scenarios without IDs", plan.len());
        }
        for a in &plan {
            println!("{} {} ({}:{})", a.id, a.name, rel(&a.file, root), a.line);
        }
        let scn = |s: &sj_core::ids::Scenario| {
            format!("{} {} ({}:{})", s.id, s.name, rel(&s.file, root), s.line)
        };
        for a in &plan {
            let why = match &a.note {
                None => continue,
                Some(sj_core::ids::Note::Taken { copy, by }) => {
                    format!("{} is taken by {}", scn(copy), scn(by))
                }
                Some(sj_core::ids::Note::Disagree { copies }) => format!(
                    "copies disagree: {}",
                    copies.iter().map(scn).collect::<Vec<_>>().join(", ")
                ),
            };
            println!(
                "note: {why}; {} ({}:{}) gets {}; give the delta copies {}",
                a.name,
                rel(&a.file, root),
                a.line,
                a.id,
                a.id
            );
        }
        if !write {
            // With targets, clashes outside the planned capabilities don't matter (IDS-021),
            // and the ones that do are reported without stopping the listing.
            let long = sj_core::ids::long_prefixes(
                &root.join(&spec_root),
                &config.id_prefixes,
                &plan,
                only.is_some(),
            )?;
            for (cap, long, short) in &long.hints {
                println!(
                    "hint: {cap} would use {long}; sj ids prefixes --write maps it to {short}"
                );
            }
            for c in &long.clashes {
                println!("note: {c}");
            }
        }
        if write && !plan.is_empty() {
            println!(
                "wrote {} to {}",
                if plan.len() == 1 {
                    "1 ID".to_string()
                } else {
                    format!("{} IDs", plan.len())
                },
                plural(files, "file")
            );
        }
    }
    Ok(if write || plan.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    })
}

fn plural(n: usize, word: &str) -> String {
    if n == 1 {
        format!("{n} {word}")
    } else {
        format!("{n} {word}s")
    }
}

fn rel(path: &Path, root: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/")
}

/// Per gap and per orphan of a report, whether the baseline lists it (all false without one),
/// and the baseline entries the report no longer has, rendered.
struct Known {
    gaps: Vec<bool>,
    orphans: Vec<bool>,
    stale: Vec<String>,
}

impl Known {
    fn new(r: &sj_core::trace::Report, baseline: Option<&sj_core::trace::Baseline>) -> Self {
        Known {
            gaps: r
                .gaps
                .iter()
                .map(|g| baseline.is_some_and(|b| b.knows_gap(g)))
                .collect(),
            orphans: r
                .orphans
                .iter()
                .map(|o| baseline.is_some_and(|b| b.knows_orphan(o)))
                .collect(),
            stale: baseline.map_or_else(Vec::new, |b| {
                b.stale(r).iter().map(|e| e.to_string()).collect()
            }),
        }
    }

    /// A gap or orphan the baseline doesn't list, or a stale baseline entry.
    fn fails_strict(&self) -> bool {
        self.gaps.iter().chain(&self.orphans).any(|k| !k) || !self.stale.is_empty()
    }
}

/// A report item with its `known` flag appended, its own fields kept in order.
#[derive(serde::Serialize)]
struct Flagged<'a, T> {
    #[serde(flatten)]
    item: &'a T,
    known: bool,
}

/// `Report` as `--json` prints it when a baseline exists: same fields, same order, then the
/// stale baseline entries.
#[derive(serde::Serialize)]
struct KnownReport<'a> {
    mapped: &'a [sj_core::trace::Mapped],
    gaps: Vec<Flagged<'a, sj_core::spec::Scenario>>,
    orphans: Vec<Flagged<'a, sj_core::trace::Orphan>>,
    unidentified: &'a [sj_core::spec::Scenario],
    not_property: &'a [String],
    warnings: &'a [String],
    stale: &'a [String],
}

impl<'a> KnownReport<'a> {
    fn new(r: &'a sj_core::trace::Report, known: &'a Known) -> Self {
        fn flag<'a, T>(items: &'a [T], flags: &[bool]) -> Vec<Flagged<'a, T>> {
            items
                .iter()
                .zip(flags)
                .map(|(item, &known)| Flagged { item, known })
                .collect()
        }
        KnownReport {
            mapped: &r.mapped,
            gaps: flag(&r.gaps, &known.gaps),
            orphans: flag(&r.orphans, &known.orphans),
            unidentified: &r.unidentified,
            not_property: &r.not_property,
            warnings: &r.warnings,
            stale: &known.stale,
        }
    }
}

fn print_compact(r: &sj_core::trace::Report, root: &Path, known: &Known, has_baseline: bool) {
    let count = |flags: &[bool], word: &str| {
        let total = plural(flags.len(), word);
        if has_baseline {
            format!("{total} ({} known)", flags.iter().filter(|k| **k).count())
        } else {
            total
        }
    };
    println!(
        "trace: {} mapped, {}, {}, {} without ID",
        r.mapped.len(),
        count(&known.gaps, "gap"),
        count(&known.orphans, "orphan"),
        r.unidentified.len()
    );
    for w in &r.warnings {
        println!("warn    {w}");
    }
    for (g, _) in r.gaps.iter().zip(&known.gaps).filter(|(_, k)| !**k) {
        println!(
            "gap     {} {}  ({}:{})",
            g.id.as_deref().unwrap_or_default(),
            g.name,
            rel(&g.file, root),
            g.line
        );
    }
    for (o, _) in r.orphans.iter().zip(&known.orphans).filter(|(_, k)| !**k) {
        println!(
            "orphan  {} {}  ({}:{})",
            o.id,
            o.test.name,
            rel(&o.test.file, root),
            o.test.line
        );
    }
    for (id, tests) in r.not_property_tests() {
        let names: Vec<&str> = tests.iter().map(|t| t.name.as_str()).collect();
        println!("not-property {id} {}", names.join(" "));
    }
    for e in &known.stale {
        println!("stale {e} (remove from {})", sj_core::trace::BASELINE_FILE);
    }
    for u in &r.unidentified {
        println!("no-id   {}  ({}:{})", u.name, rel(&u.file, root), u.line);
    }
}

/// `sj gate --help`: how to exempt a change (GATE-092). Kinds as in `sj_core::gate::KINDS`.
const EXEMPTIONS_HELP: &str = "\
Exemptions:
  A change with no behaviour to test declares an exemption with a reason, either as a
  commit trailer on any commit in the range:
    Specjutsu-Exempt: <kind> — <reason>
  or, in a change folder, as a line in its proposal.md:
    Exempt: <kind> — <reason>

  Kinds:
    refactor  pure restructuring; the full suite must still pass at head
    docs      documentation only
    config    configuration; also adopts trace baseline entries
    chore     maintenance, e.g. dependency bumps
    spike     exploratory work; blocked from merging to main";

#[derive(Clone, Copy, Debug, PartialEq, Eq, clap::ValueEnum)]
enum GateFormat {
    Text,
    Json,
    Markdown,
}

#[derive(Subcommand)]
enum CoverageCommand {
    /// Run each scenario's tests under its suite's `coverage` command and record the lines
    /// they run in .specjutsu/coverage-map.json.
    Map {
        #[arg(long, default_value = ".")]
        root: PathBuf,
        #[arg(long)]
        spec_root: Option<PathBuf>,
    },
}

fn show_cmd(item: &str, args: &SpecArgs, json: bool) -> Result<ExitCode> {
    use sj_core::authoring::show::{self, Outcome};

    let (root, spec_root) = spec_paths(args)?;
    let config = sj_core::config::load(&root)?;
    match show::show(&root, &spec_root, &config, item)? {
        Outcome::Found(found) => {
            if json {
                println!("{}", serde_json::to_string_pretty(&found)?);
            } else {
                print!("{}", show::render(&found));
            }
            Ok(ExitCode::SUCCESS)
        }
        Outcome::Ambiguous(folders) => {
            eprintln!("sj: `{item}` names several archived changes; use a folder name:");
            for f in folders {
                eprintln!("  {f}");
            }
            Ok(ExitCode::from(1))
        }
        Outcome::Unknown(near) => {
            eprintln!("sj: no scenario, change or capability named `{item}`");
            if !near.is_empty() {
                eprintln!("did you mean: {}", near.join(", "));
            }
            Ok(ExitCode::from(1))
        }
    }
}

fn view_cmd(args: &SpecArgs, json: bool) -> Result<ExitCode> {
    let (root, spec_root) = spec_paths(args)?;
    let config = sj_core::config::load(&root)?;
    let v = sj_core::agent_loop::view::view(&root, &spec_root, &config)?;
    if json {
        println!("{}", serde_json::to_string_pretty(&v)?);
    } else {
        for line in sj_core::agent_loop::view::render(&v) {
            println!("{line}");
        }
    }
    Ok(ExitCode::SUCCESS)
}
