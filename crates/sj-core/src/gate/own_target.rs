//! Head results of Cargo tests whose name another test shares: the one workspace run names no
//! binary, so each such test's own target runs again (GATE-314/317).

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use anyhow::Result;
use regex::Regex;
use sj_runners::cargo::{cargo_test, Outcome, Run, TestResult};

use super::{cargo_target, is_cargo, test_key, Input};
use crate::config::{Config, Runner};
use crate::testscan;
use crate::trace::{self, Mapped};

/// The head result of the Cargo test `t`: that of its own target's run when it had one,
/// otherwise the workspace run's first result of its name.
pub(super) fn head_result<'a>(input: &'a Input, t: &'a trace::TestRef) -> Option<&'a TestResult> {
    if let Some(own) = input.head_own.get(&test_key(t)) {
        return own.as_ref();
    }
    input
        .head_run
        .as_ref()
        .and_then(|run| named(run, &t.name).next())
}

fn named<'a>(run: &'a Run, name: &'a str) -> impl Iterator<Item = &'a TestResult> {
    let suffix = format!("::{name}");
    run.results
        .iter()
        .filter(move |r| r.path == name || r.path.ends_with(&suffix))
}

/// For [`Input::head_own`]: run the target of each shared-name Cargo test of the `targets`
/// scenarios by itself, from the project root, and look the test up in that run.
pub(super) fn run(
    root: &Path,
    config: &Config,
    mapped: &[Mapped],
    targets: &[&String],
    scanned: &[testscan::TestFn],
    head: &Run,
) -> Result<BTreeMap<(String, String), Option<TestResult>>> {
    let mut own = BTreeMap::new();
    // A workspace run that failed to build already fails the gate.
    if !head.success && head.results.is_empty() {
        return Ok(own);
    }
    let env = config.cargo_env();
    let shared = |name: &str| {
        let functions = scanned
            .iter()
            .filter(|t| matches!(t.suite, None | Some(Runner::Cargo)) && t.name == name);
        functions.count() > 1 || named(head, name).count() > 1
    };
    // A file no test target builds keeps the workspace run's result.
    let tests: Vec<_> = mapped
        .iter()
        .filter(|m| targets.contains(&&m.id))
        .flat_map(|m| &m.tests)
        .filter(|t| is_cargo(t) && crate::run::file_target(&root.join(&t.file)).is_some())
        .collect();
    // Read once, and only when a name isn't already known as shared.
    let declared = if tests.iter().all(|t| shared(&t.name)) {
        BTreeMap::new()
    } else {
        declarations(root)
    };
    // (crate folder, target) → (key, module path in the target, folder of its child modules).
    let mut jobs: BTreeMap<(String, String), Vec<_>> = BTreeMap::new();
    for t in tests
        .into_iter()
        .filter(|t| shared(&t.name) || declared.get(&t.name).is_some_and(|&n| n > 1))
    {
        let file = root.join(&t.file);
        let rel = file.strip_prefix(root).unwrap_or(&t.file);
        let Some(target) = cargo_target(root, &rel.to_string_lossy().replace('\\', "/")) else {
            continue;
        };
        let (module, dir) = match target.module {
            Some(module) => (module, target.module_dir),
            None => (String::new(), file.parent().unwrap_or(root).to_path_buf()),
        };
        jobs.entry((target.crate_dir, target.name))
            .or_default()
            .push((test_key(t), module, dir));
    }
    for ((crate_dir, target), tests) in jobs {
        let manifest = Path::new(&crate_dir).join("Cargo.toml");
        let manifest = manifest.to_string_lossy();
        let mut args = vec![
            "--no-fail-fast",
            "--manifest-path",
            &manifest,
            "--test",
            &target,
            "--",
        ];
        let names: BTreeSet<&str> = tests.iter().map(|((_, name), ..)| name.as_str()).collect();
        args.extend(names);
        // A target Cargo refuses to run reports nothing, so its tests did not run.
        let run = cargo_test(root, &args, None, &env)?;
        for (key, module, dir) in tests {
            let found = lookup(&run, &module, dir, &key.1).cloned();
            own.insert(key, found);
        }
    }
    Ok(own)
}

/// How often each function name is declared in the project's Rust files, wherever on a line,
/// strings and comments left out. The workspace run runs the tests of members that
/// `specjutsu.toml` doesn't list and of folders the scan skips, so only build output (a
/// `CACHEDIR.TAG` folder, or `target` at the root), `.git` and linked worktrees below the root
/// (each holds a copy of every test) are passed over; submodules and nested clones are
/// searched. A file that can't be read is left out.
fn declarations(root: &Path) -> BTreeMap<String, usize> {
    static FN: OnceLock<Regex> = OnceLock::new();
    let re = FN.get_or_init(|| Regex::new(r"\bfn\s+(\w+)").unwrap());
    let walk = ignore::WalkBuilder::new(root)
        .standard_filters(false)
        .filter_entry(|e| {
            let name = e.file_name();
            e.depth() == 0
                || !e.file_type().is_some_and(|t| t.is_dir())
                || !(name == ".git"
                    || (e.depth() == 1 && name == "target")
                    || is_linked_worktree(e.path())
                    || e.path().join("CACHEDIR.TAG").is_file())
        })
        .build();
    let mut names = BTreeMap::new();
    for entry in walk.filter_map(|e| e.ok()) {
        let path = entry.path();
        if !path.extension().is_some_and(|x| x == "rs") {
            continue;
        }
        let Ok(bytes) = std::fs::read(path) else {
            continue;
        };
        let content = testscan::bytes::decode(&bytes);
        let code = testscan::blank_rust_strings_and_block_comments(&content);
        let code = testscan::blank_comments(".rs", &code);
        for found in re.captures_iter(&code) {
            *names.entry(found[1].to_string()).or_default() += 1;
        }
    }
    names
}

/// Whether `dir` is a linked worktree: its `.git` is a file whose `gitdir:` line names a folder,
/// relative to `dir` or absolute, that holds a `commondir` file. A submodule's git folder has
/// none; anything missing or unreadable is not taken for a worktree.
fn is_linked_worktree(dir: &Path) -> bool {
    let git = dir.join(".git");
    git.is_file()
        && std::fs::read_to_string(git).is_ok_and(|text| {
            text.lines()
                .filter_map(|line| line.strip_prefix("gitdir:"))
                .any(|path| dir.join(path.trim()).join("commondir").is_file())
        })
}

/// The result of a file's test `name` among those the file itself can have printed: at its
/// module path `module` or in its inline modules, worst first. `dir` is where its child modules
/// are as files; one of those is another file, whose test never stands in.
fn lookup<'a>(run: &'a Run, module: &str, dir: PathBuf, name: &str) -> Option<&'a TestResult> {
    let inline = |path: &str| {
        let mut modules: Vec<&str> = path.split("::").collect();
        modules.pop() == Some(name)
            && modules
                .iter()
                .try_fold(dir.clone(), |dir, m| {
                    let of_its_own = dir.join(format!("{m}.rs")).is_file()
                        || dir.join(m).join("mod.rs").is_file();
                    (!of_its_own).then(|| dir.join(m))
                })
                .is_some()
    };
    run.results
        .iter()
        .filter(|r| {
            let rest = match module {
                "" => Some(r.path.as_str()),
                m => r.path.strip_prefix(m).and_then(|p| p.strip_prefix("::")),
            };
            rest.is_some_and(inline)
        })
        .min_by_key(|r| match r.outcome {
            Outcome::Failed => 0,
            Outcome::Ignored => 1,
            Outcome::Passed => 2,
        })
}
