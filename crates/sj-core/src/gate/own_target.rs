//! Head results of Cargo tests whose name another test shares: the one workspace run names no
//! binary, so each such test's own target runs again (GATE-314/317).

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use anyhow::Result;
use sj_runners::cargo::{cargo_test, Env, Outcome, Run, TestResult};

use super::{cargo_target, is_cargo, test_key, Input};
use crate::config::Runner;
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
    env: &Env,
    mapped: &[Mapped],
    targets: &[&String],
    scanned: &[testscan::TestFn],
    head: &Run,
) -> Result<BTreeMap<(String, String), Option<TestResult>>> {
    let shared = |name: &str| {
        let functions = scanned
            .iter()
            .filter(|t| matches!(t.suite, None | Some(Runner::Cargo)) && t.name == name);
        functions.count() > 1 || named(head, name).count() > 1
    };
    // (crate folder, target) → (key, module path in the target, folder of its child modules).
    let mut jobs: BTreeMap<(String, String), Vec<_>> = BTreeMap::new();
    for m in mapped.iter().filter(|m| targets.contains(&&m.id)) {
        for t in m.tests.iter().filter(|t| is_cargo(t) && shared(&t.name)) {
            let file = root.join(&t.file);
            // A file no test target builds keeps the workspace run's result.
            if crate::run::file_target(&file).is_none() {
                continue;
            }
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
    }
    let mut own = BTreeMap::new();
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
        let run = cargo_test(root, &args, None, env)?;
        for (key, module, dir) in tests {
            let found = lookup(&run, &module, dir, &key.1).cloned();
            own.insert(key, found);
        }
    }
    Ok(own)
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
