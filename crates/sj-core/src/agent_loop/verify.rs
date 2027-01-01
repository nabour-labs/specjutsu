//! `sj verify`: the local check before a PR. Everything the gate checks except red-on-base.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use anyhow::{bail, Result};
use serde::Serialize;

use super::{
    classification, default_base, fix_hint, not_property, targets_with_shared,
    why_unproven_against_base, BaseSource, Ledger, WhyUnproven,
};
use crate::authoring::{self, approval, archive, check};
use crate::config::Mode;
use crate::gate;
use crate::git::Git;
use crate::hook::Unchecked;
use crate::ledger;
use crate::run::{self, Outcome, Scope};

/// One line of `sj verify` output.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Problem {
    /// `untested`, `not-property`, `failing`, `lost`, `not-run`, `build-failed`, `unproven`,
    /// `orphan`, `baseline-added`, `allow-unverifiable-added`, `uncovered`, `unknown`, `clarify`,
    /// `archive`, `gate`, `id-clash`, `audit`, `drift`, `spec-changed`, `unapproved`, `unarchived`
    /// or `no-red-commit`.
    pub kind: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// The change a `spec-changed`, `unapproved` or `unarchived` line is about (LOOP-205, LOOP-229).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub change: Option<String>,
    /// The scenario IDs that differ from a change's approval, in ID order (LOOP-205), or that a
    /// `feat` commit names with no red commit (LOOP-233).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub ids: Vec<String>,
    pub message: String,
    /// How to fix it, for an unproven scenario the gate can prove (LOOP-061), an
    /// unspecified change (LOOP-082, LOOP-090), an ID clash (LOOP-108), or a finished change
    /// still open (LOOP-226).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hint: Option<String>,
    /// The `Specjutsu-Allow:` trailer that would allow an audit finding, printed under the
    /// fix as the gate does (LOOP-101).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct VerifyReport {
    pub ok: bool,
    pub problems: Vec<Problem>,
    /// Scenarios whose only missing proof waits for the gate run at the end of their change;
    /// not problems, but the change isn't done (LOOP-137, LOOP-141).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub awaiting_gate: Vec<Problem>,
    /// Problems writing the ledger, and baseline entries and `allow_unverifiable` settings a
    /// `config` exemption adopts; reported, never failing.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub warnings: Vec<String>,
    /// Warnings the gate would print for the same tree, e.g. the audit's (LOOP-105); shown
    /// on stdout with the result, never failing.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub gate_warnings: Vec<String>,
    /// `spec-changed` and `unapproved` lines the mode makes warnings, not problems (LOOP-207,
    /// LOOP-208); shown on stdout with the result, never failing.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub approval_warnings: Vec<Problem>,
    /// `no-red-commit` lines in `advisory` mode, with the fix; shown on stdout with the result,
    /// never failing (LOOP-233).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub history_warnings: Vec<Problem>,
    /// Checked changes whose tasks are all done but that are still open, as `unarchived` lines
    /// with the fix; shown on stdout with the result, never failing (LOOP-226..LOOP-229).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub unarchived: Vec<Problem>,
    /// What verify couldn't check and why, e.g. with no default branch (LOOP-067); never failing.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<String>,
    /// IDs of scenarios marked `[assumed]` in the capability specs and open changes, sorted;
    /// warned about, never a problem (LOOP-055, LOOP-056).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub assumed: Vec<String>,
    /// Changed files left out by the project's `non_source` globs alone, sorted; shown as the
    /// gate's `excluded` info line, never a problem (LOOP-091).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub excluded: Vec<String>,
    /// Tests verify ran for the checked scenarios whose latest ledger record is at least
    /// `slow_after` seconds; warned about, never a problem (LOOP-064, LOOP-066).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub slow: Vec<Slow>,
    /// Notices about changed source files the installed edit hook never checked, one per
    /// finding; never a problem (LOOP-073, LOOP-074).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub notices: Vec<String>,
    /// Scenarios whose latest passing run on the same work tree was reused instead of run
    /// again, in the order verify checked them (LOOP-122).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub cached: Vec<String>,
    /// `[test] slow_after`, in seconds.
    #[serde(skip)]
    pub slow_after: u32,
    /// Combined stdout and stderr of every runner process verify started.
    #[serde(skip)]
    pub raw_bytes: u64,
}

/// A slow test of a checked scenario, from its latest ledger record.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Slow {
    pub id: String,
    pub test: String,
    pub ms: u64,
}

pub struct Options {
    pub root: PathBuf,
    /// Spec root relative to `root`.
    pub spec_root: PathBuf,
    pub change: Option<String>,
    pub base: Option<String>,
    /// Run every scenario's tests, reusing no earlier run (LOOP-126).
    pub fresh: bool,
}

/// Whether a run on a recorded tree still stands for the current work tree: the trees are
/// equal, or differ only in Markdown files under the spec root (LOOP-130). Each recorded tree
/// is diffed at most once per verify; a missing tree or a failed diff never matches.
struct SameTree<'a> {
    git: Git,
    current: &'a str,
    /// The spec root's folder in the repository, `/`-separated with a trailing `/`; `None`
    /// when the spec root is not a plain path inside the root, so only equal trees match.
    spec_prefix: Option<String>,
    seen: std::collections::HashMap<String, bool>,
}

impl SameTree<'_> {
    fn matches(&mut self, recorded: &str) -> bool {
        if recorded == self.current {
            return true;
        }
        let Some(spec_prefix) = &self.spec_prefix else {
            return false;
        };
        if let Some(&same) = self.seen.get(recorded) {
            return same;
        }
        let same = self
            .git
            .tree_diff_names(recorded, self.current)
            .is_ok_and(|paths| {
                paths
                    .iter()
                    .all(|p| p.starts_with(spec_prefix.as_str()) && p.ends_with(".md"))
            });
        self.seen.insert(recorded.to_string(), same);
        same
    }
}

/// The records of `id`'s latest ledger run when that run can stand in for running its tests
/// again: the ledger doesn't hold `id` red (LOOP-249), that run was on a tree that `same` matches
/// (the current tree, or one differing only in spec Markdown: LOOP-122, LOOP-130), every test now
/// linked to `id` has a passed record in it (LOOP-123..LOOP-125), and no record of `id` in that
/// run failed or was skipped.
///
/// A JUnit-runner record names its test `<file>::<name>` and must match the linked test's
/// file and name; a Cargo record carries only the libtest path, so it matches by name, and a
/// scenario run of Cargo test binaries gives it only the IDs of the scenarios with a test of
/// that name in the scenario's own test files (RUN-052), so a same-named test in another file
/// can't stand in. A matched record must also carry `id`: a sibling suite's command that reports
/// more than its own files gives such a result no ID (LOOP-277). A skipped or ignored linked
/// test never has a passed record, so its scenario is never reused.
fn reusable_run<'a>(
    records: &'a [ledger::Record],
    id: &str,
    same: &mut SameTree,
    linked: &[crate::trace::TestRef],
) -> Option<Vec<&'a ledger::Record>> {
    let latest = records
        .iter()
        .rev()
        .find(|r| r.ids.iter().any(|i| i == id))?;
    if linked.is_empty() || !same.matches(&latest.tree) {
        return None;
    }
    // LOOP-249: an earlier red result can outlast the latest run (a test it didn't run).
    let of_id = records.iter().filter(|r| r.ids.iter().any(|i| i == id));
    if ledger::steps(id, of_id)
        .last()
        .is_some_and(|s| s.latest.is_red())
    {
        return None;
    }
    let in_run: Vec<&ledger::Record> = records.iter().filter(|r| r.run == latest.run).collect();
    if in_run
        .iter()
        .any(|r| r.ids.iter().any(|i| i == id) && r.result != ledger::LedgerResult::Passed)
    {
        return None;
    }
    let mut used: Vec<&ledger::Record> = Vec::new();
    for t in linked {
        let matches = |r: &ledger::Record| match t.suite {
            None | Some(crate::config::Runner::Cargo) => {
                r.test == t.name || r.test.ends_with(&format!("::{}", t.name))
            }
            Some(_) => {
                r.test
                    == format!(
                        "{}::{}",
                        t.file.to_string_lossy().replace('\\', "/"),
                        t.name
                    )
            }
        };
        let rec = in_run
            .iter()
            .rev()
            .copied()
            .find(|r| matches(r) && r.ids.iter().any(|i| i == id))?;
        if rec.result != ledger::LedgerResult::Passed {
            return None;
        }
        if !used.iter().any(|u| std::ptr::eq(*u, rec)) {
            used.push(rec);
        }
    }
    Some(used)
}

fn problem(kind: &'static str, id: Option<&str>, message: String) -> Problem {
    Problem {
        kind,
        id: id.map(str::to_string),
        change: None,
        ids: Vec::new(),
        message,
        hint: None,
        allow: None,
    }
}

/// A problem with the fix printed under it as `fix: <hint>` (LOOP-127..LOOP-129).
fn fixable(kind: &'static str, id: Option<&str>, message: String, hint: String) -> Problem {
    Problem {
        hint: Some(hint),
        ..problem(kind, id, message)
    }
}

fn untested(id: &str) -> Problem {
    fixable(
        "untested",
        Some(id),
        format!("untested {id}"),
        format!(
            "write a test that names {id} (in its name or a spec: {id} comment), then run sj test {id}"
        ),
    )
}

/// Whether `id` may wait for the gate: some checked change targets it, and every one that does
/// is between its first scenario task and its last task (LOOP-137, LOOP-140).
pub(super) fn mid_change(
    changes: &[authoring::Change],
    shared: &BTreeSet<String>,
    id: &str,
) -> Result<bool> {
    let mut targeted = false;
    for c in changes {
        if !targets_with_shared(c, shared)?.iter().any(|t| t == id) {
            continue;
        }
        let tasks = authoring::tasks(&c.dir.join("tasks.md"))?;
        let started = tasks.iter().any(|t| {
            t.done
                && !t.text.contains("(no-scenario:")
                && !authoring::blocks::task_ids(&t.text).is_empty()
        });
        if !started || tasks.iter().all(|t| t.done) {
            return Ok(false);
        }
        targeted = true;
    }
    Ok(targeted)
}

fn build_failed(id: &str) -> Problem {
    fixable(
        "build-failed",
        Some(id),
        format!("build-failed {id}"),
        format!("run sj test {id} to see the compile error"),
    )
}

/// The IDs of the scenarios in `specs/` that have an ID of one of `changes`' deltas, or the
/// name and steps of one of their scenarios, ignoring the ID and `[keep]`.
fn in_specs(spec_root: &Path, changes: &[authoring::Change]) -> Result<Vec<String>> {
    if changes.is_empty() {
        return Ok(Vec::new());
    }
    let unmarked = |text: String| {
        let marker = format!("[{}] ", crate::spec::KEEP);
        text.strip_prefix(&marker)
            .map(str::to_string)
            .unwrap_or(text)
    };
    let mut delta_ids = BTreeSet::new();
    let mut delta_texts = BTreeSet::new();
    for c in changes {
        for file in authoring::spec_files(&c.dir.join("specs"))? {
            for (s, text) in crate::spec::scenario_texts(&file, &authoring::read(&file)?) {
                delta_ids.extend(s.id);
                delta_texts.insert(unmarked(text));
            }
        }
    }
    let mut out = Vec::new();
    for file in authoring::spec_files(&spec_root.join("specs"))? {
        for (s, text) in crate::spec::scenario_texts(&file, &authoring::read(&file)?) {
            let Some(id) = s.id else { continue };
            if delta_ids.contains(&id) || delta_texts.contains(&unmarked(text)) {
                out.push(id);
            }
        }
    }
    Ok(out)
}

fn rel(path: &Path, root: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/")
}

pub fn verify(opts: &Options) -> Result<VerifyReport> {
    let root = &opts.root;
    let spec_root = root.join(&opts.spec_root);
    if !Git::new(root).is_repo() {
        bail!("{} is not in a git repository", root.display());
    }
    // Before the first push there may be no default branch: check against HEAD, so the
    // branch's committed changes go unchecked and every scenario needs a red run (LOOP-067).
    let mut notes = Vec::new();
    let base = match default_base(root, opts.base.as_deref()) {
        Some(b) => b,
        None if Git::new(root).resolve("HEAD").is_ok() => {
            notes.push(
                "no default branch found, so changes already committed on this branch weren't \
                 checked for scenarios; pass --base <ref>"
                    .to_string(),
            );
            "HEAD".to_string()
        }
        None => bail!("no commits yet: commit first, or pass --base <ref>"),
    };
    let config = crate::config::load(root)?;
    let loaded = crate::spec::load_with_shared(root, &spec_root, &config)?;
    let shared = loaded.shared_ids();
    let scenarios = loaded.scenarios();
    let prep = gate::prepare(root, &opts.spec_root, &config, &base)?;
    // An open change of the name wins over one the branch archived (LOOP-281, LOOP-282).
    let mut archived = gate::archived_on_branch(&spec_root, &prep.base_archived)?;
    let changes = match &opts.change {
        Some(name) => match authoring::find_change(&spec_root, name) {
            Ok(open) => {
                archived.clear();
                vec![open]
            }
            Err(e) => {
                archived.retain(|c| &c.name == name);
                if archived.is_empty() {
                    return Err(e);
                }
                Vec::new()
            }
        },
        None => authoring::open_changes(&spec_root)?,
    };
    let mut ids: Vec<String> = Vec::new();
    for c in &changes {
        for id in targets_with_shared(c, &shared)? {
            if !ids.contains(&id) {
                ids.push(id);
            }
        }
    }
    // LOOP-278..285: of a change the branch archived, only the added and modified scenarios.
    let archived_ids: Vec<String> = in_specs(&spec_root, &archived)?
        .into_iter()
        .filter(|id| {
            matches!(
                prep.changes.get(id),
                Some(gate::Change::Added | gate::Change::Modified)
            )
        })
        .collect();
    for id in &archived_ids {
        if !ids.contains(id) {
            ids.push(id.clone());
        }
    }
    let mut r = VerifyReport {
        notes,
        ..VerifyReport::default()
    };
    let classified = classification(root, &prep);

    // LOOP-109: build every Cargo test target once, and name each test file that fails to
    // compile, whether or not a scenario of the change uses it.
    for file in build_failed_files(root, &config)? {
        r.problems.push(fixable(
            "build-failed",
            None,
            format!("build-failed {file}"),
            format!("fix the compile error in {file}"),
        ));
    }

    // LOOP-122: a passing run of the same work tree is reused, hashed once for every scenario.
    let (earlier, tree) = if opts.fresh {
        (Vec::new(), None)
    } else {
        (
            ledger::load(root)?.records,
            Git::new(root).worktree_tree_hash().ok(),
        )
    };
    // LOOP-130: a run on a tree that differs only in spec Markdown is reused too.
    // Only a spec root inside the root (no `..`, no absolute path) relaxes reuse; any other
    // spec root keeps exact-tree reuse, so Markdown outside the real spec root still runs.
    let in_root = opts.spec_root.components().all(|c| {
        matches!(
            c,
            std::path::Component::Normal(_) | std::path::Component::CurDir
        )
    });
    let mut same = match (&tree, Git::new(root).prefix()) {
        (Some(current), Ok(prefix)) => {
            let spec_prefix = in_root.then(|| {
                let mut spec_prefix = prefix;
                for c in opts.spec_root.components() {
                    if let std::path::Component::Normal(c) = c {
                        spec_prefix.push_str(&c.to_string_lossy());
                        spec_prefix.push('/');
                    }
                }
                spec_prefix
            });
            Some(SameTree {
                git: Git::new(root),
                current: current.as_str(),
                spec_prefix,
                seen: Default::default(),
            })
        }
        _ => None,
    };

    // Run each linked target and record the run.
    let mut passing = Vec::new();
    for id in &ids {
        let Some(mapped) = prep.report.mapped.iter().find(|m| &m.id == id) else {
            r.problems.push(untested(id));
            continue;
        };
        // LOOP-038: example tests can't prove a FOR ALL scenario.
        let np = not_property(&prep.report, classified, id);
        if !np.is_empty() {
            for f in np {
                r.problems.push(problem("not-property", Some(id), f));
            }
            continue;
        }
        if let Some(recs) = same
            .as_mut()
            .and_then(|same| reusable_run(&earlier, id, same, &mapped.tests))
        {
            for rec in recs {
                if let Some(ms) = rec.ms.filter(|&ms| config.is_slow(ms)) {
                    r.slow.push(Slow {
                        id: id.clone(),
                        test: rec.test.clone(),
                        ms,
                    });
                }
            }
            r.cached.push(id.clone());
            passing.push(id.clone());
            continue;
        }
        // The tree is hashed before the run, so a file edited during it isn't recorded as
        // passing.
        let started = Git::new(root).worktree_tree_hash();
        let run = run::run_tests(root, &opts.spec_root, &Scope::Scenario(id.clone()))?;
        r.raw_bytes += run.raw_bytes;
        if let Err(e) = started.and_then(|tree| ledger::record_with_tree(root, &run, &tree)) {
            r.warnings.push(format!("run not recorded: {e:#}"));
        }
        // The run just recorded is each test's latest record, and only the tests that still
        // run for the scenario count (LOOP-065, LOOP-066).
        for t in &run.tests {
            if let Some(ms) = t.ms.filter(|&ms| config.is_slow(ms)) {
                r.slow.push(Slow {
                    id: id.clone(),
                    test: t.path.clone(),
                    ms,
                });
            }
        }
        if run.build_failed {
            r.problems.push(build_failed(id));
            continue;
        }
        let failing: Vec<&run::TestCase> = run
            .tests
            .iter()
            .filter(|t| t.result == Outcome::Failed)
            .collect();
        for t in &failing {
            r.problems.push(fixable(
                "failing",
                Some(id),
                format!("failing {}  {id}", t.path),
                format!(
                    "run sj test {id} to see the failure; fix the code, not the test \
                     (sj-debug if it is unexpected)"
                ),
            ));
        }
        for t in &run.lost {
            r.problems.push(fixable(
                "lost",
                Some(id),
                format!("lost {}  {id}", t.name),
                format!(
                    "run sj test {id}; a test binary stopped early (a crash or \
                     std::process::exit), so fix that"
                ),
            ));
        }
        if !run.partial_build_failed.is_empty() {
            r.problems.push(build_failed(id));
        } else if failing.is_empty() && run.lost.is_empty() {
            // LOOP-252: a run that ran none of a suite's tests leaves older records unproven.
            if run.not_run.is_empty() {
                passing.push(id.clone());
            } else {
                r.problems.push(fixable(
                    "not-run",
                    Some(id),
                    format!("not-run {id}"),
                    format!(
                        "no linked test ran: un-skip it, check the runner's config or run on a \
                         platform that builds it, then run sj test {id}"
                    ),
                ));
            }
        }
    }

    // Evidence, read after the runs above were recorded.
    let ledger = Ledger::load(root)?;
    let mut keep = crate::spec::marked_ids(&scenarios, |s| s.keep);
    // `sj spec archive` drops `[keep]` from `specs/`; the gate still counts it (LOOP-283).
    keep.extend(
        archived_ids
            .iter()
            .filter(|id| prep.keep.contains(*id))
            .cloned(),
    );
    // Without a classification there is no merge-base to compare red runs with (LOOP-080).
    let source = classified.map(|_| BaseSource::of(root, &prep));
    let skipped = gate::unprovable_when_skipped(&config, &prep);
    for id in &passing {
        if let Some(why) =
            why_unproven_against_base(&ledger, &keep, classified, source.as_ref(), id)?
        {
            let (list, kind) = if matches!(why, WhyUnproven::SourceChanged(_))
                && mid_change(&changes, &shared, id)?
            {
                (&mut r.awaiting_gate, "awaiting-gate")
            } else {
                (&mut r.problems, "unproven")
            };
            list.push(Problem {
                hint: fix_hint(&ledger, classified, &base, id, false, skipped.contains(id)),
                ..problem(kind, Some(id), format!("{kind} {id} ({why})"))
            });
        }
    }

    // The gate's baseline rules (LOOP-032, LOOP-033).
    let rules = gate::baseline_rules(
        &prep.baseline,
        &prep.baseline_added,
        &prep.exemptions,
        &prep.report,
    );
    for f in rules.failures {
        r.problems.push(problem("baseline-added", None, f));
    }
    r.warnings.extend(rules.warnings);
    // The gate's rule for a new `allow_unverifiable` (LOOP-265, LOOP-266).
    let accepting =
        gate::allow_unverifiable_rules(&prep.allow_unverifiable_added, &prep.exemptions);
    for f in accepting.failures {
        r.problems
            .push(problem("allow-unverifiable-added", None, f));
    }
    r.warnings.extend(accepting.warnings);
    for o in &rules.orphans {
        r.problems.push(fixable(
            "orphan",
            Some(&o.id),
            format!("orphan {} {}", o.id, o.test.name),
            format!(
                "correct the ID in the test, or add scenario {} to a spec",
                o.id
            ),
        ));
    }

    for c in &changes {
        approval_check(c, config.mode, &mut r)?;
        let tasks = authoring::tasks(&c.dir.join("tasks.md"))?;
        if authoring::is_finished(&tasks) {
            r.unarchived.push(Problem {
                change: Some(c.name.clone()),
                ..fixable(
                    "unarchived",
                    None,
                    authoring::unarchived_message(&c.name, &tasks),
                    authoring::unarchived_hint(&c.name, config.uses_openspec_cli(root)),
                )
            });
        }
        let ck = check::check_knowing(&spec_root, &c.name, &shared)?;
        for id in &ck.uncovered {
            r.problems.push(fixable(
                "uncovered",
                Some(id),
                format!("uncovered {id}"),
                format!("name {id} in a task of the change's tasks.md"),
            ));
        }
        for u in &ck.unknown {
            r.problems.push(fixable(
                "unknown",
                Some(&u.id),
                format!(
                    "unknown {} ({}:{})",
                    u.id,
                    rel(&c.dir.join(&u.file), root),
                    u.line
                ),
                format!(
                    "a task names {}, which no scenario defines: correct the ID or add the \
                     scenario",
                    u.id
                ),
            ));
        }
        for q in &ck.clarify {
            r.problems.push(fixable(
                "clarify",
                None,
                format!(
                    "clarify {} ({}:{})",
                    q.question,
                    rel(&c.dir.join(&q.file), root),
                    q.line
                ),
                "answer it with the user (sj-clarify), then replace the marker".to_string(),
            ));
        }
        // LOOP-059: a merge archive would refuse. Unlike `sj spec validate`, a delta file with
        // another error is tried too, as verify doesn't report format errors.
        for p in archive::dry_run(&spec_root, c)? {
            r.problems.push(fixable(
                "archive",
                None,
                format!("archive {}: {} ({})", c.name, p.message, rel(&p.file, root)),
                format!(
                    "correct the delta spec so sj spec archive can merge it (sj spec validate \
                     {} shows the same)",
                    c.name
                ),
            ));
        }
    }

    // The gate's rules on the whole branch.
    for f in gate::exemption_failures(&prep.exemptions, &base) {
        r.problems.push(problem("gate", None, f));
    }
    // LOOP-108: the gate's `id-taken` and `duplicate-id` failures, each with its fix.
    for (f, fix) in &prep.id_clashes {
        r.problems.push(Problem {
            hint: Some(fix.hint.clone()).filter(|h| !h.is_empty()),
            allow: Some(fix.allow.clone()).filter(|a| !a.is_empty()),
            ..problem("id-clash", None, f.clone())
        });
    }
    // Verify doesn't run base, so it can't see `green:linked`. An implemented scenario not
    // proven red on base source may be one, and a linked scenario covers no source change
    // (GATE-060, LOOP-082). Like the gate, a `[keep]` scenario is never linked, by the gate's
    // reading of `[keep]`, which counts markers archived since the merge-base (LOOP-087).
    // Without a merge-base, the ledger alone decides.
    let unspecified = |linked: &std::collections::BTreeSet<String>| {
        gate::unspecified(
            &prep.changes,
            linked,
            &prep.changed_files,
            &prep.exemptions,
            &prep.classifier,
            &prep.spec_root,
        )
    };
    let candidates: std::collections::BTreeSet<String> = prep
        .changes
        .iter()
        .filter(|(id, c)| **c == gate::Change::Implemented && !prep.keep.contains(*id))
        .map(|(id, _)| id.clone())
        .collect();
    // Read the ledger only if the change would be unspecified with every candidate linked.
    let mut linked = std::collections::BTreeSet::new();
    if unspecified(&candidates).is_some() {
        for id in candidates {
            let proven = ledger.status(&id).is_some_and(|s| s.proven)
                && match &source {
                    Some(src) => ledger.why_unproven_on_base(&id, src)?.is_none(),
                    None => true,
                };
            if !proven {
                linked.insert(id);
            }
        }
    }
    if let Some(f) = unspecified(&linked) {
        // The gate can check the scenarios not counted, given a merge-base to run them on.
        // Then the gate's own hint (LOOP-090).
        let hint = if source.is_some() && !linked.is_empty() {
            let ids: Vec<&str> = linked.iter().map(String::as_str).collect();
            format!(
                "run sj gate --base {base} to check {} on the base code; if they pass there, {}",
                ids.join(", "),
                gate::unspecified_hint()
            )
        } else {
            gate::unspecified_hint()
        };
        r.problems.push(Problem {
            hint: Some(hint),
            ..problem("gate", None, f)
        });
    }
    // LOOP-100: the gate's audit checks (AUDIT-013), never the registry ones, on the same range.
    let audit = crate::audit::run(&crate::audit::Options {
        root: root.to_path_buf(),
        base: base.clone(),
        registry: false,
    })?;
    for f in &audit.findings {
        match f.severity {
            crate::audit::Severity::Fail => r.problems.push(Problem {
                hint: Some(f.hint.clone()).filter(|h| !h.is_empty()),
                allow: Some(f.allow.clone()).filter(|a| !a.is_empty()),
                ..problem("audit", None, f.line())
            }),
            // LOOP-105: a warning in the gate is a warning here.
            crate::audit::Severity::Warn => r.gate_warnings.push(f.line()),
            crate::audit::Severity::Allowed => {}
        }
    }
    // LOOP-104: drift as the gate reports it (DRIFT-010/011); its info lines never fail.
    let drift = crate::drift::run(&crate::drift::Options {
        root: root.to_path_buf(),
        spec_root: opts.spec_root.clone(),
        base: base.clone(),
    })?;
    for f in &drift.findings {
        match f.severity {
            crate::drift::Severity::Fail => r.problems.push(problem("drift", None, f.reason())),
            crate::drift::Severity::Warn => r.gate_warnings.push(f.text()),
            crate::drift::Severity::Info => {}
        }
    }
    history_check(root, &base, &scenarios, config.mode, &mut r)?;
    r.excluded = gate::excluded_files(&prep.changed_files, &prep.classifier, &prep.spec_root);

    const START: &str = "start the agent in this repository so its hook runs";
    r.notices = match crate::hook::unchecked_edits(root, &prep.mb, &prep.classifier) {
        None => Vec::new(),
        Some(Unchecked::NeverRun) => {
            vec![format!(
                "the edit hook has never run in this work tree; {START}"
            )]
        }
        Some(Unchecked::Files(files)) => files
            .iter()
            .map(|f| format!("{f} changed without the edit hook; {START}"))
            .collect(),
    };
    r.assumed = crate::spec::assumed_ids(&scenarios).into_iter().collect();
    r.slow_after = config.test_slow_after;
    r.ok = r.problems.is_empty();
    Ok(r)
}

/// Report each unpushed `feat` commit that names a scenario with no earlier `test(<ID>): red`
/// commit, as a problem or a warning by `mode` (LOOP-233..LOOP-235). Unpushed means reachable
/// from HEAD, but not from `base` or a remote-tracking branch. Only IDs with a prefix that a
/// scenario uses count. In a shallow clone one note names those IDs instead, as the red commit
/// may be below the cut (LOOP-236).
fn history_check(
    root: &Path,
    base: &str,
    scenarios: &[crate::spec::Scenario],
    mode: Mode,
    r: &mut VerifyReport,
) -> Result<()> {
    let prefix = |id: &str| id.rsplit_once('-').map(|(p, _)| p.to_string());
    let prefixes: BTreeSet<_> = scenarios
        .iter()
        .filter_map(|s| prefix(s.id.as_deref()?))
        .collect();
    let judged = |id: &String| prefix(id).is_some_and(|p| prefixes.contains(&p));
    let git = Git::new(root);
    let unpushed: BTreeSet<String> =
        gate::history_commits(&git, &["HEAD", "--not", base, "--remotes"])?
            .into_iter()
            .filter(|c| !c.red && c.ids.iter().any(judged))
            .map(|c| c.hash)
            .collect();
    if unpushed.is_empty() {
        return Ok(());
    }
    // The red commit may be anywhere earlier, pushed or not.
    let mut red: BTreeSet<String> = BTreeSet::new();
    let mut missing = Vec::new();
    for mut c in gate::history_commits(&git, &["HEAD"])? {
        if c.red {
            red.extend(c.ids);
            continue;
        }
        if !unpushed.contains(&c.hash) {
            continue;
        }
        c.ids.retain(|id| judged(id) && !red.contains(id));
        if !c.ids.is_empty() {
            missing.push(c);
        }
    }
    if !missing.is_empty() && git.is_shallow()? {
        let ids: BTreeSet<&str> = missing
            .iter()
            .flat_map(|c| c.ids.iter().map(String::as_str))
            .collect();
        r.notes.push(format!(
            "shallow clone: no red commit in reach for {}; run git fetch --unshallow to check it",
            ids.into_iter().collect::<Vec<_>>().join(", ")
        ));
        return Ok(());
    }
    for c in missing {
        let ids = c.ids;
        let message = format!(
            "no-red-commit {} ({} {})",
            ids.join(", "),
            c.hash,
            c.subject
        );
        let p = Problem {
            ids,
            ..fixable(
                "no-red-commit",
                None,
                message,
                "before you push, reword it to name only IDs with an earlier test(<ID>): red \
                 commit, or as refactor(<ID>): … for [keep] scenarios alone"
                    .to_string(),
            )
        };
        if mode == Mode::Advisory {
            r.history_warnings.push(p);
        } else {
            r.problems.push(p);
        }
    }
    Ok(())
}

/// Report change `c` as `spec-changed` or `unapproved` against its approval file, as a problem
/// or a warning by `mode` (LOOP-205..LOOP-208).
fn approval_check(c: &authoring::Change, mode: Mode, r: &mut VerifyReport) -> Result<()> {
    let Some(f) = approval::finding(c, mode)? else {
        return Ok(());
    };
    let p = Problem {
        change: Some(c.name.clone()),
        ids: f.ids,
        hint: f.hint,
        ..problem(f.kind, None, f.message)
    };
    if f.fails {
        r.problems.push(p);
    } else {
        r.approval_warnings.push(p);
    }
    Ok(())
}

/// Build the tests of each Cargo workspace once and return the files that failed to compile,
/// relative to `root` with forward slashes, once each (LOOP-109, LOOP-110). A failed build with
/// no file location names the workspace instead (LOOP-111).
fn build_failed_files(root: &Path, config: &crate::config::Config) -> Result<Vec<String>> {
    let root = root.canonicalize().unwrap_or_else(|_| root.to_path_buf());
    let mut workspaces: Vec<PathBuf> = Vec::new();
    for p in &config.packages {
        if !p
            .suites
            .iter()
            .any(|s| s.runner == crate::config::Runner::Cargo)
        {
            continue;
        }
        let dir = if p.path == "." {
            root.clone()
        } else {
            root.join(&p.path)
        };
        if !dir.join("Cargo.toml").is_file() {
            continue;
        }
        let ws = sj_runners::cargo::cargo_workspace_root(&dir)?;
        let ws = ws.canonicalize().unwrap_or(ws);
        if !workspaces.contains(&ws) {
            workspaces.push(ws);
        }
    }
    let rel = |abs: &Path| -> String {
        let r = abs.strip_prefix(&root).unwrap_or(abs);
        let s = r
            .components()
            .map(|c| c.as_os_str().to_string_lossy().into_owned())
            .collect::<Vec<_>>()
            .join("/");
        if s.is_empty() {
            ".".to_string()
        } else {
            s
        }
    };
    let mut files = Vec::new();
    for ws in &workspaces {
        let errors = sj_runners::cargo::cargo_build_workspace_tests(ws, &config.cargo_env())?;
        let mut named = false;
        for line in &errors {
            let Some(loc) = line.trim_start().strip_prefix("-->") else {
                continue;
            };
            // `path:line:col`
            let path = loc.trim().rsplitn(3, ':').last().unwrap_or("");
            if path.is_empty() {
                continue;
            }
            named = true;
            let file = rel(&ws.join(path));
            if !files.contains(&file) {
                files.push(file);
            }
        }
        if !named {
            if let Some(first) = errors.first() {
                files.push(format!("{} {}", rel(ws), first.trim_start()));
            }
        }
    }
    Ok(files)
}
