//! The CI gate: classification, rules, red-on-base, exemptions and history check.

use std::collections::{btree_map::Entry, BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use anyhow::{Context, Result};
use regex::Regex;
use serde::Serialize;
use sj_runners::cargo::{
    cargo_test, cargo_test_failures, cargo_workspace_root, Failures, Outcome, Run, TestResult,
};

use crate::config::{Config, Package, RedOnBase, Runner, Suite};
use crate::git::{Followed, Git, Tree};
use crate::run::suite::{self, JoinedOutcome, Pick};
use crate::spec::{self, base_spec_root, under_root, Fingerprint};
use crate::testscan;
use crate::trace::{self, Baseline, BaselineEntry, Report, BASELINE_FILE};

mod own_target;
mod shared;
mod test_drift;
mod waiting;

pub(crate) use waiting::claimable;

/// How a scenario changed between base and head.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Change {
    Added,
    Modified,
    Removed,
    Unchanged,
    /// Unchanged text, but untested on base and tested at head (GATE-023).
    Implemented,
}

/// Classify scenario IDs. When an ID appears more than once on one side, the last occurrence wins
/// (a change's delta overrides the current spec).
pub fn classify(base: &[Fingerprint], head: &[Fingerprint]) -> BTreeMap<String, Change> {
    fn last(fps: &[Fingerprint]) -> BTreeMap<&str, &Fingerprint> {
        fps.iter().map(|f| (f.id.as_str(), f)).collect()
    }
    let (base, head) = (last(base), last(head));
    let mut out = BTreeMap::new();
    for (id, h) in &head {
        let change = match base.get(id) {
            None => Change::Added,
            Some(b) if b.text == h.text || drops_keep(b, h) => Change::Unchanged,
            Some(_) => Change::Modified,
        };
        out.insert(id.to_string(), change);
    }
    for id in base.keys() {
        if !head.contains_key(id) {
            out.insert(id.to_string(), Change::Removed);
        }
    }
    out
}

/// Whether `head` is `base` without its `[keep]` marker and otherwise the same (GATE-078).
fn drops_keep(base: &Fingerprint, head: &Fingerprint) -> bool {
    base.keep && !head.keep && base.text == format!("[{}] {}", spec::KEEP, head.text)
}

/// Result of running one scenario test against the base code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Red {
    #[serde(rename = "red:assert")]
    Assert,
    #[serde(rename = "red:compile")]
    Compile,
    #[serde(rename = "green-on-base")]
    Green,
    #[serde(rename = "not-run-on-base")]
    NotRun,
    #[serde(rename = "unverifiable")]
    Unverifiable,
    /// A `[keep]` scenario whose tests pass on base and at head (GATE-039). Only ever a
    /// [`Proven`] kind; base runs report a keep test's pass as [`Red::Green`].
    #[serde(rename = "green:keep")]
    Keep,
    /// An implemented scenario whose tests pass on base and at head (GATE-059): the test links
    /// existing behaviour, so it covers no source change. Only ever a [`Proven`] kind.
    #[serde(rename = "green:linked")]
    Linked,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Exemption {
    pub kind: String,
    pub reason: String,
}

/// Parse exemption lines (`<prefix> <kind> — <reason>`; `-` or `–` also accepted).
pub fn parse_exemptions(text: &str, prefix: &str) -> Vec<Exemption> {
    text.lines()
        .filter_map(|l| l.trim().strip_prefix(prefix))
        .filter_map(|rest| {
            let rest = rest.trim();
            // Kinds are single words, so the first dash separates kind from reason.
            let (kind, reason) = match rest.find(['—', '–', '-']) {
                Some(i) => {
                    let sep = rest[i..].chars().next().unwrap();
                    (&rest[..i], &rest[i + sep.len_utf8()..])
                }
                None => (rest, ""),
            };
            let kind = kind.trim();
            (!kind.is_empty()).then(|| Exemption {
                kind: kind.to_string(),
                reason: reason.trim().to_string(),
            })
        })
        .collect()
}

/// The exemption kinds, in the order help and hints list them.
pub const KINDS: [&str; 5] = ["refactor", "docs", "config", "chore", "spike"];

/// The fix for an `unspecified change`: a scenario, an exemption (with the kinds), or
/// `non_source` in specjutsu.toml (GATE-090).
pub fn unspecified_hint() -> String {
    format!(
        "add or change a scenario for these files, or exempt the change with the commit trailer \
         `Specjutsu-Exempt: <kind> — <why>` (or `Exempt: <kind> — <why>` in its proposal.md); \
         kinds: {}; or, for files with no behaviour to test (infrastructure, generated or \
         build files), list them in non_source in specjutsu.toml",
        KINDS.join(", ")
    )
}

fn is_main(base: &str) -> bool {
    let branch = ["refs/remotes/origin/", "refs/heads/", "origin/"]
        .iter()
        .find_map(|p| base.strip_prefix(p))
        .unwrap_or(base);
    matches!(branch, "main" | "master")
}

/// One test's key in the base results and the untouched set: scenario ID, repository-relative
/// file with forward slashes, and test name. The file keeps same-named tests apart (GATE-304).
pub type TestKey = (String, String, String);

/// Everything the gate rules need, gathered by [`run`].
#[derive(Debug, Clone, Default)]
pub struct Input {
    pub changes: BTreeMap<String, Change>,
    pub trace: Report,
    /// Repo-relative paths, forward slashes.
    pub changed_files: Vec<String>,
    pub exemptions: Vec<Exemption>,
    /// The `--base` ref as given, e.g. `origin/main`.
    pub base_branch: String,
    pub head_run: Option<Run>,
    /// Base results, one per test.
    pub base: BTreeMap<TestKey, Red>,
    pub allow_unverifiable: bool,
    /// Target tests whose `unverifiable` line is a warning, keyed like `base`: every skipped
    /// suite holding one has an honoured `allow_unverifiable = true` (GATE-256/258).
    pub accepted: BTreeSet<TestKey>,
    /// [`Prepared::allow_unverifiable_added`].
    pub allow_unverifiable_added: BTreeSet<String>,
    /// Spec root relative to the repository root, forward slashes.
    pub spec_root: String,
    /// Scenarios without an ID whose text is new at head: `<name> (<file>:<line>)`.
    pub unidentified: Vec<String>,
    /// Scenarios without an ID that already existed on base.
    pub unidentified_known: usize,
    /// Which changed files are implementation files.
    pub classifier: Classifier,
    /// Head results of non-Cargo tests, keyed by (repository-relative file, test name).
    pub head_other: BTreeMap<(String, String), Outcome>,
    /// Head results of the Cargo tests whose own target ran again, keyed like `head_other`;
    /// `None` is a test that run didn't report.
    pub head_own: BTreeMap<(String, String), Option<TestResult>>,
    /// Failing non-Cargo results at head, as `<file>::<name>` (for the full-suite rules).
    pub head_failing: Vec<String>,
    /// Non-Cargo suites that failed to build at head: `<package>:<runner>`.
    pub head_build_failed: Vec<String>,
    /// Why a target test is unverifiable on base (`red_on_base = "skip"`), keyed like `base`.
    pub reasons: BTreeMap<TestKey, String>,
    /// Target tests in a `red_on_base = "assert"` suite, keyed like `base`: a compile red
    /// doesn't count for them (GATE-061).
    pub assert_only: BTreeSet<TestKey>,
    /// IDs of `[keep]` scenarios at head: their tests must pass on base, not fail (GATE-039).
    pub keep: BTreeSet<String>,
    /// IDs of FOR ALL scenarios at head: only their property tests count as evidence on base;
    /// example tests must still pass at head (GATE-066/067). Those with no property test at
    /// all come from `trace.not_property` (GATE-063).
    pub property: BTreeSet<String>,
    /// The trace baseline as it is on the merge base (GATE-050/051).
    pub baseline: Baseline,
    /// Baseline entries at head that base doesn't list; honoured only with a `config`
    /// exemption (GATE-053/054).
    pub baseline_added: BTreeSet<BaselineEntry>,
    /// The base run's failure message for target tests that failed there, keyed like `base`.
    pub base_messages: BTreeMap<TestKey, String>,
    /// Files the change added or modified in a helper folder ([`crate::config::HELPER_DIRS`])
    /// that were not overlaid on base (GATE-056/062).
    pub changed_helpers: Vec<String>,
    /// Tests of modified scenarios that base already has, linked to the same scenario with the
    /// same text, keyed like `base` (GATE-081/082).
    pub untouched: BTreeSet<TestKey>,
    /// IDs the branch adds that the base branch already uses for another scenario, and IDs
    /// defined twice at head: each failure line with its fix (GATE-099/100/101).
    pub id_clashes: Vec<(String, Fix)>,
}

/// `<ID> <name>`, or just the name when it already starts with the ID (JS and Python names
/// keep their ID, TRACE-009).
fn label(id: &str, name: &str) -> String {
    if name.starts_with(id) {
        name.to_string()
    } else {
        format!("{id} {name}")
    }
}

/// The first of `helpers` that a base failure message of test `t` names (GATE-056): by its
/// path from the repository, the test's package or the test's folder, with or without its
/// extension, and with `\` or `/` as the separator.
fn missing_helper(t: &trace::TestRef, message: &str, helpers: &[String]) -> Option<String> {
    let message = &forward_slashes(message);
    let file = t.file.to_string_lossy().replace('\\', "/");
    let folder = file.rsplit_once('/').map_or("", |(d, _)| d);
    let bases = [t.package.as_deref().unwrap_or(""), folder];
    helpers
        .iter()
        .find(|h| {
            // (name, whether it is the repository path, which may end a longer absolute path)
            let mut names = vec![(h.as_str(), true)];
            names.extend(
                bases
                    .iter()
                    .filter(|b| !b.is_empty() && **b != ".")
                    .filter_map(|b| h.strip_prefix(*b)?.strip_prefix('/'))
                    .map(|n| (n, false)),
            );
            names.iter().any(|&(n, repo)| {
                let name_start = n.rfind('/').map_or(0, |i| i + 1);
                let stem = match n.rfind('.') {
                    Some(dot) if dot > name_start => &n[..dot],
                    _ => n,
                };
                names_path(message, n, repo) || names_path(message, stem, repo)
            })
        })
        .cloned()
}

/// `message` with each run of `\` as one `/`: Windows runners write `\` in paths, and escaped
/// messages (Python repr, JSON) double it. A run before a quote escapes the quote and is kept.
fn forward_slashes(message: &str) -> String {
    let mut out = String::with_capacity(message.len());
    let mut chars = message.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        let mut run = 1;
        while chars.next_if_eq(&'\\').is_some() {
            run += 1;
        }
        if matches!(chars.peek(), Some('"' | '\'')) {
            out.extend(std::iter::repeat('\\').take(run));
        } else {
            out.push('/');
        }
    }
    out
}

/// Whether `message` holds `path` as a whole path. It must start a path in the message (or
/// follow `./`, or a `/` when `after_slash`), and end it, a trailing `.` aside.
fn names_path(message: &str, path: &str, after_slash: bool) -> bool {
    let in_path = |c: char| c.is_alphanumeric() || matches!(c, '_' | '-' | '.' | '/');
    let starts_path = |before: &str| {
        let starts = |s: &str| !s.chars().next_back().is_some_and(in_path);
        starts(before)
            || before.strip_suffix("./").is_some_and(starts)
            || (after_slash && before.ends_with('/'))
    };
    let ends_path = |after: &str| {
        let after = after.strip_prefix('.').unwrap_or(after);
        !after.chars().next().is_some_and(in_path)
    };
    message
        .match_indices(path)
        .any(|(i, _)| starts_path(&message[..i]) && ends_path(&message[i + path.len()..]))
}

fn test_key(t: &trace::TestRef) -> (String, String) {
    (t.file.to_string_lossy().replace('\\', "/"), t.name.clone())
}

/// The one builder of a [`TestKey`], used by every writer and reader of the maps keyed by it.
fn result_key(id: &str, file: impl AsRef<Path>, name: &str) -> TestKey {
    let file = file.as_ref().to_string_lossy().replace('\\', "/");
    (id.to_string(), file, name.to_string())
}

/// Whether `t`'s base run counts as evidence for scenario `id`: only property tests do for
/// a FOR ALL scenario; its example tests must still pass at head (GATE-066/067).
fn is_evidence(input: &Input, id: &str, t: &trace::TestRef) -> bool {
    t.property || !input.property.contains(id)
}

/// The property library to name for a test in `t`'s suite (GATE-063).
fn property_library(t: &trace::TestRef) -> &'static str {
    match t.suite {
        None | Some(Runner::Cargo) => "proptest",
        Some(Runner::Pytest) => "Hypothesis",
        Some(Runner::Vitest | Runner::Jest | Runner::Playwright) => "fast-check",
        // A JUnit suite is scanned by file extension, so name the library the same way.
        Some(Runner::Junit) => match t.file.extension().and_then(|e| e.to_str()) {
            Some("py") => "Hypothesis",
            Some("rs") => "proptest",
            _ => "fast-check",
        },
    }
}

/// One `not-property <ID> <test> (...)` line per test of a FOR ALL scenario whose tests are
/// all example tests (GATE-063, LOOP-038).
pub(crate) fn not_property_failures(id: &str, tests: &[trace::TestRef]) -> Vec<String> {
    tests
        .iter()
        .map(|t| {
            format!(
                "not-property {} (a FOR ALL scenario needs a property test; write one with {})",
                label(id, &t.name),
                property_library(t)
            )
        })
        .collect()
}

/// The first counterexample, in trace order, printed by one of `tests` that is a property
/// test failing its assertion on base (GATE-068/071/072).
fn counterexample_of(input: &Input, id: &str, tests: &[trace::TestRef]) -> Option<Counterexample> {
    tests.iter().filter(|t| t.property).find_map(|t| {
        let key = result_key(id, &t.file, &t.name);
        if input.base.get(&key) != Some(&Red::Assert) {
            return None;
        }
        let found = crate::counterexample::counterexample(input.base_messages.get(&key)?)?;
        Some(Counterexample {
            test: t.name.clone(),
            input: found,
        })
    })
}

/// The first evidence test of scenario `id` that is not untouched and is red on base as its
/// suite requires, so it proves the scenario beside untouched green tests (GATE-081).
fn proving_test<'a>(input: &Input, id: &str, tests: &'a [trace::TestRef]) -> Option<&'a str> {
    tests
        .iter()
        .filter(|t| is_evidence(input, id, t))
        .find(|t| {
            let key = result_key(id, &t.file, &t.name);
            !input.untouched.contains(&key)
                && match input.base.get(&key) {
                    Some(Red::Assert) => true,
                    Some(Red::Compile) => {
                        !input.assert_only.contains(&key)
                            && !input.base_messages.get(&key).is_some_and(|msg| {
                                missing_helper(t, msg, &input.changed_helpers).is_some()
                            })
                    }
                    _ => false,
                }
        })
        .map(|t| t.name.as_str())
}

fn is_cargo(t: &trace::TestRef) -> bool {
    matches!(t.suite, None | Some(Runner::Cargo))
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Proven {
    pub id: String,
    pub red: Red,
    /// A FOR ALL scenario, proven by a property test (GATE-064).
    pub property: bool,
    /// The input a property test printed when it failed its assertion on base (GATE-068).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub counterexample: Option<Counterexample>,
}

/// A property test's shrunk failing input, and the test that printed it (GATE-068).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Counterexample {
    pub test: String,
    pub input: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct GateReport {
    pub pass: bool,
    pub summary: String,
    pub failures: Vec<String>,
    pub warnings: Vec<String>,
    /// Findings that never fail the gate, e.g. code drift in a refactor (DRIFT-011).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub info: Vec<String>,
    pub exemptions: Vec<String>,
    /// Changed files left out by the project's `non_source` globs alone, sorted (GATE-093).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub excluded: Vec<String>,
    /// How to fix a failure or a warning, keyed by its line in `failures` or `warnings`: audit
    /// failures (AUDIT-025), `unspecified change` (GATE-090), `unarchived` (GATE-194)
    /// and `green-on-base` (GATE-312).
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub fixes: BTreeMap<String, Fix>,
    pub proven: Vec<Proven>,
    /// Every scenario whose classification is not `unchanged`, with its kind.
    pub changes: BTreeMap<String, Change>,
    /// One row per added, modified or implemented scenario, for `--format markdown`.
    #[serde(skip)]
    pub rows: Vec<Row>,
}

/// The fix for one failure in the gate.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Fix {
    pub hint: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub allow: String,
}

/// The fix for a `green-on-base` failure, in the gate and its PR comment (GATE-312, CI-002).
pub(crate) fn green_on_base_hint(id: &str) -> String {
    format!(
        "the test passes on the base code: make it check the new behaviour, or mark {id} [keep] \
         if its behaviour is unchanged"
    )
}

/// A changed scenario's evidence: `untested`, the first failure kind of its tests (e.g.
/// `green-on-base`), or its red-on-base kind when it is proven.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub id: String,
    pub evidence: String,
    pub tests: Vec<String>,
    pub failed: bool,
    /// A `[keep]` scenario (GATE-043).
    pub keep: bool,
    /// An implemented scenario whose tests all pass on base (GATE-059).
    pub linked: bool,
    /// The input its property test printed on base, shown after the evidence (GATE-074).
    pub counterexample: Option<String>,
}

/// Failures of the exemption rules: unknown kinds, missing reasons, and a spike merging to main.
pub fn exemption_failures(exemptions: &[Exemption], base: &str) -> Vec<String> {
    let mut out = Vec::new();
    for e in exemptions {
        if !KINDS.contains(&e.kind.as_str()) {
            out.push(format!(
                "unknown exemption `{}` (kinds: {})",
                e.kind,
                KINDS.join(", ")
            ));
        }
        if e.reason.is_empty() {
            out.push(format!("exemption needs a reason ({})", e.kind));
        }
        if e.kind == "spike" && is_main(base) {
            out.push("spike cannot merge to main".to_string());
        }
    }
    out
}

/// `excluded <n> file(s) by non_source: <paths>` for the files in `GateReport::excluded`, or
/// `None` when there are none (GATE-093, GATE-094).
pub fn excluded_line(excluded: &[String]) -> Option<String> {
    let noun = if excluded.len() == 1 { "file" } else { "files" };
    (!excluded.is_empty()).then(|| {
        format!(
            "excluded {} {noun} by non_source: {}",
            excluded.len(),
            excluded.join(", ")
        )
    })
}

/// The changed files left out by the project's `non_source` globs alone, sorted and without
/// duplicates (GATE-093, GATE-094).
pub fn excluded_files(
    changed_files: &[String],
    classifier: &Classifier,
    spec_root: &str,
) -> Vec<String> {
    changed_files
        .iter()
        .filter(|f| classifier.excluded_by_non_source(f, spec_root))
        .cloned()
        .collect::<BTreeSet<String>>()
        .into_iter()
        .collect()
}

/// `unspecified change: <files>` when source files changed with no changed scenario and no
/// exemption. `linked` scenarios (implemented, every test passing on base) don't count as
/// changed (GATE-060).
pub fn unspecified(
    changes: &BTreeMap<String, Change>,
    linked: &BTreeSet<String>,
    changed_files: &[String],
    exemptions: &[Exemption],
    classifier: &Classifier,
    spec_root: &str,
) -> Option<String> {
    let targets = changes.iter().any(|(id, c)| {
        matches!(c, Change::Added | Change::Modified | Change::Implemented) && !linked.contains(id)
    });
    if targets || !exemptions.is_empty() {
        return None;
    }
    let impl_files: Vec<&str> = changed_files
        .iter()
        .filter(|f| classifier.is_impl_under(f, spec_root))
        .map(String::as_str)
        .collect();
    (!impl_files.is_empty()).then(|| format!("unspecified change: {}", impl_files.join(", ")))
}

/// Apply the gate rules. Pure: no git, no processes.
pub fn evaluate(input: &Input) -> GateReport {
    let mut r = GateReport {
        changes: input
            .changes
            .iter()
            .filter(|(_, c)| **c != Change::Unchanged)
            .map(|(id, c)| (id.clone(), *c))
            .collect(),
        excluded: excluded_files(&input.changed_files, &input.classifier, &input.spec_root),
        ..GateReport::default()
    };

    // Exemptions.
    let mut skip_red = false;
    for e in &input.exemptions {
        r.exemptions.push(format!("{} — {}", e.kind, e.reason));
        if e.kind == "refactor" || e.kind == "spike" {
            skip_red = true;
        }
    }
    r.failures
        .extend(exemption_failures(&input.exemptions, &input.base_branch));
    let refactor = input.exemptions.iter().any(|e| e.kind == "refactor");
    let touches_impl = input
        .changed_files
        .iter()
        .any(|f| input.classifier.is_impl_under(f, &input.spec_root));
    // GATE-029: any exemption that touches source still needs a green suite.
    let full_suite = refactor || (!input.exemptions.is_empty() && touches_impl);

    // Head suite must build.
    if let Some(run) = &input.head_run {
        if !run.success && run.results.is_empty() {
            r.failures
                .push("test suite failed to build at head".to_string());
        }
        if full_suite {
            for t in &run.results {
                if t.outcome == Outcome::Failed {
                    r.failures.push(format!("failing {}", t.path));
                }
            }
        }
    }
    for s in &input.head_build_failed {
        r.failures
            .push(format!("test suite failed to build at head ({s})"));
    }
    if full_suite {
        for path in &input.head_failing {
            r.failures.push(format!("failing {path}"));
        }
    }

    // Added / modified scenarios.
    let targets: Vec<&String> = input
        .changes
        .iter()
        .filter(|(_, c)| matches!(c, Change::Added | Change::Modified | Change::Implemented))
        .map(|(id, _)| id)
        .collect();
    // GATE-060: implemented scenarios whose tests all pass on base link existing behaviour,
    // and so cover no source change, whether or not they pass at head.
    let linked: BTreeSet<String> = targets
        .iter()
        .filter(|id| input.changes.get(**id) == Some(&Change::Implemented))
        .filter(|id| !input.keep.contains(**id))
        .filter(|id| {
            input
                .trace
                .mapped
                .iter()
                .find(|m| &&m.id == *id)
                .is_some_and(|m| {
                    let mut evidence = m.tests.iter().filter(|t| is_evidence(input, id, t));
                    evidence.clone().next().is_some()
                        && evidence.all(|t| {
                            input.base.get(&result_key(id, &t.file, &t.name)) == Some(&Red::Green)
                        })
                })
        })
        .map(|id| id.to_string())
        .collect();
    for id in &targets {
        let keep = input.keep.contains(*id);
        let Some(m) = input.trace.mapped.iter().find(|m| &&m.id == id) else {
            r.failures.push(format!("untested {id}"));
            r.rows.push(Row {
                id: id.to_string(),
                evidence: "untested".to_string(),
                tests: Vec::new(),
                failed: true,
                keep,
                linked: false,
                counterexample: None,
            });
            continue;
        };
        if input.trace.not_property.iter().any(|p| p == *id) {
            // GATE-063: a FOR ALL scenario whose tests are all example tests (trace's list).
            r.failures.extend(not_property_failures(id, &m.tests));
            r.rows.push(Row {
                id: id.to_string(),
                evidence: "not-property".to_string(),
                tests: m.tests.iter().map(|t| t.name.clone()).collect(),
                failed: true,
                keep,
                linked: false,
                counterexample: None,
            });
            continue;
        }
        let implemented = input.changes.get(*id) == Some(&Change::Implemented);
        let proof = if input.changes.get(*id) == Some(&Change::Modified) && !keep {
            proving_test(input, id, &m.tests)
        } else {
            None
        };
        let mut ok = true;
        let mut weakest: Option<Red> = None;
        let mut green_on_base = false;
        // An accepted unverifiable test: base never ran it, so nothing green stands for it.
        let mut unverified = false;
        let failures_before = r.failures.len();
        for t in &m.tests {
            let head = if is_cargo(t) {
                own_target::head_result(input, t).map(|r| r.outcome)
            } else {
                input.head_other.get(&test_key(t)).copied()
            };
            let what = label(id, &t.name);
            match head {
                Some(Outcome::Passed) => {}
                Some(Outcome::Failed) => {
                    ok = false;
                    let kind = if keep { "keep-broken" } else { "failing" };
                    r.failures.push(format!("{kind} {what}"));
                }
                _ => {
                    ok = false;
                    r.failures.push(format!("not-run {what}"));
                }
            }
            if skip_red || !is_evidence(input, id, t) {
                continue;
            }
            let key = result_key(id, &t.file, &t.name);
            let red = input.base.get(&key);
            // GATE-056/062: a test that fails to load because of a helper the change added or
            // modified but didn't overlay shows nothing about the old code, keep test or not.
            if red == Some(&Red::Compile) {
                if let Some(file) = input
                    .base_messages
                    .get(&key)
                    .and_then(|msg| missing_helper(t, msg, &input.changed_helpers))
                {
                    ok = false;
                    r.failures.push(format!(
                        "not-overlaid {what} ({file}; add it to the suite's support globs)"
                    ));
                    continue;
                }
            }
            // GATE-081/082: an untouched test of a modified scenario proven by another. A proof
            // exists only for a modified scenario without [keep].
            if let (Some(Red::Green), Some(by)) = (red, proof) {
                if input.untouched.contains(&key) {
                    r.info.push(format!(
                        "green-on-base {what} (untouched; {id} is proven by {by})"
                    ));
                    continue;
                }
            }
            match red {
                // GATE-039/040: a keep test must pass on base; failing there means the
                // scenario describes new behaviour.
                Some(Red::Green) if keep => {}
                // GATE-059: an implemented scenario's test may link existing behaviour.
                Some(Red::Green) if implemented => green_on_base = true,
                Some(Red::Assert | Red::Compile) if keep => {
                    ok = false;
                    r.failures.push(format!(
                        "keep-red-on-base {what} (it fails on base, so it describes new behaviour; drop [keep] to prove it red-on-base)"
                    ));
                }
                Some(Red::Compile) if input.assert_only.contains(&key) => {
                    ok = false;
                    r.failures.push(format!(
                        "compile-red {what} (suite requires an assertion failure on base)"
                    ));
                }
                Some(red @ (Red::Assert | Red::Compile)) => {
                    if weakest != Some(Red::Compile) {
                        weakest = Some(*red);
                    }
                }
                Some(Red::Green) => {
                    ok = false;
                    let failure = format!("green-on-base {what}");
                    r.fixes.insert(
                        failure.clone(),
                        Fix {
                            hint: green_on_base_hint(id),
                            allow: String::new(),
                        },
                    );
                    r.failures.push(failure);
                }
                Some(Red::Unverifiable) => {
                    let msg = match input.reasons.get(&key) {
                        Some(reason) => format!("unverifiable {what} ({reason})"),
                        None => format!(
                            "unverifiable {what} (inline test; move it to tests/ so it can run on base)"
                        ),
                    };
                    if input.allow_unverifiable || input.accepted.contains(&key) {
                        r.warnings.push(msg);
                        unverified = true;
                    } else {
                        ok = false;
                        r.failures.push(msg);
                    }
                }
                Some(Red::NotRun | Red::Keep | Red::Linked) | None => {
                    ok = false;
                    r.failures.push(format!("not-run-on-base {what}"));
                }
            }
        }
        if ok && keep && !skip_red && !unverified {
            weakest = Some(Red::Keep);
        }
        // Linked only when no test failed on base; a red-on-base test is the proof instead.
        if ok && green_on_base && !unverified && weakest.is_none() {
            weakest = Some(Red::Linked);
        }
        let mut row_counterexample = None;
        if ok {
            if let Some(red) = weakest {
                let counterexample = counterexample_of(input, id, &m.tests);
                row_counterexample = counterexample.as_ref().map(|c| c.input.clone());
                if let Some(c) = &counterexample {
                    r.info.push(format!(
                        "counterexample {}: {}",
                        label(id, &c.test),
                        c.input
                    ));
                }
                r.proven.push(Proven {
                    id: id.to_string(),
                    red,
                    property: input.property.contains(*id),
                    counterexample,
                });
            }
        }
        // The first failure's kind is its first word (`green-on-base AUTH-005 …`).
        let first_failure = r.failures[failures_before..]
            .first()
            .and_then(|f| f.split_whitespace().next())
            .map(str::to_string);
        let evidence = match (&first_failure, weakest) {
            (Some(kind), _) => kind.clone(),
            (None, Some(Red::Keep)) => "green:keep".to_string(),
            (None, Some(Red::Linked)) => "green:linked".to_string(),
            (None, Some(Red::Compile)) => "red:compile".to_string(),
            (None, Some(_)) => "red:assert".to_string(),
            (None, None) if unverified => "unverifiable".to_string(),
            (None, None) => "green (exempt)".to_string(),
        };
        r.rows.push(Row {
            id: id.to_string(),
            evidence,
            tests: m.tests.iter().map(|t| t.name.clone()).collect(),
            failed: !ok,
            keep,
            linked: linked.contains(*id),
            counterexample: row_counterexample,
        });
    }

    let rules = baseline_rules(
        &input.baseline,
        &input.baseline_added,
        &input.exemptions,
        &input.trace,
    );
    r.failures.extend(rules.failures);
    r.warnings.extend(rules.warnings);
    let baseline = rules.baseline;
    let accepting = allow_unverifiable_rules(&input.allow_unverifiable_added, &input.exemptions);
    r.failures.extend(accepting.failures);
    r.warnings.extend(accepting.warnings);

    // Unchanged gaps only warn; those the baseline lists are counted once (GATE-050).
    let mut known_gaps = 0;
    for g in &input.trace.gaps {
        if let Some(id) = &g.id {
            if targets.contains(&id) {
                continue;
            }
            if baseline.knows_gap(g) {
                known_gaps += 1;
            } else {
                r.warnings.push(format!("gap {id} {}", g.name));
            }
        }
    }
    if known_gaps > 0 {
        r.warnings
            .push(format!("known gaps: {known_gaps} ({BASELINE_FILE})"));
    }
    // GATE-055: stale entries only warn; `sj trace --strict` enforces the cleanup.
    for e in baseline.stale(&input.trace) {
        r.warnings.push(format!("stale {e}"));
    }

    for u in &input.unidentified {
        let f = format!("unidentified {u}");
        r.fixes.insert(
            f.clone(),
            Fix {
                hint: "give the scenario an ID in its heading; sj ids --write does it for \
                       this project's own specs"
                    .to_string(),
                allow: String::new(),
            },
        );
        r.failures.push(f);
    }
    for (failure, fix) in &input.id_clashes {
        r.fixes.insert(failure.clone(), fix.clone());
        r.failures.push(failure.clone());
    }
    if input.unidentified_known > 0 {
        r.warnings.push(if input.unidentified_known == 1 {
            "1 scenario without ID".to_string()
        } else {
            format!("{} scenarios without IDs", input.unidentified_known)
        });
    }

    for o in &rules.orphans {
        r.failures.push(format!("orphan {} {}", o.id, o.test.name));
    }

    if let Some(f) = unspecified(
        &input.changes,
        &linked,
        &input.changed_files,
        &input.exemptions,
        &input.classifier,
        &input.spec_root,
    ) {
        r.fixes.insert(
            f.clone(),
            Fix {
                hint: unspecified_hint(),
                allow: String::new(),
            },
        );
        r.failures.push(f);
    }

    r.pass = r.failures.is_empty();
    r.summary = if r.pass {
        let unverifiable = r
            .rows
            .iter()
            .filter(|row| row.evidence == "unverifiable")
            .count();
        pass_summary(&r.proven, unverifiable)
    } else {
        format!("gate: fail — {}", plural(r.failures.len(), "problem"))
    };
    r
}

/// What the trace baseline rules make of a branch, shared by the gate and `sj verify`.
#[derive(Debug, Clone, Default)]
pub struct BaselineRules {
    /// The base baseline, plus the entries a `config` exemption adopts.
    pub baseline: Baseline,
    /// `baseline-added <entry>` lines without a `config` exemption.
    pub failures: Vec<String>,
    /// `baseline-added <entry>` lines a `config` exemption adopts.
    pub warnings: Vec<String>,
    /// The orphans the effective baseline doesn't list.
    pub orphans: Vec<trace::Orphan>,
}

/// GATE-051/053/054: entries added at head count only with a `config` exemption, and
/// orphans the resulting baseline lists don't fail.
pub fn baseline_rules(
    base: &Baseline,
    added: &BTreeSet<BaselineEntry>,
    exemptions: &[Exemption],
    trace: &Report,
) -> BaselineRules {
    let mut r = BaselineRules {
        baseline: base.clone(),
        ..BaselineRules::default()
    };
    let adopt = adopts_config(exemptions);
    for e in added {
        let msg = format!("baseline-added {e}");
        if adopt {
            r.baseline.entries.insert(e.clone());
            r.warnings.push(msg);
        } else {
            r.failures.push(msg);
        }
    }
    r.orphans = trace
        .orphans
        .iter()
        .filter(|o| !r.baseline.knows_orphan(o))
        .cloned()
        .collect();
    r
}

fn adopts_config(exemptions: &[Exemption]) -> bool {
    exemptions.iter().any(|e| e.kind == "config")
}

/// What `allow_unverifiable` settings new on the branch make of it, shared by the gate and
/// `sj verify`.
#[derive(Debug, Clone, Default)]
pub struct AllowUnverifiableRules {
    /// `allow-unverifiable-added <suite>` lines without a `config` exemption.
    pub failures: Vec<String>,
    /// `allow-unverifiable-added <suite>` lines a `config` exemption honours.
    pub warnings: Vec<String>,
}

/// GATE-259/260: a suite added at head counts only with a `config` exemption.
pub fn allow_unverifiable_rules(
    added: &BTreeSet<String>,
    exemptions: &[Exemption],
) -> AllowUnverifiableRules {
    let lines = added
        .iter()
        .map(|suite| format!("allow-unverifiable-added {suite}"))
        .collect();
    let mut r = AllowUnverifiableRules::default();
    if adopts_config(exemptions) {
        r.warnings = lines;
    } else {
        r.failures = lines;
    }
    r
}

/// Whether the gate accepts an unverifiable test of this skipped suite: it has
/// `allow_unverifiable`, on the merge base too or with a `config` exemption (GATE-256/258).
fn accepts_unverifiable(
    pkg: &Package,
    suite: &Suite,
    added: &BTreeSet<String>,
    exemptions: &[Exemption],
) -> bool {
    suite.allow_unverifiable
        && (adopts_config(exemptions) || !added.contains(&suite_label(pkg, suite)))
}

/// Scenarios the gate can't prove because of a `red_on_base = "skip"` suite: a test of theirs
/// is in one that doesn't accept unverifiable, or all their tests are in one (LOOP-270..273).
pub fn unprovable_when_skipped(config: &Config, prep: &Prepared) -> BTreeSet<String> {
    prep.report
        .mapped
        .iter()
        .filter(|m| {
            // Per test: `None` when the gate runs it on base, else whether it is accepted.
            let skipped: Vec<Option<bool>> = m
                .tests
                .iter()
                .map(|t| {
                    let (pi, si) = suite_of(config, t.package.as_deref(), t.suite_index)?;
                    let (pkg, s) = (&config.packages[pi], &config.packages[pi].suites[si]);
                    (s.red_on_base == RedOnBase::Skip).then(|| {
                        accepts_unverifiable(
                            pkg,
                            s,
                            &prep.allow_unverifiable_added,
                            &prep.exemptions,
                        )
                    })
                })
                .collect();
            skipped.contains(&Some(false))
                || (!skipped.is_empty() && skipped.iter().all(Option::is_some))
        })
        .map(|m| m.id.clone())
        .collect()
}

fn suite_label(pkg: &Package, suite: &Suite) -> String {
    format!("{}:{}", pkg.path, suite.runner.as_str())
}

/// The pairs with `allow_unverifiable` at head that the merge base doesn't accept the same way:
/// head's suites of the runner have a test glob base's don't, head's accepting ones have a glob
/// no accepting base suite of the pair has, or head places a test file in an accepting suite
/// that base doesn't (GATE-261..264, GATE-295, GATE-296, GATE-298). Each side's default globs
/// come from its own `playwright.config`: the checkout at `root`, and `base_playwright`, the
/// merge base's by package path (GATE-299..303).
fn allow_unverifiable_added(
    root: &Path,
    head: &Config,
    base: Option<&Config>,
    base_playwright: &BTreeMap<String, String>,
    tests: &[testscan::TestFn],
) -> BTreeSet<String> {
    let head_text = |p: &Package| testscan::checkout_playwright_config(root, p);
    let base_text = |p: &Package| base_playwright.get(&p.path).cloned();
    // Each glob, with whether it is a default one, that of a suite without `tests`.
    let globs = |pkg: &Package,
                 text: &dyn Fn(&Package) -> Option<String>,
                 runner: Runner,
                 accepting_only: bool|
     -> BTreeSet<(bool, String)> {
        pkg.suites
            .iter()
            .filter(|s| s.runner == runner && (s.allow_unverifiable || !accepting_only))
            .flat_map(|s| {
                // One entry even for a runner with no default glob.
                let defaults = s.tests.is_empty().then(|| {
                    let found = testscan::default_globs(pkg, runner, || text(pkg));
                    (true, found.join("\n"))
                });
                s.tests.iter().map(|g| (false, g.clone())).chain(defaults)
            })
            .collect()
    };
    let base_suite = base.and_then(|c| testscan::suite_placer(c, base_text).ok());
    let mut added = BTreeSet::new();
    for pkg in &head.packages {
        for (si, s) in pkg.suites.iter().enumerate() {
            if !s.allow_unverifiable {
                continue;
            }
            let same_globs = base
                .and_then(|c| c.packages.iter().find(|p| p.path == pkg.path))
                .is_some_and(|p| {
                    [false, true].into_iter().all(|accepting| {
                        globs(pkg, &head_text, s.runner, accepting)
                            .is_subset(&globs(p, &base_text, s.runner, accepting))
                    })
                });
            let same_files = tests
                .iter()
                .filter(|t| {
                    t.package.as_deref() == Some(pkg.path.as_str()) && t.suite_index == Some(si)
                })
                .all(|t| {
                    let rel = t.file.to_string_lossy().replace('\\', "/");
                    base_suite
                        .as_ref()
                        .and_then(|place| place(&rel))
                        .is_some_and(|b| b.allow_unverifiable)
                });
            if !(same_globs && same_files) {
                added.insert(suite_label(pkg, s));
            }
        }
    }
    added
}

/// The text of each package's `playwright.config` at `rev`, by package path, for the packages
/// with a `playwright` suite that has no `tests`.
fn playwright_configs_at(
    git: &Git,
    rev: &str,
    config: &Config,
) -> Result<BTreeMap<String, String>> {
    let mut texts = BTreeMap::new();
    for pkg in &config.packages {
        if !pkg
            .suites
            .iter()
            .any(|s| s.runner == Runner::Playwright && s.tests.is_empty())
        {
            continue;
        }
        for path in crate::adopt::config_paths(&pkg.path, "playwright.config") {
            match git.show_followed(rev, &path)? {
                Followed::Missing => continue,
                Followed::Outside => {}
                Followed::File(text) => {
                    texts.insert(pkg.path.clone(), text);
                }
            }
            break;
        }
    }
    Ok(texts)
}

fn plural(n: usize, word: &str) -> String {
    if n == 1 {
        format!("{n} {word}")
    } else {
        format!("{n} {word}s")
    }
}

fn pass_summary(proven: &[Proven], unverifiable: usize) -> String {
    let also = if unverifiable > 0 {
        format!("; {unverifiable} unverifiable")
    } else {
        String::new()
    };
    if proven.is_empty() && unverifiable > 0 {
        return format!("gate: pass — no scenario proven{also}");
    }
    if proven.is_empty() {
        return "gate: pass — no changed scenarios to prove".to_string();
    }
    let n = |k: Red| proven.iter().filter(|p| p.red == k).count();
    let mut kinds = Vec::new();
    for (k, label) in [
        (Red::Assert, "red:assert"),
        (Red::Compile, "red:compile"),
        (Red::Keep, "green:keep"),
        (Red::Linked, "green:linked"),
    ] {
        if n(k) > 0 {
            kinds.push(format!("{} {label}", n(k)));
        }
    }
    let mut counts = kinds.join(", ");
    let property = proven.iter().filter(|p| p.property).count();
    if property > 0 {
        counts.push_str(&format!("; {property} property"));
    }
    format!(
        "gate: pass — {} proven ({counts}){also}",
        plural(proven.len(), "scenario")
    )
}

/// Any file under a `tests/` directory (test targets plus their helpers and data); these are
/// what gets overlaid on base.
fn is_test_support(rel: &str) -> bool {
    rel.split('/').rev().skip(1).any(|p| p == "tests")
}

/// Extensions of documentation and media files.
const DOC_EXTS: [&str; 11] = [
    "md", "mdx", "txt", "rst", "png", "jpg", "jpeg", "gif", "svg", "webp", "ico",
];

/// Root folders holding CI and agent configuration rather than product code.
const TOOL_DIRS: [&str; 10] = [
    ".github",
    ".claude",
    ".agents",
    ".agent",
    ".codex",
    ".cursor",
    ".gemini",
    ".kiro",
    ".windsurf",
    ".clinerules",
];

/// Package manifests and lockfiles, by file name.
const MANIFESTS: [&str; 12] = [
    "Cargo.toml",
    "Cargo.lock",
    "package.json",
    "package-lock.json",
    "pnpm-lock.yaml",
    "pnpm-workspace.yaml",
    "yarn.lock",
    "pyproject.toml",
    "uv.lock",
    "go.mod",
    "go.sum",
    "Gemfile.lock",
];

/// A changed file that needs a scenario or an exemption. Fail-closed: everything is
/// implementation unless it is a test, a spec, documentation or media, repository metadata,
/// or a manifest or lockfile.
pub fn is_impl_file(rel: &str, spec_root: &str) -> bool {
    let root = spec_root.trim_end_matches('/');
    if rel.strip_prefix(root).is_some_and(|r| r.starts_with('/')) {
        return false;
    }
    if rel
        .split('/')
        .any(|p| matches!(p, "tests" | "fixtures" | "target"))
    {
        return false;
    }
    // Repository metadata and tool configuration: CI, the project file, and the root agent
    // folders specjutsu's adapters write (GATE-048). Nested folders of the same name stay
    // source (GATE-049).
    if rel == crate::config::FILE {
        return false;
    }
    // What specjutsu writes for itself, which git may not ignore (GATE-095, GATE-097). At the
    // root only, like the project file (GATE-096).
    if crate::config::is_own_file(rel) {
        return false;
    }
    let top = rel.split('/').next().unwrap_or(rel);
    if rel.contains('/') && TOOL_DIRS.contains(&top) {
        return false;
    }
    let name = rel.rsplit('/').next().unwrap_or(rel);
    if matches!(name, ".gitignore" | ".gitattributes")
        || name.starts_with("LICENSE")
        || MANIFESTS.contains(&name)
    {
        return false;
    }
    let ext = name.rsplit_once('.').map(|(_, e)| e.to_ascii_lowercase());
    !ext.is_some_and(|e| DOC_EXTS.contains(&e.as_str()))
}

/// Decides which changed files need a scenario: the built-in rule, refined by the project
/// file's `non_source` list, its suites' test and support globs, and its packages' `sources`.
#[derive(Debug, Clone, Default)]
pub struct Classifier {
    spec_root: String,
    /// The `tests` and `support` globs of non-Cargo suites. A Cargo suite's `tests` covers
    /// every `.rs` file, since Rust tests can sit inline; the built-in `tests/` rule handles
    /// Cargo instead.
    never: Option<globset::GlobSet>,
    /// The project's `non_source` globs, kept apart so the gate can report what they exclude.
    non_source: Option<globset::GlobSet>,
    /// (package path, its `sources`) for packages that declare sources.
    packages: Vec<(String, globset::GlobSet)>,
    /// Every package path, to find a file's owner.
    owners: Vec<String>,
    /// With a `[shared]` table: the shared submodule's paths and `.gitmodules`.
    shared: Vec<String>,
}

fn globset(globs: &[String]) -> Result<globset::GlobSet> {
    let mut b = globset::GlobSetBuilder::new();
    for g in globs {
        b.add(
            globset::GlobBuilder::new(g)
                .literal_separator(true)
                .build()
                .with_context(|| format!("specjutsu.toml: bad glob `{g}`"))?,
        );
    }
    Ok(b.build()?)
}

impl Classifier {
    pub fn new(config: &crate::config::Config, spec_root: &str) -> Result<Classifier> {
        let mut never = Vec::new();
        for p in &config.packages {
            for s in &p.suites {
                if s.runner != crate::config::Runner::Cargo {
                    never.extend(s.tests.iter().cloned());
                }
                never.extend(s.support.iter().cloned());
            }
        }
        let mut packages = Vec::new();
        for p in config.packages.iter().filter(|p| !p.sources.is_empty()) {
            packages.push((p.path.clone(), globset(&p.sources)?));
        }
        Ok(Classifier {
            spec_root: spec_root.to_string(),
            never: Some(globset(&never)?),
            non_source: Some(globset(&config.non_source)?),
            packages,
            owners: config.packages.iter().map(|p| p.path.clone()).collect(),
            shared: config
                .shared
                .iter()
                .flat_map(|s| [s.path.clone(), ".gitmodules".to_string()])
                .collect(),
        })
    }

    /// The built-in rule alone, for a repository without a project file (whose default
    /// package `sources` are a guess, not a declaration).
    pub fn builtin(spec_root: &str) -> Classifier {
        Classifier {
            spec_root: spec_root.to_string(),
            ..Classifier::default()
        }
    }

    /// Whether `rel` (repository-relative, forward slashes) needs a scenario or an exemption.
    pub fn is_impl(&self, rel: &str) -> bool {
        self.is_impl_under(rel, &self.spec_root)
    }

    fn is_impl_under(&self, rel: &str, spec_root: &str) -> bool {
        !self.matches_non_source(rel) && self.is_impl_ignoring_non_source(rel, spec_root)
    }

    /// Whether `rel` is left out by the project's `non_source` globs alone: it would
    /// otherwise be an implementation file under the built-in rule, suite globs and package
    /// `sources` (GATE-093, GATE-094).
    pub fn excluded_by_non_source(&self, rel: &str, spec_root: &str) -> bool {
        self.matches_non_source(rel) && self.is_impl_ignoring_non_source(rel, spec_root)
    }

    fn matches_non_source(&self, rel: &str) -> bool {
        self.non_source.as_ref().is_some_and(|g| g.is_match(rel))
    }

    /// `is_impl_under`, ignoring `non_source`.
    fn is_impl_ignoring_non_source(&self, rel: &str, spec_root: &str) -> bool {
        if !is_impl_file(rel, spec_root)
            || self.never.as_ref().is_some_and(|g| g.is_match(rel))
            || self.shared.iter().any(|s| s == rel)
        {
            return false;
        }
        let owns =
            |pkg: &str| pkg == "." || rel.strip_prefix(pkg).is_some_and(|r| r.starts_with('/'));
        let owner = self.owners.iter().filter(|p| owns(p)).max_by_key(|p| {
            if *p == "." {
                0
            } else {
                p.len() + 1
            }
        });
        match owner.and_then(|o| self.packages.iter().find(|(p, _)| p == o)) {
            Some((_, sources)) => sources.is_match(rel),
            None => true,
        }
    }
}

/// What the gate and `sj verify` both work from: the merge-base, the scenario classification,
/// the trace, changed files and exemptions.
pub struct Prepared {
    pub mb: String,
    /// Spec root relative to the repository root, forward slashes.
    pub spec_root: String,
    pub classifier: Classifier,
    pub changes: BTreeMap<String, Change>,
    /// The scenarios waiting for their code on the merge base that head still has, as `Added` or
    /// `Modified` (GATE-246). `changes` has them so only once the branch takes them on.
    pub waiting: BTreeMap<String, Change>,
    /// The IDs of `waiting` the branch hasn't taken on.
    pub untaken: BTreeSet<String>,
    pub unidentified: Vec<String>,
    pub unidentified_known: usize,
    pub scan: testscan::Scan,
    pub report: Report,
    pub changed_files: Vec<String>,
    pub exemptions: Vec<Exemption>,
    /// The trace baseline on the merge base; empty when base has none.
    pub baseline: Baseline,
    /// Entries of the head baseline that the base baseline doesn't list.
    pub baseline_added: BTreeSet<BaselineEntry>,
    /// Suites (`<package>:<runner>`) whose `allow_unverifiable` the merge base doesn't accept
    /// the same way; honoured only with a `config` exemption (GATE-259/260).
    pub allow_unverifiable_added: BTreeSet<String>,
    /// IDs of `[keep]` scenarios at head, by the change's version of each (GATE-039), including
    /// those a change archived since the merge base marks (GATE-079).
    pub keep: BTreeSet<String>,
    /// IDs of FOR ALL scenarios at head, by the change's version of each (GATE-063).
    pub property: BTreeSet<String>,
    /// The keys of modified scenarios' tests that are untouched since base (GATE-081/082).
    pub untouched: BTreeSet<TestKey>,
    /// IDs the branch adds that the base tip uses for another scenario, and IDs defined twice
    /// at head, with their fixes (GATE-099/100/101).
    pub id_clashes: Vec<(String, Fix)>,
    /// Folder names in `changes/archive/` on the merge base (GATE-191).
    pub base_archived: BTreeSet<String>,
    /// Each change open on the merge base with its `approval` file's text (GATE-193).
    pub base_approvals: BTreeMap<String, String>,
    /// Each change open on the merge base whose `tasks.md` there is finished (GATE-196).
    pub base_finished: BTreeSet<String>,
}

/// Gather the gate's inputs against the merge-base of `base` and `HEAD`, without running tests.
pub fn prepare(root: &Path, spec_root_rel: &Path, config: &Config, base: &str) -> Result<Prepared> {
    let git = Git::new(root);
    let base_sha = git.resolve(base)?;
    let head_sha = git.resolve("HEAD")?;
    let mb = git.merge_base(&base_sha, &head_sha)?;
    let spec_root = spec_root_rel.to_string_lossy().replace('\\', "/");
    // Package sources are a declaration only when the project file exists (GATE-035).
    let mut classifier = if root.join(crate::config::FILE).is_file() {
        Classifier::new(config, &spec_root)?
    } else {
        Classifier::builtin(&spec_root)
    };

    // Classification: base from git objects, head from the working tree.
    let mut base_fps = Vec::new();
    let mut base_texts: BTreeSet<String> = BTreeSet::new();
    // Texts of base scenarios without an ID: gaining one is not a change (GATE-036).
    let mut base_unidentified: BTreeSet<String> = BTreeSet::new();
    let base_tree = git.tree(&mb)?;
    let mut base_paths = base_tree.paths();
    let base_root = base_spec_root(&base_tree, &spec_root, &base_paths)?;
    // The baseline as it is on the merge base, never the head copy (GATE-050/051).
    let baseline_path = under_root(&base_root, BASELINE_FILE);
    let baseline = if base_paths.contains(&baseline_path) {
        let text = base_tree.show(&baseline_path)?;
        Baseline::parse(&text).with_context(|| format!("{baseline_path} on {base}"))?
    } else {
        Baseline::default()
    };
    // Head's order: `specs/` first, then the open changes, so the last copy of a scenario,
    // which `classify` keeps, is the open change's on both sides (GATE-045).
    let specs_dir = under_root(&base_root, "specs/");
    // By path components, as `discover_spec_files` sorts: change `x` before `x-y`.
    base_paths.sort_by_key(|p| (!p.starts_with(&specs_dir), PathBuf::from(p)));
    let mut base_specs = Vec::new();
    for path in &base_paths {
        if spec::is_spec_path(path, &base_root) {
            base_specs.push((path.clone(), base_tree.show(path)?));
        }
    }
    let local_specs = base_specs.len();
    let loaded = spec::load_with_shared(root, &root.join(spec_root_rel), config)?;
    // Whether the merge base has no `[shared]` table: then nothing shared counts as new.
    let mut adopting = false;
    if let Some(head) = &loaded.specs {
        match shared::read(root, &base_tree, &mb, head)? {
            Some(base) => {
                // The old path of a moved submodule; a file there now is source.
                if !root.join(&base.path).is_file() {
                    classifier.shared.push(base.path);
                }
                base_specs.extend(base.specs);
            }
            None => adopting = true,
        }
    }
    // The IDs of the merge base's own specs, for the clash check.
    let mut mb_ids: BTreeSet<String> = BTreeSet::new();
    for (i, (path, content)) in base_specs.iter().enumerate() {
        let fps = spec::fingerprints(content);
        if i < local_specs {
            mb_ids.extend(fps.iter().map(|f| f.id.clone()));
        }
        base_fps.extend(fps);
        for (s, t) in spec::scenario_texts(Path::new(path), content) {
            if s.id.is_none() {
                base_unidentified.insert(t.clone());
            }
            base_texts.insert(t);
        }
    }
    // A base config that is missing or unreadable honours nothing (GATE-264).
    let base_config = base_tree
        .show(crate::config::FILE)
        .ok()
        .and_then(|text| Config::parse(&text).ok());
    let head_spec_root = root.join(spec_root_rel);
    let head_baseline_path = head_spec_root.join(BASELINE_FILE);
    let baseline_added = if head_baseline_path.is_file() {
        let text = std::fs::read_to_string(&head_baseline_path)?;
        Baseline::parse(&text)
            .with_context(|| head_baseline_path.display().to_string())?
            .entries
            .difference(&baseline.entries)
            .cloned()
            .collect()
    } else {
        BTreeSet::new()
    };
    let archived_keep = archived_keep(&head_spec_root, &base_root, &base_paths)?;
    let archive_dir = under_root(&base_root, "changes/archive/");
    let base_archived: BTreeSet<String> = base_paths
        .iter()
        .filter_map(|p| p.strip_prefix(&archive_dir)?.split_once('/'))
        .map(|(name, _)| name.to_string())
        .collect();
    let changes_dir = under_root(&base_root, "changes/");
    let mut base_approvals = BTreeMap::new();
    let mut base_finished = BTreeSet::new();
    let mut base_tasks = BTreeMap::new();
    for path in &base_paths {
        let Some((name, file)) = path
            .strip_prefix(&changes_dir)
            .and_then(|p| p.split_once('/'))
        else {
            continue;
        };
        match file {
            _ if name == "archive" => {}
            "approval" => {
                base_approvals.insert(name.to_string(), base_tree.show(path)?);
            }
            "tasks.md" => {
                let tasks = crate::authoring::tasks_in(&base_tree.show(path)?);
                if crate::authoring::is_finished(&tasks) {
                    base_finished.insert(name.to_string());
                }
                base_tasks.insert(name.to_string(), tasks);
            }
            _ => {}
        }
    }
    let head_specs = head_spec_root.join("specs");
    let mut head_fps = Vec::new();
    // Scenarios without an ID: new text fails, text already on base only counts (GATE-024/025).
    let mut unidentified = Vec::new();
    let mut unidentified_known = 0;
    // Each ID's scenario texts at head (specs/ and open changes), for the clash check.
    let mut head_ids: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    // In discovery order, as the base side reads them; a file's scenarios are adjacent.
    let mut shared_files: Vec<&PathBuf> = loaded.shared.iter().map(|s| &s.file).collect();
    shared_files.dedup();
    let local_files = spec::discover_spec_files(&head_spec_root)?;
    for (file, is_shared) in local_files
        .iter()
        .map(|f| (f, false))
        .chain(shared_files.into_iter().map(|f| (f, true)))
    {
        let content = std::fs::read_to_string(file)?;
        let mut fps = spec::fingerprints(&content);
        // GATE-079: archiving took the marker off; an open change's copy is read as it is.
        if file.starts_with(&head_specs) {
            for f in &mut fps {
                if let Some(a) = archived_keep
                    .iter()
                    .find(|a| a.id == f.id && drops_keep(a, f))
                {
                    *f = a.clone();
                }
            }
        }
        if is_shared && adopting {
            // Every copy, so base's last one is head's, as `classify` compares them.
            base_fps.extend(fps.iter().filter(|f| !mb_ids.contains(&f.id)).cloned());
            let texts = spec::scenario_texts(file, &content);
            base_texts.extend(texts.into_iter().map(|(_, t)| t));
        }
        head_fps.extend(fps);
        for (s, text) in spec::scenario_texts(file, &content) {
            if let Some(id) = s.id {
                // Commands that write IDs use the local root only.
                if !is_shared {
                    head_ids.entry(id).or_default().insert(text);
                }
                continue;
            }
            if base_texts.contains(&text) {
                unidentified_known += 1;
            } else {
                let rel = file
                    .strip_prefix(root)
                    .unwrap_or(file)
                    .to_string_lossy()
                    .replace('\\', "/");
                unidentified.push(format!("{} ({rel}:{})", s.name, s.line));
            }
        }
    }
    // Added by the branch: at head, not at the merge-base (GATE-099/100).
    head_ids.retain(|id, _| !mb_ids.contains(id.as_str()));
    // The clash rules `sj ids rebase` shares, so the two can't disagree (GATE-099..103).
    let shared_root = loaded.specs.as_ref().map(|s| root.join(&s.spec_root));
    let clashes = crate::ids::clash::find(
        &git,
        &base_sha,
        &spec_root,
        &head_spec_root,
        shared_root.as_deref(),
        &head_ids,
    )?;
    let changes_folder = head_spec_root.join("changes");
    let id_clashes = id_clash_failures(root, base, &clashes, &changes_folder, shared_root);
    let mut changes = classify(&base_fps, &head_fps);
    // GATE-036: an added ID whose text (last occurrence, as `classify`) existed without an ID.
    let head_text: BTreeMap<&str, &str> = head_fps
        .iter()
        .map(|f| (f.id.as_str(), f.text.as_str()))
        .collect();
    for (id, c) in changes.iter_mut() {
        if *c == Change::Added
            && head_text
                .get(id.as_str())
                .is_some_and(|t| base_unidentified.contains(*t))
        {
            *c = Change::Unchanged;
        }
    }

    // Judged by each ID's last copy, as `classify`.
    let keep = head_fps
        .iter()
        .map(|f| (&f.id, f.keep))
        .collect::<BTreeMap<_, _>>()
        .into_iter()
        .filter(|(_, keep)| *keep)
        .map(|(id, _)| id.clone())
        .collect();

    let scenarios = loaded.scenarios();
    let scan = testscan::scan_project(root, config)?;
    let base_playwright = match &base_config {
        Some(c) => playwright_configs_at(&git, &mb, c)?,
        None => BTreeMap::new(),
    };
    let allow_unverifiable_added = allow_unverifiable_added(
        root,
        config,
        base_config.as_ref(),
        &base_playwright,
        &scan.tests,
    );
    let report = trace::build_report_knowing(&scenarios, &loaded.unowned, &scan.tests);
    let property = spec::property_ids(&scenarios);

    // GATE-023: unchanged scenarios that gain their first test are in scope.
    let base_mapped = base_mapped_tests(&base_tree, root, config, &base_specs)?;
    for m in &report.mapped {
        if let Some(c) = changes.get_mut(&m.id) {
            if *c == Change::Unchanged && !base_mapped.contains_key(&m.id) {
                *c = Change::Implemented;
            }
        }
    }
    // GATE-246: a scenario merged ahead of its code is added or modified once taken on. So is
    // one no task named there, once a task is ticked or its change archived (GATE-278).
    // The IDs the branch gave their text: one that had it anywhere on the merge base, shared
    // specs included, is not what a scenario without an ID there got (GATE-249).
    let had: BTreeSet<(&str, &str)> = base_fps
        .iter()
        .map(|f| (f.id.as_str(), f.text.as_str()))
        .collect();
    let mut given = head_text.clone();
    given.retain(|id, text| !had.contains(&(*id, *text)));
    let mut unfinished =
        waiting::on_base(&base_root, &base_specs[..local_specs], &base_tasks, &given);
    unfinished.retain(|id, _| changes.get(id).is_some_and(|c| *c != Change::Removed));
    let taken_on = waiting::Head {
        root,
        spec_root: &head_spec_root,
        base_archived: &base_archived,
        report: &report,
        tests: &scan.tests,
        base_mapped: &base_mapped,
    }
    .taken_on(&unfinished)?;
    for id in &taken_on {
        changes.insert(id.clone(), unfinished[id].change);
    }
    let waiting: BTreeMap<_, _> = unfinished
        .into_iter()
        .filter(|(_, w)| w.is_waiting())
        .map(|(id, w)| (id, w.change))
        .collect();
    let untaken = waiting
        .keys()
        .filter(|id| !taken_on.contains(*id))
        .cloned()
        .collect();
    let untouched = untouched_tests(root, &changes, &report, &scan.tests, &base_mapped)?;
    let mut changed_files = git.changed_files(&mb)?;
    // GATE-044: files leaving the base spec root are spec files, not source.
    if base_root != spec_root {
        let old = format!("{}/", base_root.trim_end_matches('/'));
        changed_files.retain(|f| !f.starts_with(&old));
    }

    // Exemptions: proposals of touched change folders, then commit trailers.
    let mut exemptions = Vec::new();
    // An archived folder counts only when the branch touched it (GATE-176, GATE-177).
    let touched: BTreeSet<Vec<&str>> = changed_files
        .iter()
        .filter_map(|f| f.strip_prefix(&format!("{spec_root}/changes/")))
        .filter_map(|rest| {
            let mut parts = rest.split('/');
            match (parts.next()?, parts.next()?, parts.next()) {
                ("archive", dir, Some(_)) => Some(vec!["archive", dir]),
                ("archive", ..) => None,
                (c, _, _) => Some(vec![c]),
            }
        })
        .collect();
    for folder in touched {
        let proposal = folder
            .iter()
            .fold(head_spec_root.join("changes"), |p, part| p.join(part))
            .join("proposal.md");
        if let Ok(text) = std::fs::read_to_string(proposal) {
            exemptions.extend(parse_exemptions(&text, "Exempt:"));
        }
    }
    for c in git.log(&format!("{mb}..{head_sha}"))? {
        exemptions.extend(parse_exemptions(&c.body, "Specjutsu-Exempt:"));
    }
    Ok(Prepared {
        mb,
        spec_root,
        classifier,
        changes,
        waiting,
        untaken,
        unidentified,
        unidentified_known,
        scan,
        report,
        changed_files,
        exemptions,
        baseline,
        baseline_added,
        allow_unverifiable_added,
        keep,
        property,
        untouched,
        id_clashes,
        base_archived,
        base_approvals,
        base_finished,
    })
}

/// `id-taken <ID> (<base>: <file>:<line> <name>)` for each ID the branch adds that the base tip
/// uses for a scenario with other text (GATE-099/100/102).
fn taken_failures(base: &str, clashes: &crate::ids::clash::Clashes) -> Vec<(String, String)> {
    clashes
        .taken
        .iter()
        .map(|id| {
            let t = &clashes.tip[id][0];
            let failure = format!("id-taken {id} ({base}: {}:{} {})", t.file, t.line, t.name);
            (id.clone(), failure)
        })
        .collect()
}

/// `duplicate-id <ID> (<file>:<line> and <file>:<line>)` for each ID defined twice at head
/// (GATE-101).
fn head_duplicates(root: &Path, clashes: &crate::ids::clash::Clashes) -> Vec<(String, String)> {
    let rel = |p: &Path| {
        p.strip_prefix(root)
            .unwrap_or(p)
            .to_string_lossy()
            .replace('\\', "/")
    };
    clashes
        .duplicates
        .iter()
        .map(|d| {
            let failure = format!(
                "duplicate-id {} ({}:{} and {}:{})",
                d.id,
                rel(&d.first.0),
                d.first.1,
                rel(&d.second.0),
                d.second.1
            );
            (d.id.clone(), failure)
        })
        .collect()
}

/// The id-taken and duplicate-id failures, each with a fix naming the ID `sj ids rebase --base
/// <base>` gives it: numbers are taken in the order of the clashing IDs, as the rebase takes
/// them, so several clashes get distinct IDs (GATE-099, GATE-103, GATE-186). A local reuse of a
/// shared ID that the rebase leaves alone, outside the open changes under `changes_dir` or with
/// text the base tip has under that ID, is told to take another ID (IDS-066).
fn id_clash_failures(
    root: &Path,
    base: &str,
    clashes: &crate::ids::clash::Clashes,
    changes_dir: &Path,
    shared_root: Option<PathBuf>,
) -> Vec<(String, Fix)> {
    let mut found = taken_failures(base, clashes);
    let taken = found.len();
    found.extend(head_duplicates(root, clashes));
    // Whether each of `found` must be renumbered by hand, in the order of `found`.
    let by_hand: Vec<bool> = std::iter::repeat(false)
        .take(taken)
        .chain(clashes.duplicates.iter().map(|d| {
            shared_root
                .as_ref()
                .is_some_and(|s| d.second.0.starts_with(s))
                && (!d.first.0.starts_with(changes_dir) || on_tip(clashes, &d.id, &d.first))
        }))
        .collect();
    let mut order: Vec<usize> = (0..found.len()).collect();
    order.sort_by(|a, b| found[*a].0.cmp(&found[*b].0));
    let mut highest = clashes.highest.clone();
    let mut next = vec![None; found.len()];
    for i in order {
        next[i] = crate::ids::clash::take_next(&found[i].0, &mut highest);
    }
    found
        .into_iter()
        .zip(next)
        .zip(by_hand)
        .map(|(((id, failure), to), by_hand)| {
            let fix = if by_hand {
                reuse_fix(&id, to.as_deref())
            } else {
                renumber_fix(&id, to.as_deref(), base)
            };
            (failure, fix)
        })
        .collect()
}

/// Whether the base tip has, under `id`, the text of the scenario at `at` (file, line).
fn on_tip(clashes: &crate::ids::clash::Clashes, id: &str, at: &(PathBuf, usize)) -> bool {
    std::fs::read_to_string(&at.0).is_ok_and(|content| {
        crate::spec::scenario_texts(&at.0, &content)
            .into_iter()
            .any(|(s, text)| s.line == at.1 && clashes.tip_has(id, &text))
    })
}

/// The shared specs have `id`, so the local scenario takes `to` (IDS-066).
fn reuse_fix(id: &str, to: Option<&str>) -> Fix {
    let such_as = to.map(|to| format!(", such as {to}")).unwrap_or_default();
    Fix {
        hint: format!(
            "the shared specs have {id}: give the local scenario another ID{such_as}, \
             and change its test links"
        ),
        allow: String::new(),
    }
}

/// Renumber `id` to `to` with `sj ids rebase` (GATE-099).
fn renumber_fix(id: &str, to: Option<&str>, base: &str) -> Fix {
    let hint = match to {
        Some(to) => format!("renumber {id} to {to}: run sj ids rebase --base {base}"),
        None => format!("renumber {id}: run sj ids rebase --base {base}"),
    };
    Fix {
        hint,
        allow: String::new(),
    }
}

pub struct Options {
    pub root: PathBuf,
    /// Spec root relative to `root`.
    pub spec_root: PathBuf,
    pub base: String,
    pub allow_unverifiable: bool,
}

/// Gather inputs from git and the runners (including red-on-base), then evaluate.
pub fn run(opts: &Options) -> Result<GateReport> {
    let root = &opts.root;
    let config = crate::config::load(root)?;
    // GATE-026: never pass a repository the gate cannot test.
    if config.packages.iter().all(|p| p.suites.is_empty()) {
        anyhow::bail!(
            "no test suite configured in {} (supported runners: {}); \
             run `sj adopt` to write {}",
            root.display(),
            Runner::ALL.map(Runner::as_str).join(", "),
            crate::config::FILE
        );
    }
    let has_cargo = config
        .packages
        .iter()
        .any(|p| p.suites.iter().any(|s| s.runner == Runner::Cargo));
    let git = Git::new(root);
    let Prepared {
        mb,
        spec_root,
        classifier,
        changes,
        unidentified,
        unidentified_known,
        scan,
        report,
        changed_files,
        exemptions,
        baseline,
        baseline_added,
        allow_unverifiable_added,
        keep,
        property,
        untouched,
        id_clashes,
        base_archived,
        base_approvals,
        base_finished,
        waiting: _,
        untaken: _,
    } = prepare(root, &opts.spec_root, &config, &opts.base)?;

    let targets: Vec<&String> = changes
        .iter()
        .filter(|(_, c)| matches!(c, Change::Added | Change::Modified | Change::Implemented))
        .map(|(id, _)| id)
        .collect();
    let refactor = exemptions.iter().any(|e| e.kind == "refactor");
    let skip_red = refactor || exemptions.iter().any(|e| e.kind == "spike");
    let touches_impl = changed_files.iter().any(|f| classifier.is_impl(f));
    let full_suite = refactor || (!exemptions.is_empty() && touches_impl);
    let need_head = !targets.is_empty() || full_suite;
    // Whether red-on-base runs: only then can the gate record proof.
    let red_runs = !skip_red && !targets.is_empty();
    // LEDGER-016: the tree the head tests run on, hashed before they run, and only when
    // `red_runs`.
    let head_tree = red_runs.then(|| git.worktree_tree_hash());

    // Target tests, by the suite that runs them: (package index, suite index) → (ID, test).
    let mut by_suite: BTreeMap<(usize, usize), Vec<(String, testscan::TestFn)>> = BTreeMap::new();
    let mut cargo_jobs: Vec<(String, String, String)> = Vec::new();
    // Cargo target tests in a `red_on_base = "skip"` suite, and its reason (GATE-276).
    let mut cargo_skipped: Vec<(TestKey, String)> = Vec::new();
    // Target tests in a `red_on_base = "assert"` suite (GATE-061).
    let mut assert_only = BTreeSet::new();
    let rel = |p: &Path| -> String {
        p.strip_prefix(root)
            .unwrap_or(p)
            .to_string_lossy()
            .replace('\\', "/")
    };
    for m in report.mapped.iter().filter(|m| targets.contains(&&m.id)) {
        for t in &m.tests {
            if is_cargo(t) {
                let key = result_key(&m.id, &t.file, &t.name);
                if let Some((pi, si)) = suite_of(&config, t.package.as_deref(), t.suite_index) {
                    let s = &config.packages[pi].suites[si];
                    match s.red_on_base {
                        RedOnBase::Skip => {
                            cargo_skipped.push((key, s.reason.clone().unwrap_or_default()));
                            continue;
                        }
                        RedOnBase::Assert => {
                            assert_only.insert(key);
                        }
                        RedOnBase::Run => {}
                    }
                }
                cargo_jobs.push((m.id.clone(), t.name.clone(), rel(&t.file)));
                continue;
            }
            let Some(at) = suite_of(&config, t.package.as_deref(), t.suite_index) else {
                continue;
            };
            if let Some(full) = scan
                .tests
                .iter()
                .find(|x| x.file == t.file && x.name == t.name)
            {
                by_suite
                    .entry(at)
                    .or_default()
                    .push((m.id.clone(), full.clone()));
            }
        }
    }
    let traced_in = |(pi, si): (usize, usize)| -> Vec<testscan::TestFn> {
        let pkg = &config.packages[pi];
        scan.tests
            .iter()
            .filter(|t| {
                t.package.as_deref() == Some(pkg.path.as_str()) && t.suite_index == Some(si)
            })
            .cloned()
            .collect()
    };

    // Head runs.
    let head_run = if need_head && has_cargo {
        let args = ["--workspace", "--no-fail-fast"];
        Some(cargo_test(root, &args, None, &config.cargo_env())?)
    } else {
        None
    };
    let head_own = match &head_run {
        Some(run) => own_target::run(
            root,
            &config.cargo_env(),
            &report.mapped,
            &targets,
            &scan.tests,
            run,
        )?,
        None => BTreeMap::new(),
    };
    let mut head_other = BTreeMap::new();
    let mut head_failing = Vec::new();
    let mut head_build_failed = Vec::new();
    // Each non-Cargo test's path as `sj test` records it, keyed like `head_other`.
    let mut head_paths = BTreeMap::new();
    if need_head {
        for (pi, pkg) in config.packages.iter().enumerate() {
            for (si, s) in pkg.suites.iter().enumerate() {
                if s.runner == Runner::Cargo {
                    continue;
                }
                let pick = if full_suite {
                    Pick::All
                } else if let Some(jobs) = by_suite.get(&(pi, si)) {
                    Pick::Tests(jobs.iter().map(|(_, t)| t.clone()).collect())
                } else {
                    continue;
                };
                let traced = traced_in((pi, si));
                let res = suite::run_suite(root, &config, pkg, s, &traced, &pick)?;
                if res.no_report {
                    head_build_failed.push(format!("{}:{}", pkg.path, s.runner.as_str()));
                    continue;
                }
                for j in res.joined {
                    let outcome = match j.outcome {
                        JoinedOutcome::Passed => Outcome::Passed,
                        JoinedOutcome::Failed | JoinedOutcome::BuildFailed => Outcome::Failed,
                        JoinedOutcome::Skipped => Outcome::Ignored,
                    };
                    if outcome == Outcome::Failed {
                        head_failing.push(j.path.clone());
                    }
                    if let Some(i) = j.test {
                        let t = &traced[i];
                        let key = (t.file.to_string_lossy().replace('\\', "/"), t.name.clone());
                        head_paths.insert(key.clone(), j.path.clone());
                        head_other.insert(key, outcome);
                    }
                }
            }
        }
    }

    // Red-on-base.
    let mut base = BTreeMap::new();
    let mut base_messages = BTreeMap::new();
    let mut changed_helpers = Vec::new();
    let mut reasons = BTreeMap::new();
    let mut accepted = BTreeSet::new();
    // (ID, name) of each skipped suite's test that isn't accepted: it refuses a same-named
    // accepted one (GATE-258). A test run on base has its own key, so is never in `accepted`.
    let mut refused = BTreeSet::new();
    if red_runs {
        for (id, name, file) in &cargo_jobs {
            if cargo_target(root, file).is_none() {
                base.insert(result_key(id, file, name), Red::Unverifiable);
            }
        }
        // `allow_unverifiable` is refused on cargo suites, so none of these is accepted.
        for (key, reason) in cargo_skipped {
            base.insert(key.clone(), Red::Unverifiable);
            reasons.insert(key.clone(), reason);
            refused.insert((key.0, key.2));
        }
        let mut suite_jobs = Vec::new();
        for (&(pi, si), jobs) in &by_suite {
            let s = &config.packages[pi].suites[si];
            if s.red_on_base == RedOnBase::Skip {
                for (id, t) in jobs {
                    let key = result_key(id, &t.file, &t.name);
                    base.insert(key.clone(), Red::Unverifiable);
                    reasons.insert(key.clone(), s.reason.clone().unwrap_or_default());
                    if accepts_unverifiable(
                        &config.packages[pi],
                        s,
                        &allow_unverifiable_added,
                        &exemptions,
                    ) {
                        accepted.insert(key);
                    } else {
                        refused.insert((key.0, key.2));
                    }
                }
            } else {
                if s.red_on_base == RedOnBase::Assert {
                    assert_only.extend(jobs.iter().map(|(id, t)| result_key(id, &t.file, &t.name)));
                }
                suite_jobs.push(SuiteJob {
                    at: (pi, si),
                    traced: traced_in((pi, si)),
                    jobs: jobs.clone(),
                });
            }
        }
        let overlay_globs = {
            let mut g = Vec::new();
            for p in &config.packages {
                for s in &p.suites {
                    if s.runner != Runner::Cargo {
                        g.extend(s.tests.iter().cloned());
                    }
                    g.extend(s.support.iter().cloned());
                }
            }
            globset(&g)?
        };
        let overlay: Vec<&String> = changed_files
            .iter()
            .filter(|f| {
                (is_test_support(f) || overlay_globs.is_match(f.as_str())) && root.join(f).is_file()
            })
            .collect();
        // GATE-056/062: helpers the change added or modified that weren't overlaid.
        changed_helpers = changed_files
            .iter()
            .filter(|f| {
                f.rsplit_once('/')
                    .is_some_and(|(dir, _)| dir.split('/').any(crate::config::is_helper_dir))
                    && !overlay.contains(f)
                    && root.join(f).is_file()
            })
            .cloned()
            .collect();
        let verifiable: Vec<&(String, String, String)> = cargo_jobs
            .iter()
            .filter(|(_, _, f)| cargo_target(root, f).is_some())
            .collect();
        if !verifiable.is_empty() || !suite_jobs.is_empty() {
            let (results, messages, why) =
                run_on_base(&git, root, &config, &mb, &overlay, &verifiable, &suite_jobs)?;
            base.extend(results);
            reasons.extend(why);
            base_messages = messages;
        }
    }
    accepted.retain(|(id, _, name)| !refused.contains(&(id.clone(), name.clone())));

    let input = Input {
        changes,
        trace: report,
        changed_files,
        exemptions,
        base_branch: opts.base.clone(),
        head_run,
        base,
        allow_unverifiable: opts.allow_unverifiable,
        accepted,
        allow_unverifiable_added,
        spec_root,
        unidentified,
        unidentified_known,
        classifier,
        head_other,
        head_own,
        head_failing,
        head_build_failed,
        reasons,
        assert_only,
        keep,
        property,
        baseline,
        baseline_added,
        base_messages,
        changed_helpers,
        untouched,
        id_clashes,
    };
    let mut gate = evaluate(&input);
    if red_runs {
        let targets: Vec<String> = input
            .changes
            .iter()
            .filter(|(_, c)| matches!(c, Change::Added | Change::Modified | Change::Implemented))
            .map(|(id, _)| id.clone())
            .collect();
        test_drift::check(&mut gate, root, &config, &mb, &opts.spec_root, &targets)?;
    }
    // AUDIT-013: the audit's test checks (never the registry ones) over the same range.
    let audit = crate::audit::run(&crate::audit::Options {
        root: root.to_path_buf(),
        base: opts.base.clone(),
        registry: false,
    })?;
    merge_audit(&mut gate, &audit);
    // DRIFT-010/011: spec drift, failing only with `[drift] fail = true`.
    let drift = crate::drift::run(&crate::drift::Options {
        root: root.to_path_buf(),
        spec_root: opts.spec_root.clone(),
        base: opts.base.clone(),
    })?;
    merge_drift(&mut gate, &drift);
    // GATE-190, GATE-192: every change open at head, checked against its approval as verify does;
    // GATE-191: and every change the branch archived; GATE-193: re-approvals are listed.
    merge_approval(
        &mut gate,
        &root.join(&opts.spec_root),
        &base_archived,
        &base_approvals,
        config.mode,
    )?;
    // GATE-194..197: a change the branch finished but left open.
    merge_unarchived(
        &mut gate,
        &root.join(&opts.spec_root),
        &base_finished,
        config.mode,
        config.gate_unarchived,
        config.uses_openspec_cli(root),
    )?;
    // GATE-265: a scenario of an open change that no task names.
    merge_uncovered(
        &mut gate,
        root,
        &input.spec_root,
        config.mode,
        config.gate_uncovered,
    )?;
    // LEDGER-019: a proof that can't be written is a warning; the gate's result stands.
    if let Err(e) = record_proof(
        root,
        &git,
        &mb,
        head_tree,
        &input,
        &gate.proven,
        &head_paths,
    ) {
        gate.warnings.push(format!("proof not recorded: {e:#}"));
    }
    Ok(gate)
}

/// Append the red-on-base proof of each scenario proven `red:assert` or `red:compile` to the
/// ledger: a red record per test that was red on base, on the merge-base's tree, then a passed
/// record per test that passed at head, on `head_tree` (LEDGER-016). Nothing is recorded
/// without a default branch, when `mb` is older than the branch point (LEDGER-018), or when git
/// doesn't ignore the ledger (LEDGER-020).
fn record_proof(
    root: &Path,
    git: &Git,
    mb: &str,
    head_tree: Option<Result<String>>,
    input: &Input,
    proven: &[Proven],
    head_paths: &BTreeMap<(String, String), String>,
) -> Result<()> {
    use crate::ledger::{self, LedgerResult, Record};
    let ids: BTreeSet<&str> = proven
        .iter()
        .filter(|p| matches!(p.red, Red::Assert | Red::Compile))
        .map(|p| p.id.as_str())
        .collect();
    if ids.is_empty() {
        return Ok(());
    }
    // Hashed exactly when red-on-base ran (`red_runs`), so present for every red proof.
    let Some(head_tree) = head_tree else {
        return Ok(());
    };
    let Some(default) = crate::agent_loop::default_base(root, None) else {
        return Ok(());
    };
    let branch_point = git.merge_base(&git.resolve(&default)?, &git.resolve("HEAD")?)?;
    if branch_point != mb && !git.is_ancestor(&branch_point, mb)? {
        return Ok(());
    }
    // LEDGER-020: never leave a file in the head checkout that git would show.
    if !git.is_ignored(".specjutsu/ledger/runs.jsonl")? {
        return Ok(());
    }
    let base_tree = git.run(&["rev-parse", &format!("{mb}^{{tree}}")])?;
    let base_tree = base_tree.trim();
    let head_tree = head_tree?;
    let ts = ledger::now_ms();
    let run = format!("{ts}-{}", std::process::id());
    let record = |test: &str, id: &str, result, tree: &str, base: Option<&str>| Record {
        v: ledger::FORMAT,
        run: run.clone(),
        ts,
        tree: tree.to_string(),
        test: test.to_string(),
        ids: vec![id.to_string()],
        result,
        counterexample: None,
        ms: None,
        base: base.map(str::to_string),
        whole: None,
    };
    let (mut red, mut passed) = (Vec::new(), Vec::new());
    for m in input
        .trace
        .mapped
        .iter()
        .filter(|m| ids.contains(m.id.as_str()))
    {
        for t in &m.tests {
            // The test's result at head and its path as `sj test` records it.
            let (outcome, path) = if is_cargo(t) {
                let found = own_target::head_result(input, t);
                (found.map(|r| r.outcome), found.map(|r| r.path.as_str()))
            } else {
                let key = test_key(t);
                (
                    input.head_other.get(&key).copied(),
                    head_paths.get(&key).map(String::as_str),
                )
            };
            let path = path.unwrap_or(&t.name);
            match input.base.get(&result_key(&m.id, &t.file, &t.name)) {
                Some(Red::Assert) => red.push(record(
                    path,
                    &m.id,
                    LedgerResult::Failed,
                    base_tree,
                    Some(mb),
                )),
                Some(Red::Compile) => red.push(record(
                    path,
                    &m.id,
                    LedgerResult::BuildFailed,
                    base_tree,
                    Some(mb),
                )),
                _ => {}
            }
            if outcome == Some(Outcome::Passed) {
                passed.push(record(path, &m.id, LedgerResult::Passed, &head_tree, None));
            }
        }
    }
    red.extend(passed);
    ledger::append(root, &red)
}

/// Add drift findings to a gate report by severity.
pub fn merge_drift(gate: &mut GateReport, drift: &crate::drift::DriftReport) {
    use crate::drift::Severity;
    let before = gate.failures.len();
    for f in &drift.findings {
        match f.severity {
            Severity::Fail => gate.failures.push(f.reason()),
            Severity::Warn => gate.warnings.push(f.text()),
            Severity::Info => gate.info.push(f.text()),
        }
    }
    if gate.failures.len() > before {
        gate.pass = false;
        gate.summary = format!("gate: fail — {}", plural(gate.failures.len(), "problem"));
    }
}

/// Add the approval [`Finding`](crate::authoring::approval::Finding) of each change open in
/// `spec_root`, and of each archived change whose folder isn't in `base_archived`, to a gate
/// report: a failure or a warning by `mode` (GATE-190, GATE-191, GATE-192). A change whose
/// approval differs from its copy in `base_approvals` gets a `re-approved` info line (GATE-193).
pub fn merge_approval(
    gate: &mut GateReport,
    spec_root: &Path,
    base_archived: &BTreeSet<String>,
    base_approvals: &BTreeMap<String, String>,
    mode: crate::config::Mode,
) -> Result<()> {
    use crate::authoring::{approval, open_changes};
    let before = gate.failures.len();
    let mut changes = open_changes(spec_root)?;
    changes.extend(archived_on_branch(spec_root, base_archived)?);
    for c in changes {
        if let (Some(base), Ok(head)) = (
            base_approvals.get(&c.name),
            std::fs::read_to_string(c.dir.join("approval")),
        ) {
            if let (Ok(old), Ok(new)) = (approval::parse(base), approval::parse(&head)) {
                let diffs = approval::differences(&old, &new);
                if !diffs.is_empty() {
                    gate.info
                        .push(format!("re-approved {}: {}", c.name, diffs.join(", ")));
                }
            }
        }
        let Some(f) = approval::finding(&c, mode)? else {
            continue;
        };
        if !f.fails {
            gate.warnings.push(f.message);
            continue;
        }
        if let Some(hint) = f.hint {
            gate.fixes.insert(
                f.message.clone(),
                Fix {
                    hint,
                    allow: String::new(),
                },
            );
        }
        gate.failures.push(f.message);
    }
    if gate.failures.len() > before {
        gate.pass = false;
        gate.summary = format!("gate: fail — {}", plural(gate.failures.len(), "problem"));
    }
    Ok(())
}

/// Add `unarchived <change> (<done>/<total> tasks done)` for each change open in `spec_root` that
/// is finished and wasn't finished on the merge base (`base_finished`): a failure, or a warning in
/// `advisory` mode or with `[gate] unarchived = "warn"`. Both carry the fix (GATE-194..197).
pub fn merge_unarchived(
    gate: &mut GateReport,
    spec_root: &Path,
    base_finished: &BTreeSet<String>,
    mode: crate::config::Mode,
    setting: crate::config::Unarchived,
    openspec_cli: bool,
) -> Result<()> {
    use crate::authoring::{is_finished, open_changes, tasks, unarchived_hint, unarchived_message};
    let fails = mode != crate::config::Mode::Advisory && setting == crate::config::Unarchived::Fail;
    let before = gate.failures.len();
    for c in open_changes(spec_root)? {
        let t = tasks(&c.dir.join("tasks.md"))?;
        if !is_finished(&t) || base_finished.contains(&c.name) {
            continue;
        }
        let message = unarchived_message(&c.name, &t);
        gate.fixes.insert(
            message.clone(),
            Fix {
                hint: unarchived_hint(&c.name, openspec_cli),
                allow: String::new(),
            },
        );
        if fails {
            gate.failures.push(message);
        } else {
            gate.warnings.push(message);
        }
    }
    if gate.failures.len() > before {
        gate.pass = false;
        gate.summary = format!("gate: fail — {}", plural(gate.failures.len(), "problem"));
    }
    Ok(())
}

/// Add `uncovered <ID> (<change>)` for each scenario that no task names, in each change open in
/// `spec_root` (relative to `root`) whose `tasks.md` has a task: a failure, or a warning in
/// `advisory` mode or with `[gate] uncovered = "warn"`. Both carry the fix (GATE-265..267).
pub fn merge_uncovered(
    gate: &mut GateReport,
    root: &Path,
    spec_root: &str,
    mode: crate::config::Mode,
    setting: crate::config::Uncovered,
) -> Result<()> {
    use crate::authoring::{check::Delta, open_changes, tasks};
    let fails = mode != crate::config::Mode::Advisory && setting == crate::config::Uncovered::Fail;
    let before = gate.failures.len();
    for c in open_changes(&root.join(spec_root))? {
        let t = tasks(&c.dir.join("tasks.md"))?;
        if t.is_empty() {
            continue;
        }
        let file = under_root(spec_root, &format!("changes/{}/tasks.md", c.name));
        for id in Delta::read(&c.dir)?.uncovered(&t) {
            let message = format!("uncovered {id} ({})", c.name);
            gate.fixes.insert(
                message.clone(),
                Fix {
                    hint: format!("name {id} in a task of {file}"),
                    allow: String::new(),
                },
            );
            if fails {
                gate.failures.push(message);
            } else {
                gate.warnings.push(message);
            }
        }
    }
    if gate.failures.len() > before {
        gate.pass = false;
        gate.summary = format!("gate: fail — {}", plural(gate.failures.len(), "problem"));
    }
    Ok(())
}

/// The changes in `spec_root`'s `changes/archive/` whose folder isn't in `base_archived`, in
/// folder order, each named without its `YYYY-MM-DD-` prefix (GATE-191).
pub(crate) fn archived_on_branch(
    spec_root: &Path,
    base_archived: &BTreeSet<String>,
) -> Result<Vec<crate::authoring::Change>> {
    let archive = spec_root.join("changes/archive");
    if !archive.is_dir() {
        return Ok(Vec::new());
    }
    let mut out = Vec::new();
    for entry in std::fs::read_dir(&archive)? {
        let entry = entry?;
        let folder = entry.file_name().to_string_lossy().into_owned();
        if !entry.path().is_dir() || base_archived.contains(&folder) {
            continue;
        }
        let name = match folder.get(..11) {
            Some(date)
                if date.as_bytes()[10] == b'-'
                    && chrono::NaiveDate::parse_from_str(&date[..10], "%Y-%m-%d").is_ok() =>
            {
                folder[11..].to_string()
            }
            _ => folder.clone(),
        };
        out.push(crate::authoring::Change {
            name,
            dir: entry.path(),
        });
    }
    out.sort_by(|a, b| a.dir.cmp(&b.dir));
    Ok(out)
}

/// Add audit findings to a gate report: failures fail the gate, the rest are listed.
pub fn merge_audit(gate: &mut GateReport, audit: &crate::audit::AuditReport) {
    use crate::audit::Severity;
    let before = gate.failures.len();
    for f in &audit.findings {
        match f.severity {
            Severity::Fail => {
                gate.failures.push(f.line());
                if !f.hint.is_empty() || !f.allow.is_empty() {
                    gate.fixes.insert(
                        f.line(),
                        Fix {
                            hint: f.hint.clone(),
                            allow: f.allow.clone(),
                        },
                    );
                }
            }
            Severity::Warn => gate.warnings.push(f.line()),
            Severity::Allowed => gate.exemptions.push(format!("allowed {}", f.line())),
        }
    }
    if gate.failures.len() > before {
        gate.pass = false;
        gate.summary = format!("gate: fail — {}", plural(gate.failures.len(), "problem"));
    }
}

/// The (package, suite) indexes of a traced test's suite.
fn suite_of(
    config: &Config,
    package: Option<&str>,
    suite_index: Option<usize>,
) -> Option<(usize, usize)> {
    let (package, si) = (package?, suite_index?);
    let pi = config.packages.iter().position(|p| p.path == package)?;
    Some((pi, si))
}

/// Target tests of one non-Cargo suite to run on base.
struct SuiteJob {
    at: (usize, usize),
    /// Every traced test of the suite (what its report is joined to).
    traced: Vec<testscan::TestFn>,
    /// (scenario ID, target test).
    jobs: Vec<(String, testscan::TestFn)>,
}

/// The `[keep]` scenarios of the archived changes at head that the merge base, whose spec root is
/// `base_root`, doesn't have (GATE-079).
fn archived_keep(
    head_spec_root: &Path,
    base_root: &str,
    base_paths: &[String],
) -> Result<Vec<Fingerprint>> {
    let archive = head_spec_root.join("changes/archive");
    let mut out = Vec::new();
    if !archive.is_dir() {
        return Ok(out);
    }
    for entry in std::fs::read_dir(&archive)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        let on_base = under_root(base_root, &format!("changes/archive/{name}/"));
        if base_paths.iter().any(|p| p.starts_with(&on_base)) {
            continue;
        }
        for file in crate::authoring::spec_files(&entry.path().join("specs"))? {
            let fps = spec::fingerprints(&std::fs::read_to_string(&file)?);
            out.extend(fps.into_iter().filter(|f| f.keep));
        }
    }
    Ok(out)
}

/// The untouched-test keys ([`crate::audit::untouched_key`]) of the tests base links to each
/// scenario ID, for the IDs base tests.
fn base_mapped_tests(
    tree: &Tree,
    root: &Path,
    config: &Config,
    specs: &[(String, String)],
) -> Result<BTreeMap<String, BTreeSet<String>>> {
    let scenarios: Vec<spec::Scenario> = specs
        .iter()
        .flat_map(|(path, content)| spec::parse_scenarios(Path::new(path), content))
        .collect();
    let paths = tree.paths();
    let mut contents: BTreeMap<String, String> = BTreeMap::new();
    let tests = testscan::scan_listed(root, config, &paths, |p| {
        let text = tree.show(p)?;
        contents.insert(p.to_string(), text.clone());
        Ok(text)
    })?;
    let mut out: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for m in trace::build_report(&scenarios, &tests).mapped {
        let keys = out.entry(m.id).or_default();
        for t in &m.tests {
            let rel = t.file.to_string_lossy().replace('\\', "/");
            if let (Some(full), Some(content)) = (scanned(&tests, t), contents.get(&rel)) {
                keys.insert(crate::audit::untouched_key(full, content));
            }
        }
    }
    Ok(out)
}

/// The scanned test behind a trace entry.
fn scanned<'a>(tests: &'a [testscan::TestFn], t: &trace::TestRef) -> Option<&'a testscan::TestFn> {
    tests
        .iter()
        .find(|x| x.file == t.file && x.name == t.name && x.line == t.line)
}

/// The key of each test of a modified scenario whose untouched-test key matches a test base
/// links to the same ID (GATE-081/082).
fn untouched_tests(
    root: &Path,
    changes: &BTreeMap<String, Change>,
    report: &Report,
    tests: &[testscan::TestFn],
    base: &BTreeMap<String, BTreeSet<String>>,
) -> Result<BTreeSet<TestKey>> {
    let mut contents: BTreeMap<PathBuf, Option<String>> = BTreeMap::new();
    let mut out = BTreeSet::new();
    for m in &report.mapped {
        let Some(keys) = base.get(&m.id) else {
            continue;
        };
        if changes.get(&m.id) != Some(&Change::Modified) {
            continue;
        }
        for t in &m.tests {
            let Some(full) = scanned(tests, t) else {
                continue;
            };
            let content = match contents.entry(t.file.clone()) {
                Entry::Occupied(e) => e.into_mut(),
                Entry::Vacant(e) => {
                    let rel = t.file.to_string_lossy().replace('\\', "/");
                    e.insert(testscan::read_test_file(root, &rel)?)
                }
            };
            if content
                .as_deref()
                .is_some_and(|c| keys.contains(&crate::audit::untouched_key(full, c)))
            {
                out.insert(result_key(&m.id, &t.file, &t.name));
            }
        }
    }
    Ok(out)
}

/// Base results, failure messages and unverifiable reasons, one per test.
type BaseResults = (
    BTreeMap<TestKey, Red>,
    BTreeMap<TestKey, String>,
    BTreeMap<TestKey, String>,
);

/// Lines of output kept from a failing base `setup`.
const SETUP_ERROR_LINES: usize = 20;

/// Check out `rev` in a temporary worktree, overlay the change's test files, and run each Cargo
/// test target and each non-Cargo suite that holds a scenario test. Returns each target test's
/// result and, for non-Cargo tests that failed and Cargo tests that failed their assertion, the
/// base run's failure message.
fn run_on_base(
    git: &Git,
    root: &Path,
    config: &Config,
    rev: &str,
    overlay: &[&String],
    jobs: &[&(String, String, String)],
    suite_jobs: &[SuiteJob],
) -> Result<BaseResults> {
    let lay = |wt: &Path| -> Result<()> {
        for f in overlay {
            let context = || format!("overlaying {f} on base");
            test_drift::clear_way(wt, Path::new(f)).with_context(context)?;
            std::fs::copy(root.join(f), wt.join(f)).with_context(context)?;
        }
        Ok(())
    };
    let names = CheckoutNames {
        target: "sj-base",
        place: "on base",
        check: "red-on-base",
        crash: Red::Compile,
        stop_on_unfinished: false,
    };
    run_in_checkout(git, root, config, rev, names, lay, jobs, suite_jobs)
}

/// What a checkout run is called: the build folder under `target/`, and the place and check
/// its errors name.
struct CheckoutNames {
    target: &'static str,
    place: &'static str,
    check: &'static str,
    /// The result of a test that reported no outcome in a failed run, when its build or load
    /// didn't fail.
    crash: Red,
    /// A module target whose binary ends before reporting makes the run an error, not
    /// unverifiable: a replay can't tell which test ended it.
    stop_on_unfinished: bool,
}

/// Check out `rev` in a temporary worktree, let `lay` put files over it, and run the given
/// tests there, building Cargo targets in `target/<names.target>`.
#[allow(clippy::too_many_arguments)]
fn run_in_checkout(
    git: &Git,
    root: &Path,
    config: &Config,
    rev: &str,
    names: CheckoutNames,
    lay: impl FnOnce(&Path) -> Result<()>,
    jobs: &[&(String, String, String)],
    suite_jobs: &[SuiteJob],
) -> Result<BaseResults> {
    let tmp = tempfile::tempdir().context("creating temp dir for the checkout")?;
    let checkout = tmp.path().join("base");
    git.worktree_add(&checkout, rev)?;
    // The checkout holds the whole repository; the project is in its folder of it (GATE-120).
    let prefix = git.prefix()?;
    let result = (|| -> Result<BaseResults> {
        let wt = test_drift::project_dir(&checkout, &prefix)?;
        lay(&wt)?;
        if let Some(shared) = &config.shared {
            shared::lay(root, &wt, &shared.path)?;
        }
        let target_dir = root.join("target").join(names.target);
        let env = config.cargo_env();
        // One cargo invocation per test target: (crate dir, target name).
        let mut runs: BTreeMap<(String, String), Failures> = BTreeMap::new();
        let mut built: BTreeMap<(String, String), bool> = BTreeMap::new();
        // Module files emptied to get their target to build, with why their tests are
        // unverifiable (`None` for a file that fails in the unmodified build), and why a
        // target never built.
        let mut emptied: BTreeMap<PathBuf, Option<String>> = BTreeMap::new();
        let mut unbuildable: BTreeMap<(String, String), String> = BTreeMap::new();
        let mut reasons = BTreeMap::new();
        let mut out = BTreeMap::new();
        let mut messages = BTreeMap::new();
        for (id, name, file) in jobs {
            let Some(target) = cargo_target(root, file) else {
                continue;
            };
            let (crate_dir, stem) = (target.crate_dir.clone(), target.name.clone());
            let key = (crate_dir.clone(), stem.clone());
            if !runs.contains_key(&key) {
                let dir = wt.join(&crate_dir);
                let mut args = vec!["--no-fail-fast", "--test", stem.as_str()];
                // GATE-127: a module target can hold a whole suite, so it runs filtered to the
                // names of its tests under check. libtest matches them as substrings, so an
                // unchanged test whose path contains one of the names runs too.
                if target.module.is_some() {
                    args.push("--");
                    args.extend(
                        jobs.iter()
                            .filter(|(_, _, f)| {
                                cargo_target(root, f)
                                    .is_some_and(|t| t.crate_dir == crate_dir && t.name == stem)
                            })
                            .map(|(_, n, _)| n.as_str()),
                    );
                }
                let mut run = Failures::default();
                if dir.join("Cargo.toml").is_file() {
                    run = cargo_test_failures(&dir, &args, Some(&target_dir), &env)?;
                    // GATE-129: a module that doesn't compile takes its whole target with it,
                    // so it is emptied and the target built again without it.
                    // A file that first fails once others are empty may only miss them.
                    let mut after_emptying: Option<String> = None;
                    while target.module.is_some() && !run.build_errors.is_empty() {
                        match failing_modules(&wt, &target, &run.build_errors)? {
                            Ok(files) => {
                                let reason = after_emptying.clone();
                                if let (None, Some(first)) = (&after_emptying, files.first()) {
                                    after_emptying = Some(does_not_compile(&wt, first)?);
                                }
                                for f in files {
                                    std::fs::write(&f, "")?;
                                    emptied.insert(f, reason.clone());
                                }
                                run = cargo_test_failures(&dir, &args, Some(&target_dir), &env)?;
                            }
                            // GATE-130
                            Err(reason) => {
                                unbuildable.insert(key.clone(), reason);
                                break;
                            }
                        }
                    }
                }
                runs.insert(key.clone(), run);
            }
            let Failures {
                run,
                failures,
                no_test_target,
                unfinished,
                ..
            } = &runs[&key];
            let job = result_key(id, file, name);
            if let Ok(path) = wt.join(file).canonicalize() {
                if let Some(why) = emptied.get(&path) {
                    match why {
                        Some(reason) => {
                            reasons.insert(job.clone(), reason.clone());
                            out.insert(job, Red::Unverifiable);
                        }
                        None => {
                            out.insert(job, Red::Compile);
                        }
                    }
                    continue;
                }
                // An emptied module takes its child modules with it, unbuilt and unjudged.
                let parent = emptied.iter().find(|(f, _)| {
                    let children = if f.ends_with("mod.rs") {
                        f.parent().map(Path::to_path_buf)
                    } else {
                        Some(f.with_extension(""))
                    };
                    children.is_some_and(|dir| path.starts_with(dir))
                });
                if let Some((f, why)) = parent {
                    let reason = match why {
                        Some(reason) => reason.clone(),
                        None => does_not_compile(&wt, f)?,
                    };
                    reasons.insert(job.clone(), reason);
                    out.insert(job, Red::Unverifiable);
                    continue;
                }
            }
            if let Some(reason) = unbuildable.get(&key) {
                reasons.insert(job.clone(), reason.clone());
                out.insert(job, Red::Unverifiable);
                continue;
            }
            // GATE-128: no target ran, so nothing shows the test fails on the old code.
            if *no_test_target {
                reasons.insert(job.clone(), format!("no test target `{stem}` on base"));
                out.insert(job, Red::Unverifiable);
                continue;
            }
            if !root.join(&crate_dir).join("Cargo.toml").is_file() {
                reasons.insert(job.clone(), format!("no test target `{stem}` on base"));
                out.insert(job, Red::Unverifiable);
                continue;
            }
            let found = target.result(run, name);
            // GATE-131: only a compile failure, handled above, makes a module target's test
            // red:compile. A binary that ended early says nothing about the tests it didn't
            // report.
            if found.is_none() && target.module.is_some() && *unfinished {
                // GATE-170: a replay that ends early can't tell which test did it.
                if names.stop_on_unfinished {
                    anyhow::bail!(
                        "{}: test target `{stem}` ended before reporting a result",
                        job.0
                    );
                }
                reasons.insert(
                    job.clone(),
                    format!("test target `{stem}` ended on base before reporting a result"),
                );
                out.insert(job, Red::Unverifiable);
                continue;
            }
            let red = match found.map(|r| r.outcome) {
                Some(Outcome::Passed) => Red::Green,
                Some(Outcome::Failed) => Red::Assert,
                Some(Outcome::Ignored) => Red::NotRun,
                None if run.success || target.module.is_some() => Red::NotRun,
                None if names.crash == Red::Compile => Red::Compile,
                // Cargo exits non-zero both for a failed build and for a binary that died.
                None => {
                    if !built.contains_key(&key) {
                        let dir = wt.join(&crate_dir);
                        let ok = dir.join("Cargo.toml").is_file()
                            && cargo_test(
                                &dir,
                                &["--no-run", "--test", &stem],
                                Some(&target_dir),
                                &env,
                            )?
                            .success;
                        built.insert(key.clone(), ok);
                    }
                    if built[&key] {
                        names.crash
                    } else {
                        Red::Compile
                    }
                }
            };
            // GATE-068: keep an assertion failure's text, e.g. for its counterexample.
            if red == Red::Assert {
                if let Some(text) = found.and_then(|r| failures.get(&r.path)) {
                    messages.insert(job.clone(), text.clone());
                }
            }
            out.insert(job, red);
        }

        // Non-Cargo suites: setup once per (folder, command), then the target tests. A
        // workspace install runs once at the workspace root (GATE-089).
        let mut set_up: BTreeSet<(PathBuf, String)> = BTreeSet::new();
        for job in suite_jobs {
            let (pi, si) = job.at;
            let pkg = &config.packages[pi];
            let s = &pkg.suites[si];
            if let Some(cmd) = &s.setup {
                let dir = setup_dir(&wt, pkg, cmd);
                if set_up.insert((dir.clone(), cmd.clone())) {
                    run_setup(&dir, pkg, s, cmd, names.place)?;
                }
            }
            let picked: Vec<testscan::TestFn> = job.jobs.iter().map(|(_, t)| t.clone()).collect();
            let res = suite::run_suite(&wt, config, pkg, s, &job.traced, &Pick::Tests(picked))?;
            // No report means the runner never ran the tests (missing dependencies, executable
            // or config), so it cannot show they fail on the old code (GATE-046). A test that
            // fails to load still gets a report entry for its file (GATE-033, GATE-047).
            if res.no_report {
                anyhow::bail!(
                    "{}:{} wrote no report {}, so {} can't be checked; \
                     declare `setup` for the suite (e.g. `setup = \"pnpm install --frozen-lockfile\"`) \
                     or `red_on_base = \"skip\"` with a `reason`\n{}",
                    pkg.path,
                    s.runner.as_str(),
                    names.place,
                    names.check,
                    res.build_errors.join("\n")
                );
            }
            let failed_early = !res.exit_ok;
            for (id, t) in &job.jobs {
                let joined = res.joined.iter().find(|j| {
                    j.test.is_some_and(|i| {
                        job.traced[i].file == t.file && job.traced[i].name == t.name
                    })
                });
                let red = match joined.map(|j| j.outcome) {
                    Some(JoinedOutcome::Passed) => Red::Green,
                    Some(JoinedOutcome::Failed) => Red::Assert,
                    Some(JoinedOutcome::BuildFailed) => Red::Compile,
                    Some(JoinedOutcome::Skipped) => Red::NotRun,
                    None if failed_early => names.crash,
                    None => Red::NotRun,
                };
                let key = result_key(id, &t.file, &t.name);
                if let Some(msg) = joined.and_then(|j| j.message.clone()) {
                    messages.insert(key.clone(), msg);
                }
                out.insert(key, red);
            }
        }
        Ok((out, messages, reasons))
    })();
    let cleanup = git.worktree_remove(&checkout);
    let out = result?;
    cleanup?;
    Ok(out)
}

/// The module files of test target `stem` that the compiler errors of a failed base build are
/// located in, or why the target can't be checked when they name none: its `main.rs` is not a
/// module, and a file already emptied can't fail again.
fn failing_modules(
    wt: &Path,
    target: &CargoTarget,
    errors: &[String],
) -> Result<std::result::Result<BTreeSet<PathBuf>, String>> {
    let dir = wt.join(&target.crate_dir);
    let stem = &target.name;
    let target_dir = wt.join(&target.main_dir).canonicalize()?;
    let main = target_dir.join("main.rs");
    // rustc prints locations relative to the workspace root.
    let workspace = cargo_workspace_root(&dir)?;
    let located: Vec<PathBuf> = errors
        .iter()
        .filter_map(|l| l.trim_start().strip_prefix("-->"))
        .filter_map(|l| l.trim().rsplitn(3, ':').nth(2))
        .filter_map(|p| workspace.join(p).canonicalize().ok())
        .collect();
    let modules: BTreeSet<PathBuf> = located
        .iter()
        .filter(|p| p.starts_with(&target_dir) && **p != main)
        .filter(|p| std::fs::metadata(p).is_ok_and(|m| m.len() > 0))
        .cloned()
        .collect();
    if !modules.is_empty() {
        return Ok(Ok(modules));
    }
    Ok(Err(match located.first() {
        Some(f) => does_not_compile(wt, f)?,
        None => format!("test target `{stem}` does not compile on base"),
    }))
}

/// `<file> does not compile on base`, with the canonical path `file` relative to the project.
fn does_not_compile(wt: &Path, file: &Path) -> Result<String> {
    let project = wt.canonicalize()?;
    let rel = file.strip_prefix(&project).unwrap_or(file);
    Ok(format!(
        "{} does not compile on base",
        rel.to_string_lossy().replace('\\', "/")
    ))
}

/// Where a suite's `setup` runs in the base worktree: for a lockfile install (the commands
/// `sj adopt` writes) whose nearest lockfile sits in a workspace root, that root, since an
/// install there covers every member (GATE-089); otherwise the package directory.
fn setup_dir(wt: &Path, pkg: &crate::config::Package, cmd: &str) -> PathBuf {
    let pkg_dir = suite::package_dir(wt, pkg);
    let locks: Vec<&str> = crate::adopt::JS_LOCKS
        .iter()
        .chain(crate::adopt::PY_LOCKS.iter())
        .filter(|(_, c)| *c == cmd.trim())
        .map(|(f, _)| *f)
        .collect();
    if locks.is_empty() {
        return pkg_dir;
    }
    let mut cur = pkg_dir.clone();
    loop {
        if locks.iter().any(|f| cur.join(f).is_file()) {
            return if is_workspace_root(&cur) {
                cur
            } else {
                pkg_dir
            };
        }
        if cur == wt || !cur.pop() {
            return pkg_dir;
        }
    }
}

/// Whether `dir` declares a JS or uv workspace.
fn is_workspace_root(dir: &Path) -> bool {
    if dir.join("pnpm-workspace.yaml").is_file() {
        return true;
    }
    let declares = |file: &str, re: &str| {
        std::fs::read_to_string(dir.join(file))
            .ok()
            .is_some_and(|t| Regex::new(re).unwrap().is_match(&t))
    };
    declares("package.json", r#""workspaces"\s*:"#)
        || declares("pyproject.toml", r"(?m)^\s*\[tool\.uv\.workspace\]")
}

/// Run a suite's `setup` in `dir` of the base worktree. A failure is an environment error
/// carrying the command's last lines (GATE-032).
fn run_setup(
    dir: &Path,
    pkg: &crate::config::Package,
    s: &crate::config::Suite,
    cmd: &str,
    place: &str,
) -> Result<()> {
    let out = suite::shell(cmd)
        .current_dir(dir)
        .envs(&s.env)
        .stdin(std::process::Stdio::null())
        .output()
        .with_context(|| {
            format!(
                "cannot run setup `{cmd}` for {}:{}",
                pkg.path,
                s.runner.as_str()
            )
        })?;
    if out.status.success() {
        return Ok(());
    }
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    let lines: Vec<&str> = text.lines().collect();
    let tail = lines[lines.len().saturating_sub(SETUP_ERROR_LINES)..].join("\n");
    anyhow::bail!(
        "setup `{cmd}` failed {place} for {}:{} ({})\n{tail}",
        pkg.path,
        s.runner.as_str(),
        out.status
    )
}

/// The Cargo test target a test file is compiled into.
struct CargoTarget {
    crate_dir: String,
    name: String,
    /// The file's module path in the target (`""` for its `main.rs`); `None` when the file is
    /// the target itself.
    module: Option<String>,
    /// The project-relative folder of the target's `main.rs`; unused when the file is the
    /// target itself.
    main_dir: String,
    /// Where the file's child modules are as files.
    module_dir: PathBuf,
}

impl CargoTarget {
    /// The result of the file's test `name`. In a module target it is `<module>::…::<name>`,
    /// so a same-named test of another module never stands in for it (GATE-126).
    fn result<'a>(&self, run: &'a Run, name: &str) -> Option<&'a TestResult> {
        let suffix = format!("::{name}");
        let is_file_module = |seg: &str| {
            self.module_dir.join(format!("{seg}.rs")).is_file()
                || self.module_dir.join(seg).join("mod.rs").is_file()
        };
        let Some(module) = &self.module else {
            let mut named = run
                .results
                .iter()
                .filter(|r| r.path == name || r.path.ends_with(&suffix));
            // A child module that is a file of its own is not the file's (GATE-320). With no
            // other result the first still counts: none would read as red on base.
            let own = named.clone().find(|r| {
                !r.path
                    .split_once("::")
                    .is_some_and(|(seg, _)| is_file_module(seg))
            });
            return own.or_else(|| named.next());
        };
        let (prefix, exact) = match module.as_str() {
            "" => (String::new(), name.to_string()),
            m => (format!("{m}::"), format!("{m}::{name}")),
        };
        if let Some(r) = run.results.iter().find(|r| r.path == exact) {
            return Some(r);
        }
        // A test in an inline module of the file, if only one can be it. A child module that
        // is a file of its own is not the file's.
        let mut inline = run.results.iter().filter(|r| {
            r.path.ends_with(&suffix)
                && r.path.strip_prefix(&prefix).is_some_and(|rest| {
                    rest.split_once("::")
                        .is_some_and(|(seg, _)| !is_file_module(seg))
                })
        });
        inline.next().filter(|_| inline.next().is_none())
    }
}

/// The target of the project-relative test file `file`: a top-level `*.rs` file of a crate's
/// `tests/` dir is its own target (`crates/sj-core/tests/gate.rs` is `gate`), and a file under
/// `tests/<t>/` is a module of target `<t>` when `tests/<t>/main.rs` exists. `None` for any
/// other file, which can't run on base.
fn cargo_target(root: &Path, file: &str) -> Option<CargoTarget> {
    let stem = file.strip_suffix(".rs")?;
    let parts: Vec<&str> = stem.split('/').collect();
    let n = parts.len();
    let slashed = |p: &Path| p.to_string_lossy().replace('\\', "/");
    let resolved = crate::run::file_target(&root.join(file)).and_then(|t| {
        let crate_dir = t.dir.strip_prefix(root).ok()?.to_path_buf();
        Some((slashed(&crate_dir), t.name, crate_dir.join(t.root_file)))
    });
    let (crate_dir, name, root_file) = match resolved {
        Some(found) => found,
        // No target builds the file as the manifest stands: it keeps the target its path
        // suggests, which the base run then reports missing (GATE-128).
        None => {
            let main = (0..n.saturating_sub(2)).rev().find(|&i| {
                let main = root.join(parts[..i + 2].join("/")).join("main.rs");
                parts[i] == "tests" && main.is_file()
            });
            match main {
                Some(i) => (
                    parts[..i].join("/"),
                    parts[i + 1].to_string(),
                    Path::new(&parts[..i + 2].join("/")).join("main.rs"),
                ),
                None if n >= 2 && parts[n - 2] == "tests" => (
                    parts[..n - 2].join("/"),
                    parts[n - 1].to_string(),
                    PathBuf::from(file),
                ),
                None => return None,
            }
        }
    };
    let main_dir = root_file.parent()?;
    let is_module_target = root_file.file_name().is_some_and(|f| f == "main.rs")
        && main_dir
            .parent()
            .and_then(Path::file_name)
            .is_some_and(|d| d == "tests");
    if !is_module_target {
        return Some(CargoTarget {
            crate_dir,
            name,
            module: None,
            main_dir: String::new(),
            module_dir: root.join(file).parent()?.to_path_buf(),
        });
    }
    let rel = Path::new(stem).strip_prefix(main_dir).ok()?;
    let mut module: Vec<String> = rel
        .iter()
        .map(|c| c.to_string_lossy().into_owned())
        .collect();
    if module == ["main"] || module.last().is_some_and(|m| m == "mod") {
        module.pop();
    }
    Some(CargoTarget {
        crate_dir,
        name,
        main_dir: slashed(main_dir),
        module_dir: module
            .iter()
            .fold(root.join(main_dir), |dir, m| dir.join(m)),
        module: Some(module.join("::")),
    })
}

/// Expand `TRACE-001..006`, `TRACE-001..TRACE-006` and comma-separated lists into IDs.
pub fn expand_ids(list: &str) -> Vec<String> {
    static RANGE: OnceLock<Regex> = OnceLock::new();
    let re = RANGE.get_or_init(|| {
        Regex::new(r"^([A-Z][A-Z0-9]*)-([0-9]+)(?:\.\.(?:[A-Z][A-Z0-9]*-)?([0-9]+))?$").unwrap()
    });
    let mut out = Vec::new();
    for item in list.split(',').map(str::trim).filter(|s| !s.is_empty()) {
        let Some(c) = re.captures(item) else { continue };
        let (prefix, start) = (&c[1], &c[2]);
        let width = start.len();
        let a: u64 = start.parse().unwrap_or(0);
        let b: u64 = c.get(3).and_then(|m| m.as_str().parse().ok()).unwrap_or(a);
        for n in a..=b.max(a) {
            out.push(format!("{prefix}-{n:0width$}"));
        }
    }
    out
}

/// A commit with a `test(<IDs>): red` or `feat(<IDs>)` subject.
pub(crate) struct HistoryCommit {
    pub hash: String,
    pub subject: String,
    /// `test(…): red` rather than `feat(…)`.
    pub red: bool,
    pub ids: Vec<String>,
}

/// The red and `feat` commits `git log` lists for `revs`, oldest first.
pub(crate) fn history_commits(git: &Git, revs: &[&str]) -> Result<Vec<HistoryCommit>> {
    static SUBJECT: OnceLock<Regex> = OnceLock::new();
    let re = SUBJECT.get_or_init(|| Regex::new(r"^(test|feat)\(([^)]*)\)(:\s*red\b)?").unwrap());
    let mut out = Vec::new();
    for c in git.log_revs(revs)? {
        let Some(m) = re.captures(&c.subject) else {
            continue;
        };
        let red = &m[1] == "test" && m.get(3).is_some();
        if red || &m[1] == "feat" {
            out.push(HistoryCommit {
                red,
                ids: expand_ids(&m[2]),
                hash: c.hash,
                subject: c.subject,
            });
        }
    }
    Ok(out)
}

/// Check that every ID in a `feat(<IDs>)` subject after `since` has an earlier `test(<IDs>): red`.
pub fn history(root: &Path, since: &str) -> Result<GateReport> {
    let git = Git::new(root);
    let since = git.resolve(since)?;
    let mut red: BTreeSet<String> = BTreeSet::new();
    let mut proven: BTreeSet<String> = BTreeSet::new();
    let mut r = GateReport::default();
    for c in history_commits(&git, &[&format!("{since}..HEAD")])? {
        if c.red {
            red.extend(c.ids);
        } else {
            for id in c.ids {
                if red.contains(&id) {
                    proven.insert(id);
                } else if !r.failures.contains(&format!("no red commit {id}")) {
                    r.failures.push(format!("no red commit {id}"));
                }
            }
        }
    }
    r.pass = r.failures.is_empty();
    r.summary = if r.pass {
        format!(
            "gate: pass — history: {} red before green",
            plural(proven.len(), "scenario")
        )
    } else {
        format!("gate: fail — {}", plural(r.failures.len(), "problem"))
    };
    Ok(r)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Which helper a base failure message names for the STAFF-073 test in `apps/api/src`.
    fn named(message: &str, helpers: &[&str]) -> Option<String> {
        let t = trace::TestRef {
            name: "STAFF-073 lists admins".into(),
            file: PathBuf::from("apps/api/src/users.test.ts"),
            package: Some("apps/api".into()),
            ..trace::TestRef::default()
        };
        let helpers: Vec<String> = helpers.iter().map(|h| h.to_string()).collect();
        missing_helper(&t, message, &helpers)
    }

    #[test]
    fn missing_helper_matches_whole_paths() {
        let admin = "apps/api/src/testing/admin.ts";
        let hit = Some(admin.to_string());
        // From the test's folder, the package and the repository, with or without extension.
        assert_eq!(named("Failed to load url ./testing/admin", &[admin]), hit);
        assert_eq!(named("Cannot find './testing/admin.ts'.", &[admin]), hit);
        assert_eq!(named("Cannot find src/testing/admin", &[admin]), hit);
        assert_eq!(
            named("ENOENT /tmp/x/base/apps/api/src/testing/admin.ts", &[admin]),
            hit
        );
        // Not inside an unrelated path, and not a longer or different file name.
        assert_eq!(
            named("Failed to load url ./other/testing/admin", &[admin]),
            None
        );
        assert_eq!(
            named("Failed to load url ./testing/admin.spec", &[admin]),
            None
        );
        assert_eq!(
            named("Failed to load url ./testing/admin/index", &[admin]),
            None
        );
        assert_eq!(
            named(
                "Failed to load url ./testing/admin",
                &["apps/api/src/testing/a.ts"]
            ),
            None
        );
    }

    #[test]
    fn missing_helper_matches_backslash_paths() {
        let admin = "apps/api/src/testing/admin.ts";
        let hit = Some(admin.to_string());
        assert_eq!(named(r"Failed to load url .\testing\admin", &[admin]), hit);
        assert_eq!(
            named(r"ENOENT C:\x\base\apps\api\src\testing\admin.ts", &[admin]),
            hit
        );
        assert_eq!(
            named(r"Failed to load url .\other\testing\admin", &[admin]),
            None
        );
        // Escaped, as Python repr and JSON write them: a run of `\` is one separator, and a
        // `\` before a quote escapes the quote.
        assert_eq!(
            named(
                r"ENOENT C:\\x\\base\\apps\\api\\src\\testing\\admin.ts",
                &[admin]
            ),
            hit
        );
        assert_eq!(
            named(r#"Failed to load url \"./testing/admin\""#, &[admin]),
            hit
        );
    }
}
