//! The ID clash rules `sj gate` reports and `sj ids rebase` fixes, kept in one place so the two
//! can't disagree (GATE-099..103, IDS-029..034).

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use anyhow::Result;

use crate::authoring::validate::{self, Duplicate};
use crate::git::Git;
use crate::spec::{self, base_spec_root, under_root};

/// A scenario with an ID on the base tip.
#[derive(Debug, Clone)]
pub struct TipScenario {
    pub file: String,
    pub line: usize,
    pub name: String,
    /// Fingerprint text: name and steps.
    pub text: String,
}

/// The clashes between the branch and the base tip, and the numbers in use.
pub struct Clashes {
    /// The base tip's scenarios with an ID, in `specs/` and open changes, `specs/` first.
    pub tip: BTreeMap<String, Vec<TipScenario>>,
    /// IDs the branch adds that the base tip uses for a scenario with other text (GATE-099/100).
    pub taken: Vec<String>,
    /// IDs defined twice at head, by `sj spec validate`'s duplicate rule (GATE-101), then each
    /// shared ID a local scenario reuses, the local copy first (IDS-064).
    pub duplicates: Vec<Duplicate>,
    /// The highest number per prefix across head, the shared specs and the base tip, archives
    /// included (GATE-103).
    pub highest: BTreeMap<String, u64>,
}

impl Clashes {
    /// Whether the base tip has `text` under `id`.
    pub fn tip_has(&self, id: &str, text: &str) -> bool {
        self.tip
            .get(id)
            .is_some_and(|t| t.iter().any(|t| t.text == text))
    }
}

/// The clashes of `added` (each ID the branch adds, with its texts at head) against the base tip
/// `base_sha`, and the duplicate IDs under the working tree's `head_spec_root`, against itself and
/// against the shared specs under `shared_root`.
pub fn find(
    git: &Git,
    base_sha: &str,
    spec_root: &str,
    head_spec_root: &Path,
    shared_root: Option<&Path>,
    added: &BTreeMap<String, BTreeSet<String>>,
) -> Result<Clashes> {
    let mut highest = crate::ids::highest_numbers(head_spec_root)?;
    let tree = git.tree(base_sha)?;
    let mut paths = tree.paths();
    let tip_root = base_spec_root(&tree, spec_root, &paths)?;
    let specs_dir = under_root(&tip_root, "specs/");
    let changes_dir = under_root(&tip_root, "changes/");
    // `specs/` first, as the gate orders the merge-base's, so its copy is the one named.
    paths.sort_by_key(|p| (!p.starts_with(&specs_dir), p.clone()));
    let mut tip: BTreeMap<String, Vec<TipScenario>> = BTreeMap::new();
    for path in &paths {
        let under = path.starts_with(&specs_dir) || path.starts_with(&changes_dir);
        if !under || !path.ends_with("/spec.md") {
            continue;
        }
        let content = tree.show(path)?;
        let live = spec::is_spec_path(path, &tip_root);
        for (s, text) in spec::scenario_texts(Path::new(path), &content) {
            let Some(id) = s.id else { continue };
            crate::ids::note_highest(&mut highest, &id);
            if live {
                tip.entry(id).or_default().push(TipScenario {
                    file: path.clone(),
                    line: s.line,
                    name: s.name,
                    text,
                });
            }
        }
    }
    let taken = added
        .iter()
        .filter(|(id, texts)| {
            tip.get(*id)
                .is_some_and(|theirs| !theirs.iter().any(|t| texts.contains(&t.text)))
        })
        .map(|(id, _)| id.clone())
        .collect();
    let mut duplicates = validate::duplicate_ids(head_spec_root)?;
    if let Some(shared_root) = shared_root {
        for id in crate::ids::used_ids(shared_root)? {
            crate::ids::note_highest(&mut highest, &id);
        }
        duplicates.extend(shared_duplicates(head_spec_root, shared_root)?);
    }
    Ok(Clashes {
        tip,
        taken,
        duplicates,
        highest,
    })
}

/// For each shared ID, in any capability, that a local scenario reuses: the first local copy and
/// the shared one.
fn shared_duplicates(spec_root: &Path, shared_root: &Path) -> Result<Vec<Duplicate>> {
    let mut shared = BTreeMap::new();
    for s in spec::load_scenarios(shared_root)? {
        if let Some(id) = s.id {
            shared.entry(id).or_insert((s.file, s.line));
        }
    }
    let mut out = Vec::new();
    for s in spec::load_scenarios(spec_root)? {
        let Some(id) = s.id else { continue };
        // Removed once found, so each ID is reported once.
        if let Some(second) = shared.remove(&id) {
            out.push(Duplicate {
                id,
                first: (s.file, s.line),
                second,
            });
        }
    }
    Ok(out)
}

/// The next free ID for `id`: its prefix's highest number plus one, zero-padded like `id`
/// (GATE-103). `None` when `id` is not `<PREFIX>-<number>`.
pub fn next_free(id: &str, highest: &BTreeMap<String, u64>) -> Option<String> {
    let (prefix, digits) = id.rsplit_once('-')?;
    let next = highest.get(prefix).copied().unwrap_or(0) + 1;
    Some(format!("{prefix}-{next:0width$}", width = digits.len()))
}

/// Take the next free ID for `id`, as [`next_free`], and count it as used so the next clash of
/// the same prefix gets the number after it (IDS-033).
pub fn take_next(id: &str, highest: &mut BTreeMap<String, u64>) -> Option<String> {
    let to = next_free(id, highest)?;
    crate::ids::note_highest(highest, &to);
    Some(to)
}
