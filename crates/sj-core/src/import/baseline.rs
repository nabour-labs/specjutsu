//! `sj import speckit --write --baseline`: accept the debt an import brings in, adding the gaps
//! of its finished features and every orphan test to the trace baseline.

use std::path::{Path, PathBuf};

use anyhow::{bail, Context, Result};
use serde::Serialize;

use super::speckit::Plan;
use crate::config::Config;
use crate::spec;
use crate::testscan;
use crate::trace::{self, Baseline, BASELINE_FILE};

/// What has to be read before the import writes anything, so a failure leaves no file behind.
pub struct Before {
    file: PathBuf,
    baseline: Baseline,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Counts {
    pub added: usize,
    pub entries: usize,
}

/// Read the baseline, the tests and the specs. A feature that already has a spec is refused,
/// with or without `--force`: an edited scenario can get a new ID, and the tests linked to the
/// old one would pass as orphans.
pub fn before(root: &Path, spec_root: &Path, config: &Config, plan: &Plan) -> Result<Before> {
    let converted = plan.features.iter().map(|f| &f.name);
    for name in converted.chain(plan.skipped.iter().map(|s| &s.name)) {
        let specs = Path::new("specs").join(name).join("spec.md");
        let existing = [
            spec_root.join(&specs),
            spec_root.join("changes").join(name).join(&specs),
        ]
        .into_iter()
        .find(|p| p.exists());
        if let Some(p) = existing {
            bail!(
                "{} already exists; --baseline can't re-import a feature",
                p.display()
            );
        }
    }
    let file = spec_root.join(BASELINE_FILE);
    let baseline = if file.exists() {
        let name = || file.display().to_string();
        let text = std::fs::read_to_string(&file).with_context(name)?;
        Baseline::parse(&text).with_context(name)?
    } else {
        Baseline::default()
    };
    spec::load_with_shared(root, spec_root, config)?;
    // Only to fail now on an unreadable test file; `add` scans again.
    testscan::scan_project(root, config)?;
    Ok(Before { file, baseline })
}

/// After the import has written its files, merge the new entries into the baseline. With none to
/// add, the file is left alone.
pub fn add(
    root: &Path,
    spec_root: &Path,
    config: &Config,
    plan: &Plan,
    before: Before,
) -> Result<Counts> {
    let loaded = spec::load_with_shared(root, spec_root, config)?;
    // Scanned after the write: the source files the import copied can hold tests too.
    let tests = testscan::scan_project(root, config)?.tests;
    let mut report = trace::build_report_knowing(&loaded.scenarios(), &loaded.unowned, &tests);
    let finished: Vec<PathBuf> = plan
        .features
        .iter()
        .filter(|f| f.finished)
        .map(|f| spec_root.join("specs").join(&f.name).join("spec.md"))
        .collect();
    report.gaps.retain(|g| finished.contains(&g.file));
    let mut baseline = before.baseline;
    let old = baseline.entries.len();
    baseline
        .entries
        .extend(Baseline::from_report(&report).entries);
    let counts = Counts {
        added: baseline.entries.len() - old,
        entries: baseline.entries.len(),
    };
    if counts.added > 0 {
        std::fs::create_dir_all(spec_root)
            .and_then(|()| std::fs::write(&before.file, baseline.render()))
            .with_context(|| format!("cannot write {}", before.file.display()))?;
    }
    Ok(counts)
}
