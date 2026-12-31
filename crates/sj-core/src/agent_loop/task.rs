//! `sj task done`: check tasks' boxes, with proof in strict mode.

use std::collections::BTreeSet;
use std::path::Path;

use anyhow::{bail, Context, Result};

use super::verify::mid_change;
use super::WhyUnproven;
use super::{not_property, task_number, why_unproven_against_base, Ledger};
use crate::authoring::{self, blocks};
use crate::config::Mode;
use crate::testscan::Unreadable;

/// An ID the task names that the ledger does not prove.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unproven {
    pub id: String,
    pub why: String,
    /// How to prove it, when the gate can (LOOP-062).
    pub hint: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    AlreadyDone {
        text: String,
    },
    /// The box was checked; `warnings` are the unproven IDs (never strict mode).
    Done {
        text: String,
        warnings: Vec<Unproven>,
        /// IDs red only after source changed, left for the gate in every mode (LOOP-142,
        /// LOOP-143).
        awaiting_gate: Vec<Unproven>,
        /// `not-property` lines for FOR ALL scenarios with only example tests (LOOP-039).
        not_property: Vec<String>,
        /// Why the merge-base classification couldn't be read, when it couldn't.
        notes: Vec<String>,
    },
    /// Strict mode: nothing was written.
    Refused {
        unproven: Vec<Unproven>,
        not_property: Vec<String>,
        notes: Vec<String>,
    },
}

/// Byte offset of each line start in `raw`, treating `\r\n`, `\n` and a lone `\r` as line ends
/// (the same lines `authoring::read` sees after normalising).
fn line_starts(raw: &[u8]) -> Vec<usize> {
    let mut out = vec![0];
    let mut i = 0;
    while i < raw.len() {
        match raw[i] {
            b'\r' if raw.get(i + 1) == Some(&b'\n') => {
                out.push(i + 2);
                i += 2;
                continue;
            }
            b'\r' | b'\n' => out.push(i + 1),
            _ => {}
        }
        i += 1;
    }
    out
}

/// The task numbers `specs` name, in file order: numbers, ranges `<first>-<last>` and `all`
/// (every open task). An unknown number or range end, or a range that runs backwards, fails
/// before anything is checked.
pub fn select(spec_root: &Path, change: &str, specs: &[String]) -> Result<Vec<String>> {
    let c = authoring::find_change(spec_root, change)?;
    let file = c.dir.join("tasks.md");
    let tasks = authoring::tasks(&file)?;
    let index = |number: &str| -> Result<usize> {
        match tasks.iter().position(|t| task_number(&t.text) == number) {
            Some(i) => Ok(i),
            None => bail!("no task {number} in {}", file.display()),
        }
    };
    let mut picked = vec![false; tasks.len()];
    for spec in specs {
        if spec == "all" {
            for (i, t) in tasks.iter().enumerate() {
                picked[i] |= !t.done;
            }
        } else if let (Err(_), Some((first, last))) = (index(spec), spec.split_once('-')) {
            if first.is_empty() {
                bail!("range {spec} has no start");
            }
            if last.is_empty() {
                bail!("range {spec} has no end");
            }
            let (first, last) = (index(first)?, index(last)?);
            if first > last {
                bail!("range {spec} runs backwards in {}", file.display());
            }
            for p in picked.iter_mut().take(last + 1).skip(first) {
                *p = true;
            }
        } else {
            picked[index(spec)?] = true;
        }
    }
    Ok(tasks
        .iter()
        .zip(picked)
        .filter(|(_, p)| *p)
        .map(|(t, _)| task_number(&t.text).to_string())
        .collect())
}

pub fn done(
    spec_root: &Path,
    root: &Path,
    change: &str,
    number: &str,
    mode: Mode,
) -> Result<Outcome> {
    let c = authoring::find_change(spec_root, change)?;
    let file = c.dir.join("tasks.md");
    let tasks = authoring::tasks(&file)?;
    let Some(task) = tasks.iter().find(|t| task_number(&t.text) == number) else {
        bail!("no task {number} in {}", file.display());
    };
    if task.done {
        return Ok(Outcome::AlreadyDone {
            text: task.text.clone(),
        });
    }

    let ledger = Ledger::load(root)?;
    let config = crate::config::load(root)?;
    let loaded = crate::spec::load_with_shared(root, spec_root, &config)?;
    let shared = loaded.shared_ids();
    let scenarios = loaded.scenarios();
    let keep = crate::spec::marked_ids(&scenarios, |s| s.keep);
    let ids = blocks::task_ids(&task.text);
    // The gate's classification and the base source it judges red runs by (LOOP-086), worked
    // out (one `gate::prepare`) whenever the task names a scenario. A FOR ALL one's tests are
    // then scanned (LOOP-039). When that fails, every scenario needs a red run, but red runs are
    // not checked against base source. A test file that can't be read stops it instead (LOOP-237).
    let mut notes = Vec::new();
    let property = crate::spec::property_ids(&scenarios);
    let for_all = ids.iter().any(|id| property.contains(id));
    let ((changes, report), source, untaken, skipped) = if ids.is_empty() {
        ((None, None), None, BTreeSet::new(), BTreeSet::new())
    } else {
        match super::classify_with_source(root, spec_root) {
            Ok(classified) => classified,
            Err(e) if e.is::<Unreadable>() => return Err(e),
            Err(e) => {
                notes.push(format!(
                    "cannot classify scenarios against the merge-base, so every one needs a red \
                     run, red runs are not checked against base source and every FOR ALL one needs \
                     a property test: {e:#}"
                ));
                ((None, None), None, BTreeSet::new(), BTreeSet::new())
            }
        }
    };
    // The base `classify_with_source` judged against, when it classified.
    let base = changes
        .as_ref()
        .and_then(|_| super::default_base(root, None));
    let mut unproven = Vec::new();
    let mut awaiting_gate = Vec::new();
    for id in &ids {
        if unproven
            .iter()
            .chain(&awaiting_gate)
            .any(|u: &Unproven| &u.id == id)
        {
            continue;
        }
        if let Some(why) =
            why_unproven_against_base(&ledger, &keep, changes.as_ref(), source.as_ref(), id)?
        {
            // Judged as the change is now, before this task's box is checked.
            let waits = matches!(why, WhyUnproven::SourceChanged(_))
                && mid_change(std::slice::from_ref(&c), &shared, id)?;
            let list = if waits {
                &mut awaiting_gate
            } else {
                &mut unproven
            };
            list.push(Unproven {
                id: id.clone(),
                why: why.to_string(),
                hint: base.as_deref().and_then(|b| {
                    super::fix_hint(
                        &ledger,
                        changes.as_ref(),
                        b,
                        id,
                        untaken.contains(id),
                        skipped.contains(id),
                    )
                }),
            });
        }
    }
    let mut not_property_lines = Vec::new();
    if for_all {
        // The gate's report when classified; otherwise the tests are scanned here.
        let report = match report {
            Some(r) => r,
            None => {
                let scan = crate::testscan::scan_project(root, &config)?;
                crate::trace::build_report(&scenarios, &scan.tests)
            }
        };
        let mut seen = Vec::new();
        for id in &ids {
            if !seen.contains(&id) {
                seen.push(id);
                not_property_lines.extend(not_property(&report, changes.as_ref(), id));
            }
        }
    }
    if mode == Mode::Strict && !(unproven.is_empty() && not_property_lines.is_empty()) {
        return Ok(Outcome::Refused {
            unproven,
            not_property: not_property_lines,
            notes,
        });
    }

    let mut raw =
        std::fs::read(&file).with_context(|| format!("cannot read {}", file.display()))?;
    let starts = line_starts(&raw);
    let start = starts[task.line - 1];
    let end = starts.get(task.line).copied().unwrap_or(raw.len());
    let Some(at) = raw[start..end].windows(3).position(|w| w == b"[ ]") else {
        bail!("cannot find the box of task {number} in {}", file.display());
    };
    raw[start + at + 1] = b'x';
    std::fs::write(&file, &raw).with_context(|| format!("cannot write {}", file.display()))?;
    Ok(Outcome::Done {
        text: task.text.clone(),
        warnings: unproven,
        awaiting_gate,
        not_property: not_property_lines,
        notes,
    })
}
