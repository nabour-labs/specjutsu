//! `sj verify`: the local check before a PR. Everything the gate checks except red-on-base.

use std::path::{Path, PathBuf};

use anyhow::{bail, Result};
use serde::Serialize;

use super::{
    classification, default_base, fix_hint, not_property, targets, why_unproven_against_base,
    Ledger,
};
use crate::authoring::{self, archive, check};
use crate::gate;
use crate::git::Git;
use crate::hook::Unchecked;
use crate::ledger;
use crate::run::{self, Outcome, Scope};

/// One line of `sj verify` output.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Problem {
    /// `untested`, `not-property`, `failing`, `build-failed`, `unproven`, `orphan`, `baseline-added`,
    /// `uncovered`, `unknown`, `clarify`, `archive` or `gate`.
    pub kind: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    pub message: String,
    /// How to fix it, for an unproven scenario the gate can prove (LOOP-061) or an
    /// unspecified change (LOOP-090).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hint: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct VerifyReport {
    pub ok: bool,
    pub problems: Vec<Problem>,
    /// Problems writing the ledger, and baseline entries a `config` exemption adopts;
    /// reported, never failing.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub warnings: Vec<String>,
    /// What verify couldn't check and why, e.g. with no default branch (LOOP-067); never failing.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<String>,
    /// IDs of scenarios marked `[assumed]` in the capability specs and open changes, sorted;
    /// warned about, never a problem (LOOP-055, LOOP-056).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub assumed: Vec<String>,
    /// Tests verify ran for the checked scenarios whose latest ledger record is at least
    /// `slow_after` seconds; warned about, never a problem (LOOP-064, LOOP-066).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub slow: Vec<Slow>,
    /// Notices about changed source files the installed edit hook never checked, one per
    /// finding; never a problem (LOOP-073, LOOP-074).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub notices: Vec<String>,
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
}

fn problem(kind: &'static str, id: Option<&str>, message: String) -> Problem {
    Problem {
        kind,
        id: id.map(str::to_string),
        message,
        hint: None,
    }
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
    let changes = match &opts.change {
        Some(name) => vec![authoring::find_change(&spec_root, name)?],
        None => authoring::open_changes(&spec_root)?,
    };
    let mut ids: Vec<String> = Vec::new();
    for c in &changes {
        for id in targets(c)? {
            if !ids.contains(&id) {
                ids.push(id);
            }
        }
    }
    let prep = gate::prepare(root, &opts.spec_root, &config, &base)?;
    let mut r = VerifyReport {
        notes,
        ..VerifyReport::default()
    };
    let classified = classification(root, &prep);

    // Run each linked target and record the run.
    let mut passing = Vec::new();
    for id in &ids {
        if !prep.report.mapped.iter().any(|m| &m.id == id) {
            r.problems
                .push(problem("untested", Some(id), format!("untested {id}")));
            continue;
        }
        // LOOP-038: example tests can't prove a FOR ALL scenario.
        let np = not_property(&prep.report, classified, id);
        if !np.is_empty() {
            for f in np {
                r.problems.push(problem("not-property", Some(id), f));
            }
            continue;
        }
        let run = run::run_tests(root, &opts.spec_root, &Scope::Scenario(id.clone()))?;
        r.raw_bytes += run.raw_bytes;
        if let Err(e) = ledger::record(root, &run) {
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
            r.problems.push(problem(
                "build-failed",
                Some(id),
                format!("build-failed {id}"),
            ));
            continue;
        }
        let failing: Vec<&run::TestCase> = run
            .tests
            .iter()
            .filter(|t| t.result == Outcome::Failed)
            .collect();
        for t in &failing {
            r.problems.push(problem(
                "failing",
                Some(id),
                format!("failing {}  {id}", t.path),
            ));
        }
        if failing.is_empty() && run.partial_build_failed.is_empty() {
            passing.push(id.clone());
        } else if !run.partial_build_failed.is_empty() {
            r.problems.push(problem(
                "build-failed",
                Some(id),
                format!("build-failed {id}"),
            ));
        }
    }

    // Evidence, read after the runs above were recorded.
    let ledger = Ledger::load(root)?;
    let scenarios = crate::spec::load_scenarios(&spec_root)?;
    let keep = crate::spec::marked_ids(&scenarios, |s| s.keep);
    for id in &passing {
        if let Some(why) = why_unproven_against_base(&ledger, &keep, classified, id) {
            r.problems.push(Problem {
                hint: fix_hint(&ledger, classified, &base, id),
                ..problem("unproven", Some(id), format!("unproven {id} ({why})"))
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
    for o in &rules.orphans {
        r.problems.push(problem(
            "orphan",
            Some(&o.id),
            format!("orphan {} {}", o.id, o.test.name),
        ));
    }

    for c in &changes {
        let ck = check::check(&spec_root, &c.name)?;
        for id in &ck.uncovered {
            r.problems
                .push(problem("uncovered", Some(id), format!("uncovered {id}")));
        }
        for u in &ck.unknown {
            r.problems.push(problem(
                "unknown",
                Some(&u.id),
                format!(
                    "unknown {} ({}:{})",
                    u.id,
                    rel(&c.dir.join(&u.file), root),
                    u.line
                ),
            ));
        }
        for q in &ck.clarify {
            r.problems.push(problem(
                "clarify",
                None,
                format!(
                    "clarify {} ({}:{})",
                    q.question,
                    rel(&c.dir.join(&q.file), root),
                    q.line
                ),
            ));
        }
        // LOOP-059: a merge archive would refuse. Unlike `sj spec validate`, a delta file with
        // another error is tried too, as verify doesn't report format errors.
        for p in archive::dry_run(&spec_root, c)? {
            r.problems.push(problem(
                "archive",
                None,
                format!("archive {}: {} ({})", c.name, p.message, rel(&p.file, root)),
            ));
        }
    }

    // The gate's rules on the whole branch.
    for f in gate::exemption_failures(&prep.exemptions, &base) {
        r.problems.push(problem("gate", None, f));
    }
    // Verify doesn't run base, so it can't see `green:linked`. An implemented scenario never
    // proven red may be one, and a linked scenario covers no source change (GATE-060).
    let linked: std::collections::BTreeSet<String> = prep
        .changes
        .iter()
        .filter(|(id, c)| {
            **c == gate::Change::Implemented && !ledger.status(id).is_some_and(|s| s.proven)
        })
        .map(|(id, _)| id.clone())
        .collect();
    if let Some(f) = gate::unspecified(
        &prep.changes,
        &linked,
        &prep.changed_files,
        &prep.exemptions,
        &prep.classifier,
        &prep.spec_root,
    ) {
        let mut p = problem("gate", None, f);
        p.hint = Some(gate::unspecified_hint());
        r.problems.push(p);
    }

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
