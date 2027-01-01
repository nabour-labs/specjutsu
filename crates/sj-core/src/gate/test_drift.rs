//! Test drift: a scenario's tests as its last `test(<ID>)` commit left them, run on head's code.
//! Red-on-base in reverse, so a test weakened after its red commit fails (GATE-150/151/155).

use super::*;

/// Fail `gate` for each test of `targets` that fails, or no longer compiles or loads (GATE-154),
/// on head's code as the scenario's last `test(<ID>)` commit had it. Nothing runs for a scenario
/// whose test and support files are unchanged since that commit (GATE-156), or that no `test(…)`
/// commit names (GATE-157).
pub(super) fn check(
    gate: &mut GateReport,
    root: &Path,
    config: &Config,
    mb: &str,
    spec_root: &Path,
    targets: &[String],
) -> Result<()> {
    let git = Git::new(root);
    let commits = last_test_commits(&git, mb, targets)?;
    if commits.is_empty() {
        return Ok(());
    }
    let scenarios = spec::load_with_shared(root, &root.join(spec_root), config)?.scenarios();
    let mut support = Vec::new();
    for p in &config.packages {
        for s in &p.suites {
            support.extend(s.support.iter().cloned());
        }
    }
    let support = globset(&support)?;
    let is_support = |f: &str| is_test_support(f) || support.is_match(f);
    list_edits(
        gate,
        &git,
        root,
        config,
        mb,
        &scenarios,
        targets,
        &is_support,
    )?;
    let off_base: BTreeSet<String> = git.changed_files(mb)?.into_iter().collect();

    let before = gate.failures.len();
    for (commit, ids) in &commits {
        // The reader is dropped here, so no git process stays open during the replay.
        let (paths, tests) = {
            let tree = git.tree(commit)?;
            let paths = tree.paths();
            let tests = testscan::scan_listed(root, config, &paths, |p| tree.show(p))?;
            (paths, tests)
        };
        // A file that is as the base has it, and that none of the branch's own commits touched
        // since the test commit, was changed by the base (GATE-163).
        let touched = git.run(&[
            "log",
            "--no-merges",
            "--format=",
            "--name-only",
            "--no-renames",
            "--relative",
            "-z",
            &format!("{commit}..HEAD"),
            &format!("^{mb}"),
        ])?;
        let touched: BTreeSet<&str> = touched.split('\0').map(|p| p.trim_matches('\n')).collect();
        let holds_tests: BTreeSet<String> = tests
            .iter()
            .map(|t| t.file.to_string_lossy().replace('\\', "/"))
            .collect();
        // The commit's test and support files with the base's later changes merged in, which is
        // what the replay restores. One that then matches head's was changed only by the base
        // (GATE-179). Only files the base changed since the commit branched from it are merged.
        let fork = git.merge_base(commit, mb)?;
        let by_base: BTreeSet<String> = git.diff_names(&fork, mb)?.into_iter().collect();
        let since_commit = git.changed_files(commit)?;
        let mut merged: BTreeMap<String, String> = BTreeMap::new();
        for f in since_commit
            .iter()
            .filter(|f| by_base.contains(*f) && (holds_tests.contains(*f) || is_support(f)))
        {
            if let Some(id) = with_base_changes(&git, commit, &fork, mb, f)? {
                merged.insert(f.clone(), id);
            }
        }
        // Compared as git stores them, so line-ending conversion of the working tree is no change.
        let changed: BTreeSet<String> = since_commit
            .into_iter()
            .filter(|f| off_base.contains(f) || touched.contains(f.as_str()))
            .filter(|f| match merged.get(f) {
                Some(id) => git
                    .run(&["hash-object", "--", f])
                    .map_or(true, |head| head.trim() != id),
                None => true,
            })
            .collect();
        let changed_support: Vec<&String> = paths
            .iter()
            .filter(|f| changed.contains(*f) && !holds_tests.contains(*f))
            .filter(|f| is_support(f))
            .collect();

        let mut overlay: BTreeSet<String> = BTreeSet::new();
        let mut cargo_jobs: Vec<(String, String, String)> = Vec::new();
        let mut by_suite: BTreeMap<(usize, usize), Vec<(String, testscan::TestFn)>> =
            BTreeMap::new();
        for m in trace::build_report(&scenarios, &tests).mapped {
            if !ids.contains(&m.id) {
                continue;
            }
            let files: BTreeSet<String> = m.tests.iter().map(|t| test_key(t).0).collect();
            if changed_support.is_empty() && files.is_disjoint(&changed) {
                continue;
            }
            for t in &m.tests {
                let file = test_key(t).0;
                let Some(at) = suite_of(config, t.package.as_deref(), t.suite_index) else {
                    continue;
                };
                if config.packages[at.0].suites[at.1].red_on_base == RedOnBase::Skip {
                    continue;
                }
                if is_cargo(t) {
                    // An inline test can't be restored without the code around it.
                    if cargo_target(root, &file).is_none() {
                        let warning = format!(
                            "test-unchecked {} {} (inline in {file}, not replayed)",
                            m.id, t.name
                        );
                        if !gate.warnings.contains(&warning) {
                            gate.warnings.push(warning);
                        }
                        continue;
                    }
                    cargo_jobs.push((m.id.clone(), t.name.clone(), file.clone()));
                } else if let Some(full) = scanned(&tests, t) {
                    by_suite
                        .entry(at)
                        .or_default()
                        .push((m.id.clone(), full.clone()));
                }
                overlay.insert(file);
            }
        }
        if overlay.is_empty() {
            continue;
        }
        overlay.extend(changed_support.into_iter().cloned());

        let suite_jobs: Vec<SuiteJob> = by_suite
            .into_iter()
            .map(|(at, jobs)| SuiteJob {
                at,
                traced: tests
                    .iter()
                    .filter(|t| suite_of(config, t.package.as_deref(), t.suite_index) == Some(at))
                    .cloned()
                    .collect(),
                jobs,
            })
            .collect();
        let jobs: Vec<&(String, String, String)> = cargo_jobs.iter().collect();
        let replayed: BTreeSet<&str> = jobs
            .iter()
            .map(|j| j.0.as_str())
            .chain(
                suite_jobs
                    .iter()
                    .flat_map(|s| s.jobs.iter().map(|j| j.0.as_str())),
            )
            .collect();
        let (results, _, _) = run_in_checkout(
            &git,
            root,
            config,
            "HEAD",
            CheckoutNames {
                target: "sj-drift",
                place: "on the test commit's tests",
                check: "test-drift",
                crash: Red::Assert,
                stop_on_unfinished: true,
            },
            |wt| {
                copy_working_tree(&git, root, wt)?;
                let mut args = vec!["checkout", commit.as_str(), "--"];
                args.extend(overlay.iter().map(String::as_str));
                let wt_git = Git::checkout(wt);
                wt_git.run(&args)?;
                // In working-tree form, as `git checkout` wrote the other files (GATE-184).
                for (path, id) in merged.iter().filter(|(p, _)| overlay.contains(*p)) {
                    std::fs::write(wt.join(path), wt_git.blob_for_checkout(id, path)?)?;
                }
                Ok(())
            },
            &jobs,
            &suite_jobs,
        )
        .with_context(|| {
            let ids: Vec<&str> = replayed.iter().copied().collect();
            format!("test-drift can't be checked for {}", ids.join(", "))
        })?;
        let short = &commit[..7];
        for ((id, _, name), red) in results {
            let (kind, what, hint) = match red {
                Red::Assert => (
                    "test-weakened",
                    "fails on",
                    format!(
                        "restore the test and its support files from {short} and fix the code; \
                         if the test itself was wrong, commit the change as `test({id}): red`{}",
                        ci_hint()
                    ),
                ),
                Red::Compile => (
                    "test-changed",
                    "doesn't compile or load on",
                    format!(
                        "commit the updated test as `test({id}): …`; if it is already committed, \
                         `git commit --allow-empty` with that subject works"
                    ),
                ),
                _ => continue,
            };
            let failure = format!(
                "{kind} {} (as of {short} it {what} head's code)",
                label(&id, &name)
            );
            gate.fixes.insert(
                failure.clone(),
                Fix {
                    hint,
                    allow: String::new(),
                },
            );
            gate.failures.push(failure);
            // Not proven, so no proof is recorded for it.
            gate.proven.retain(|p| p.id != id);
            for row in gate.rows.iter_mut().filter(|r| r.id == id) {
                row.evidence = kind.to_string();
                row.failed = true;
            }
        }
    }
    if gate.failures.len() > before {
        gate.pass = false;
        gate.summary = format!("gate: fail — {}", plural(gate.failures.len(), "problem"));
    }
    Ok(())
}

/// The CI variables set to `true` in this run, which the replayed test inherits, and how to set
/// them locally. Empty when there are none (GATE-241..243).
fn ci_hint() -> String {
    let vars: Vec<String> = ["CI", "GITHUB_ACTIONS"]
        .into_iter()
        .filter(|name| std::env::var_os(name).is_some_and(|v| v == "true"))
        .map(|name| format!("{name}=true"))
        .collect();
    if vars.is_empty() {
        return String::new();
    }
    let vars = vars.join(" ");
    format!(
        "; this run set `{vars}`, which the replayed test sees: if it passes on your machine, \
         reproduce it with `{vars} sj gate --base <base>`"
    )
}

/// `path` as `commit` has it, with the base's changes since `fork` (where `commit` branched from
/// the base) up to `mb` merged in, byte for byte, as the id of its blob (GATE-179/182), which is
/// written to the object store.
/// `None` when the base didn't change it, a version is missing or isn't a regular file, a side
/// that both changed is binary (GATE-183), or the merge conflicts (GATE-181): the commit's file is
/// replayed as it is.
fn with_base_changes(
    git: &Git,
    commit: &str,
    fork: &str,
    mb: &str,
    path: &str,
) -> Result<Option<String>> {
    let (Some(ours), Some(ancestor), Some(theirs)) = (
        git.show_blob(commit, path)?,
        git.show_blob(fork, path)?,
        git.show_blob(mb, path)?,
    ) else {
        return Ok(None);
    };
    if theirs.0 == ancestor.0 {
        return Ok(None);
    }
    // Only the base changed it, or both changed it the same way.
    if ours.0 == ancestor.0 || ours.0 == theirs.0 {
        return Ok(Some(theirs.0));
    }
    // `git merge-file` refuses what git takes for binary: a NUL in the first 8000 bytes.
    let binary = |b: &[u8]| b[..b.len().min(8000)].contains(&0);
    if [&ours.1, &ancestor.1, &theirs.1]
        .into_iter()
        .any(|b| binary(b))
    {
        return Ok(None);
    }
    let dir = tempfile::tempdir().context("creating temp dir for a three-way merge")?;
    let mut files = Vec::new();
    for (name, bytes) in [
        ("ours", &ours.1),
        ("base", &ancestor.1),
        ("theirs", &theirs.1),
    ] {
        let file = dir.path().join(name);
        std::fs::write(&file, bytes)?;
        files.push(file);
    }
    let Some(bytes) = git.merge_file(&files[0], &files[1], &files[2])? else {
        return Ok(None);
    };
    std::fs::write(&files[0], &bytes)?;
    let file = files[0].to_string_lossy();
    let id = git.run(&["hash-object", "-w", "--no-filters", "--", &file])?;
    Ok(Some(id.trim().to_string()))
}

/// The last commit after `mb` whose `test(<IDs>)` subject names each of `targets`, with the IDs
/// it is the last one for.
fn last_test_commits(
    git: &Git,
    mb: &str,
    targets: &[String],
) -> Result<BTreeMap<String, BTreeSet<String>>> {
    let log = git.run(&[
        "log",
        "--reverse",
        "--topo-order",
        "--format=%H %s",
        &format!("{mb}..HEAD"),
    ])?;
    let mut last: BTreeMap<String, &str> = BTreeMap::new();
    for line in log.lines() {
        let Some((sha, subject)) = line.split_once(' ') else {
            continue;
        };
        let Some((ids, _)) = subject
            .strip_prefix("test(")
            .and_then(|rest| rest.split_once(')'))
        else {
            continue;
        };
        for id in expand_ids(ids) {
            if targets.contains(&id) {
                last.insert(id, sha);
            }
        }
    }
    let mut out: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for (id, sha) in last {
        out.entry(sha.to_string()).or_default().insert(id);
    }
    Ok(out)
}

/// Warn for each `test(<ID>)` commit in `mb..HEAD` that comes after a `feat(<ID>)` commit and
/// finds a test the scenario already had, or a support file, changed since the previous
/// `test(<ID>)` commit, naming the commit that changed it (GATE-158/162/164). Adding a test is
/// no edit (GATE-159).
#[allow(clippy::too_many_arguments)]
fn list_edits(
    gate: &mut GateReport,
    git: &Git,
    root: &Path,
    config: &Config,
    mb: &str,
    scenarios: &[spec::Scenario],
    targets: &[String],
    is_support: &dyn Fn(&str) -> bool,
) -> Result<()> {
    let log = git.run(&[
        "log",
        "--reverse",
        "--topo-order",
        "--format=%H %s",
        &format!("{mb}..HEAD"),
    ])?;
    let ids_of = |subject: &str, kind: &str| -> Vec<String> {
        subject
            .strip_prefix(kind)
            .and_then(|rest| rest.strip_prefix('('))
            .and_then(|rest| rest.split_once(')'))
            .map(|(ids, _)| expand_ids(ids))
            .unwrap_or_default()
    };
    // Whether `to` no longer has a test of `id`, or a support file, as `from` has it.
    let edits = |id: &str, from: &str, to: &str| -> Result<bool> {
        let diff = git.run(&[
            "diff",
            "--raw",
            "--no-renames",
            "--relative",
            "-z",
            from,
            to,
        ])?;
        // `-z` prints `:OLDMODE NEWMODE OLDID NEWID STATUS\0path\0`. A side has a file unless
        // its mode is 000000 (no entry) or 160000 (a submodule, GATE-214).
        let mut fields = diff.split('\0');
        let (mut in_from, mut in_to): (Vec<String>, Vec<String>) = (Vec::new(), Vec::new());
        while let (Some(meta), Some(path)) = (fields.next(), fields.next()) {
            let mut modes = meta.trim_start_matches(':').split(' ');
            for side in [&mut in_from, &mut in_to] {
                if !matches!(modes.next(), Some("000000" | "160000")) {
                    side.push(path.to_string());
                }
            }
        }
        let keys_at =
            |paths: Vec<String>, rev: &str| -> Result<(BTreeSet<String>, BTreeSet<String>)> {
                let mut contents: BTreeMap<String, String> = BTreeMap::new();
                let tests = testscan::scan_listed(root, config, &paths, |p| {
                    let text = git.show(rev, p)?;
                    contents.insert(p.to_string(), text.clone());
                    Ok(text)
                })?;
                let mut keys = BTreeSet::new();
                for m in trace::build_report(scenarios, &tests).mapped {
                    if m.id != id {
                        continue;
                    }
                    for t in &m.tests {
                        if let (Some(full), Some(text)) =
                            (scanned(&tests, t), contents.get(&test_key(t).0))
                        {
                            keys.insert(crate::audit::untouched_key(full, text));
                        }
                    }
                }
                let holds: BTreeSet<String> = tests
                    .iter()
                    .map(|t| t.file.to_string_lossy().replace('\\', "/"))
                    .collect();
                let support = paths
                    .into_iter()
                    .filter(|p| is_support(p) && !holds.contains(p))
                    .collect();
                Ok((keys, support))
            };
        let ((had, support), (has, _)) = (keys_at(in_from, from)?, keys_at(in_to, to)?);
        // A support file in the diff that `from` has was changed or deleted.
        Ok(!had.is_subset(&has) || !support.is_empty())
    };
    let subjects: BTreeMap<&str, &str> = log.lines().filter_map(|l| l.split_once(' ')).collect();
    let mut coded: BTreeMap<String, &str> = BTreeMap::new();
    let mut previous: BTreeMap<String, &str> = BTreeMap::new();
    for line in log.lines() {
        let Some((sha, subject)) = line.split_once(' ') else {
            continue;
        };
        for id in ids_of(subject, "feat") {
            coded.entry(id).or_insert(sha);
        }
        for id in ids_of(subject, "test") {
            if !targets.contains(&id) {
                continue;
            }
            let before = previous.insert(id.clone(), sha);
            let Some(feat) = coded.get(&id) else {
                continue;
            };
            let listed = match before {
                Some(before) => git.run(&[
                    "rev-list",
                    "--reverse",
                    "--topo-order",
                    "--no-merges",
                    sha,
                    &format!("^{before}"),
                    &format!("^{mb}"),
                ])?,
                None => sha.to_string(),
            };
            // Only what came after the first `feat(<ID>)` is after its code.
            let all: Vec<&str> = listed.lines().collect();
            let from = all.iter().position(|c| c == feat).unwrap_or(0);
            let commits = &all[from..];
            let since = match (before, from) {
                (Some(before), 0) => Some(before.to_string()),
                (_, _) => commits.first().map(|c| format!("{c}^")),
            };
            if let (Some(since), Some(_)) = (since, before) {
                if !edits(&id, &since, sha)? {
                    continue;
                }
            }
            for c in commits {
                if edits(&id, &format!("{c}^"), c)? {
                    let short = c.get(..7).unwrap_or(c);
                    let subject = subjects.get(c).copied().unwrap_or_default();
                    let warning = format!("test-edited {id} after its code, in {short} {subject}");
                    if !gate.warnings.contains(&warning) {
                        gate.warnings.push(warning);
                    }
                }
            }
        }
    }
    Ok(())
}

/// Make the checkout of `HEAD` at `wt` match the working tree, which is the code the gate
/// tests at head. No link in the checkout is followed, so nothing is written or removed
/// outside it (GATE-160).
fn copy_working_tree(git: &Git, root: &Path, wt: &Path) -> Result<()> {
    for f in git.changed_files("HEAD")? {
        let rel = Path::new(&f);
        // The root build directory holds this run's own output.
        if rel.starts_with("target") {
            continue;
        }
        let from = root.join(rel);
        // A path below a link in the working tree is not itself in the working tree.
        let source = if below_real_dirs(root, rel) {
            std::fs::symlink_metadata(&from).ok()
        } else {
            None
        };
        let to = wt.join(rel);
        let Some(source) = source else {
            if below_real_dirs(wt, rel) && std::fs::symlink_metadata(&to).is_ok_and(|m| !m.is_dir())
            {
                std::fs::remove_file(&to)?;
            }
            continue;
        };
        if source.is_dir() {
            continue;
        }
        clear_way(wt, rel)?;
        if source.is_symlink() {
            make_link(&from, &to)?;
        } else {
            // Written rather than copied: a copy can keep the old mtime, and Cargo would then
            // take an earlier build in the shared target dir for this code.
            std::fs::write(&to, std::fs::read(&from)?)?;
            std::fs::set_permissions(&to, source.permissions())?;
        }
    }
    Ok(())
}

/// Make way for a file at `base/rel`: a real directory for each folder above it, and nothing
/// at the path itself. No link is followed (GATE-160, GATE-224).
pub(super) fn clear_way(base: &Path, rel: &Path) -> Result<()> {
    let mut dir = base.to_path_buf();
    for part in rel.parent().into_iter().flat_map(Path::components) {
        dir.push(part);
        match std::fs::symlink_metadata(&dir) {
            Ok(m) if m.is_dir() => continue,
            Ok(_) => remove_entry(&dir)?,
            Err(_) => {}
        }
        std::fs::create_dir(&dir)?;
    }
    remove_entry(&base.join(rel))
}

/// The project's folder `prefix` of `checkout`, with a real directory in place of each part
/// of it the checked-out revision has as a link: through a link, everything done there would
/// act outside the checkout (GATE-160).
pub(super) fn project_dir(checkout: &Path, prefix: &str) -> Result<PathBuf> {
    let mut dir = checkout.to_path_buf();
    for part in Path::new(prefix).components() {
        dir.push(part);
        if std::fs::symlink_metadata(&dir).is_ok_and(|m| m.is_symlink()) {
            remove_entry(&dir)?;
            std::fs::create_dir(&dir)?;
        }
    }
    Ok(checkout.join(prefix))
}

/// Whether every folder between `base` and `base/rel` is a directory and not a link to one.
fn below_real_dirs(base: &Path, rel: &Path) -> bool {
    let mut dir = base.to_path_buf();
    rel.parent()
        .into_iter()
        .flat_map(Path::components)
        .all(|part| {
            dir.push(part);
            std::fs::symlink_metadata(&dir).is_ok_and(|m| m.is_dir())
        })
}

/// Remove what is at `path`, if anything, without following a link.
fn remove_entry(path: &Path) -> Result<()> {
    let Ok(m) = std::fs::symlink_metadata(path) else {
        return Ok(());
    };
    if m.is_dir() {
        std::fs::remove_dir_all(path)?;
    } else if std::fs::remove_file(path).is_err() {
        // On Windows a link to a directory is removed as a directory.
        std::fs::remove_dir(path)?;
    }
    Ok(())
}

#[cfg(unix)]
fn make_link(from: &Path, to: &Path) -> Result<()> {
    Ok(std::os::unix::fs::symlink(std::fs::read_link(from)?, to)?)
}

#[cfg(windows)]
fn make_link(from: &Path, to: &Path) -> Result<()> {
    let dest = std::fs::read_link(from)?;
    if from.is_dir() {
        std::os::windows::fs::symlink_dir(dest, to)?;
    } else {
        std::os::windows::fs::symlink_file(dest, to)?;
    }
    Ok(())
}
