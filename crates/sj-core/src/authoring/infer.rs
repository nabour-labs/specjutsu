//! `sj spec infer`: draft scenarios from existing tests.

use std::path::{Path, PathBuf};

use anyhow::{bail, Context, Result};

use crate::config::{Config, Runner};
use crate::{ids, spec, testscan, trace};

/// One scenario `sj spec infer` would draft from an untraced test.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Draft {
    pub id: String,
    pub heading: String,
    /// The test's file, relative to the project root.
    pub file: PathBuf,
    pub line: usize,
    /// The test's suite runner, which picks the `spec:` comment syntax.
    pub suite: Option<Runner>,
    /// The drafted WHEN, after `- **WHEN** `; `None` when there was nothing to draft from.
    pub when: Option<String>,
    /// The drafted THEN, after `- **THEN** `; `None` when there was nothing to draft from.
    pub then: Option<String>,
}

/// What a dry run would draft, and the tests under its paths it left out.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DryRun {
    /// The capability the drafts belong to.
    pub capability: String,
    pub drafts: Vec<Draft>,
    /// Tests that already carry a scenario ID.
    pub linked: usize,
    /// Untraced tests marked skip, todo or fixme.
    pub skipped: usize,
}

/// Draft scenarios for the untraced tests in suite files under `paths` (SPEC-048, SPEC-049,
/// SPEC-056). Paths are relative to `root` or absolute. Tests that carry a scenario ID and
/// skipped tests are left out; drafts are numbered after the highest number the capability's
/// prefix has used under `spec_root`. Errors when no untraced test is left, and writes nothing.
pub fn dry_run(
    root: &Path,
    config: &Config,
    spec_root: &Path,
    paths: &[PathBuf],
    capability: Option<&str>,
) -> Result<DryRun> {
    if let Some(c) = capability {
        if !super::is_kebab(c) {
            bail!("capability `{c}` must be kebab-case (lowercase letters, digits and hyphens)");
        }
    }
    let mut scenarios = spec::load_scenarios(spec_root)?;
    // A shared scenario, whoever owns it, traces its tests and takes its number.
    if let Some(shared) = ids::shared_root(root)? {
        scenarios.extend(spec::load_scenarios(&shared)?);
    }
    let scan = testscan::scan_project(root, config)?;
    // The IDs each scanned test carries in its name or `spec:` comments.
    let carried: Vec<Vec<String>> = scan
        .tests
        .iter()
        .map(|t| {
            let mut ids: Vec<String> = t.name_ids.iter().chain(&t.comment_ids).cloned().collect();
            ids.sort();
            ids.dedup();
            ids
        })
        .collect();
    let targets: Vec<PathBuf> = paths.iter().map(|p| resolve(root, p)).collect();
    let targeted: Vec<testscan::TestFn> = scan
        .tests
        .into_iter()
        .filter(|t| {
            let file = resolve(root, &t.file);
            targets.iter().any(|p| file.starts_with(p))
        })
        .collect();
    let untraced = trace::untraced(&scenarios, &targeted);
    let linked = targeted.len() - untraced.len();
    let (skipped, selected): (Vec<_>, Vec<_>) = untraced.into_iter().partition(|t| t.skipped);
    if selected.is_empty() {
        let given: Vec<String> = paths.iter().map(|p| shown(p)).collect();
        bail!("no untraced tests under {}", given.join(" "));
    }
    let capability = match capability {
        Some(c) => c.to_string(),
        None => capability_from_folders(&selected)?,
    };
    // Configured prefix first, then the one the capability's IDs use, then the folder name
    // (SPEC-083).
    let prefixes = ids::effective_prefixes(spec_root, &config.id_prefixes)?;
    ids::check_prefix_free(spec_root, &prefixes, &capability)?;
    let prefix = ids::prefix_for(&prefixes, &capability);
    if prefix.is_empty() {
        bail!(
            "capability `{capability}` has no letters to make a prefix; \
             map it in [ids.prefixes] in specjutsu.toml"
        );
    }
    let number = |id: &str| -> Option<u64> {
        let (p, n) = id.rsplit_once('-')?;
        (p == prefix).then(|| n.parse().ok()).flatten()
    };
    let mut used = ids::used_ids(spec_root)?;
    used.extend(ids::shared_ids(root)?);
    let mut next = carried
        .iter()
        .flatten()
        .chain(&used)
        .filter_map(|id| number(id))
        .max()
        .unwrap_or(0);
    // A test whose name carries an ID with this prefix keeps it (SPEC-068), unless another
    // scanned test carries it too or a scenario ever used it (SPEC-071).
    let mut drafts = Vec::new();
    // Each JS or TS draft's titles, groups first (SPEC-086).
    let mut titles: Vec<Vec<String>> = Vec::new();
    // Each test file's text, read once.
    let mut contents: std::collections::HashMap<PathBuf, String> = Default::default();
    for t in selected {
        let id = match t.name_ids.iter().find(|id| number(id).is_some()) {
            Some(id) => {
                let carriers = carried.iter().filter(|ids| ids.contains(id)).count();
                if carriers > 1 || used.contains(id) {
                    let why = if carriers > 1 {
                        "another test carries it too"
                    } else {
                        "a scenario already used it"
                    };
                    bail!(
                        "test {} in {} carries {id}, but {why}; rename the test",
                        t.name,
                        shown(&t.file)
                    );
                }
                id.clone()
            }
            None => {
                next += 1;
                format!("{prefix}-{next:03}")
            }
        };
        let own: Vec<String> = if t.titles.is_empty() {
            t.name.split(" > ").map(str::to_string).collect()
        } else {
            t.titles.clone()
        };
        let heading = if is_js(t.suite) {
            js_heading(own.last().map(String::as_str).into_iter())
        } else {
            heading_from_test(&t.name, t.suite)
        };
        titles.push(own);
        if !contents.contains_key(&t.file) {
            let rel = shown(&t.file);
            let text = testscan::read_test_file(root, &rel)?
                .with_context(|| format!("cannot read {rel}"))?;
            contents.insert(t.file.clone(), text);
        }
        let (when, then) = match lang_of(t.suite, &t.file) {
            Some(lang) => draft_steps(
                &body_statements(&contents[&t.file], t.line, t.end_line, lang),
                lang,
            ),
            None => (None, None),
        };
        drafts.push(Draft {
            id,
            heading,
            file: t.file.clone(),
            line: t.line,
            suite: t.suite,
            when,
            then,
        });
    }
    // A JS or TS test whose own title would give another test in its file the same heading
    // keeps its group titles (SPEC-086). Restored headings are checked again, until none
    // clashes or every clashing test already has all its titles.
    loop {
        let restore: Vec<usize> = (0..drafts.len())
            .filter(|&i| {
                let d = &drafts[i];
                is_js(d.suite)
                    && d.heading != js_heading(titles[i].iter().map(String::as_str))
                    && drafts
                        .iter()
                        .enumerate()
                        .any(|(j, o)| j != i && o.file == d.file && o.heading == d.heading)
            })
            .collect();
        if restore.is_empty() {
            break;
        }
        for i in restore {
            drafts[i].heading = js_heading(titles[i].iter().map(String::as_str));
        }
    }
    Ok(DryRun {
        capability,
        drafts,
        linked,
        skipped: skipped.len(),
    })
}

/// Write the dry run's drafts as `changes/<change>/` under `spec_root` (SPEC-050, SPEC-053):
/// a proposal, one task per test file, and an ADDED delta with one `[keep]` requirement per
/// test file whose scenarios ask for the behaviour. Refuses, writing nothing, when `change`
/// is not kebab-case or the folder exists (SPEC-051). Then links each test to its draft with a
/// `spec:` comment (SPEC-054); when that fails, the change folder is removed again. Returns the
/// folder and the drafts with the lines their tests are on once the comments are in (SPEC-067).
pub fn write(
    root: &Path,
    spec_root: &Path,
    change: &str,
    run: &DryRun,
) -> Result<(PathBuf, Vec<Draft>)> {
    if !super::is_kebab(change) {
        bail!("change name `{change}` must be kebab-case (lowercase letters, digits and hyphens)");
    }
    let dir = spec_root.join("changes").join(change);
    if change == "archive" || dir.exists() {
        bail!("change {change} already exists");
    }
    let (edits, lines) = plan_links(root, &run.drafts)?;
    let drafts: Vec<Draft> = run
        .drafts
        .iter()
        .zip(lines)
        .map(|(d, line)| Draft { line, ..d.clone() })
        .collect();
    let mut files: Vec<(String, Vec<&Draft>)> = Vec::new();
    for d in &drafts {
        let file = shown(&d.file);
        match files.iter_mut().find(|(f, _)| *f == file) {
            Some((_, ds)) => ds.push(d),
            None => files.push((file, vec![d])),
        }
    }
    let cap = &run.capability;
    let target = spec_root.join("specs").join(cap).join("spec.md");
    // The capability's spec and every open change's delta for it (SPEC-069).
    let mut sources = vec![target.clone()];
    for c in super::open_changes(spec_root)? {
        sources.push(c.dir.join("specs").join(cap).join("spec.md"));
    }
    let mut existing = Vec::new();
    for s in &sources {
        existing.extend(existing_names(s)?);
    }
    let names = requirement_names(&files, &existing)?;
    let mut spec = String::from("## ADDED Requirements\n");
    let mut tasks = String::from("# Tasks\n\n## 1. Keep the tested behaviour\n");
    for (i, ((file, drafts), name)) in files.iter().zip(&names).enumerate() {
        spec.push_str(&format!(
            "\n### Requirement: {name}\nThe system SHALL keep the behaviour that {file} tests.\n"
        ));
        for d in drafts {
            let at = format!("{file}:{}", d.line);
            let ask =
                |what: &str| format!("[NEEDS CLARIFICATION: what the test {what} — see {at}]");
            let when = d.when.clone().unwrap_or_else(|| ask("sets up"));
            let then = d.then.clone().unwrap_or_else(|| ask("checks"));
            spec.push_str(&format!(
                "\n#### Scenario: {} [keep] {}\n- **WHEN** {when}\n- **THEN** {then}\n\
                 - [NEEDS CLARIFICATION: confirm the drafted steps — see {at}]\n",
                d.id, d.heading
            ));
        }
        let ids: Vec<&str> = drafts.iter().map(|d| d.id.as_str()).collect();
        tasks.push_str(&format!(
            "- [ ] 1.{} Keep the behaviour that {file} tests ({})\n",
            i + 1,
            id_list(&ids)
        ));
    }
    let (new, modified) = if sources.iter().any(|s| s.is_file()) {
        ("None.".to_string(), format!("- `{cap}`"))
    } else {
        (format!("- `{cap}`"), "None.".to_string())
    };
    let proposal = format!(
        "## Why\n\nExisting tests prove behaviour of {cap} that no scenario describes. \
         `sj spec infer` drafted these scenarios from them.\n\n\
         ## What Changes\n\n- Add `[keep]` scenarios for {cap}, one per existing test. Their \
         steps are drafted from the tests: check each against the behaviour its test proves, \
         and replace or remove the review markers.\n\n\
         ## Capabilities\n\n### New Capabilities\n\n{new}\n\n### Modified Capabilities\n\n\
         {modified}\n\n## Impact\n\nSpecs, and one `spec:` comment line above each test that links it.\n"
    );
    let written = (|| -> Result<()> {
        let cap_dir = dir.join("specs").join(cap);
        std::fs::create_dir_all(&cap_dir)
            .with_context(|| format!("cannot create {}", cap_dir.display()))?;
        for (path, text) in [
            (dir.join("proposal.md"), proposal),
            (dir.join("tasks.md"), tasks),
            (cap_dir.join("spec.md"), spec),
        ] {
            std::fs::write(&path, text)
                .with_context(|| format!("cannot write {}", path.display()))?;
        }
        Ok(())
    })()
    .and_then(|()| apply_links(&edits));
    if let Err(e) = written {
        // The folder did not exist before this run, so removing it leaves no partial change.
        let _ = std::fs::remove_dir_all(&dir);
        return Err(e);
    }
    Ok((dir, drafts))
}

/// A test file's path, its old bytes and its bytes with the `spec:` comments in.
type Edit = (PathBuf, Vec<u8>, Vec<u8>);

/// Work out the `spec: <ID>` comment above each draft's test (SPEC-054), and each draft's line
/// once the comments are in: its line plus the comments inserted at or above it (SPEC-067).
fn plan_links(root: &Path, drafts: &[Draft]) -> Result<(Vec<Edit>, Vec<usize>)> {
    let mut files: Vec<(PathBuf, Vec<usize>)> = Vec::new();
    for (i, d) in drafts.iter().enumerate() {
        let path = root.join(&d.file);
        match files.iter_mut().find(|(f, _)| *f == path) {
            Some((_, ds)) => ds.push(i),
            None => files.push((path, vec![i])),
        }
    }
    let mut lines: Vec<usize> = drafts.iter().map(|d| d.line).collect();
    let mut edits: Vec<Edit> = Vec::new();
    for (path, ds) in files {
        let bytes = testscan::read_to_edit(root, &shown(&drafts[ds[0]].file))?;
        let old = testscan::bytes::decode(&bytes);
        let python = ds.iter().any(|&i| is_python(&drafts[i]));
        let mark = if python { "#" } else { "//" };
        let text_lines: Vec<&str> = old
            .split_inclusive('\n')
            .map(|s| s.trim_end_matches('\n').trim_end_matches('\r'))
            .collect();
        let comments: Vec<(usize, String)> = ds
            .iter()
            .map(|&i| {
                let d = &drafts[i];
                let at = first_header_line(&text_lines, d.line.saturating_sub(1), python);
                (at, format!("{mark} spec: {}", d.id))
            })
            .collect();
        for &i in &ds {
            let decl = drafts[i].line.saturating_sub(1);
            lines[i] += comments.iter().filter(|(at, _)| *at <= decl).count();
        }
        let new = with_spec_comments(&old, &comments);
        let new = testscan::bytes::encode(&bytes, &new)
            .with_context(|| format!("cannot write {}", path.display()))?;
        edits.push((path, bytes, new));
    }
    Ok((edits, lines))
}

/// Write each test file's new bytes; if a write fails, the files already written get their old
/// bytes back.
fn apply_links(edits: &[Edit]) -> Result<()> {
    for (i, (path, _, new)) in edits.iter().enumerate() {
        if let Err(e) = std::fs::write(path, new) {
            for (done, old, _) in &edits[..i] {
                let _ = std::fs::write(done, old);
            }
            return Err(e).with_context(|| format!("cannot write {}", path.display()));
        }
    }
    Ok(())
}

/// Whether a draft's test is Python: its suite is pytest, or it has no suite and a `.py` file.
fn is_python(d: &Draft) -> bool {
    match d.suite {
        Some(r) => r == Runner::Pytest,
        None => d.file.extension().is_some_and(|e| e == "py"),
    }
}

/// `content` with each comment on its own line above its 0-based line, at that line's
/// indentation. Each inserted line ends like the line below it, so line endings, a missing final
/// newline and a leading BOM are kept.
fn with_spec_comments(content: &str, comments: &[(usize, String)]) -> String {
    let segments: Vec<&str> = content.split_inclusive('\n').collect();
    let mut at: Vec<(usize, &str)> = comments.iter().map(|(k, c)| (*k, c.as_str())).collect();
    at.sort_by_key(|(k, _)| *k);
    let mut out = String::with_capacity(content.len() + 32 * at.len());
    let mut next = at.iter().peekable();
    for (k, seg) in segments.iter().enumerate() {
        let (bom, seg) = match seg.strip_prefix('\u{feff}') {
            Some(rest) if k == 0 => ("\u{feff}", rest),
            _ => ("", *seg),
        };
        out.push_str(bom);
        let eol = if seg.ends_with("\r\n") {
            "\r\n"
        } else if seg.ends_with('\n') {
            "\n"
        } else if k > 0 && segments[k - 1].ends_with("\r\n") {
            "\r\n"
        } else {
            "\n"
        };
        let indent = &seg[..seg.len() - seg.trim_start_matches([' ', '\t']).len()];
        while let Some((_, c)) = next.next_if(|(line, _)| *line == k) {
            out.push_str(indent);
            out.push_str(c);
            out.push_str(eol);
        }
        out.push_str(seg);
    }
    out
}

/// The 0-based line of the first attribute (`#[...]`) or decorator (`@...`, possibly spanning
/// lines in Python) above the declaration on 0-based line `decl`, or `decl` itself. Comment
/// lines between attributes or decorators are walked past; comments above the first stay above.
fn first_header_line(lines: &[&str], decl: usize, python: bool) -> usize {
    let comment = |l: &str| {
        let t = l.trim_start();
        if python {
            t.starts_with('#')
        } else {
            t.starts_with("//")
        }
    };
    let mut k = decl.min(lines.len());
    loop {
        let mut m = k;
        while m > 0 && comment(lines[m - 1]) {
            m -= 1;
        }
        match m
            .checked_sub(1)
            .and_then(|end| header_start(lines, end, python))
        {
            Some(start) => k = start,
            None => return k,
        }
    }
}

/// The 0-based first line of the attribute or decorator that ends on 0-based line `end`:
/// `end` itself for a line that is a whole `#[...]` attribute (not Python; an attribute that
/// shares its line with an item belongs to that item) or an `@...` decorator, or the `@` line
/// of a Python decorator whose brackets stay open until exactly `end`.
fn header_start(lines: &[&str], end: usize, python: bool) -> Option<usize> {
    let decorator = |l: &str| l.trim_start().starts_with('@');
    let line = lines[end];
    let t = line.trim();
    let rust_attr = t.starts_with("#[") && t.ends_with(']') && bracket_balance(t) == 0;
    if (!python && rust_attr) || decorator(line) {
        return Some(end);
    }
    if !python || line.trim().is_empty() {
        return None;
    }
    let start = (0..end).rev().find(|&j| decorator(lines[j]))?;
    let mut depth = 0;
    let closes_here = (start..=end).all(|i| {
        depth += bracket_balance(lines[i]);
        if i == end {
            depth == 0
        } else {
            depth > 0
        }
    });
    closes_here.then_some(start)
}

/// Opening minus closing brackets on a line.
fn bracket_balance(line: &str) -> i32 {
    line.chars()
        .map(|c| match c {
            '(' | '[' | '{' => 1,
            ')' | ']' | '}' => -1,
            _ => 0,
        })
        .sum()
}

/// The requirement names in `target`, as comparison keys; none when it does not exist.
fn existing_names(target: &Path) -> Result<Vec<String>> {
    if !target.is_file() {
        return Ok(Vec::new());
    }
    let text = std::fs::read_to_string(target)
        .with_context(|| format!("cannot read {}", target.display()))?;
    Ok(text
        .lines()
        .filter_map(super::blocks::requirement_name)
        .map(|n| name_key(&n))
        .collect())
}

/// A requirement name as archive compares it: lower-case, single spaces.
fn name_key(name: &str) -> String {
    name.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

/// One requirement name per test file (SPEC-065, SPEC-066): the file's stem in words, or its
/// path in words when the stem name is empty, used by another file in the delta, or already
/// a requirement of the capability. Errors when the path name is taken too.
fn requirement_names<T>(files: &[(String, T)], existing: &[String]) -> Result<Vec<String>> {
    let stems: Vec<String> = files.iter().map(|(f, _)| file_words(f)).collect();
    let mut names: Vec<String> = Vec::new();
    for (i, (file, _)) in files.iter().enumerate() {
        let key = name_key(&stems[i]);
        let clash = key.is_empty()
            || existing.contains(&key)
            || stems
                .iter()
                .enumerate()
                .any(|(j, s)| j != i && name_key(s) == key);
        let name = if clash {
            path_words(file)
        } else {
            stems[i].clone()
        };
        let key = name_key(&name);
        if key.is_empty() || existing.contains(&key) || names.iter().any(|n| name_key(n) == key) {
            bail!(
                "requirement name `{name}` for {file} is already taken; \
                 rename the test file or draft it in another run"
            );
        }
        names.push(name);
    }
    Ok(names)
}

/// A test file's root-relative path in words, extensions included: `/`, `_`, `-` and `.` as
/// spaces, the first letter upper-cased.
fn path_words(file: &str) -> String {
    upper_first(&join(file.split(['/', '_', '-', '.'])))
}

/// A test file's name in words: the name before its first `.`, `_` and `-` as spaces, the
/// first letter upper-cased.
fn file_words(file: &str) -> String {
    let name = file.rsplit('/').next().unwrap_or(file);
    let stem = name.split('.').next().unwrap_or(name);
    upper_first(&join(stem.split(['_', '-'])))
}

/// IDs as a task names them: `A-001..003` when they run on without a gap, else `A-001, A-004`.
fn id_list(ids: &[&str]) -> String {
    let num = |id: &str| id.rsplit('-').next().and_then(|n| n.parse::<u32>().ok());
    let nums: Vec<Option<u32>> = ids.iter().map(|id| num(id)).collect();
    let contiguous = nums.windows(2).all(|w| match (w[0], w[1]) {
        (Some(a), Some(b)) => b == a + 1,
        _ => false,
    });
    match (ids.first(), ids.last()) {
        (Some(first), Some(last)) if ids.len() > 1 && contiguous => {
            format!("{first}..{}", last.rsplit('-').next().unwrap_or(last))
        }
        _ => ids.join(", "),
    }
}

/// Folders that hold tests rather than name a capability, compared case-insensitively.
const TEST_FOLDERS: [&str; 8] = [
    "tests",
    "test",
    "__tests__",
    "spec",
    "unit",
    "integration",
    "e2e",
    "src",
];

/// The capability a test file's folders name (SPEC-058, SPEC-061): the nearest folder above
/// `file` that is not a test folder, in kebab-case. `None` when there is no such folder.
pub fn capability_from_path(file: &Path) -> Option<String> {
    file.parent()
        .into_iter()
        .flat_map(Path::ancestors)
        .filter_map(|p| p.file_name()?.to_str())
        .find(|n| !TEST_FOLDERS.iter().any(|t| t.eq_ignore_ascii_case(n)))
        .map(kebab_case)
}

/// The one capability the tests' folders name (SPEC-062, SPEC-063). Errors when a file has
/// none or the files name different capabilities.
fn capability_from_folders(tests: &[&testscan::TestFn]) -> Result<String> {
    let mut found: Vec<String> = Vec::new();
    for t in tests {
        let Some(cap) = capability_from_path(&t.file) else {
            bail!(
                "{} is in no capability folder; pass --capability to name the capability",
                shown(&t.file)
            );
        };
        if !found.contains(&cap) {
            found.push(cap);
        }
    }
    if found.len() > 1 {
        bail!(
            "the tests' folders name capabilities {}; pass --capability to pick one",
            found.join(", ")
        );
    }
    Ok(found.pop().unwrap_or_default())
}

/// `name` in kebab-case: lower-case words joined by `-`, split at `_`, spaces, `-`, `.` and
/// a lower-to-upper case change.
fn kebab_case(name: &str) -> String {
    let mut out = String::new();
    let mut prev_lower = false;
    for c in name.chars() {
        if c == '_' || c == ' ' || c == '-' || c == '.' {
            if !out.is_empty() && !out.ends_with('-') {
                out.push('-');
            }
            prev_lower = false;
        } else {
            if c.is_uppercase() && prev_lower && !out.ends_with('-') {
                out.push('-');
            }
            prev_lower = c.is_lowercase() || c.is_ascii_digit();
            out.extend(c.to_lowercase());
        }
    }
    out.trim_end_matches('-').to_string()
}

/// A path as given, with `/` separators and no trailing separator.
fn shown(path: &Path) -> String {
    let s = path.to_string_lossy().replace('\\', "/");
    match s.trim_end_matches('/') {
        "" => s,
        t => t.to_string(),
    }
}

/// `path` joined to `root` when relative, canonical when it exists.
fn resolve(root: &Path, path: &Path) -> PathBuf {
    let joined = root.join(path);
    joined.canonicalize().unwrap_or(joined)
}

/// The scenario heading for a test named as the scanners report it (SPEC-052).
///
/// A JS or TS test (`Refunds > auto-approves under $100`) is named by its own title, without
/// the titles of the groups around it, with `each` placeholders made words (SPEC-087).
/// Rust and pytest names are identifiers: a leading `test` word is dropped and `_` and `-`
/// become spaces. A pytest `Class::func` (or `Outer::Inner::func`) becomes each class name
/// in order, with a leading `Test` word dropped by the same rule, followed by the function's
/// words. The first letter is upper-cased; when nothing is left the heading is `Test`.
pub fn heading_from_test(name: &str, runner: Option<Runner>) -> String {
    if is_js(runner) {
        return js_heading(name.rsplit(" > ").take(1));
    }
    let mut parts: Vec<&str> = name.split("::").collect();
    let func = parts.pop().unwrap_or_default();
    let classes = parts.into_iter().map(|c| identifier_words(c, "Test"));
    heading(join(classes.chain([identifier_words(func, "test")])))
}

fn is_js(runner: Option<Runner>) -> bool {
    matches!(
        runner,
        Some(Runner::Jest | Runner::Vitest | Runner::Playwright)
    )
}

/// The heading for JS or TS titles: each title's placeholders made words, then joined with
/// a space.
fn js_heading<'a>(titles: impl Iterator<Item = &'a str>) -> String {
    heading(join(titles.map(placeholder_words)))
}

/// `words` with its first letter upper-cased, or `Test` when it is empty.
fn heading(words: String) -> String {
    if words.is_empty() {
        return "Test".to_string();
    }
    upper_first(&words)
}

/// A JS or TS title with its `it.each` / `test.each` placeholders made words (SPEC-087):
/// `%s`, `%d`, `%i`, `%f`, `%j`, `%o`, `%O`, `%p` and `%c` become `value`, `%#` becomes
/// `case`, `%%` becomes `%`, and `$name` or `$a.b` becomes its key's words.
fn placeholder_words(title: &str) -> String {
    let starts_key = |c: Option<&char>| c.is_some_and(|c| c.is_alphabetic() || *c == '_');
    let mut out = String::new();
    let mut chars = title.chars().peekable();
    while let Some(c) = chars.next() {
        match (c, chars.peek()) {
            ('%', Some('s' | 'd' | 'i' | 'f' | 'j' | 'o' | 'O' | 'p' | 'c')) => {
                chars.next();
                out.push_str("value");
            }
            ('%', Some('#')) => {
                chars.next();
                out.push_str("case");
            }
            ('%', Some('%')) => {
                chars.next();
                out.push('%');
            }
            ('$', next) if starts_key(next) => loop {
                while let Some(&k) = chars.peek() {
                    if !(k.is_alphanumeric() || k == '_') {
                        break;
                    }
                    out.push(k);
                    chars.next();
                }
                let mut ahead = chars.clone();
                if ahead.next() == Some('.') && starts_key(ahead.peek()) {
                    chars.next();
                    out.push(' ');
                } else {
                    break;
                }
            },
            _ => out.push(c),
        }
    }
    out
}

/// The non-empty parts, trimmed and joined with a space.
fn join<S: AsRef<str>>(parts: impl Iterator<Item = S>) -> String {
    let parts: Vec<String> = parts
        .map(|p| p.as_ref().trim().to_string())
        .filter(|p| !p.is_empty())
        .collect();
    parts.join(" ")
}

/// An identifier's words: a leading `word` dropped when it is a whole word (the whole name,
/// `word_`, or `word` before an upper-case letter), then `_` and `-` as spaces.
fn identifier_words(name: &str, word: &str) -> String {
    let rest = match name.strip_prefix(word) {
        Some(r) if r.is_empty() || r.starts_with(|c: char| c == '_' || c.is_uppercase()) => r,
        _ => name,
    };
    join(rest.split(['_', '-']))
}

fn upper_first(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        Some(c) => c.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

/// The language a test is written in, which decides how its body is read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Lang {
    Rust,
    Js,
    Python,
}

/// A test's language from its suite runner, or from its file's extension when it has none.
/// `None` for a language whose assertions are not read (JUnit).
fn lang_of(suite: Option<Runner>, file: &Path) -> Option<Lang> {
    match suite {
        Some(Runner::Cargo) => Some(Lang::Rust),
        Some(Runner::Pytest) => Some(Lang::Python),
        Some(Runner::Junit) => None,
        Some(_) => Some(Lang::Js),
        None => match file.extension().and_then(|e| e.to_str()) {
            Some("rs") => Some(Lang::Rust),
            Some("py") => Some(Lang::Python),
            Some("js" | "jsx" | "ts" | "tsx" | "mjs" | "cjs" | "mts" | "cts") => Some(Lang::Js),
            _ => None,
        },
    }
}

/// The statements in a test's body (SPEC-088): the lines after its opening line (the first
/// line from its declaration on that ends in `{`, or `:` in Python) up to its closing line,
/// with a statement's continuation lines joined until its brackets balance, and split at
/// top-level `;`. Blank lines, comments, lone braces and a Python docstring are skipped, and
/// a trailing `;` is dropped. A test with no such opening line has its body on its
/// declaration line (SPEC-094).
fn body_statements(content: &str, line: usize, end_line: usize, lang: Lang) -> Vec<String> {
    let lines: Vec<&str> = content.lines().collect();
    let first = line.saturating_sub(1);
    let last = end_line.min(lines.len());
    if first >= last {
        return Vec::new();
    }
    let opener = if lang == Lang::Python { ':' } else { '{' };
    let Some(open) =
        (first..last).find(|&i| strip_comment(lines[i], lang).trim_end().ends_with(opener))
    else {
        if lang == Lang::Python {
            return Vec::new();
        }
        return one_line_body(&lines[first..last].join(" "), lang).unwrap_or_default();
    };
    // Python's end line is the body's last line; the others' is the closing brace.
    let end = if lang == Lang::Python {
        last
    } else {
        last.saturating_sub(1)
    };
    let mut out = Vec::new();
    let mut pending: Vec<&str> = Vec::new();
    let mut depth = 0i32;
    // The closing quotes of a docstring still open, and whether one may still start.
    let mut doc: Option<&str> = None;
    let mut doc_allowed = lang == Lang::Python;
    for l in lines.get(open + 1..end).unwrap_or_default() {
        let t = l.trim();
        if let Some(q) = doc {
            if t.contains(q) {
                doc = None;
            }
            continue;
        }
        let t = strip_comment(t, lang).trim_end();
        if pending.is_empty() {
            let comment = t.starts_with("//") || (lang == Lang::Python && t.starts_with('#'));
            if t.is_empty()
                || comment
                || t.starts_with('}')
                || t.chars().all(|c| "{}()[];,".contains(c))
            {
                continue;
            }
            // A docstring is a first statement that is a single string literal.
            if std::mem::take(&mut doc_allowed) {
                if let Some(q) = ["\"\"\"", "'''"].into_iter().find(|q| t.starts_with(q)) {
                    match t[3..].find(q) {
                        None => {
                            doc = Some(q);
                            continue;
                        }
                        Some(k) if k + 6 == t.len() => continue,
                        Some(_) => {}
                    }
                } else if let Some(c) = t.chars().next().filter(|&c| c == '"' || c == '\'') {
                    if string_len(t, c) == t.len() {
                        continue;
                    }
                }
            }
        }
        pending.push(t);
        depth += code_balance(t, lang);
        // A line that opens a block (`for x in v {`) is a statement of its own.
        let block = pending.len() == 1 && depth == 1 && t.ends_with('{') && opens_block(t);
        if depth <= 0 || block {
            let mut stmt = join_statement(&pending);
            if block {
                stmt = stmt.trim_end_matches('{').trim_end().to_string();
            }
            out.extend(split_top(&stmt, ";", lang));
            pending.clear();
            depth = 0;
        }
    }
    if !pending.is_empty() {
        out.extend(split_top(&join_statement(&pending), ";", lang));
    }
    out
}

/// The statements of a body written on the declaration line (SPEC-094): the expression after
/// a JS arrow, or what the braces after the arrow (or, with no arrow, the first braces) hold.
fn one_line_body(text: &str, lang: Lang) -> Option<Vec<String>> {
    let code = code_chars(text, lang);
    let arrow = (lang == Lang::Js)
        .then(|| code.iter().find(|&&(i, _)| text[i..].starts_with("=>")))
        .flatten();
    let rest = match arrow {
        Some(&(i, _)) => text[i + 2..].trim_start(),
        None => &text[code.iter().find(|&&(_, c)| c == '{')?.0..],
    };
    let inner = if rest.starts_with('{') {
        &rest[1..matching(rest, lang)?]
    } else {
        // The expression ends where a bracket it did not open closes.
        let mut depth = 0;
        let end = code_chars(rest, lang)
            .into_iter()
            .find(|&(_, c)| {
                match c {
                    '(' | '[' | '{' => depth += 1,
                    ')' | ']' | '}' => depth -= 1,
                    _ => {}
                }
                depth < 0
            })
            .map_or(rest.len(), |(i, _)| i);
        &rest[..end]
    };
    Some(
        split_top(inner, ";", lang)
            .iter()
            .map(|s| join_statement(&[s]))
            .collect(),
    )
}

/// The characters of `s` outside string and character literals, with their byte indices.
fn code_chars(s: &str, lang: Lang) -> Vec<(usize, char)> {
    let mut out = Vec::new();
    let mut i = 0;
    while let Some(c) = s[i..].chars().next() {
        let rest = &s[i..];
        if lang == Lang::Rust && c == '\'' {
            if let Some(n) = rust_char_len(rest) {
                i += n;
                continue;
            }
        }
        if c == '"' || (lang != Lang::Rust && (c == '\'' || c == '`')) {
            i += string_len(rest, c);
            continue;
        }
        out.push((i, c));
        i += c.len_utf8();
    }
    out
}

/// The byte length of the string literal `s` starts with, quoted by `q`; all of `s` when it
/// does not close.
fn string_len(s: &str, q: char) -> usize {
    let mut escaped = false;
    for (j, c) in s.char_indices().skip(1) {
        if escaped {
            escaped = false;
        } else if c == '\\' {
            escaped = true;
        } else if c == q {
            return j + c.len_utf8();
        }
    }
    s.len()
}

/// The byte length of the Rust character literal `s` starts with (`'x'`, `'\n'`), or `None`
/// when its `'` marks a lifetime.
fn rust_char_len(s: &str) -> Option<usize> {
    let mut cs = s.char_indices().skip(1);
    let (_, c) = cs.next()?;
    if c == '\\' {
        return cs.take(10).find(|&(_, c)| c == '\'').map(|(j, _)| j + 1);
    }
    let (j, close) = cs.next()?;
    (close == '\'').then_some(j + 1)
}

/// `line` without a trailing `#` (Python) or `//` comment outside string literals.
fn strip_comment(line: &str, lang: Lang) -> &str {
    let at = code_chars(line, lang)
        .into_iter()
        .find(|&(i, c)| match lang {
            Lang::Python => c == '#',
            _ => line[i..].starts_with("//"),
        });
    at.map_or(line, |(i, _)| &line[..i])
}

/// Whether a statement's first line, ending in `{`, opens a block (`for x in v {`) rather
/// than a struct or object literal: it starts with a control keyword or ends in `=> {`.
fn opens_block(line: &str) -> bool {
    const KEYWORDS: [&str; 10] = [
        "for", "while", "if", "else", "loop", "match", "unsafe", "try", "async", "do",
    ];
    let word = line
        .split(|c: char| !(c.is_alphanumeric() || c == '_'))
        .next()
        .unwrap_or("");
    KEYWORDS.contains(&word) || line.ends_with("=> {")
}

/// Opening minus closing brackets in `line`, outside string literals.
fn code_balance(line: &str, lang: Lang) -> i32 {
    code_chars(line, lang)
        .into_iter()
        .map(|(_, c)| match c {
            '(' | '[' | '{' => 1,
            ')' | ']' | '}' => -1,
            _ => 0,
        })
        .sum()
}

/// A statement's lines as one, with a trailing `;` dropped.
fn join_statement(lines: &[&str]) -> String {
    let mut s = lines.join(" ");
    for (from, to) in [
        ("( ", "("),
        ("[ ", "["),
        (" )", ")"),
        (" ]", "]"),
        (",)", ")"),
        (",]", "]"),
        (", }", " }"),
    ] {
        s = s.replace(from, to);
    }
    s.trim_end_matches(';').trim().to_string()
}

/// The drafted WHEN and THEN for a test's statements (SPEC-088): the last two statements
/// before its first assertion, and its assertions as sentences, the list cut after three
/// (SPEC-093). `None` for a step with nothing to draft from (SPEC-091).
fn draft_steps(stmts: &[String], lang: Lang) -> (Option<String>, Option<String>) {
    let first = stmts
        .iter()
        .position(|s| is_assertion(s, lang))
        .unwrap_or(stmts.len());
    let setup = &stmts[first.saturating_sub(2)..first];
    let when = (!setup.is_empty()).then(|| {
        let runs: Vec<String> = setup.iter().map(|s| code(s)).collect();
        format!("the test runs {}", runs.join(", then "))
    });
    let checks: Vec<String> = stmts
        .iter()
        .filter(|s| is_assertion(s, lang))
        .map(|s| check_sentence(s, lang))
        .collect();
    let then = match checks.len() {
        0 => None,
        1 => Some(checks[0].clone()),
        2 | 3 => {
            let (last, rest) = checks.split_last().unwrap();
            Some(format!("{}, and {last}", rest.join(", ")))
        }
        n => Some(format!(
            "{}, and {} more checks",
            checks[..3].join(", "),
            n - 3
        )),
    };
    (when, then)
}

/// Whether a statement is an assertion in its language.
fn is_assertion(s: &str, lang: Lang) -> bool {
    let macro_call = |s: &str| {
        let name = s.split_once('!').map_or("", |(n, _)| n);
        let rest = s.get(name.len() + 1..).unwrap_or("").trim_start();
        let name = name.strip_prefix("prop_").unwrap_or(name);
        name.starts_with("assert")
            && name.chars().all(|c| c.is_alphanumeric() || c == '_')
            && rest.starts_with('(')
    };
    match lang {
        Lang::Rust => macro_call(s),
        Lang::Js => ["expect(", "await expect(", "assert(", "assert."]
            .iter()
            .any(|p| s.starts_with(p)),
        Lang::Python => {
            s.starts_with("assert ")
                || s.starts_with("assert(")
                || s.starts_with("with pytest.raises(")
                || s.strip_prefix("self.assert").is_some_and(|r| {
                    let name = r.split('(').next().unwrap_or("");
                    r.len() > name.len() && name.chars().all(|c| c.is_alphanumeric() || c == '_')
                })
        }
    }
}

/// An assertion as a sentence: equality, inequality, truth and falsity, JS matchers and
/// pytest's `raises` in words; any other assertion as its statement in inline code.
fn check_sentence(s: &str, lang: Lang) -> String {
    let sentence = match lang {
        Lang::Rust => rust_check(s, lang),
        Lang::Js => js_check(s, lang),
        Lang::Python => python_check(s, lang),
    };
    sentence.unwrap_or_else(|| code(s))
}

fn rust_check(s: &str, lang: Lang) -> Option<String> {
    let (name, rest) = s.split_once('!')?;
    let args = call_args(rest.trim_start(), lang)?;
    match (name, args.as_slice()) {
        ("assert_eq", [a, b, ..]) => Some(equals(a, b, true)),
        ("assert_ne", [a, b, ..]) => Some(equals(a, b, false)),
        ("assert", [x, ..]) => Some(truth(
            x.strip_prefix('!').filter(|r| single_operand(r, lang)),
            x,
        )),
        _ => None,
    }
}

fn python_check(s: &str, lang: Lang) -> Option<String> {
    if let Some(rest) = s.strip_prefix("with pytest.raises") {
        // `with pytest.raises(E) as e:` names the error the same way.
        let rest = rest.trim_end_matches(':').trim_end();
        let call = split_top(rest, " as ", lang).into_iter().next()?;
        let args = call_args(&call, lang)?;
        return Some(format!("it raises {}", code(args.first()?)));
    }
    if let Some(rest) = s.strip_prefix("self.assertEqual") {
        return match call_args(rest, lang)?.as_slice() {
            [a, b, ..] => Some(equals(a, b, true)),
            _ => None,
        };
    }
    let expr = s.strip_prefix("assert ")?;
    let expr = split_top(expr, ",", lang).into_iter().next()?;
    for (op, same) in [(" == ", true), (" != ", false)] {
        if let [a, b] = split_top(&expr, op, lang).as_slice() {
            return Some(equals(a, b, same));
        }
    }
    Some(truth(
        expr.strip_prefix("not ")
            .filter(|r| single_operand(r, lang)),
        &expr,
    ))
}

fn js_check(s: &str, lang: Lang) -> Option<String> {
    let s = s.strip_prefix("await ").unwrap_or(s);
    let rest = s.strip_prefix("expect")?;
    let close = matching(rest, lang)?;
    let subject = rest[1..close].trim();
    let mut chain = &rest[close + 1..];
    let mut not = false;
    loop {
        chain = chain.strip_prefix('.')?;
        let name_len = chain
            .find(|c: char| !(c.is_alphanumeric() || c == '_'))
            .unwrap_or(chain.len());
        let (name, after) = chain.split_at(name_len);
        match name {
            "not" => not = true,
            "resolves" | "rejects" => {}
            _ => {
                let close = matching(after, lang)?;
                if close + 1 != after.len() {
                    return None;
                }
                let arg = after[1..close].trim();
                let words = matcher_words(name, not);
                return Some(if arg.is_empty() {
                    format!("{} {words}", code(subject))
                } else {
                    format!("{} {words} {}", code(subject), code(arg))
                });
            }
        }
        chain = after;
    }
}

/// A JS matcher in words (SPEC-089): a leading `to` dropped, camelCase split and lower-cased,
/// the first word conjugated (`be` → `is`, `have` → `has`), or negated with `.not`.
fn matcher_words(name: &str, not: bool) -> String {
    let name = name
        .strip_prefix("to")
        .filter(|r| r.starts_with(|c: char| c.is_uppercase()))
        .unwrap_or(name);
    let mut words: Vec<String> = Vec::new();
    for c in name.chars() {
        if c.is_uppercase() || words.is_empty() {
            words.push(String::new());
        }
        words.last_mut().unwrap().extend(c.to_lowercase());
    }
    let Some((first, rest)) = words.split_first() else {
        return String::new();
    };
    let verb = match (first.as_str(), not) {
        ("be", false) => "is".to_string(),
        ("be", true) => "is not".to_string(),
        ("have", false) => "has".to_string(),
        (w, true) => format!("does not {w}"),
        (w, false) if ["ch", "sh", "s", "x"].iter().any(|e| w.ends_with(e)) => format!("{w}es"),
        (w, false) => format!("{w}s"),
    };
    std::iter::once(verb)
        .chain(rest.iter().cloned())
        .collect::<Vec<_>>()
        .join(" ")
}

fn equals(a: &str, b: &str, same: bool) -> String {
    let verb = if same { "equals" } else { "does not equal" };
    format!("{} {verb} {}", code(a), code(b))
}

/// Whether a negated expression is one operand: no top-level `&&`, `||`, `and`, `or` or
/// comparison, so its negation reads as "is false".
fn single_operand(x: &str, lang: Lang) -> bool {
    let ops: &[&str] = match lang {
        Lang::Python => &[" and ", " or ", "==", "!=", "<", ">", " is ", " in "],
        _ => &["&&", "||", "==", "!=", "<", ">", "??"],
    };
    ops.iter().all(|op| split_top(x, op, lang).len() <= 1)
}

/// `` `x` is false `` when `negated` holds the expression without its negation, otherwise
/// `` `whole` is true ``.
fn truth(negated: Option<&str>, whole: &str) -> String {
    match negated {
        Some(x) => format!("{} is false", code(x.trim())),
        None => format!("{} is true", code(whole)),
    }
}

/// `s` as inline code; a double-backtick span when it holds a backtick.
fn code(s: &str) -> String {
    if s.contains('`') {
        format!("`` {s} ``")
    } else {
        format!("`{s}`")
    }
}

/// The arguments of a call written `(…)` that spans all of `s`, split at top-level commas.
fn call_args(s: &str, lang: Lang) -> Option<Vec<String>> {
    let close = matching(s, lang)?;
    if close + 1 != s.len() {
        return None;
    }
    Some(split_top(&s[1..close], ",", lang))
}

/// The byte index of the bracket closing the one `s` starts with.
fn matching(s: &str, lang: Lang) -> Option<usize> {
    if !s.starts_with(['(', '[', '{']) {
        return None;
    }
    let mut depth = 0;
    for (i, c) in code_chars(s, lang) {
        match c {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => {
                depth -= 1;
                if depth == 0 {
                    return Some(i);
                }
            }
            _ => {}
        }
    }
    None
}

/// `s` split at each `sep` outside brackets and string literals, the parts trimmed and empty
/// ones dropped.
fn split_top(s: &str, sep: &str, lang: Lang) -> Vec<String> {
    let mut parts = Vec::new();
    let mut depth = 0;
    let mut start = 0;
    for (i, c) in code_chars(s, lang) {
        match c {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            _ if depth == 0 && i >= start && s[i..].starts_with(sep) => {
                parts.push(s[start..i].trim().to_string());
                start = i + sep.len();
            }
            _ => {}
        }
    }
    parts.push(s[start..].trim().to_string());
    parts.retain(|p| !p.is_empty());
    parts
}
