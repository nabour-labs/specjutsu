//! `sj ids rebase --base <ref>`: renumber the IDs an open change took that the base branch also
//! took, by the gate's clash rules (IDS-029..034).

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use anyhow::{Context, Result};
use regex::Regex;

use crate::config::Config;
use crate::git::{Git, Tree};
use crate::spec::{self, base_spec_root, Scenario};
use crate::{testscan, trace};

/// One ID `sj ids rebase` renumbered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Renumbered {
    pub from: String,
    pub to: String,
    pub name: String,
    pub file: PathBuf,
    pub line: usize,
    /// The files the rewrite changed: the delta spec, then the change's `tasks.md` if any of
    /// its task lines named the ID (IDS-030), then each test file whose links to the ID were
    /// rewritten (IDS-031).
    pub changed: Vec<PathBuf>,
    /// Each test linked to the old ID whose link could not be rewritten, as (file relative to
    /// the root, line, test name), so it is not left silently on the base's scenario.
    pub not_renumbered: Vec<(PathBuf, usize, String)>,
    /// The tests whose links moved to the new ID, as (file relative to the root, test name)
    /// (LEDGER-025, LEDGER-027).
    pub tests: Vec<(PathBuf, String)>,
    /// Each line that still names the old ID after the edits and isn't the base tip's, as (file
    /// relative to the root, line): left as it is, since it may mean the base's scenario (IDS-061).
    pub still_names: Vec<(String, usize)>,
}

/// What `sj ids rebase` would do: the IDs it renumbers and the files' new contents, written
/// only by [`RebasePlan::write`], so a dry run (IDS-035) computes the same and writes nothing.
#[derive(Debug, Default)]
pub struct RebasePlan {
    pub renumbered: Vec<Renumbered>,
    root: PathBuf,
    edits: Edits,
}

impl RebasePlan {
    /// Write each changed file's new content, then append a `renumbered` ledger record per
    /// renumber, so the moved tests' earlier records count for the new ID (LEDGER-025).
    pub fn write(&self) -> Result<()> {
        for (path, content) in self.edits.bytes()? {
            std::fs::write(path, content)
                .with_context(|| format!("cannot write {}", path.display()))?;
        }
        let renumbers: Vec<crate::ledger::Renumbering<'_>> = self
            .renumbered
            .iter()
            .map(|r| (r.from.as_str(), r.to.as_str(), r.tests.as_slice()))
            .collect();
        crate::ledger::record_renumbers(&self.root, &renumbers).context(
            "the files were already rewritten, but the ledger's renumbered records could not \
             be appended",
        )
    }
}

/// New file contents not yet written, read back in place of the file on disk.
#[derive(Debug, Default)]
struct Edits {
    text: BTreeMap<PathBuf, String>,
    /// The bytes on disk of each test file read, which its new text is written back with.
    originals: BTreeMap<PathBuf, Vec<u8>>,
}

impl Edits {
    fn read(&self, path: &Path) -> Result<String> {
        match self.text.get(path) {
            Some(content) => Ok(content.clone()),
            None => std::fs::read_to_string(path)
                .with_context(|| format!("cannot read {}", path.display())),
        }
    }

    /// [`Edits::read`] for the test file at `rel`, relative to `root`.
    fn read_test(&mut self, root: &Path, rel: &Path) -> Result<String> {
        let path = root.join(rel);
        if let Some(content) = self.text.get(&path) {
            return Ok(content.clone());
        }
        let rel = rel.to_string_lossy().replace('\\', "/");
        let original = testscan::read_to_edit(root, &rel)?;
        let content = testscan::bytes::decode(&original);
        self.originals.insert(path, original);
        Ok(content)
    }

    fn set(&mut self, path: &Path, content: String) {
        self.text.insert(path.to_path_buf(), content);
    }

    /// Each changed file and the bytes to write to it.
    fn bytes(&self) -> Result<Vec<(&Path, Vec<u8>)>> {
        self.text
            .iter()
            .map(|(path, content)| {
                let bytes = match self.originals.get(path) {
                    Some(original) => testscan::bytes::encode(original, content)
                        .with_context(|| format!("cannot write {}", path.display()))?,
                    None => content.clone().into_bytes(),
                };
                Ok((path.as_path(), bytes))
            })
            .collect()
    }

    /// Whether `path` is a test file read that isn't UTF-8.
    fn not_utf_8(&self, path: &Path) -> bool {
        self.originals
            .get(path)
            .is_some_and(|b| std::str::from_utf8(b).is_err())
    }
}

/// Plan how to renumber the scenarios in the open changes' delta specs under
/// `root`/`spec_root_rel` whose ID clashes with `base` (taken on the base tip, or duplicated at
/// head) and whose text the base tip doesn't have under that ID. Each takes the next free
/// number, and the tests linked to it at head but not at the base tip follow it.
pub fn rebase(
    root: &Path,
    config: &Config,
    spec_root_rel: &Path,
    base: &str,
) -> Result<RebasePlan> {
    let git = Git::new(root);
    let base_sha = git.resolve(base)?;
    let head_sha = git.resolve("HEAD")?;
    if let Some(what) = in_progress(root, &git)? {
        anyhow::bail!("{what} is in progress: commit or abort it first, then run sj ids rebase");
    }
    let mb = git.merge_base(&base_sha, &head_sha)?;
    let spec_root = spec_root_rel.to_string_lossy().replace('\\', "/");

    // The IDs on the merge-base, as the gate reads them.
    let mb_tree = git.tree(&mb)?;
    let mb_paths = mb_tree.paths();
    let mb_root = base_spec_root(&mb_tree, &spec_root, &mb_paths)?;
    let mut mb_ids = BTreeSet::new();
    for path in &mb_paths {
        if spec::is_spec_path(path, &mb_root) {
            let content = mb_tree.show(path)?;
            mb_ids.extend(spec::fingerprints(&content).into_iter().map(|f| f.id));
        }
    }

    let head_spec_root = root.join(spec_root_rel);
    let changes_dir = head_spec_root.join("changes");
    // The `specs/` scenarios at head and on the base tip, by (capability, requirement, name):
    // a MODIFIED scenario matching one is a copy and keeps its ID (IDS-039, IDS-043).
    let mut originals: BTreeSet<CopyKey> = BTreeSet::new();
    let tip_tree = git.tree(&base_sha)?;
    let tip_paths = tip_tree.paths();
    let tip_root = base_spec_root(&tip_tree, &spec_root, &tip_paths)?;
    for path in &tip_paths {
        let Some(cap) = path
            .strip_prefix(tip_root.trim_end_matches('/'))
            .and_then(|rest| rest.strip_prefix('/'))
            .and_then(capability_in_specs)
        else {
            continue;
        };
        let content = tip_tree.show(path)?;
        originals.extend(origin_keys(cap, Path::new(path), &content));
    }
    let mut head_ids: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    // The open changes' identified scenarios that are not MODIFIED copies, the only ones
    // renumbered (IDS-039, IDS-043): (ID, file, line, name, text).
    let mut in_changes = Vec::new();
    // The identified scenarios outside the open changes, in `specs/`: a clash there can't be
    // renumbered and is refused (IDS-037). A change's other copies are left alone (IDS-039).
    let mut elsewhere = Vec::new();
    let mut head_scenarios = Vec::new();
    // (file, line, text) of each identified scenario at head, to tell a duplicate's copies apart.
    let mut scenario_lines: Vec<(PathBuf, usize, String)> = Vec::new();
    let mut texts = Vec::new();
    for file in spec::discover_spec_files(&head_spec_root)? {
        let content = std::fs::read_to_string(&file)
            .with_context(|| format!("cannot read {}", file.display()))?;
        let rel = file.strip_prefix(&head_spec_root).unwrap_or(&file);
        let rel = rel.to_string_lossy().replace('\\', "/");
        if let Some(cap) = capability_in_specs(&rel) {
            originals.extend(origin_keys(cap, &file, &content));
        }
        texts.push((file, rel, content));
    }
    for (file, rel, content) in &texts {
        let copies = capability_in_change(rel)
            .map(|cap| copy_lines(cap, content, &originals))
            .unwrap_or_default();
        for (s, text) in spec::scenario_texts(file, content) {
            head_scenarios.push(s.clone());
            let Some(id) = s.id else { continue };
            scenario_lines.push((file.clone(), s.line, text.clone()));
            if !file.starts_with(&changes_dir) {
                elsewhere.push((id.clone(), file.clone(), s.line, text.clone()));
            } else if !copies.contains(&s.line) {
                in_changes.push((id.clone(), file.clone(), s.line, s.name, text.clone()));
            }
            if !mb_ids.contains(&id) {
                head_ids.entry(id).or_default().insert(text);
            }
        }
    }

    let shared_root = super::shared_root(root)?;
    let mut clashes = super::clash::find(
        &git,
        &base_sha,
        &spec_root,
        &head_spec_root,
        shared_root.as_deref(),
        &head_ids,
    )?;
    let taken: BTreeSet<&String> = clashes.taken.iter().collect();
    // Of a duplicate, the copy whose text the base tip lacks under that ID is renumbered: the
    // branch's, wherever the gate orders it (IDS-045). When both are the branch's, the copy the
    // gate names second (IDS-038).
    let text_at: BTreeMap<(&Path, usize), &str> = scenario_lines
        .iter()
        .map(|(file, line, text)| ((file.as_path(), *line), text.as_str()))
        .collect();
    let branch_copy = |id: &String, at: &(PathBuf, usize)| {
        text_at
            .get(&(at.0.as_path(), at.1))
            .is_some_and(|text| !clashes.tip_has(id, text))
    };
    let renumber_copies: BTreeSet<(&String, &Path, usize)> = clashes
        .duplicates
        .iter()
        .filter_map(|d| {
            let at = match (branch_copy(&d.id, &d.first), branch_copy(&d.id, &d.second)) {
                (true, false) => &d.first,
                (_, true) => &d.second,
                (false, false) => return None,
            };
            Some((&d.id, at.0.as_path(), at.1))
        })
        .collect();
    let mut highest = std::mem::take(&mut clashes.highest);
    let clashes_at = |id: &String, file: &Path, line: usize, text: &str| {
        (taken.contains(id) || renumber_copies.contains(&(id, file, line)))
            && !clashes.tip_has(id, text)
    };

    // A clash outside an open change is refused before anything is written.
    let stuck: Vec<String> = elsewhere
        .iter()
        .filter(|(id, file, line, text)| clashes_at(id, file, *line, text))
        .map(|(id, file, line, _)| {
            let shown = file.strip_prefix(root).unwrap_or(file);
            let shown = shown.display().to_string().replace('\\', "/");
            format!("{id} at {shown}:{line}")
        })
        .collect();
    if !stuck.is_empty() {
        anyhow::bail!(
            "{} clash{} with {base} outside an open change, so sj ids rebase \
             can't renumber {}: {}; renumber {} by hand",
            stuck.len(),
            if stuck.len() == 1 { "" } else { "es" },
            if stuck.len() == 1 { "it" } else { "them" },
            stuck.join(", "),
            if stuck.len() == 1 { "it" } else { "them" },
        );
    }

    in_changes.sort_by(|a, b| (&a.0, &a.1, a.2).cmp(&(&b.0, &b.1, b.2)));
    let mut out = Vec::new();
    for (id, file, line, name, text) in in_changes {
        if !clashes_at(&id, &file, line, &text) {
            continue;
        }
        let Some(to) = super::clash::take_next(&id, &mut highest) else {
            continue;
        };
        out.push(Renumbered {
            from: id,
            to,
            name,
            file,
            line,
            changed: Vec::new(),
            not_renumbered: Vec::new(),
            tests: Vec::new(),
            still_names: Vec::new(),
        });
    }
    let test_links = if out.is_empty() {
        TestLinks::default()
    } else {
        let shared = match &shared_root {
            Some(shared) => spec::load_scenarios(shared)?,
            None => Vec::new(),
        };
        TestLinks::new(root, config, &tip_tree, &tip_root, &head_scenarios, shared)?
    };
    let mut edits = Edits::default();
    for r in &mut out {
        rewrite_heading(&mut edits, r)?;
        r.changed.push(r.file.clone());
        let change = r
            .file
            .strip_prefix(&changes_dir)
            .ok()
            .and_then(|p| p.components().next());
        if let Some(change) = change {
            let tasks = changes_dir.join(change).join("tasks.md");
            if rewrite_tasks(&mut edits, &tasks, &r.from, &r.to)? {
                r.changed.push(tasks);
            }
            let approval = changes_dir
                .join(change)
                .join(crate::authoring::approval::FILE);
            if rewrite_approval(&mut edits, &approval, &r.from, &r.to)? {
                r.changed.push(approval);
            }
        }
        let tests = test_links.rewrite(&mut edits, root, &r.from, &r.to)?;
        r.changed
            .extend(tests.changed.into_iter().map(|rel| root.join(rel)));
        r.not_renumbered = tests.not_renumbered;
        r.tests = tests.moved;
    }
    if !out.is_empty() {
        find_still_named(&mut out, &edits, root, &git, &base_sha)?;
    }
    Ok(RebasePlan {
        renumbered: out,
        root: root.to_path_buf(),
        edits,
    })
}

/// Fill each renumber's `still_names` from the files git tracks or would track, read as `edits`
/// leaves them. Links, binary files and files that can't be read are skipped, and so are
/// specjutsu's own: the ledger names old IDs by design.
fn find_still_named(
    renumbered: &mut [Renumbered],
    edits: &Edits,
    root: &Path,
    git: &Git,
    base_sha: &str,
) -> Result<()> {
    let words = renumbered
        .iter()
        .map(|r| Regex::new(&format!(r"\b{}\b", regex::escape(&r.from))))
        .collect::<Result<Vec<_>, _>>()?;
    for rel in git.files()? {
        let path = root.join(&rel);
        let is_file = std::fs::symlink_metadata(&path).is_ok_and(|m| m.is_file());
        // Only UTF-8 text is listed, so an edited test file that isn't stays out (IDS-063).
        if !is_file || crate::config::is_own_file(&rel) || edits.not_utf_8(&path) {
            continue;
        }
        let Ok(content) = edits.read(&path) else {
            continue;
        };
        if content.contains('\0') || !words.iter().any(|w| w.is_match(&content)) {
            continue;
        }
        // `lines` drops a `\r\n` too, so a checkout's line endings don't hide the base's line.
        let base = git.show_blob(base_sha, &rel)?.map(|(_, bytes)| bytes);
        let base = String::from_utf8_lossy(base.as_deref().unwrap_or_default());
        let base_lines: BTreeSet<&str> = base.lines().collect();
        for (i, line) in content.lines().enumerate() {
            if base_lines.contains(line) {
                continue;
            }
            for (r, word) in renumbered.iter_mut().zip(&words) {
                if word.is_match(line) {
                    r.still_names.push((rel.clone(), i + 1));
                }
            }
        }
    }
    Ok(())
}

/// The merge, rebase, git am, cherry-pick or revert in progress, if any (IDS-044, IDS-046,
/// IDS-058, IDS-059, IDS-060), from its markers in the per-worktree git dir. Their paths are
/// asked of git, not built on `.git/`: in a worktree `.git` is a file. `rebase-apply` serves
/// both a rebase and a `git am`; git writes `rebase-apply/applying` only for `git am`. A
/// failing git command is an error, not "none in progress".
fn in_progress(root: &Path, git: &Git) -> Result<Option<&'static str>> {
    let markers = [
        ("MERGE_HEAD", "a merge"),
        ("REBASE_HEAD", "a rebase"),
        ("rebase-merge", "a rebase"),
        ("rebase-apply", "a rebase"),
        ("CHERRY_PICK_HEAD", "a cherry-pick"),
        ("REVERT_HEAD", "a revert"),
    ];
    for (marker, what) in markers {
        let rel = git.run(&["rev-parse", "--git-path", marker])?;
        let path = root.join(rel.trim_end());
        if path.exists() {
            if marker == "rebase-apply" && path.join("applying").exists() {
                return Ok(Some("a git am"));
            }
            return Ok(Some(what));
        }
    }
    Ok(None)
}

/// The tests the trace matcher links to each ID at head and at the base tip.
#[derive(Default)]
struct TestLinks {
    head: trace::Report,
    head_tests: Vec<testscan::TestFn>,
    /// (ID, file, test name) of each link on the base tip.
    base: BTreeSet<(String, PathBuf, String)>,
}

impl TestLinks {
    fn new(
        root: &Path,
        config: &Config,
        tip: &Tree,
        tip_root: &str,
        head_scenarios: &[Scenario],
        shared: Vec<Scenario>,
    ) -> Result<Self> {
        let head_tests = testscan::scan_project(root, config)?.tests;
        let head = trace::build_report(head_scenarios, &head_tests);

        let paths = tip.paths();
        // A base test of a shared scenario is base-linked too.
        let mut scenarios = shared;
        for path in &paths {
            if spec::is_spec_path(path, tip_root) {
                scenarios.extend(spec::parse_scenarios(Path::new(path), &tip.show(path)?));
            }
        }
        let tests = testscan::scan_listed(root, config, &paths, |p| tip.show(p))?;
        let base = trace::build_report(&scenarios, &tests)
            .mapped
            .into_iter()
            .flat_map(|m| {
                m.tests
                    .into_iter()
                    .map(move |t| (m.id.clone(), t.file, t.name))
            })
            .collect();
        Ok(TestLinks {
            head,
            head_tests,
            base,
        })
    }

    /// Rewrite, in each test linked to `from` at head and not at the base tip, the link itself:
    /// the ID on each line the scanner read it from (its `spec:` comments, markers, group
    /// title, class and name). Returns the files changed and, as (file, line, test name), each
    /// such test whose link some line still holds, as a line a base-linked test also reads does.
    fn rewrite(&self, edits: &mut Edits, root: &Path, from: &str, to: &str) -> Result<Rewritten> {
        let link_lines = |t: &testscan::TestFn| -> BTreeSet<usize> {
            t.id_lines
                .iter()
                .filter(|(i, _)| i == from)
                .map(|(_, l)| *l)
                .collect()
        };
        let mut by_file: BTreeMap<&Path, Vec<&testscan::TestFn>> = BTreeMap::new();
        // Per file, the lines a test the base tip links to `from` reads it from: left as they are.
        let mut shared: BTreeMap<&Path, BTreeSet<usize>> = BTreeMap::new();
        for t in self.head.tests_for(from) {
            let full = self
                .head_tests
                .iter()
                .find(|f| f.file == t.file && f.line == t.line && f.name == t.name);
            let Some(full) = full else { continue };
            if self
                .base
                .contains(&(from.to_string(), t.file.clone(), t.name.clone()))
            {
                shared
                    .entry(full.file.as_path())
                    .or_default()
                    .extend(link_lines(full));
            } else {
                by_file.entry(full.file.as_path()).or_default().push(full);
            }
        }
        let Some(id) = IdRewrite::new(from, to) else {
            return Ok(Rewritten::default());
        };
        let mut out = Rewritten::default();
        for (rel, tests) in by_file {
            let path = root.join(rel);
            let content = edits.read_test(root, rel)?;
            let mut lines: Vec<String> =
                content.split_inclusive('\n').map(str::to_string).collect();
            let keep = shared.get(rel).cloned().unwrap_or_default();
            // Each line rewritten once, though several tests may read the ID from it.
            let mut rewritten = BTreeSet::new();
            for line in tests.iter().flat_map(|t| link_lines(t)) {
                if keep.contains(&line) || rewritten.contains(&line) {
                    continue;
                }
                let new = lines.get(line.wrapping_sub(1)).and_then(|l| id.apply(l));
                if let Some(new) = new {
                    lines[line - 1] = new;
                    rewritten.insert(line);
                }
            }
            for t in &tests {
                let held = link_lines(t);
                if held.is_empty() || !held.is_subset(&rewritten) {
                    out.not_renumbered
                        .push((rel.to_path_buf(), t.line, t.name.clone()));
                } else {
                    out.moved.push((rel.to_path_buf(), t.name.clone()));
                }
            }
            let new_content = lines.concat();
            if new_content != content {
                edits.set(&path, new_content);
                out.changed.push(rel.to_path_buf());
            }
        }
        Ok(out)
    }
}

/// What [`TestLinks::rewrite`] did for one ID.
#[derive(Default)]
struct Rewritten {
    changed: Vec<PathBuf>,
    not_renumbered: Vec<(PathBuf, usize, String)>,
    /// (file relative to the root, test name) of each test whose every link was rewritten.
    moved: Vec<(PathBuf, String)>,
}

/// Replaces each whole occurrence of one ID with another: as written (`MATH-002`), or as a
/// name's `_`-separated segments (`math_002`, `MATH_002`), keeping the prefix's case.
struct IdRewrite {
    re: Regex,
    prefix: String,
    num: String,
}

impl IdRewrite {
    fn new(from: &str, to: &str) -> Option<Self> {
        let (fp, fnum) = from.rsplit_once('-')?;
        let (tp, tnum) = to.rsplit_once('-')?;
        let re = Regex::new(&format!(
            r"(?i)(^|[^A-Za-z0-9])({}[-_]){}($|[^0-9])",
            regex::escape(fp),
            regex::escape(fnum)
        ))
        .ok()?;
        Some(IdRewrite {
            re,
            prefix: tp.to_string(),
            num: tnum.to_string(),
        })
    }

    /// `line` with the ID replaced, or `None` when it doesn't hold the ID.
    fn apply(&self, line: &str) -> Option<String> {
        if !self.re.is_match(line) {
            return None;
        }
        let out = self.re.replace_all(line, |c: &regex::Captures| {
            let written = &c[2];
            let prefix = &written[..written.len() - 1];
            let sep = &written[written.len() - 1..];
            let new_prefix = if prefix.chars().all(|ch| !ch.is_ascii_uppercase()) {
                self.prefix.to_ascii_lowercase()
            } else {
                self.prefix.clone()
            };
            format!("{}{new_prefix}{sep}{}{}", &c[1], self.num, &c[3])
        });
        Some(out.into_owned())
    }
}

/// A scenario's (capability, requirement, name), the ID and `[keep]` left out.
type CopyKey = (String, String, String);

/// The capability of a `specs/<capability>/spec.md` path relative to the spec root.
fn capability_in_specs(rel: &str) -> Option<&str> {
    rel.strip_prefix("specs/")?.strip_suffix("/spec.md")
}

/// The capability of a `changes/<change>/specs/<capability>/spec.md` path relative to the spec
/// root.
fn capability_in_change(rel: &str) -> Option<&str> {
    let (_, rest) = rel.strip_prefix("changes/")?.split_once('/')?;
    capability_in_specs(rest)
}

/// The keys of the scenarios in a `specs/` file.
fn origin_keys(cap: &str, file: &Path, content: &str) -> Vec<CopyKey> {
    use crate::authoring::blocks;
    spec::locate_scenarios(file, content)
        .into_iter()
        .map(|l| {
            let requirement = l.requirement.as_deref().unwrap_or_default();
            (
                cap.to_string(),
                blocks::normalize_name(requirement),
                l.scenario.name,
            )
        })
        .collect()
}

/// The 1-based heading lines of a delta's MODIFIED scenarios that copy one of `originals`, a
/// RENAMED requirement matched by its old name.
fn copy_lines(cap: &str, content: &str, originals: &BTreeSet<CopyKey>) -> BTreeSet<usize> {
    use crate::authoring::blocks;
    let lines: Vec<&str> = content.split('\n').collect();
    let mask = blocks::fence_mask(&lines);
    let delta = blocks::parse_delta(content);
    let mut out = BTreeSet::new();
    for b in &delta.modified {
        let requirement = blocks::normalize_name(blocks::name_before(&delta.renamed, &b.name));
        for s in blocks::scenarios_in(&lines, &mask, b.lines.clone()) {
            if originals.contains(&(cap.to_string(), requirement.clone(), s.name)) {
                out.insert(s.line);
            }
        }
    }
    out
}

/// Replace `r.from` with `r.to` on the heading line `r.line` of `r.file`, changing no other byte.
fn rewrite_heading(edits: &mut Edits, r: &Renumbered) -> Result<()> {
    let content = edits.read(&r.file)?;
    let mut out = String::with_capacity(content.len());
    for (i, line) in content.split_inclusive('\n').enumerate() {
        if i + 1 == r.line {
            out.push_str(&line.replacen(&r.from, &r.to, 1));
        } else {
            out.push_str(line);
        }
    }
    edits.set(&r.file, out);
    Ok(())
}

/// Rename `from` to `to` in the change's approval file, keeping its hash and date, since the
/// hash doesn't cover the ID (IDS-062). Returns whether it was rewritten: a missing or
/// unreadable approval, or one without a line for `from`, is left as it is.
fn rewrite_approval(edits: &mut Edits, approval: &Path, from: &str, to: &str) -> Result<bool> {
    use crate::authoring::approval;
    if !approval.is_file() {
        return Ok(false);
    }
    let content = edits.read(approval)?;
    let Ok(mut a) = approval::parse(&content) else {
        return Ok(false);
    };
    let date = content.lines().find_map(|l| {
        let d = l
            .strip_suffix('\r')
            .unwrap_or(l)
            .strip_prefix("approved ")?;
        chrono::NaiveDate::parse_from_str(d, "%Y-%m-%d").ok()
    });
    let (Some(date), Some(hash)) = (date, a.scenarios.remove(from)) else {
        return Ok(false);
    };
    a.scenarios.insert(to.to_string(), hash);
    edits.set(approval, approval::render(&a, date));
    Ok(true)
}

/// Replace `from` with `to` inside the parentheses of `tasks`' task lines, outside fenced code.
/// A range holding `from` becomes `to` followed by what is left of the range. No other byte
/// changes. Returns whether the file changed; a missing file is left alone.
fn rewrite_tasks(edits: &mut Edits, tasks: &Path, from: &str, to: &str) -> Result<bool> {
    static TASK: OnceLock<Regex> = OnceLock::new();
    static PARENS: OnceLock<Regex> = OnceLock::new();
    let task_re = TASK.get_or_init(|| Regex::new(r"^\s*[-*] \[( |x|X)\]\s").unwrap());
    let parens_re = PARENS.get_or_init(|| Regex::new(r"\(([^()]*)\)").unwrap());
    if !tasks.is_file() {
        return Ok(false);
    }
    let content = edits.read(tasks)?;
    let raw: Vec<&str> = content.split_inclusive('\n').collect();
    let lines: Vec<&str> = raw
        .iter()
        .map(|l| l.trim_end_matches(['\n', '\r']))
        .collect();
    let mask = crate::authoring::blocks::fence_mask(&lines);
    let mut out = String::with_capacity(content.len());
    for (i, line) in raw.iter().enumerate() {
        if mask[i] || !task_re.is_match(lines[i]) {
            out.push_str(line);
            continue;
        }
        let rewritten = parens_re.replace_all(line, |c: &regex::Captures| {
            let list: Vec<String> = c[1]
                .split(',')
                .map(|piece| {
                    let item = piece.trim();
                    match rewrite_item(item, from, to) {
                        Some(new) => piece.replacen(item, &new, 1),
                        None => piece.to_string(),
                    }
                })
                .collect();
            format!("({})", list.join(","))
        });
        out.push_str(&rewritten);
    }
    if out == content {
        return Ok(false);
    }
    edits.set(tasks, out);
    Ok(true)
}

/// `item` with `from` replaced by `to`, if `item` is `from` or a range holding it: the range
/// becomes `to` followed by the parts of it left over.
fn rewrite_item(item: &str, from: &str, to: &str) -> Option<String> {
    static RANGE: OnceLock<Regex> = OnceLock::new();
    let re = RANGE.get_or_init(|| {
        Regex::new(r"^([A-Z][A-Z0-9]*)-([0-9]+)\.\.((?:[A-Z][A-Z0-9]*-)?)([0-9]+)$").unwrap()
    });
    if item == from {
        return Some(to.to_string());
    }
    let c = re.captures(item)?;
    let (prefix, start, end_prefix) = (&c[1], &c[2], &c[3]);
    if !end_prefix.is_empty() && end_prefix != format!("{prefix}-") {
        return None;
    }
    let (from_prefix, from_num) = from.rsplit_once('-')?;
    let n: u64 = from_num.parse().ok()?;
    let a: u64 = start.parse().ok()?;
    let b: u64 = c[4].parse().ok()?;
    if from_prefix != prefix || n < a || n > b {
        return None;
    }
    let width = start.len();
    let part = |x: u64, y: u64| {
        if x == y {
            format!("{prefix}-{x:0width$}")
        } else {
            format!("{prefix}-{x:0width$}..{end_prefix}{y:0width$}")
        }
    };
    let mut parts = vec![to.to_string()];
    if n > a {
        parts.push(part(a, n - 1));
    }
    if n < b {
        parts.push(part(n + 1, b));
    }
    Some(parts.join(", "))
}
