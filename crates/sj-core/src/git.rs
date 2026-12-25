//! Thin wrapper over the `git` CLI.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStderr, ChildStdin, ChildStdout, Command, Stdio};
use std::sync::OnceLock;

use anyhow::{bail, Context, Result};

/// A commit's short hash, subject and body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Commit {
    pub hash: String,
    pub subject: String,
    pub body: String,
}

pub struct Git {
    root: PathBuf,
}

/// One entry of `git worktree list --porcelain`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Worktree {
    /// The worktree's folder, as git records it (absolute).
    pub path: PathBuf,
    /// The checked-out branch without `refs/heads/`; `None` when detached or bare.
    pub branch: Option<String>,
}

/// The files of one commit, listed once and read through one `git cat-file --batch`. A submodule
/// is a commit of another repository, not a file, so it is left out.
pub struct Tree {
    root: PathBuf,
    rev: String,
    /// Each path's object id.
    ids: BTreeMap<String, String>,
    /// Started by the first read, and again by the first read after a failed one.
    batch: RefCell<Option<Batch>>,
}

/// A running `git cat-file --batch`. Dropping it ends the process.
struct Batch {
    child: Child,
    stdin: Option<ChildStdin>,
    stdout: Option<BufReader<ChildStdout>>,
    stderr: Option<ChildStderr>,
}

/// What a hook's environment says of its repository and work tree.
const PLACE_VARS: [&str; 5] = [
    "GIT_DIR",
    "GIT_WORK_TREE",
    "GIT_IMPLICIT_WORK_TREE",
    "GIT_COMMON_DIR",
    "GIT_PREFIX",
];

/// What a hook's environment says of its repository's objects and history.
const OBJECT_VARS: [&str; 6] = [
    "GIT_OBJECT_DIRECTORY",
    "GIT_ALTERNATE_OBJECT_DIRECTORIES",
    "GIT_GRAFT_FILE",
    "GIT_SHALLOW_FILE",
    "GIT_NO_REPLACE_OBJECTS",
    "GIT_REPLACE_REF_BASE",
];

/// A `git` command for the repository `dir` is in, run in `dir`. Every git process of this crate
/// starts here, but the one in [`implicit_work_tree`].
///
/// Git hands its hooks variables that name one repository: in a linked worktree or a submodule an
/// absolute `GIT_DIR`. With `GIT_DIR` set, the top of its work tree is `GIT_WORK_TREE`, or else
/// [`implicit_work_tree`], whatever `.git` is at or above that folder. In that tree, down to any
/// folder with a `.git` of its own, the command gets both as absolute paths, since git run in
/// `dir` could take `dir` for the top. They are set on the command alone: a test that `sj` starts
/// with `GIT_WORK_TREE` could write the user's work tree.
///
/// Anywhere else, git finds the repository from `dir`. It gets the hook's `GIT_INDEX_FILE` when
/// that is an absolute path to a file in the git directory found there, as the index of
/// `git commit -a` or `git commit <path>` is: a hook that left the top of the work tree has it
/// nowhere else to read. With no `GIT_DIR`, it also stays for the repository this process started
/// in, wherever it is. Otherwise, as in a submodule or a temporary checkout, it is dropped, since
/// git would read or write it as that work tree's index.
pub fn command(dir: &Path) -> Command {
    let mut command = Command::new("git");
    command.current_dir(dir);
    let named = std::env::var_os("GIT_DIR").map(PathBuf::from);
    if let Some(named) = &named {
        let tree = std::env::var_os("GIT_WORK_TREE")
            .map(PathBuf::from)
            .unwrap_or_else(|| implicit_work_tree().to_path_buf());
        if in_work_tree(dir, &tree) {
            // git runs in `dir`, so it would read a relative path from there.
            for (var, path) in [
                ("GIT_DIR", named.as_path()),
                ("GIT_WORK_TREE", tree.as_path()),
            ] {
                if let Ok(path) = std::path::absolute(path) {
                    command.env(var, path);
                }
            }
            return command;
        }
    }
    // No `.git`, as with a bare repository and `GIT_WORK_TREE`: the variables are all there is.
    let Some((_, there)) = dot_git(dir) else {
        return command;
    };
    let home = match &named {
        Some(named) => named.canonicalize().ok(),
        None => dot_git(Path::new(".")).map(|(_, git_dir)| git_dir),
    };
    for var in PLACE_VARS {
        command.env_remove(var);
    }
    // A relative path would be read from another folder than the one it is resolved from here.
    let own_index = std::env::var_os("GIT_INDEX_FILE")
        .map(PathBuf::from)
        .filter(|index| index.is_absolute())
        .and_then(|index| index.parent()?.canonicalize().ok())
        .is_some_and(|folder| folder == there);
    let started_there = named.is_none() && home.as_ref() == Some(&there);
    if !own_index && !started_there {
        command.env_remove("GIT_INDEX_FILE");
    }
    if home.map(|h| common_dir(&h)) != Some(common_dir(&there)) {
        for var in OBJECT_VARS {
            command.env_remove(var);
        }
    }
    command
}

/// The top of the work tree with `GIT_DIR` set and no `GIT_WORK_TREE`, as git answers where this
/// process started, asked once: the `core.worktree` of that git directory, which every submodule
/// sets, or else that folder. `.`, that folder, when git has no answer, as for a bare repository.
fn implicit_work_tree() -> &'static Path {
    static TOP: OnceLock<PathBuf> = OnceLock::new();
    TOP.get_or_init(|| {
        Command::new("git")
            .args(["rev-parse", "--show-toplevel"])
            .output()
            .ok()
            .filter(|out| out.status.success())
            .map(|out| {
                let top = String::from_utf8_lossy(&out.stdout);
                PathBuf::from(top.trim_end_matches(['\r', '\n']))
            })
            .unwrap_or_else(|| ".".into())
    })
}

/// Whether `dir` is `tree` or a folder of it, with no `.git` of its own below `tree`.
fn in_work_tree(dir: &Path, tree: &Path) -> bool {
    match (tree.canonicalize(), dir.canonicalize()) {
        (Ok(tree), Ok(dir)) => {
            dir.starts_with(&tree)
                && !dir
                    .ancestors()
                    .take_while(|a| *a != tree)
                    .any(|a| a.join(".git").exists())
        }
        _ => false,
    }
}

/// The folder of the nearest `.git` at or above `dir`, and the git directory it names.
fn dot_git(dir: &Path) -> Option<(PathBuf, PathBuf)> {
    let dir = dir.canonicalize().ok()?;
    let (top, dot) = dir
        .ancestors()
        .map(|a| (a, a.join(".git")))
        .find(|(_, dot)| dot.exists())?;
    if dot.is_dir() {
        return Some((top.to_path_buf(), dot.canonicalize().ok()?));
    }
    // A linked worktree's or a submodule's `.git` is a file that names the directory.
    let text = std::fs::read_to_string(&dot).ok()?;
    let named = text.strip_prefix("gitdir:")?.trim();
    Some((top.to_path_buf(), top.join(named).canonicalize().ok()?))
}

/// The directory a linked worktree's git directory shares with the repository's others.
fn common_dir(git_dir: &Path) -> PathBuf {
    std::fs::read_to_string(git_dir.join("commondir"))
        .ok()
        .and_then(|d| git_dir.join(d.trim()).canonicalize().ok())
        .unwrap_or_else(|| git_dir.to_path_buf())
}

impl Git {
    pub fn new(root: &Path) -> Self {
        Git {
            root: root.to_path_buf(),
        }
    }

    /// Run git with `args` in the repo root and return stdout.
    pub fn run(&self, args: &[&str]) -> Result<String> {
        self.run_env(args, &[])
    }

    /// Like `run`, with extra environment variables.
    pub fn run_env(&self, args: &[&str], env: &[(&str, &OsStr)]) -> Result<String> {
        let out = command(&self.root)
            .args(args)
            .envs(env.iter().copied())
            .output()
            .context("running git (is it installed and on PATH?)")?;
        if !out.status.success() {
            bail!(
                "git {} failed: {}",
                args.join(" "),
                String::from_utf8_lossy(&out.stderr).trim()
            );
        }
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    }

    /// Like `run`, writing `input` to git's stdin: for path lists too long for argv.
    pub fn run_stdin(&self, args: &[&str], input: &str) -> Result<String> {
        let mut child = command(&self.root)
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .context("running git (is it installed and on PATH?)")?;
        let mut stdin = child.stdin.take().context("opening git's stdin")?;
        let input = input.to_string();
        // Written from a thread so a large input can't deadlock against a full stdout pipe.
        let writer = std::thread::spawn(move || stdin.write_all(input.as_bytes()));
        let out = child.wait_with_output().context("running git")?;
        writer
            .join()
            .map_err(|_| anyhow::anyhow!("writing to git's stdin panicked"))?
            .context("writing to git's stdin")?;
        if !out.status.success() {
            bail!(
                "git {} failed: {}",
                args.join(" "),
                String::from_utf8_lossy(&out.stderr).trim()
            );
        }
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    }

    /// Resolve a ref to a commit SHA; errors name the ref and suggest a full fetch.
    pub fn resolve(&self, rev: &str) -> Result<String> {
        let spec = format!("{rev}^{{commit}}");
        match self.run(&["rev-parse", "--verify", "--quiet", &spec]) {
            Ok(sha) if !sha.trim().is_empty() => Ok(sha.trim().to_string()),
            _ => bail!(
                "base ref `{rev}` not found in this repository; fetch it first \
                 (in GitHub Actions use actions/checkout with `fetch-depth: 0`)"
            ),
        }
    }

    pub fn merge_base(&self, a: &str, b: &str) -> Result<String> {
        Ok(self.run(&["merge-base", a, b])?.trim().to_string())
    }

    /// Whether commit `a` is an ancestor of commit `b` (or the same commit).
    pub fn is_ancestor(&self, a: &str, b: &str) -> Result<bool> {
        self.run_yes_no(&["merge-base", "--is-ancestor", a, b])
    }

    /// Whether git ignores `path` (repo-relative); the path need not exist.
    pub fn is_ignored(&self, path: &str) -> Result<bool> {
        self.run_yes_no(&["check-ignore", "-q", path])
    }

    /// The type of the object each of `ids` names (`tree`, `commit`, …), or `None` when git
    /// has no such object, in one `git cat-file --batch-check`: `git gc` prunes unreachable
    /// trees. Each id must be a full hex object id ([`Git::object_id_len`]): git reads a
    /// shorter one as an abbreviation.
    pub fn object_types(&self, ids: &[&str]) -> Result<Vec<Option<String>>> {
        let mut child = command(&self.root)
            .args(["cat-file", "--batch-check"])
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .context("running git (is it installed and on PATH?)")?;
        let input: String = ids.iter().map(|id| format!("{id}\n")).collect();
        // Written from a thread: git may fill its stdout pipe before reading all of stdin.
        let mut stdin = child.stdin.take().context("git cat-file stdin")?;
        let writer = std::thread::spawn(move || stdin.write_all(input.as_bytes()));
        let out = child.wait_with_output().context("running git cat-file")?;
        writer
            .join()
            .map_err(|_| anyhow::anyhow!("writing to git cat-file panicked"))?
            .context("writing to git cat-file")?;
        if !out.status.success() {
            bail!(
                "git cat-file --batch-check failed: {}",
                String::from_utf8_lossy(&out.stderr).trim()
            );
        }
        // Each line is `<id> <type> <size>`, or `<id> missing` (or `ambiguous`).
        let types: Vec<Option<String>> = String::from_utf8_lossy(&out.stdout)
            .lines()
            .map(|l| {
                let fields: Vec<&str> = l.split(' ').collect();
                (fields.len() == 3).then(|| fields[1].to_string())
            })
            .collect();
        if types.len() != ids.len() {
            bail!(
                "git cat-file --batch-check answered {} of {} ids",
                types.len(),
                ids.len()
            );
        }
        Ok(types)
    }

    /// The length in hex digits of a full object id here: 64 in a SHA-256 repository, else 40.
    pub fn object_id_len(&self) -> usize {
        match self.run(&["rev-parse", "--show-object-format"]) {
            Ok(f) if f.trim() == "sha256" => 64,
            _ => 40,
        }
    }

    /// Run a git command that answers by exit code: 0 is yes, 1 is no, anything else an error.
    fn run_yes_no(&self, args: &[&str]) -> Result<bool> {
        let out = command(&self.root)
            .args(args)
            .output()
            .context("running git (is it installed and on PATH?)")?;
        match out.status.code() {
            Some(0) => Ok(true),
            Some(1) => Ok(false),
            _ => bail!(
                "git {} failed: {}",
                args.join(" "),
                String::from_utf8_lossy(&out.stderr).trim()
            ),
        }
    }

    /// Files that differ between `base` and the working tree, plus untracked files, relative to
    /// the root; paths outside the root are left out. Every path `Git` returns or takes is
    /// relative to the root, even when it is a subfolder of the repository.
    pub fn changed_files(&self, base: &str) -> Result<Vec<String>> {
        // `--relative`: `diff` names files from the repository's top otherwise, while
        // `ls-files` names them from the folder git runs in.
        self.changed(&[
            "diff",
            "--name-only",
            "--no-renames",
            "--relative",
            "-z",
            base,
        ])
    }

    /// Files git sees as renamed between `base` and the working tree, as new path to old path,
    /// relative to the root.
    pub fn renames(&self, base: &str) -> Result<BTreeMap<String, String>> {
        Ok(parse_renames(&self.run(&[
            "diff",
            "-M",
            "--name-status",
            "-z",
            "--relative",
            base,
        ])?))
    }

    /// Every worktree of the repository, the main one first (`git worktree list --porcelain`).
    pub fn worktrees(&self) -> Result<Vec<Worktree>> {
        Ok(parse_worktrees(&self.run(&[
            "worktree",
            "list",
            "--porcelain",
        ])?))
    }

    /// The root's folder in the repository, `/`-separated with a trailing `/`; empty when the
    /// root is the repository's top.
    pub fn prefix(&self) -> Result<String> {
        Ok(self
            .run(&["rev-parse", "--show-prefix"])?
            .trim_end_matches(['\n', '\r'])
            .to_string())
    }

    /// The paths that differ between trees `a` and `b`, relative to the repository's top.
    /// Fails when either tree object is missing.
    pub fn tree_diff_names(&self, a: &str, b: &str) -> Result<Vec<String>> {
        let out = self.run(&["diff-tree", "-r", "-z", "--no-renames", "--name-only", a, b])?;
        Ok(out
            .split('\0')
            .filter(|p| !p.is_empty())
            .map(str::to_string)
            .collect())
    }

    /// The files `diff` names plus untracked files, sorted and deduplicated. `-z`: git would
    /// otherwise quote names that aren't ASCII.
    fn changed(&self, diff: &[&str]) -> Result<Vec<String>> {
        let mut files: Vec<String> = self
            .run(diff)?
            .split('\0')
            .chain(
                self.run(&["ls-files", "--others", "--exclude-standard", "-z"])?
                    .split('\0'),
            )
            .filter(|p| !p.is_empty())
            .map(str::to_string)
            .collect();
        files.sort();
        files.dedup();
        Ok(files)
    }

    /// The files git tracks or would track (untracked and not ignored), relative to the root,
    /// sorted; paths outside the root are left out. A tracked file may be gone from disk.
    pub fn files(&self) -> Result<Vec<String>> {
        self.changed(&["ls-files", "--cached", "-z"])
    }

    /// Files that differ between tree-ishes `from` and `to`, relative to the root; paths outside
    /// it are left out.
    pub fn diff_names(&self, from: &str, to: &str) -> Result<Vec<String>> {
        // `-z`: git would otherwise quote names that aren't ASCII.
        Ok(self
            .run(&[
                "diff",
                "--name-only",
                "--no-renames",
                "--relative",
                "-z",
                from,
                to,
            ])?
            .split('\0')
            .filter(|p| !p.is_empty())
            .map(str::to_string)
            .collect())
    }

    /// `git diff -U0` hunks of `path` from `from` to `to` (the working tree when `None`), as
    /// `(old_start, old_len, new_start, new_len)`.
    pub fn hunks(&self, from: &str, to: Option<&str>, path: &str) -> Result<Vec<Hunk>> {
        let mut args = vec!["diff", "-U0", "--no-color", "--no-renames", from];
        if let Some(t) = to {
            args.push(t);
        }
        args.extend(["--", path]);
        Ok(parse_hunks(&self.run(&args)?))
    }

    /// Every file path in the tree of `rev` under the root, relative to it.
    pub fn ls_tree(&self, rev: &str) -> Result<Vec<String>> {
        // `-z`: git would otherwise quote names that aren't ASCII.
        Ok(self
            .run(&["ls-tree", "-r", "-z", "--name-only", rev])?
            .split('\0')
            .filter(|p| !p.is_empty())
            .map(str::to_string)
            .collect())
    }

    /// Contents of `path`, relative to the root, at `rev`.
    pub fn show(&self, rev: &str, path: &str) -> Result<String> {
        // `./`: git reads `<rev>:<path>` from the repository's top otherwise.
        self.run(&["show", &format!("{rev}:./{path}")])
    }

    /// A reader of the files of `rev` under the root.
    pub fn tree(&self, rev: &str) -> Result<Tree> {
        // Each entry is `<mode> <type> <id>\t<path>`.
        let mut ids = BTreeMap::new();
        for entry in self.run(&["ls-tree", "-r", "-z", rev])?.split('\0') {
            let Some((meta, path)) = entry.split_once('\t') else {
                continue;
            };
            let mut fields = meta.split(' ').skip(1);
            let (Some(kind), Some(id)) = (fields.next(), fields.next()) else {
                continue;
            };
            // A submodule.
            if kind == "commit" {
                continue;
            }
            ids.insert(path.to_string(), id.to_string());
        }
        Ok(Tree {
            root: self.root.clone(),
            rev: rev.to_string(),
            ids,
            batch: RefCell::new(None),
        })
    }

    /// The object id and raw bytes of `path`, relative to the root, at `rev`, when it is a
    /// regular file there; `None` when `rev` has no such file, or has a link or a submodule.
    pub fn show_blob(&self, rev: &str, path: &str) -> Result<Option<(String, Vec<u8>)>> {
        // Paths after `--` are read from the folder git runs in, as `rev:./path` is.
        let entry = self.run(&["ls-tree", "-z", rev, "--", path])?;
        let Some((meta, _)) = entry.split('\0').next().and_then(|e| e.split_once('\t')) else {
            return Ok(None);
        };
        let mut fields = meta.split(' ');
        let (Some(mode), Some("blob"), Some(id)) = (fields.next(), fields.next(), fields.next())
        else {
            return Ok(None);
        };
        if mode != "100644" && mode != "100755" {
            return Ok(None);
        }
        let out = command(&self.root)
            .args(["cat-file", "blob", id])
            .output()
            .context("running git (is it installed and on PATH?)")?;
        if !out.status.success() {
            bail!(
                "git cat-file blob {id} ({rev}:{path}) failed: {}",
                String::from_utf8_lossy(&out.stderr).trim()
            );
        }
        Ok(Some((id.to_string(), out.stdout)))
    }

    /// Blob `id` as a checkout writes it at `path`, relative to the root: with the line-ending
    /// and filter attributes for `path` applied (GATE-184/185).
    pub fn blob_for_checkout(&self, id: &str, path: &str) -> Result<Vec<u8>> {
        // `--path` is read from the repository's top, not from the folder git runs in.
        let full = format!("{}{path}", self.prefix()?);
        let out = command(&self.root)
            .args(["cat-file", "--filters", &format!("--path={full}"), id])
            .output()
            .context("running git (is it installed and on PATH?)")?;
        if !out.status.success() {
            bail!(
                "git cat-file --filters {id} ({path}) failed: {}",
                String::from_utf8_lossy(&out.stderr).trim()
            );
        }
        Ok(out.stdout)
    }

    /// The three-way merge of `ours`, `base` and `theirs` (`git merge-file`); `None` when it
    /// conflicts.
    pub fn merge_file(&self, ours: &Path, base: &Path, theirs: &Path) -> Result<Option<Vec<u8>>> {
        let out = command(&self.root)
            .arg("merge-file")
            .arg("-p")
            .args([ours, base, theirs])
            .output()
            .context("running git (is it installed and on PATH?)")?;
        match out.status.code() {
            Some(0) => Ok(Some(out.stdout)),
            // The exit code counts the conflicts, up to 127; an error is negative.
            Some(1..=127) => Ok(None),
            _ => bail!(
                "git merge-file failed: {}",
                String::from_utf8_lossy(&out.stderr).trim()
            ),
        }
    }

    /// Commits in `range`, oldest first.
    pub fn log(&self, range: &str) -> Result<Vec<Commit>> {
        self.log_revs(&[range])
    }

    /// Commits `git log` lists for the revision arguments `revs`, oldest first.
    pub fn log_revs(&self, revs: &[&str]) -> Result<Vec<Commit>> {
        let mut args = vec!["log", "--reverse", "--format=%h%x00%s%x00%b%x1e"];
        args.extend_from_slice(revs);
        // A file or folder named like a revision would otherwise make the name ambiguous.
        args.push("--");
        let raw = self.run(&args)?;
        Ok(raw
            .split('\x1e')
            .filter(|c| !c.trim().is_empty())
            .map(|c| {
                let mut parts = c.splitn(3, '\0');
                let mut field = || parts.next().unwrap_or("").trim().to_string();
                let (hash, subject, body) = (field(), field(), field());
                Commit {
                    hash,
                    subject,
                    body,
                }
            })
            .collect())
    }

    /// Whether the clone lacks history below a cut, as after `git clone --depth`.
    pub fn is_shallow(&self) -> Result<bool> {
        Ok(self.run(&["rev-parse", "--is-shallow-repository"])?.trim() == "true")
    }

    pub fn worktree_add(&self, path: &Path, rev: &str) -> Result<()> {
        let p = path.to_string_lossy();
        self.run_own_index(&["worktree", "add", "--quiet", "--detach", &p, rev])
    }

    pub fn worktree_remove(&self, path: &Path) -> Result<()> {
        let p = path.to_string_lossy();
        self.run_own_index(&["worktree", "remove", "--force", &p])?;
        self.run_own_index(&["worktree", "prune"])
    }

    /// Like `run`, for a command that works on another worktree's index: git would write that
    /// one into a hook's `GIT_INDEX_FILE`.
    fn run_own_index(&self, args: &[&str]) -> Result<()> {
        let out = command(&self.root)
            .args(args)
            .env_remove("GIT_INDEX_FILE")
            .output()
            .context("running git (is it installed and on PATH?)")?;
        if !out.status.success() {
            bail!(
                "git {} failed: {}",
                args.join(" "),
                String::from_utf8_lossy(&out.stderr).trim()
            );
        }
        Ok(())
    }

    /// Paths `git status` lists: modified, staged, deleted and untracked-but-not-ignored files,
    /// relative to the root with `/` separators. Paths outside the root are left out. A rename
    /// lists both paths. Takes no index lock and never rewrites the index, so it is safe to run
    /// next to an agent's `git add` or `git commit`.
    pub fn status_paths(&self) -> Result<Vec<String>> {
        let prefix = self.prefix()?;
        let out = self.run(&[
            "--no-optional-locks",
            "status",
            "--porcelain",
            "-z",
            "--untracked-files=all",
        ])?;
        let mut paths = Vec::new();
        let mut fields = out.split('\0').filter(|f| !f.is_empty());
        while let Some(entry) = fields.next() {
            let (xy, path) = entry.split_at(entry.len().min(3));
            paths.push(path.to_string());
            if xy.starts_with(['R', 'C']) {
                // Renames and copies are followed by their original path.
                paths.extend(fields.next().map(str::to_string));
            }
        }
        // Porcelain paths are relative to the repo top level, wherever git runs.
        Ok(paths
            .iter()
            .filter_map(|p| p.strip_prefix(prefix.as_str()))
            .map(str::to_string)
            .collect())
    }

    /// Whether the root is inside a git work tree.
    pub fn is_repo(&self) -> bool {
        self.run(&["rev-parse", "--is-inside-work-tree"])
            .is_ok_and(|o| o.trim() == "true")
    }

    /// Tree hash of the working tree as it is now: tracked, modified and untracked-but-not-ignored
    /// files, without specjutsu's own files. It writes them between runs, so counting them
    /// where git doesn't ignore them would make the same code hash differently (LEDGER-023).
    /// Uses a throwaway copy of the index, so the user's index and files are never touched.
    pub fn worktree_tree_hash(&self) -> Result<String> {
        let real = self.run(&["rev-parse", "--git-path", "index"])?;
        let real = self.root.join(real.trim());
        let dir = tempfile::tempdir().context("creating a temporary index directory")?;
        let tmp = dir.path().join("index");
        if real.is_file() {
            std::fs::copy(&real, &tmp).context("copying the git index")?;
            // Git trusts an entry's cached stat data unless the entry is as new as the index
            // file. A copy with a fresh mtime (as on Linux) would make a same-size edit made in
            // the same second as the last index write look unchanged, and hash the old tree.
            // Keep the original's mtime so git re-reads those racily clean entries.
            if let Ok(mtime) = std::fs::metadata(&real).and_then(|m| m.modified()) {
                std::fs::File::options()
                    .write(true)
                    .open(&tmp)
                    .and_then(|f| f.set_modified(mtime))
                    .context("keeping the git index's modification time")?;
            }
        }
        let env = [("GIT_INDEX_FILE", tmp.as_os_str())];
        self.run_env(&["add", "-A", "--", ":/"], &env)?;
        // Removed after `add` rather than excluded from it, so committed ones go too. The paths
        // are relative to the root, which can be a subfolder of the repository (LEDGER-024).
        let mut rm = vec!["rm", "-r", "-f", "-q", "--cached", "--ignore-unmatch", "--"];
        rm.extend(crate::config::OWN_FILES);
        self.run_env(&rm, &env)?;
        Ok(self.run_env(&["write-tree"], &env)?.trim().to_string())
    }
}

/// One `@@ -a,b +c,d @@` hunk header: `old_len` 0 is a pure insertion after `old_start`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Hunk {
    pub old_start: usize,
    pub old_len: usize,
    pub new_start: usize,
    pub new_len: usize,
}

impl Hunk {
    /// Base lines the hunk modifies or deletes.
    pub fn old_lines(&self) -> std::ops::Range<usize> {
        self.old_start..self.old_start + self.old_len
    }
}

/// Parse the hunk headers of a unified diff.
pub fn parse_hunks(diff: &str) -> Vec<Hunk> {
    let side = |s: &str| -> Option<(usize, usize)> {
        let (start, len) = match s.split_once(',') {
            Some((a, b)) => (a.parse().ok()?, b.parse().ok()?),
            None => (s.parse().ok()?, 1),
        };
        Some((start, len))
    };
    diff.lines()
        .filter_map(|l| l.strip_prefix("@@ -"))
        .filter_map(|rest| {
            let (old, rest) = rest.split_once(" +")?;
            let new = rest.split_once(' ').map(|(n, _)| n).unwrap_or(rest);
            let (old_start, old_len) = side(old)?;
            let (new_start, new_len) = side(new)?;
            Some(Hunk {
                old_start,
                old_len,
                new_start,
                new_len,
            })
        })
        .collect()
}

/// The entries of `git worktree list --porcelain`: blank-line-separated records, each
/// starting with `worktree <path>`.
fn parse_worktrees(out: &str) -> Vec<Worktree> {
    let mut trees: Vec<Worktree> = Vec::new();
    for line in out.lines() {
        if let Some(path) = line.strip_prefix("worktree ") {
            trees.push(Worktree {
                path: PathBuf::from(path),
                branch: None,
            });
        } else if let (Some(b), Some(t)) = (line.strip_prefix("branch "), trees.last_mut()) {
            t.branch = Some(b.strip_prefix("refs/heads/").unwrap_or(b).to_string());
        }
    }
    trees
}

/// New path to old path for the `R` entries of `git diff --name-status -z`: each entry is a
/// status then one path, or two (old, new) for a rename or copy.
fn parse_renames(out: &str) -> BTreeMap<String, String> {
    let mut renames = BTreeMap::new();
    let mut parts = out.split('\0').filter(|p| !p.is_empty());
    while let Some(status) = parts.next() {
        if status.starts_with(['R', 'C']) {
            if let (Some(old), Some(new)) = (parts.next(), parts.next()) {
                if status.starts_with('R') {
                    renames.insert(new.to_string(), old.to_string());
                }
            }
        } else {
            parts.next();
        }
    }
    renames
}

impl Tree {
    /// Every file path in the tree, relative to the root; no submodule is one.
    pub fn paths(&self) -> Vec<String> {
        self.ids.keys().cloned().collect()
    }

    /// Contents of `path`, or `None` when the tree has no file there, as for a submodule's path.
    /// A file git can't read is an error.
    pub fn read(&self, path: &str) -> Result<Option<String>> {
        if !self.ids.contains_key(path) {
            return Ok(None);
        }
        self.show(path).map(Some)
    }

    /// Contents of `path`, decoded as [`Git::show`] decodes it.
    pub fn show(&self, path: &str) -> Result<String> {
        let name = format!("{}:{path}", self.rev);
        let Some(id) = self.ids.get(path) else {
            bail!("reading {name} failed: the tree has no such file");
        };
        let mut slot = self.batch.borrow_mut();
        let mut batch = match slot.take() {
            Some(batch) => batch,
            None => Batch::start(&self.root).with_context(|| format!("reading {name}"))?,
        };
        match batch.read(id) {
            Ok(bytes) => {
                *slot = Some(batch);
                Ok(String::from_utf8_lossy(&bytes).into_owned())
            }
            // The process isn't kept: git exits on a corrupt object.
            Err(error) => {
                let mut stderr = batch.stop();
                if !stderr.is_empty() {
                    stderr.insert_str(0, ": ");
                }
                bail!("reading {name} failed: {error:#}{stderr}")
            }
        }
    }
}

impl Batch {
    fn start(root: &Path) -> Result<Self> {
        let mut child = command(root)
            .args(["cat-file", "--batch"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .context("running git (is it installed and on PATH?)")?;
        Ok(Batch {
            stdin: child.stdin.take(),
            stdout: child.stdout.take().map(BufReader::new),
            stderr: child.stderr.take(),
            child,
        })
    }

    /// Ask for blob `id` and read the whole reply: git answers before it reads on, so neither
    /// side can block the other.
    fn read(&mut self, id: &str) -> Result<Vec<u8>> {
        let stdin = self.stdin.as_mut().context("opening git's stdin")?;
        writeln!(stdin, "{id}")
            .and_then(|()| stdin.flush())
            .context("writing to git cat-file")?;
        let stdout = self.stdout.as_mut().context("opening git's stdout")?;
        let mut header = String::new();
        stdout
            .read_line(&mut header)
            .context("reading from git cat-file")?;
        // `<id> <type> <size>`, or `<id> missing`.
        let fields: Vec<&str> = header.trim_end().split(' ').collect();
        let &[_, "blob", size] = fields.as_slice() else {
            bail!("git cat-file answered `{}`", header.trim_end());
        };
        let size: usize = size.parse().context("git cat-file gave no size")?;
        // The content and the newline git puts after it.
        let mut bytes = vec![0; size + 1];
        stdout
            .read_exact(&mut bytes)
            .context("git cat-file ended early")?;
        if bytes.pop() != Some(b'\n') {
            bail!("git cat-file put no newline after the file");
        }
        Ok(bytes)
    }

    /// End the process and return its stderr. The order matters: git blocks on a reply nobody
    /// reads, and keeps stderr open while stdin is.
    fn stop(&mut self) -> String {
        self.stdin = None;
        self.stdout = None;
        let mut errors = Vec::new();
        if let Some(mut stderr) = self.stderr.take() {
            // What could be read is kept; there is nothing to do about the rest.
            let _ = stderr.read_to_end(&mut errors);
        }
        // Waiting only fails when the process is gone already.
        let _ = self.child.wait();
        String::from_utf8_lossy(&errors).trim().to_string()
    }
}

impl Drop for Batch {
    fn drop(&mut self) {
        self.stop();
    }
}

#[cfg(test)]
mod rename_tests {
    use super::parse_renames;

    #[test]
    fn keeps_only_renames_as_new_to_old() {
        let out = "M\0a.rs\0R100\0old/b.rs\0new/b.rs\0C75\0c.rs\0d.rs\0A\0e.rs\0";
        let got: Vec<_> = parse_renames(out).into_iter().collect();
        assert_eq!(got, [("new/b.rs".to_string(), "old/b.rs".to_string())]);
    }
}

#[cfg(test)]
mod worktree_tests {
    use super::parse_worktrees;
    use std::path::Path;

    #[test]
    fn reads_path_and_branch_of_each_record() {
        let out = "worktree /r/app\nHEAD 1\nbranch refs/heads/main\n\n\
                   worktree /r/app-a\nHEAD 2\ndetached\n\n";
        let got = parse_worktrees(out);
        assert_eq!(got.len(), 2);
        assert_eq!(got[0].path, Path::new("/r/app"));
        assert_eq!(got[0].branch.as_deref(), Some("main"));
        assert_eq!(got[1].branch, None);
    }
}
