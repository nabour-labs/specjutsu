//! `sj import speckit`: convert Spec Kit features (`NNN-<name>/`, in `specs/` by default) into
//! the specjutsu layout.

use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use anyhow::{bail, Context, Result};
use regex::Regex;
use serde::Serialize;

use crate::authoring::blocks::fence_mask;
use crate::authoring::find_archived_change;
use crate::authoring::validate::{names_no_scenario, LEGACY_TASKS};
use crate::{authoring, ids, spec};

/// What a target file holds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Content {
    /// A byte copy of this source file.
    Copy(PathBuf),
    /// Generated text.
    Text(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Output {
    pub path: PathBuf,
    pub content: Content,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Feature {
    pub name: String,
    /// The feature folder, `NNN-<name>/`.
    pub folder: PathBuf,
    /// Imported as history, or the header's status is a done word, or no task is unchecked: the
    /// feature becomes current specs plus an archived change.
    pub finished: bool,
    pub requirements: usize,
    pub scenarios: usize,
    /// FR IDs no acceptance scenario names.
    pub gaps: Vec<String>,
    /// `spec.md` lines that define an `FR-`/`AC-` ID but became no requirement or scenario.
    pub unrecognised: Vec<usize>,
    pub duplicates: Vec<Duplicate>,
    pub outputs: Vec<Output>,
}

/// An ID that two or more lines of one `spec.md` define.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Duplicate {
    pub id: String,
    pub lines: Vec<usize>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Plan {
    pub features: Vec<Feature>,
    pub principles: Option<Output>,
    /// Features left out because they are already imported.
    #[serde(skip)]
    pub skipped: Vec<Skipped>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Skipped {
    pub name: String,
    /// The feature's `spec.md` is not the copy its converted change keeps, or there is none.
    pub changed: bool,
}

impl Plan {
    pub fn outputs(&self) -> impl Iterator<Item = &Output> {
        self.features
            .iter()
            .flat_map(|f| &f.outputs)
            .chain(self.principles.as_ref())
    }

    /// Target paths that already exist.
    pub fn conflicts(&self) -> Vec<PathBuf> {
        self.outputs()
            .filter(|o| o.path.exists())
            .map(|o| o.path.clone())
            .collect()
    }
}

fn re(cell: &'static OnceLock<Regex>, pattern: &str) -> &'static Regex {
    cell.get_or_init(|| Regex::new(pattern).unwrap())
}

fn read(p: &Path) -> Result<String> {
    let t = std::fs::read_to_string(p).with_context(|| format!("cannot read {}", p.display()))?;
    Ok(t.strip_prefix('\u{feff}')
        .unwrap_or(&t)
        .replace("\r\n", "\n")
        .replace('\r', "\n"))
}

/// Cut `s` to at most `max` characters at a word boundary.
fn cut_words(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        return s.to_string();
    }
    let mut out = String::new();
    for w in s.split_whitespace() {
        let next = if out.is_empty() {
            w.chars().count()
        } else {
            out.chars().count() + 1 + w.chars().count()
        };
        if next > max {
            break;
        }
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(w);
    }
    if out.is_empty() {
        s.chars().take(max).collect()
    } else {
        out
    }
}

/// Trim blank lines at both ends of a block of lines.
fn trim_lines(lines: &[&str]) -> String {
    let start = lines.iter().position(|l| !l.trim().is_empty());
    let end = lines.iter().rposition(|l| !l.trim().is_empty());
    match (start, end) {
        (Some(s), Some(e)) => lines[s..=e].join("\n"),
        _ => String::new(),
    }
}

/// A `#`-level section: its heading line and body lines.
struct Section<'a> {
    title: String,
    heading: &'a str,
    body: Vec<&'a str>,
}

/// Split `lines` into sections at headings of exactly `level` `#`s, outside fences. Lines before
/// the first heading come back as the preamble.
fn sections<'a>(lines: &[&'a str], level: usize) -> (Vec<&'a str>, Vec<Section<'a>>) {
    let marker = format!("{} ", "#".repeat(level));
    let mut pre = Vec::new();
    let mut out: Vec<Section> = Vec::new();
    let mut fence = false;
    for &l in lines {
        if l.trim_start().starts_with("```") || l.trim_start().starts_with("~~~") {
            fence = !fence;
        }
        if !fence && l.starts_with(&marker) {
            out.push(Section {
                title: l[marker.len()..].trim().to_string(),
                heading: l,
                body: Vec::new(),
            });
            continue;
        }
        match out.last_mut() {
            Some(s) => s.body.push(l),
            None => pre.push(l),
        }
    }
    (pre, out)
}

/// A section title without a trailing `*(mandatory)*`-style note, lowercased.
fn key(title: &str) -> String {
    let t = title.split(" *(").next().unwrap_or(title);
    t.trim().to_ascii_lowercase()
}

struct Story {
    n: usize,
    title: String,
    text: String,
    items: Vec<Item>,
}

struct Item {
    given: Option<String>,
    when: Option<String>,
    then: Option<String>,
    raw: String,
    /// The address of its line in the spec text.
    at: usize,
}

fn clause(s: &str) -> String {
    s.trim().trim_end_matches(',').trim().to_string()
}

fn parse_item(text: &str) -> Item {
    static MARK: OnceLock<Regex> = OnceLock::new();
    let mark = re(&MARK, r"\*\*(Given|When|Then)\*\*");
    let mut parts: Vec<(String, usize, usize)> = Vec::new();
    for m in mark.captures_iter(text) {
        let whole = m.get(0).unwrap();
        parts.push((m[1].to_string(), whole.start(), whole.end()));
    }
    let mut item = Item {
        given: None,
        when: None,
        then: None,
        raw: text.to_string(),
        at: 0,
    };
    for (i, (kind, _, end)) in parts.iter().enumerate() {
        let stop = parts.get(i + 1).map_or(text.len(), |p| p.1);
        let c = clause(&text[*end..stop]);
        match kind.as_str() {
            "Given" => item.given = Some(c),
            "When" => item.when = Some(c),
            _ => item.then = Some(c),
        }
    }
    item
}

fn parse_story(n: usize, title: &str, body: &[&str]) -> Story {
    static ITEM: OnceLock<Regex> = OnceLock::new();
    let item_re = re(&ITEM, r"^\s*\d+\.\s+(.*)$");
    let title = title
        .split(" (Priority")
        .next()
        .unwrap_or(title)
        .trim()
        .to_string();
    let cut = body
        .iter()
        .position(|l| l.trim_start().starts_with("**Acceptance Scenarios**"))
        .unwrap_or(body.len());
    let text = trim_lines(
        &body[..cut]
            .iter()
            .copied()
            .filter(|l| l.trim() != "---")
            .collect::<Vec<_>>(),
    );
    let items = body[cut..]
        .iter()
        .filter_map(|l| {
            let mut item = parse_item(&item_re.captures(l)?[1]);
            item.at = l.as_ptr() as usize;
            Some(item)
        })
        .collect();
    Story {
        n,
        title,
        text,
        items,
    }
}

struct Fr {
    id: String,
    text: String,
    /// The address of its line in the spec text.
    at: usize,
}

/// `fenced` holds the addresses of the spec's lines inside code fences; those define nothing.
fn parse_frs(body: &[&str], fenced: &HashSet<usize>) -> Vec<Fr> {
    static FR: OnceLock<Regex> = OnceLock::new();
    let fr = re(&FR, r"^\s*[-*]\s+\*\*(FR-[0-9]+[a-z]*)\*\*:\s*(.*?)\s*$");
    body.iter()
        .filter(|l| !fenced.contains(&(l.as_ptr() as usize)))
        .filter_map(|l| {
            let c = fr.captures(l)?;
            Some(Fr {
                id: c[1].to_string(),
                text: c[2].to_string(),
                at: l.as_ptr() as usize,
            })
        })
        .collect()
}

fn first_clause(text: &str) -> String {
    let end = [text.find(';'), text.find(':'), text.find(", ")]
        .into_iter()
        .flatten()
        .min()
        .unwrap_or(text.len());
    cut_words(text[..end].trim(), 60)
}

/// The parts of a Spec Kit `spec.md` the conversion needs.
struct Parsed {
    created: Option<String>,
    /// The header's first status line says the feature is done.
    done: bool,
    purpose: String,
    stories: Vec<Story>,
    frs: Vec<Fr>,
    proposal: String,
}

fn parse_spec(text: &str, folder: &str) -> Parsed {
    static CREATED: OnceLock<Regex> = OnceLock::new();
    static INPUT: OnceLock<Regex> = OnceLock::new();
    static STATUS: OnceLock<Regex> = OnceLock::new();
    static DONE: OnceLock<Regex> = OnceLock::new();
    // The colon of a header field sits after its bold name or inside it.
    let created_re = re(
        &CREATED,
        r"^\*\*Created(?:\*\*:|:\*\*)\s*(\d{4}-\d{2}-\d{2})\b",
    );
    let status_re = re(&STATUS, r"^\*\*Status(?:\*\*:|:\*\*)\s*(.*?)\s*$");
    // A done word after marks, followed by the end, a date or a mark.
    let done_re = re(
        &DONE,
        r"(?i)^[^\p{L}\p{N}]*(?:completed?|done|implemented|shipped|released|merged)(?:$|\s*(?:\d{4}-\d{2}-\d{2}|[^\p{L}\p{N}\s]))",
    );
    let input_re = re(&INPUT, r"^\*\*Input\*\*:\s*(.*)$");
    let lines: Vec<&str> = text.split('\n').collect();
    let (pre, top) = sections(&lines, 2);
    // Over the whole spec, as `definitions` does: a fence may span section headings.
    let fenced: HashSet<usize> = lines
        .iter()
        .zip(fence_mask(&lines))
        .filter(|(_, fenced)| *fenced)
        .map(|(l, _)| l.as_ptr() as usize)
        .collect();

    let created = pre
        .iter()
        .find_map(|l| created_re.captures(l).map(|c| c[1].to_string()));
    let done = pre
        .iter()
        .filter(|l| !fenced.contains(&(l.as_ptr() as usize)))
        .find_map(|l| status_re.captures(l))
        .is_some_and(|c| {
            // An empty box or struck-out text is not done.
            !c[1].starts_with("[ ]") && !c[1].starts_with("~~") && done_re.is_match(&c[1])
        });
    let input = pre
        .iter()
        .find_map(|l| input_re.captures(l).map(|c| c[1].trim().to_string()));

    let mut stories = Vec::new();
    let mut frs = Vec::new();
    let mut overview: Option<String> = None;
    let mut kept: Vec<String> = Vec::new();
    for s in &top {
        match key(&s.title).as_str() {
            "overview" => overview = Some(trim_lines(&s.body)),
            "user scenarios & testing" => {
                let (_, subs) = sections(&s.body, 3);
                for sub in subs {
                    if let Some(rest) = sub.title.strip_prefix("User Story ") {
                        let n = rest
                            .split(|c: char| !c.is_ascii_digit())
                            .next()
                            .and_then(|d| d.parse().ok())
                            .unwrap_or(stories.len() + 1);
                        let title = rest.split_once(" - ").map_or(rest, |(_, t)| t);
                        stories.push(parse_story(n, title, &sub.body));
                    } else {
                        kept.push(format!("## {}\n\n{}", sub.title, trim_lines(&sub.body)));
                    }
                }
            }
            "requirements" => {
                let (_, subs) = sections(&s.body, 3);
                for sub in subs {
                    if key(&sub.title) == "functional requirements" {
                        frs.extend(parse_frs(&sub.body, &fenced));
                        // Verbatim too, so group labels between FR lines aren't lost.
                        kept.push(format!("## {}\n\n{}", sub.title, trim_lines(&sub.body)));
                    } else {
                        kept.push(format!("## {}\n\n{}", sub.title, trim_lines(&sub.body)));
                    }
                }
            }
            _ => kept.push(format!("{}\n\n{}", s.heading, trim_lines(&s.body))),
        }
    }

    let purpose = overview
        .as_deref()
        .and_then(|o| o.split("\n\n").next())
        .map(|p| p.trim().to_string())
        .filter(|p| !p.is_empty())
        .or_else(|| input.clone())
        .unwrap_or_else(|| format!("Imported from Spec Kit feature {folder}."));
    let why = overview
        .filter(|o| !o.is_empty())
        .or(input)
        .unwrap_or_else(|| format!("Imported from Spec Kit feature {folder}."));
    let mut proposal = format!("## Why\n\n{why}\n\n## Source\n\n{}\n", trim_lines(&pre));
    for k in kept {
        proposal.push_str(&format!("\n{}\n", k.trim_end()));
    }
    Parsed {
        created,
        done,
        purpose,
        stories,
        frs,
        proposal,
    }
}

/// A line that starts with an `FR-`/`AC-` ID and defines it, not merely mentions it.
struct Definition<'a> {
    line: usize,
    id: &'a str,
    table: bool,
    /// The line became a requirement or a scenario.
    used: bool,
}

fn definitions<'a>(text: &'a str, parsed: &Parsed) -> Vec<Definition<'a>> {
    static START: OnceLock<Regex> = OnceLock::new();
    static AFTER: OnceLock<Regex> = OnceLock::new();
    let start = re(
        &START,
        r"^\s*(?P<marks>(?:(?:#+|[-*+]|[0-9]+\.|\[[ xX]\])\s+)*)(?P<pipe>\|\s*)?(?P<bold>\*\*|__)?(?P<id>(?:FR|AC)-[0-9]+[a-z]*)\b",
    );
    let after = re(&AFTER, r"^(?:\s*\([^)]*\))?(?:\s*:|\s+[-–—]\s)");
    let used: HashSet<usize> = parsed
        .frs
        .iter()
        .map(|f| f.at)
        .chain(parsed.stories.iter().flat_map(|s| &s.items).map(|i| i.at))
        .collect();
    let lines: Vec<&str> = text.split('\n').collect();
    let fenced = fence_mask(&lines);
    let mut out = Vec::new();
    for (i, l) in lines.iter().enumerate() {
        if fenced[i] {
            continue;
        }
        let Some(c) = start.captures(l) else { continue };
        let table = c.name("pipe").is_some();
        let defines = table
            || c.name("bold").is_some()
            || c["marks"].contains('#')
            || after.is_match(&l[c.get(0).map_or(0, |m| m.end())..]);
        if defines {
            out.push(Definition {
                line: i + 1,
                id: c.name("id").map_or("", |m| m.as_str()),
                table,
                used: used.contains(&(l.as_ptr() as usize)),
            });
        }
    }
    out
}

/// The lines to report as unrecognised, and the IDs defined more than once. A table row whose ID
/// a line outside a table defines only cites it.
fn findings(text: &str, parsed: &Parsed) -> (Vec<usize>, Vec<Duplicate>) {
    let all = definitions(text, parsed);
    let mut defined: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for d in all.iter().filter(|d| !d.table) {
        defined.entry(d.id).or_default().push(d.line);
    }
    let unrecognised = all
        .iter()
        .filter(|d| !(d.used || d.table && defined.contains_key(d.id)))
        .map(|d| d.line)
        .collect();
    let duplicates = defined
        .into_iter()
        .filter(|(_, lines)| lines.len() > 1)
        .map(|(id, lines)| Duplicate {
            id: id.to_string(),
            lines,
        })
        .collect();
    (unrecognised, duplicates)
}

/// The GIVEN, WHEN and THEN lines of a scenario, whitespace-collapsed.
fn steps_of(text: &str) -> String {
    text.lines()
        .map(|l| l.split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|l| {
            ["- **GIVEN**", "- **WHEN**", "- **THEN**"]
                .iter()
                .any(|k| l.starts_with(k))
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// The ID and steps of each scenario the feature `name` was converted to before, in file order:
/// from its open change, else its current spec.
fn converted(spec_root: &Path, name: &str) -> Result<Vec<(String, String)>> {
    let change = spec_root.join("changes").join(name);
    let base = if change.is_dir() { &change } else { spec_root };
    let path = base.join("specs").join(name).join("spec.md");
    if !path.is_file() {
        return Ok(Vec::new());
    }
    Ok(spec::scenario_texts(&path, &read(&path)?)
        .into_iter()
        .filter_map(|(s, text)| Some((s.id?, steps_of(&text))))
        .collect())
}

/// Requirement blocks for one feature. A scenario with the same steps as one in `old` takes its
/// ID, each old ID once; the others are numbered from `next`.
fn requirements(
    p: &Parsed,
    prefix: &str,
    next: &mut u64,
    mut old: Vec<(String, String)>,
) -> (String, usize, Vec<String>) {
    let mut out = String::new();
    let mut scenarios = 0;
    for s in &p.stories {
        out.push_str(&format!("### Requirement: {}\n", s.title));
        if !s.text.is_empty() {
            out.push_str(&format!("{}\n\n", s.text));
        }
        out.push_str(&format!(
            "The system SHALL support this story: {}.\n",
            s.title.trim_end_matches('.')
        ));
        for (m, item) in s.items.iter().enumerate() {
            scenarios += 1;
            let mut steps = String::new();
            match (&item.given, &item.when) {
                (Some(g), Some(w)) => {
                    steps.push_str(&format!("- **GIVEN** {g}\n- **WHEN** {w}\n"));
                }
                (None, Some(w)) => steps.push_str(&format!("- **WHEN** {w}\n")),
                (Some(g), None) => steps.push_str(&format!("- **WHEN** {g}\n")),
                (None, None) => {}
            }
            if let Some(t) = &item.then {
                steps.push_str(&format!("- **THEN** {t}\n"));
            }
            let key = steps_of(&steps);
            let id = match old.iter().position(|(_, s)| *s == key) {
                Some(i) => old.remove(i).0,
                None => {
                    *next += 1;
                    format!("{prefix}-{:03}", *next)
                }
            };
            let lead = item.when.as_deref().or(item.given.as_deref()).unwrap_or("");
            out.push_str(&format!(
                "\n#### Scenario: {id} US{}.{} {}\n{steps}",
                s.n,
                m + 1,
                cut_words(lead, 60)
            ));
        }
        out.push('\n');
    }
    let mut gaps = Vec::new();
    for fr in &p.frs {
        out.push_str(&format!(
            "### Requirement: {} {}\n{}\n",
            fr.id,
            first_clause(&fr.text),
            fr.text
        ));
        let covered = p.stories.iter().flat_map(|s| &s.items).any(|i| {
            Regex::new(&format!(r"\b{}\b", regex::escape(&fr.id)))
                .map(|r| r.is_match(&i.raw))
                .unwrap_or(false)
        });
        if !covered {
            out.push_str(&format!(
                "\n[NEEDS CLARIFICATION: add a scenario for {}]\n",
                fr.id
            ));
            gaps.push(fr.id.clone());
        }
        out.push('\n');
    }
    (out.trim_end().to_string() + "\n", scenarios, gaps)
}

/// `path` as a message shows it: relative to `root` where it is inside, with `/`.
fn shown(root: &Path, path: &Path) -> String {
    let path = path.strip_prefix(root).unwrap_or(path);
    path.display().to_string().replace('\\', "/")
}

/// Files under `dir`, recursively, sorted.
fn files_in(dir: &Path) -> Result<Vec<PathBuf>> {
    let mut out = Vec::new();
    if !dir.is_dir() {
        return Ok(out);
    }
    let mut entries: Vec<PathBuf> = std::fs::read_dir(dir)
        .with_context(|| format!("cannot read {}", dir.display()))?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .collect();
    entries.sort();
    for p in entries {
        if p.is_dir() {
            out.extend(files_in(&p)?);
        } else {
            out.push(p);
        }
    }
    Ok(out)
}

fn has_open_task(tasks: &Path) -> Result<bool> {
    static OPEN: OnceLock<Regex> = OnceLock::new();
    let open = re(&OPEN, r"(?m)^\s*[-*] \[ \]");
    if !tasks.is_file() {
        return Ok(false);
    }
    Ok(open.is_match(&read(tasks)?))
}

/// The `NNN-<name>/` folders of `specs` that hold a `spec.md`, sorted, each with its folder name,
/// which names the feature.
fn feature_folders(specs: &Path) -> Result<Vec<(PathBuf, String)>> {
    static FOLDER: OnceLock<Regex> = OnceLock::new();
    let folder_re = re(&FOLDER, r"^\d+-.+$");
    let mut folders: Vec<PathBuf> = if specs.is_dir() {
        std::fs::read_dir(specs)
            .with_context(|| format!("cannot read {}", specs.display()))?
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.join("spec.md").is_file())
            .collect()
    } else {
        Vec::new()
    };
    folders.sort();
    Ok(folders
        .into_iter()
        .filter_map(|p| {
            let name = p.file_name()?.to_string_lossy().into_owned();
            folder_re.is_match(&name).then_some((p, name))
        })
        .collect())
}

/// The folder a `--specs <dir>` names, relative to `root` or absolute. One without a feature is
/// an error.
pub fn specs_folder(root: &Path, dir: &Path) -> Result<PathBuf> {
    let specs = root.join(dir);
    if feature_folders(&specs)?.is_empty() {
        bail!("--specs {}: no NNN-<name>/spec.md there", dir.display());
    }
    Ok(specs)
}

/// Work out every file the import of `<root>/specs` would write. `spec_root` is absolute; `today`
/// names the archive of a finished feature without a `**Created**` date.
pub fn plan(
    root: &Path,
    spec_root: &Path,
    prefixes: &BTreeMap<String, String>,
    today: &str,
) -> Result<Plan> {
    let specs = root.join("specs");
    plan_from(root, &specs, spec_root, prefixes, today, false, false)
}

/// The feature `name`, if an earlier import converted it: its current spec, its open change or
/// an archived one exists.
fn imported(spec_root: &Path, name: &str, folder: &Path) -> Result<Option<Skipped>> {
    let open = spec_root.join("changes").join(name);
    let change = if open.is_dir() {
        Some(open)
    } else {
        find_archived_change(spec_root, name)?.map(|c| c.dir)
    };
    let current = spec_root.join("specs").join(name).join("spec.md");
    if change.is_none() && !current.exists() {
        return Ok(None);
    }
    // Bytes, not `read`: a skipped feature's spec need not be text.
    let bytes = |p: &Path| std::fs::read(p).with_context(|| format!("cannot read {}", p.display()));
    let changed = match change.map(|dir| dir.join("speckit-spec.txt")) {
        Some(copy) if copy.is_file() => bytes(&copy)? != bytes(&folder.join("spec.md"))?,
        _ => true,
    };
    Ok(Some(Skipped {
        name: name.to_string(),
        changed,
    }))
}

/// The features in `specs` that are already imported, in feature order.
pub fn already_imported(specs: &Path, spec_root: &Path) -> Result<Vec<String>> {
    let mut names = Vec::new();
    for (folder, name) in feature_folders(specs)? {
        if imported(spec_root, &name, &folder)?.is_some() {
            names.push(name);
        }
    }
    Ok(names)
}

/// [`plan`], reading the features from `specs` instead. With `history`, every feature is
/// finished. With `skip_imported`, a feature that is already imported is only listed in
/// [`Plan::skipped`], and an existing `principles.md` is left out. Without it, a scenario of an
/// already imported feature whose steps are unchanged keeps its ID.
pub fn plan_from(
    root: &Path,
    specs: &Path,
    spec_root: &Path,
    prefixes: &BTreeMap<String, String>,
    today: &str,
    history: bool,
    skip_imported: bool,
) -> Result<Plan> {
    let mut highest = ids::highest_numbers(spec_root)?;
    let mut plan = Plan::default();
    // Each output path, lowercased, with the feature folder that writes it.
    let mut written: BTreeMap<String, PathBuf> = BTreeMap::new();

    for (folder, name) in feature_folders(specs)? {
        if skip_imported {
            if let Some(skipped) = imported(spec_root, &name, &folder)? {
                plan.skipped.push(skipped);
                continue;
            }
        }
        let text = read(&folder.join("spec.md"))?;
        let parsed = parse_spec(&text, &name);
        let (unrecognised, duplicates) = findings(&text, &parsed);
        let prefix = prefixes
            .get(&name)
            .cloned()
            .unwrap_or_else(|| ids::derive_prefix(&name));
        if !ids::is_prefix(&prefix) {
            bail!("no ID prefix for `{name}`; set one under [ids.prefixes] in specjutsu.toml");
        }
        let next = highest.entry(prefix.clone()).or_insert(0);
        // With `skip_imported`, an imported feature never gets here.
        let old = if skip_imported {
            Vec::new()
        } else {
            converted(spec_root, &name)?
        };
        let (blocks, scenarios, gaps) = requirements(&parsed, &prefix, next, old);
        let finished = history || parsed.done || !has_open_task(&folder.join("tasks.md"))?;

        let (spec_path, spec_text, change_dir) = if finished {
            let date = parsed.created.clone().unwrap_or_else(|| today.to_string());
            (
                spec_root.join("specs").join(&name).join("spec.md"),
                format!(
                    "# {name} Specification\n\n## Purpose\n{}\n\n## Requirements\n\n{blocks}",
                    parsed.purpose
                ),
                spec_root
                    .join("changes")
                    .join("archive")
                    .join(format!("{date}-{name}")),
            )
        } else {
            let dir = spec_root.join("changes").join(&name);
            (
                dir.join("specs").join(&name).join("spec.md"),
                format!("## ADDED Requirements\n\n{blocks}"),
                dir,
            )
        };
        let mut outputs = vec![
            Output {
                path: spec_path,
                content: Content::Text(spec_text),
            },
            Output {
                path: change_dir.join("proposal.md"),
                content: Content::Text(parsed.proposal.clone()),
            },
        ];
        // A finished feature's tasks are history, which `validate` doesn't read.
        if !finished {
            let legacy: String = authoring::tasks(&folder.join("tasks.md"))?
                .into_iter()
                .filter(|t| names_no_scenario(&t.text))
                .map(|t| t.text + "\n")
                .collect();
            if !legacy.is_empty() {
                outputs.push(Output {
                    path: change_dir.join(LEGACY_TASKS),
                    content: Content::Text(legacy),
                });
            }
        }
        let sources = files_in(&folder)?;
        // The other files the import writes into the change folder, which no source may replace.
        let mut taken = vec![PathBuf::from("speckit-spec.txt"), "proposal.md".into()];
        if sources.contains(&folder.join("plan.md")) {
            taken.push("design.md".into());
        }
        // Even with no task to list: the file would excuse tasks from `validate`.
        if !finished {
            taken.push(LEGACY_TASKS.into());
        }
        // A finished feature's spec is written outside the change folder.
        taken.extend(
            outputs[0]
                .path
                .strip_prefix(&change_dir)
                .map(Path::to_path_buf),
        );
        for src in &sources {
            let rel = src.strip_prefix(&folder).unwrap_or(src);
            // Any casing: on a case-insensitive disk it is the same file. A file where a folder
            // is needed, or a folder where a file is, is in the way too.
            let in_way = taken.iter().find(|t| {
                rel.components()
                    .zip(t.components())
                    .all(|(a, b)| a.as_os_str().eq_ignore_ascii_case(b.as_os_str()))
            });
            if let Some(out) = in_way {
                let mut named = folder.clone();
                named.extend(rel.components().take(out.components().count()));
                bail!(
                    "{} is in the way of the import's {}; rename or remove it",
                    shown(root, &named),
                    shown(root, out)
                );
            }
            let target = match rel.to_str() {
                // Not `.md`, so `sj spec check` doesn't count its markers a second time.
                Some("spec.md") => PathBuf::from("speckit-spec.txt"),
                Some("plan.md") => PathBuf::from("design.md"),
                _ => rel.to_path_buf(),
            };
            outputs.push(Output {
                path: change_dir.join(target),
                content: Content::Copy(src.clone()),
            });
        }
        for o in &outputs {
            // Any casing: on a case-insensitive disk it is the same file.
            let path = o.path.to_string_lossy().to_lowercase();
            if let Some(other) = written.insert(path, folder.clone()) {
                if other != folder {
                    bail!(
                        "{} and {} would both write {}; rename one of them",
                        shown(root, &other),
                        shown(root, &folder),
                        shown(root, &o.path)
                    );
                }
            }
        }
        plan.features.push(Feature {
            name,
            folder: folder.clone(),
            finished,
            requirements: parsed.stories.len() + parsed.frs.len(),
            scenarios,
            gaps,
            unrecognised,
            duplicates,
            outputs,
        });
    }

    let constitution = root.join(".specify").join("memory").join("constitution.md");
    let principles = spec_root.join("principles.md");
    if constitution.is_file() && !(skip_imported && principles.exists()) {
        plan.principles = Some(Output {
            path: principles,
            content: Content::Copy(constitution),
        });
    }
    Ok(plan)
}

/// Write every output. Without `force`, any existing target is an error and nothing is written.
pub fn write(plan: &Plan, force: bool) -> Result<()> {
    if !force {
        let conflicts = plan.conflicts();
        if !conflicts.is_empty() {
            bail!(
                "{} already exist(s); pass --force to overwrite: {}",
                conflicts.len(),
                conflicts
                    .iter()
                    .map(|p| p.display().to_string())
                    .collect::<Vec<_>>()
                    .join(", ")
            );
        }
    }
    for o in plan.outputs() {
        if let Some(dir) = o.path.parent() {
            std::fs::create_dir_all(dir)
                .with_context(|| format!("cannot create {}", dir.display()))?;
        }
        match &o.content {
            Content::Text(t) => std::fs::write(&o.path, t),
            Content::Copy(src) => std::fs::copy(src, &o.path).map(|_| ()),
        }
        .with_context(|| format!("cannot write {}", o.path.display()))?;
    }
    Ok(())
}
