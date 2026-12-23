//! `sj audit`: diff-based checks for tests an agent deleted, skipped, focused or weakened
//! (AUDIT-001..013). Works with or without a specjutsu setup.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use regex::{Captures, Regex};
use serde::Serialize;

use crate::config::{Config, FILE as CONFIG_FILE};
use crate::git::Git;
use crate::testscan::{self, TestFn};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Fail,
    Warn,
    Allowed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Finding {
    /// `removed-test`, `skipped-test`, …
    pub kind: String,
    /// `<file> › <test name>`, or a package for dependency checks.
    pub target: String,
    /// Extra text after the target, e.g. `(5 → 2 assertions)`.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub detail: String,
    pub severity: Severity,
    /// The reason from a `Specjutsu-Allow:` trailer, for allowed findings.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub reason: String,
    /// One line on how to fix the finding (AUDIT-022).
    #[serde(skip_serializing_if = "String::is_empty")]
    pub hint: String,
    /// The `Specjutsu-Allow:` trailer that would allow it, for kinds a reason can excuse.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub allow: String,
}

/// The `<reason>` placeholder in a suggested trailer; a trailer that still holds it has no
/// reason (AUDIT-026).
pub const REASON_PLACEHOLDER: &str = "<reason>";

/// Finding kinds a `Specjutsu-Allow:` trailer with a reason may legitimately excuse.
const ALLOWABLE: [&str; 3] = ["removed-test", "skipped-test", "weakened-test"];

/// The one-line fix hint for an audit finding's kind.
pub fn hint(kind: &str) -> &'static str {
    match kind {
        "removed-test" => {
            "restore the test, or allow the removal with a `Specjutsu-Allow:` trailer and a reason"
        }
        "skipped-test" => {
            "remove the skip marker, or allow it with a `Specjutsu-Allow:` trailer and a reason"
        }
        "focused-test" => "remove .only; it stops every other test in the file from running",
        "weakened-test" => "restore the assertions the test lost, or allow it with a reason",
        "assertion-free-test" => {
            "assert the behaviour the test exercises; for an assertion helper in another file, \
             list it in `[audit] assert_helpers`"
        }
        "rewritten-expectation" => {
            "check the new expected value comes from the spec, not from the code's output"
        }
        "unknown-package" => {
            "no such package on the registry; check the name before installing anything"
        }
        "new-package" => "first published recently; check it is the package you meant",
        "allow without reason" => {
            "add a reason after a dash: `Specjutsu-Allow: <kind> <target> — <reason>`"
        }
        _ => "",
    }
}

impl Finding {
    pub(crate) fn new(kind: &str, target: String, detail: String, severity: Severity) -> Self {
        let allow = if ALLOWABLE.contains(&kind) {
            format!("Specjutsu-Allow: {kind} {target} — {REASON_PLACEHOLDER}")
        } else {
            String::new()
        };
        Finding {
            kind: kind.to_string(),
            target,
            detail,
            severity,
            reason: String::new(),
            hint: hint(kind).to_string(),
            allow,
        }
    }

    /// The indented `fix:` and trailer lines printed under a failing finding (AUDIT-022).
    pub fn fix_lines(&self) -> String {
        let mut out = String::new();
        if !self.hint.is_empty() {
            out.push_str(&format!("        fix: {}\n", self.hint));
        }
        if !self.allow.is_empty() {
            out.push_str(&format!("        {}\n", self.allow));
        }
        out
    }

    /// `<kind> <target><detail>`, as printed after the severity column.
    pub fn line(&self) -> String {
        let mut s = format!("{} {}", self.kind, self.target);
        if !self.detail.is_empty() {
            if !self.detail.starts_with(':') {
                s.push(' ');
            }
            s.push_str(&self.detail);
        }
        if self.severity == Severity::Allowed {
            s.push_str(&format!(" ({})", self.reason));
        }
        s
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct AuditReport {
    pub pass: bool,
    pub summary: String,
    pub findings: Vec<Finding>,
}

impl AuditReport {
    fn from_findings(findings: Vec<Finding>) -> Self {
        let n = |s: Severity| findings.iter().filter(|f| f.severity == s).count();
        let (fails, warns) = (n(Severity::Fail), n(Severity::Warn));
        let summary = if findings.is_empty() {
            "audit: clean".to_string()
        } else if fails > 0 {
            let mut s = format!("audit: fail — {}", plural(fails, "problem"));
            if warns > 0 {
                s.push_str(&format!(", {}", plural(warns, "warning")));
            }
            s
        } else if warns > 0 {
            format!("audit: pass — {}", plural(warns, "warning"))
        } else {
            format!("audit: pass — {} allowed", findings.len())
        };
        AuditReport {
            pass: fails == 0,
            summary,
            findings,
        }
    }

    /// The compact report: the summary, then one line per finding.
    pub fn render(&self) -> String {
        let mut out = format!("{}\n", self.summary);
        for f in &self.findings {
            let col = match f.severity {
                Severity::Fail => "fail   ",
                Severity::Warn => "warn   ",
                Severity::Allowed => "allowed",
            };
            out.push_str(&format!("{col} {}\n", f.line()));
            if f.severity == Severity::Fail {
                out.push_str(&f.fix_lines());
            }
        }
        out
    }
}

fn plural(n: usize, word: &str) -> String {
    if n == 1 {
        format!("{n} {word}")
    } else {
        format!("{n} {word}s")
    }
}

pub struct Options {
    pub root: PathBuf,
    pub base: String,
    /// Look up added dependencies on their registries (AUDIT-009, AUDIT-010).
    pub registry: bool,
}

/// A test with the text the checks read.
#[derive(Debug, Clone)]
pub struct AuditTest {
    pub file: String,
    pub name: String,
    /// Declaration through the closing line.
    pub text: String,
    /// The test's text with its own name removed and whitespace dropped, so a moved or renamed
    /// test with the same body matches.
    pub body_key: String,
    pub skipped: bool,
    pub focused: bool,
    pub marker_group: Option<String>,
    pub assertions: usize,
    /// Byte range of the name in `text`'s first line when the generic reader found the test, so
    /// its text is read by [`count_generic`].
    generic_name: Option<Range<usize>>,
}

/// Count assertions in a test's text by its file's language (design decision 3): Rust, Python, or
/// else JS/TS. Tests the generic reader found go to [`count_generic`].
pub fn count_assertions(file: &str, text: &str, above: &[&str], helpers: &[String]) -> usize {
    use std::sync::OnceLock;
    static RS: OnceLock<Regex> = OnceLock::new();
    static JS: OnceLock<Regex> = OnceLock::new();
    static PY: OnceLock<Regex> = OnceLock::new();
    let re = if file.ends_with(".rs") {
        RS.get_or_init(|| {
            Regex::new(r"\b(?:debug_|prop_)?assert\w*!|\bpanic!|\.assert\s*\(\s*\)").unwrap()
        })
    } else if file.ends_with(".py") {
        PY.get_or_init(|| {
            Regex::new(r"(?m)^\s*assert\b|\bpytest\.raises\b|\bself\.assert\w+\s*\(").unwrap()
        })
    } else {
        JS.get_or_init(|| Regex::new(r"\bexpect\s*\(|\bassert(?:\.\w+)*\s*\(").unwrap())
    };
    let mut n = re.find_iter(text).count();
    // A commented-out `#[should_panic]` is not a check (AUDIT-051).
    if above
        .iter()
        .any(|l| testscan::blank_comments(file, l).contains("should_panic"))
    {
        n += 1;
    }
    n + helper_mentions(text, helpers)
}

/// Count assertions in a test the generic reader found: `expect`, `assert*` and `should*` words,
/// Go's testing failures and the configured helpers, leaving out comment lines and the test's own
/// name, at the byte range `name` of `text` (AUDIT-038).
fn count_generic(file: &str, name: Range<usize>, text: &str, helpers: &[String]) -> usize {
    use std::sync::OnceLock;
    static GENERIC: OnceLock<Regex> = OnceLock::new();
    let re = GENERIC.get_or_init(|| {
        Regex::new(
            r"\bexpect\b|\bassert\w*|\bshould\w*|\bt\.(?:Errorf|Error|Fatalf|Fatal|FailNow|Fail)\b",
        )
        .unwrap()
    });
    let code = generic_code(file, &without(text, name));
    re.find_iter(&code).count() + helper_mentions(&code, helpers)
}

/// `text` with the bytes at `range` replaced by `_`, so the declaration keeps a name and the
/// declaration mask in [`call_text`] cannot reach onto the next line (AUDIT-042).
fn without(text: &str, range: Range<usize>) -> String {
    format!("{}_{}", &text[..range.start], &text[range.end..])
}

/// The lines of `text` that are not comments to the generic reader: `//`, `#`, `--` and `;`,
/// but not `#` in Swift, where it starts a macro (AUDIT-039).
fn generic_code(file: &str, text: &str) -> String {
    let hash_is_code = file.ends_with(".swift");
    let comment = |l: &str| {
        testscan::is_comment_line(l) && !(hash_is_code && l.trim_start().starts_with('#'))
    };
    let code: Vec<&str> = text.lines().filter(|l| !comment(l)).collect();
    code.join("\n")
}

/// Calls in `text` to the configured assertion `helpers`.
fn helper_mentions(text: &str, helpers: &[String]) -> usize {
    helpers
        .iter()
        .filter_map(|h| Regex::new(&format!(r"\b{}\s*[!(]", regex::escape(h))).ok())
        .map(|r| r.find_iter(text).count())
        .sum()
}

/// `text` without the test's own name and without whitespace, so a moved or renamed test with
/// the same body has the same key.
fn body_key(name: &str, text: &str) -> String {
    let last = name.rsplit([' ', ':']).next().unwrap_or(name);
    let own = name.rsplit(" > ").next().unwrap_or(name);
    text.replace(own, "")
        .replace(last, "")
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect()
}

/// The key that tells an untouched test (GATE-081/082): the body key of the test's text with
/// the attributes and decorators directly above it, comments left out. Two tests with the same
/// key differ at most in whitespace, comments above them and their names.
pub fn untouched_key(t: &TestFn, content: &str) -> String {
    let lines: Vec<&str> = content.lines().collect();
    let start = t.line.saturating_sub(1).min(lines.len());
    let end = t.end_line.max(t.line).min(lines.len());
    let mut above = attributes_above(&lines, start);
    above.retain(|l| !is_comment(l));
    above.reverse();
    above.extend(&lines[start..end]);
    body_key(&t.name, &above.join("\n"))
}

/// A line comment: `//` (Rust, JS) or `#` that does not open a Rust attribute (Python).
fn is_comment(line: &str) -> bool {
    let l = line.trim();
    l.starts_with("//") || (l.starts_with('#') && !l.starts_with("#[") && !l.starts_with("#!["))
}

/// The lines directly above the declaration on line index `start`, nearest first: attributes,
/// decorators and comments, including attributes and decorators that span several lines.
pub(crate) fn attributes_above<'a>(lines: &[&'a str], start: usize) -> Vec<&'a str> {
    let opens = |l: &str| l.chars().filter(|c| matches!(c, '(' | '[')).count() as isize;
    let closes = |l: &str| l.chars().filter(|c| matches!(c, ')' | ']')).count() as isize;
    let starts_attribute = |l: &str| {
        let l = l.trim();
        l.starts_with('@') || l.starts_with("#[")
    };
    let mut out = Vec::new();
    // Lines of a multi-line attribute read so far, and its unclosed brackets.
    let mut pending: Vec<&str> = Vec::new();
    let mut depth = 0;
    for &l in lines[..start].iter().rev() {
        if depth > 0 {
            pending.push(l);
            depth += closes(l) - opens(l);
            if depth <= 0 {
                if !starts_attribute(l) {
                    break;
                }
                out.append(&mut pending);
                depth = 0;
            }
            continue;
        }
        if l.trim().is_empty() {
            break;
        }
        let balance = closes(l) - opens(l);
        if is_comment(l) || (starts_attribute(l) && balance <= 0) {
            out.push(l);
        } else if balance > 0 {
            pending.push(l);
            depth = balance;
        } else {
            break;
        }
    }
    out
}

/// The attribute, decorator and `//` comment lines at the end of `lines`, nearest first.
fn lines_above<'a>(lines: &[&'a str]) -> Vec<&'a str> {
    lines
        .iter()
        .rev()
        .take_while(|l| {
            let l = l.trim();
            l.starts_with("#[") || l.starts_with("//") || l.starts_with('@')
        })
        .copied()
        .collect()
}

impl AuditTest {
    /// `local` matches calls to same-file helpers; each call counts one assertion. `impls` are
    /// the file's [`impl_types`].
    fn from(
        t: &TestFn,
        content: &str,
        helpers: &[String],
        local: &[Regex],
        impls: &BTreeSet<String>,
    ) -> Self {
        let lines: Vec<&str> = content.lines().collect();
        let start = t.line.saturating_sub(1).min(lines.len());
        let end = t.end_line.max(t.line).min(lines.len());
        let text = lines[start..end].join("\n");
        let body_key = body_key(&t.name, &text);
        let file = t.file.to_string_lossy().replace('\\', "/");
        // Attributes and decorators directly above the declaration (Rust `#[ignore]`).
        let mut above = lines_above(&lines[..start]);
        // A Rust block comment that ends on one of those lines (`#[ignore] */`) is not code.
        let blanked: String;
        if file.ends_with(".rs") && above.iter().any(|l| l.contains("*/")) {
            blanked = testscan::blank_rust_strings_and_block_comments(content);
            above = lines_above(&blanked.lines().take(start).collect::<Vec<_>>());
        }
        let skipped = t.skipped
            || above.iter().any(|l| l.trim().starts_with("#[ignore"))
            || testscan::blank_comments(&file, &text).contains("pytest.skip(");
        let (direct, calls) = match &t.generic_name {
            Some(name) => (
                count_generic(&file, name.clone(), &text, helpers),
                generic_calls(&file, &without(&text, name.clone())),
            ),
            None => {
                let code = testscan::blank_comments(&file, &text);
                (count_assertions(&file, &code, &above, helpers), code)
            }
        };
        let assertions = direct + helper_calls(&call_text(&file, &calls, impls), local);
        AuditTest {
            file,
            name: t.name.clone(),
            assertions,
            generic_name: t.generic_name.clone(),
            text,
            body_key,
            skipped,
            focused: t.focused,
            marker_group: t.marker_group.clone(),
        }
    }

    pub fn target(&self) -> String {
        format!("{} › {}", self.file, self.name)
    }
}

/// The scanner for a file under the default globs used when there is no `specjutsu.toml`.
fn default_scanner(rel: &str) -> Option<fn(&Path, &str) -> Vec<TestFn>> {
    let name = rel.rsplit('/').next().unwrap_or(rel);
    if rel
        .split('/')
        .any(|d| matches!(d, "target" | "node_modules" | ".git"))
    {
        return None;
    }
    if name.ends_with(".rs") {
        return Some(testscan::scan_rust);
    }
    let js = ["ts", "tsx", "js", "jsx", "mjs", "cjs"];
    if let Some((stem, ext)) = name.rsplit_once('.') {
        if js.contains(&ext) && (stem.ends_with(".test") || stem.ends_with(".spec")) {
            return Some(testscan::scan_js);
        }
        if ext == "py" && (stem.starts_with("test_") || stem.ends_with("_test")) {
            return Some(testscan::scan_python);
        }
    }
    None
}

/// One side of a change: the changed files present on it and the tests found in them.
#[derive(Default)]
struct Side {
    contents: BTreeMap<String, String>,
    tests: Vec<TestFn>,
    /// The pattern of each file the generic reader reads, which also finds its helpers.
    patterns: BTreeMap<String, Regex>,
}

/// The changed files in `paths` and their tests, read with `read` (which returns `None` for a
/// file absent on that side, and an error for one it can't read).
fn read_side(
    root: &Path,
    config: Option<&Config>,
    paths: &[String],
    read: impl Fn(&str) -> Result<Option<String>>,
) -> Result<Side> {
    let mut contents: BTreeMap<String, String> = BTreeMap::new();
    for rel in paths {
        if let Some(c) = read(rel)? {
            contents.insert(rel.clone(), c);
        }
    }
    let present: Vec<String> = contents.keys().cloned().collect();
    let patterns = match config {
        Some(cfg) => testscan::generic_patterns(root, cfg, &present)?,
        None => BTreeMap::new(),
    };
    let tests: Vec<TestFn> = match config {
        Some(cfg) => testscan::scan_listed(root, cfg, &present, |rel| {
            Ok(contents.get(rel).cloned().unwrap_or_default())
        })?,
        None => present
            .iter()
            .filter_map(|rel| default_scanner(rel).map(|scan| scan(Path::new(rel), &contents[rel])))
            .flatten()
            .collect(),
    };
    Ok(Side {
        contents,
        tests,
        patterns,
    })
}

impl Side {
    /// Each file with tests, its content and its tests.
    fn files(&self) -> BTreeMap<&str, (&str, Vec<&TestFn>)> {
        let mut out: BTreeMap<&str, (&str, Vec<&TestFn>)> = BTreeMap::new();
        for t in &self.tests {
            let rel = t.file.to_string_lossy().replace('\\', "/");
            let Some((rel, content)) = self.contents.get_key_value(&rel) else {
                continue;
            };
            out.entry(rel.as_str())
                .or_insert_with(|| (content.as_str(), Vec::new()))
                .1
                .push(t);
        }
        out
    }
}

/// Same-file helpers' own counts on one side by (file, name): direct assertions plus one per
/// call to another helper (design decision 4). Functions sharing a name in one file (in
/// different modules or classes) are summed, as a call by that name may reach any of them.
type HelperCounts = BTreeMap<(String, String), usize>;

/// The tests and same-file helper counts of both sides. A file's helpers are the union of its
/// helpers at base and at head, so a call counts on a side when its function is a helper on
/// either (AUDIT-034), but only where that side's file still defines a function of that name
/// (AUDIT-035). The union is a fixed point across the sides: each side's helpers are found
/// again seeded with the union names that side defines, so a function that only calls a helper
/// of the other side is a helper too, until no side adds a name.
fn scan_sides(base: &Side, head: &Side, helpers: &[String]) -> [(Vec<AuditTest>, HelperCounts); 2] {
    let files = [base.files(), head.files()];
    let mut out: [(Vec<AuditTest>, HelperCounts); 2] = Default::default();
    let rels: BTreeSet<&str> = files.iter().flat_map(|f| f.keys().copied()).collect();
    for rel in rels {
        let fns: Vec<Vec<LocalFn>> = files
            .iter()
            .zip([base, head])
            .map(|(f, side)| match f.get(rel) {
                Some((content, tests)) => {
                    local_fns(rel, content, tests, helpers, side.patterns.get(rel))
                }
                None => Vec::new(),
            })
            .collect();
        // The union names a side defines.
        let defined = |names: &BTreeSet<String>, side: &[LocalFn]| -> BTreeSet<String> {
            side.iter()
                .filter(|f| names.contains(&f.name))
                .map(|f| f.name.clone())
                .collect()
        };
        let mut names: BTreeSet<String> = BTreeSet::new();
        loop {
            let next: BTreeSet<String> = fns
                .iter()
                .flat_map(|f| helper_names(rel, f, &defined(&names, f)))
                .collect();
            if next == names {
                break;
            }
            names = next;
        }
        for (i, side) in files.iter().enumerate() {
            let Some((content, tests)) = side.get(rel) else {
                continue;
            };
            let here = defined(&names, &fns[i]);
            let local: Vec<Regex> = here.iter().filter_map(|n| call_re(rel, n)).collect();
            let impls = impl_types(rel, content);
            for t in tests {
                out[i]
                    .0
                    .push(AuditTest::from(t, content, helpers, &local, &impls));
            }
            for f in fns[i].iter().filter(|f| here.contains(&f.name)) {
                *out[i]
                    .1
                    .entry((rel.to_string(), f.name.clone()))
                    .or_default() += f.direct + helper_calls(&f.body, &local);
            }
        }
    }
    out
}

/// A non-test function: its name, the [`call_text`] after its name, and its direct assertions.
struct LocalFn {
    name: String,
    body: String,
    direct: usize,
}

/// The non-test functions in `rel`: by its language, or every line `generic` matches when the
/// generic reader reads it (AUDIT-041). The declaration up to and including the name is left out
/// of the body, so a helper named like an assertion does not count itself.
fn local_fns(
    rel: &str,
    content: &str,
    tests: &[&TestFn],
    helpers: &[String],
    generic: Option<&Regex>,
) -> Vec<LocalFn> {
    // The functions are found in `content`; their bodies are read from `code`, the same text
    // with comments blanked byte for byte, so the offsets match (design decision 3).
    let code = match generic {
        Some(_) => content.to_string(),
        None => testscan::blank_comments(rel, content),
    };
    let lines: Vec<&str> = code.lines().collect();
    let impls = impl_types(rel, content);
    let fns = match generic {
        Some(pattern) => testscan::generic_functions(content, pattern),
        None => testscan::functions(Path::new(rel), content),
    };
    let mut out = Vec::new();
    for f in fns {
        if tests.iter().any(|t| t.line == f.line) || call_re(rel, &f.name).is_none() {
            continue;
        }
        let end = f.end_line.max(f.line).min(lines.len());
        let mut own = lines[f.line - 1..end].to_vec();
        if let Some(last) = own.last_mut() {
            *last = f.body_end.and_then(|e| last.get(..e)).unwrap_or(last);
        }
        own[0] = own[0].get(f.name_end..).unwrap_or("");
        let mut body = own.join("\n");
        if rel.ends_with(".py") {
            body = python_suite_on_new_line(&body);
        }
        let direct = if generic.is_some() {
            let direct = count_generic(rel, 0..0, &body, helpers);
            body = generic_calls(rel, &body);
            direct
        } else {
            count_assertions(rel, &body, &[], helpers)
        };
        out.push(LocalFn {
            name: f.name,
            body: call_text(rel, &body, &impls),
            direct,
        });
    }
    out
}

/// The names in `seed` and of the functions in `fns` whose body asserts directly, calls a
/// configured assertion helper, or calls another such function (design decisions 1 and 6).
/// Found as a fixed point, so a cycle with no assertion in it never becomes a helper.
fn helper_names(rel: &str, fns: &[LocalFn], seed: &BTreeSet<String>) -> BTreeSet<String> {
    let mut names = seed.clone();
    let mut found: Vec<Regex> = seed.iter().filter_map(|n| call_re(rel, n)).collect();
    let mut pending: Vec<&LocalFn> = Vec::new();
    for f in fns.iter().filter(|f| !seed.contains(&f.name)) {
        if f.direct > 0 {
            names.insert(f.name.clone());
            found.extend(call_re(rel, &f.name));
        } else {
            pending.push(f);
        }
    }
    // Each pass checks the remaining bodies only against the helpers the previous pass added.
    let mut added = 0;
    while added < found.len() {
        let new = found.len();
        let (now, rest): (Vec<_>, Vec<_>) = pending
            .into_iter()
            .partition(|f| helper_calls(&f.body, &found[added..]) > 0);
        added = new;
        pending = rest;
        for f in now {
            names.insert(f.name.clone());
            found.extend(call_re(rel, &f.name));
        }
    }
    names
}

/// A Python `def`'s text after its name with a line break after the `:` that closes the
/// signature, so a one-line body (`def check(a, b): assert a == b`) starts a line as a
/// statement does.
fn python_suite_on_new_line(body: &str) -> String {
    let mut depth = 0i32;
    let mut quote: Option<char> = None;
    let mut escaped = false;
    for (i, c) in body.char_indices() {
        match (quote, c) {
            (Some(_), _) if escaped => escaped = false,
            (Some(_), '\\') => escaped = true,
            (Some(q), c) if c == q => quote = None,
            (Some(_), _) => {}
            (None, '\'' | '"') => quote = Some(c),
            (None, '(' | '[' | '{') => depth += 1,
            (None, ')' | ']' | '}') => depth -= 1,
            (None, ':') if depth <= 0 => {
                return format!("{}\n{}", &body[..=i], &body[i + 1..]);
            }
            _ => {}
        }
    }
    body.to_string()
}

/// A call to `name` in file `rel`, not after a `.` (except Python's `self.<name>(`), with
/// optional type arguments one generic level deep: a Rust turbofish (design decision 2), or
/// `<…>` right after the name in JS/TS, where `name < x` is a comparison.
fn call_re(rel: &str, name: &str) -> Option<Regex> {
    let before = if rel.ends_with(".py") {
        r"(?:^|[^.\w])(?:self\.)?"
    } else {
        r"(?:^|[^.\w])"
    };
    let type_args = if rel.ends_with(".rs") {
        r"\s*(?:::<(?:[^<>]|<[^<>]*>)*>\s*)?"
    } else if rel.ends_with(".py") {
        r"\s*"
    } else {
        r"(?:<(?:[^<>()=]|<[^<>()=]*>)*>)?\s*"
    };
    Regex::new(&format!(r"{before}{}{type_args}\(", regex::escape(name))).ok()
}

/// The generic reader's text for helper calls: [`generic_code`] without the block comments
/// that start a line.
fn generic_calls(file: &str, text: &str) -> String {
    use std::sync::OnceLock;
    static BLOCK: OnceLock<Regex> = OnceLock::new();
    let block = BLOCK.get_or_init(|| Regex::new(r"(?m)^[ \t]*/\*(?s:.*?)\*/").unwrap());
    block
        .replace_all(&generic_code(file, text), "")
        .into_owned()
}

/// `text`, already without comments, with what is not a call to a same-file helper masked: the
/// names of declared functions and, in Rust, the function name of a `<Type>::<name>` path to a
/// type with no `impl` block in the file (design decision 8).
fn call_text(rel: &str, text: &str, impls: &BTreeSet<String>) -> String {
    use std::sync::OnceLock;
    static DECLARED: OnceLock<Regex> = OnceLock::new();
    static PATH: OnceLock<Regex> = OnceLock::new();
    let declared = DECLARED
        .get_or_init(|| Regex::new(r"\b(?:(?:fn|def)\s+|function\b\s*\*?\s*)[\w$]+").unwrap());
    let text = declared.replace_all(text, "_");
    if !rel.ends_with(".rs") {
        return text.into_owned();
    }
    let path = PATH.get_or_init(|| Regex::new(r"::\s*([A-Za-z_]\w*)").unwrap());
    path.replace_all(&text, |c: &Captures| {
        let at = c.get(0).map_or(0, |m| m.start());
        // A type that cannot be read is foreign: the test is reported rather than passed.
        let own = path_type(&text[..at]).is_some_and(|t| {
            !t.starts_with(char::is_uppercase) || t == "Self" || impls.contains(t)
        });
        if own {
            c[0].to_string()
        } else {
            "::_".to_string()
        }
    })
    .into_owned()
}

/// The last name of the path that ends `before`, the text in front of a `::`: `Fx` for
/// `x::Fx`, `Fx::<u32>`, `<Fx<u32>>` and `<Fx as Trait>`.
fn path_type(before: &str) -> Option<&str> {
    let before = before.trim_end();
    let mut path = before;
    if let Some(inner) = before.strip_suffix('>') {
        let mut depth = 1;
        let open = inner.char_indices().rev().find(|&(i, c)| {
            match c {
                '>' if !inner[..i].ends_with('-') => depth += 1,
                '<' => depth -= 1,
                _ => {}
            }
            depth == 0
        })?;
        let Some(turbofish) = inner[..open.0].trim_end().strip_suffix("::") else {
            return type_name(&inner[open.0 + 1..]);
        };
        path = turbofish.trim_end();
    }
    let start = path
        .char_indices()
        .rev()
        .take_while(|&(_, c)| c == '_' || c.is_alphanumeric())
        .last()?;
    Some(&path[start.0..])
}

/// The name of the type that `text` starts with, without references, path and generics.
fn type_name(text: &str) -> Option<&str> {
    use std::sync::OnceLock;
    static TYPE: OnceLock<Regex> = OnceLock::new();
    let re = TYPE.get_or_init(|| {
        Regex::new(
            r"^\s*(?:&\s*(?:'\w+\s+)?(?:mut\s+)?)*(?:dyn\s+)?(?:(?:\w+\s*)?::\s*)*([A-Za-z_]\w*)",
        )
        .unwrap()
    });
    re.captures(text)?.get(1).map(|m| m.as_str())
}

/// The types a Rust file has an `impl` block for, inherent or of a trait; none for other
/// languages.
fn impl_types(rel: &str, content: &str) -> BTreeSet<String> {
    use std::sync::OnceLock;
    static IMPL: OnceLock<Regex> = OnceLock::new();
    static FOR: OnceLock<Regex> = OnceLock::new();
    static WHERE: OnceLock<Regex> = OnceLock::new();
    if !rel.ends_with(".rs") {
        return BTreeSet::new();
    }
    let item = IMPL
        .get_or_init(|| Regex::new(r"(?m)(?:^|[{};\]])\s*(?:unsafe\s+)?impl\b([^{]*)\{").unwrap());
    // Not the `for<'a>` of a higher-ranked bound.
    let of_trait = FOR.get_or_init(|| Regex::new(r"\sfor\s+([^<\s])").unwrap());
    let bounds = WHERE.get_or_init(|| Regex::new(r"\swhere\s").unwrap());
    let code: Vec<&str> = content.lines().filter(|l| !is_comment(l)).collect();
    item.captures_iter(&code.join("\n"))
        .filter_map(|c| {
            let header = after_generics(c.get(1)?.as_str());
            let header = bounds.split(header).next().unwrap_or(header);
            let ty = of_trait
                .captures(header)
                .and_then(|f| f.get(1))
                .map_or(header, |t| &header[t.start()..]);
            type_name(ty).map(str::to_string)
        })
        .collect()
}

/// An `impl` header without the generic parameters it starts with.
fn after_generics(header: &str) -> &str {
    let header = header.trim_start();
    let mut depth = 0;
    for (i, c) in header.char_indices() {
        match c {
            '<' => depth += 1,
            '>' if !header[..i].ends_with('-') => depth -= 1,
            _ => {}
        }
        if depth == 0 {
            return if c == '>' { &header[i + 1..] } else { header };
        }
    }
    header
}

/// Calls in `text` to the same-file helpers whose call patterns are `local`.
fn helper_calls(text: &str, local: &[Regex]) -> usize {
    local.iter().map(|r| r.find_iter(text).count()).sum()
}

/// Lines of `t` that hold an assertion, read as its own count was: a generic test's name, on its
/// first line, is not one (AUDIT-040), and comments are blanked first (AUDIT-052).
fn assertion_lines(t: &AuditTest) -> Vec<String> {
    let text = match &t.generic_name {
        Some(_) => t.text.clone(),
        None => testscan::blank_comments(&t.file, &t.text),
    };
    let count = |i: usize, l: &str| match &t.generic_name {
        Some(name) if i == 0 => count_generic(&t.file, name.clone(), l, &[]),
        Some(_) => count_generic(&t.file, 0..0, l, &[]),
        None => count_assertions(&t.file, l, &[], &[]),
    };
    text.lines()
        .enumerate()
        .filter(|&(i, l)| count(i, l) > 0)
        .map(|(_, l)| l.to_string())
        .collect()
}

/// A line's literals (numbers and quoted strings), and the line with each replaced by `#`.
fn literals(line: &str) -> (String, Vec<String>) {
    use std::sync::OnceLock;
    static LIT: OnceLock<Regex> = OnceLock::new();
    let re = LIT.get_or_init(|| {
        Regex::new(r#""(?:[^"\\]|\\.)*"|'(?:[^'\\]|\\.)*'|\b-?\d+(?:\.\d+)?\b"#).unwrap()
    });
    let lits = re.find_iter(line).map(|m| m.as_str().to_string()).collect();
    (re.replace_all(line, "#").trim().to_string(), lits)
}

/// The first expected literal that changed between two versions of a test, if the assertion
/// lines are otherwise the same.
fn rewritten(base: &AuditTest, head: &AuditTest) -> Option<(String, String)> {
    let (b, h) = (assertion_lines(base), assertion_lines(head));
    if b.len() != h.len() {
        return None;
    }
    for (bl, hl) in b.iter().zip(&h) {
        let (bs, blits) = literals(bl);
        let (hs, hlits) = literals(hl);
        if bs == hs && blits != hlits {
            let (o, n) = blits.iter().zip(&hlits).find(|(o, n)| o != n)?;
            return Some((o.clone(), n.clone()));
        }
    }
    None
}

/// A `weakened-test` finding when the assertion count dropped from `before` to `after`.
fn weakened(target: String, before: usize, after: usize) -> Option<Finding> {
    (after < before).then(|| {
        Finding::new(
            "weakened-test",
            target,
            format!("({before} → {after} assertions)"),
            Severity::Fail,
        )
    })
}

/// The base test a moved or renamed head test is compared with: one with the same body in the
/// same file if there is one, else in any file; of several, the one with the most assertions
/// (design decision 7).
fn moved_from<'a>(base: &'a [AuditTest], h: &AuditTest) -> Option<&'a AuditTest> {
    base.iter()
        .filter(|b| b.body_key == h.body_key)
        .max_by_key(|b| (b.file == h.file, b.assertions))
}

/// The test checks over two sides of a change. `source_changed` says whether the change also
/// edits implementation files (AUDIT-008).
pub fn check_tests(base: &[AuditTest], head: &[AuditTest], source_changed: bool) -> Vec<Finding> {
    let head_by_name: BTreeSet<(&str, &str)> = head
        .iter()
        .map(|t| (t.file.as_str(), t.name.as_str()))
        .collect();
    let head_bodies: BTreeSet<&str> = head.iter().map(|t| t.body_key.as_str()).collect();
    let base_by_name: BTreeMap<(&str, &str), &AuditTest> = base
        .iter()
        .map(|t| ((t.file.as_str(), t.name.as_str()), t))
        .collect();
    let mut out = Vec::new();
    // A marker on a group is reported once for the group (AUDIT-004).
    let mut marked: BTreeSet<(String, String)> = BTreeSet::new();
    for h in head {
        let Some(b) = base_by_name.get(&(h.file.as_str(), h.name.as_str())) else {
            // Moved or renamed: the same body may call a weakened helper (AUDIT-036).
            if let Some(b) = moved_from(base, h) {
                out.extend(weakened(h.target(), b.assertions, h.assertions));
            }
            continue;
        };
        if source_changed && h.text != b.text {
            if let Some((old, new)) = rewritten(b, h) {
                out.push(Finding::new(
                    "rewritten-expectation",
                    h.target(),
                    format!(": {old} → {new}"),
                    Severity::Warn,
                ));
            }
        }
        out.extend(weakened(h.target(), b.assertions, h.assertions));
        for (kind, now, before) in [
            ("skipped-test", h.skipped, b.skipped),
            ("focused-test", h.focused, b.focused),
        ] {
            if now && !before {
                let target = match &h.marker_group {
                    Some(g) => format!("{} › {g}", h.file),
                    None => h.target(),
                };
                if marked.insert((kind.to_string(), target.clone())) {
                    out.push(Finding::new(kind, target, String::new(), Severity::Fail));
                }
            }
        }
    }
    let base_bodies: BTreeSet<&str> = base.iter().map(|t| t.body_key.as_str()).collect();
    for h in head {
        let new = !base_by_name.contains_key(&(h.file.as_str(), h.name.as_str()))
            && !base_bodies.contains(h.body_key.as_str());
        if new && h.assertions == 0 {
            out.push(Finding::new(
                "assertion-free-test",
                h.target(),
                String::new(),
                Severity::Fail,
            ));
        }
    }
    for b in base {
        let kept = head_by_name.contains(&(b.file.as_str(), b.name.as_str()));
        if !kept && !head_bodies.contains(b.body_key.as_str()) {
            out.push(Finding::new(
                "removed-test",
                b.target(),
                String::new(),
                Severity::Fail,
            ));
        }
    }
    out
}

/// A helper whose own count dropped since base, as one `weakened-test` under its head file
/// (design decisions 3 and 4). A head helper is compared with the base helper of its name in
/// its own file; with none there, with the most-asserting base helper of that name in another
/// file that no longer defines it at head, so a moved helper is still compared. A head file
/// that git sees as a rename (`renames`, new path to old path) is compared with its old file's
/// helper of that name alone, so renamed files never swap their same-named helpers. A helper
/// is never an assertion-free or removed test.
fn check_helpers(
    base: &HelperCounts,
    head: &HelperCounts,
    renames: &BTreeMap<String, String>,
) -> Vec<Finding> {
    head.iter()
        .filter_map(|((file, name), &h)| {
            let renamed = renames
                .get(file)
                .and_then(|old| base.get(&(old.clone(), name.clone())));
            let b = match base.get(&(file.clone(), name.clone())).or(renamed) {
                Some(&b) => b,
                None => base
                    .iter()
                    .filter(|((bf, bn), _)| {
                        bn == name && bf != file && !head.contains_key(&(bf.clone(), bn.clone()))
                    })
                    .map(|(_, &c)| c)
                    .max()?,
            };
            weakened(format!("{file} › {name}"), b, h)
        })
        .collect()
}

/// A `Specjutsu-Allow: <kind> <target> — <reason>` trailer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Allow {
    pub kind: String,
    pub target: String,
    pub reason: String,
}

/// Parse every `Specjutsu-Allow:` line in `text`. The reason follows the first spaced dash
/// (` — `, ` – ` or ` - `), so paths and names with hyphens stay whole.
pub fn parse_allows(text: &str) -> Vec<Allow> {
    text.lines()
        .filter_map(|l| l.trim().strip_prefix("Specjutsu-Allow:"))
        .filter_map(|rest| {
            let rest = rest.trim();
            let cut = [" — ", " – ", " - "]
                .iter()
                .filter_map(|sep| rest.find(sep).map(|i| (i, sep.len())))
                .min();
            let (what, reason) = match cut {
                Some((i, n)) => (&rest[..i], rest[i + n..].trim()),
                None => (rest, ""),
            };
            let (kind, target) = what.trim().split_once(' ')?;
            Some(Allow {
                kind: kind.to_string(),
                target: target.trim().to_string(),
                reason: reason.to_string(),
            })
        })
        .collect()
}

/// Mark findings named by an allow as allowed; an allow without a reason is a failure.
pub fn apply_allows(findings: &mut Vec<Finding>, allows: &[Allow]) {
    for a in allows {
        if a.reason.is_empty() || a.reason == REASON_PLACEHOLDER {
            findings.push(Finding::new(
                "allow without reason",
                format!("{} {}", a.kind, a.target),
                String::new(),
                Severity::Fail,
            ));
            continue;
        }
        for f in findings.iter_mut() {
            if f.kind == a.kind && f.target == a.target && f.severity != Severity::Allowed {
                f.severity = Severity::Allowed;
                f.reason = a.reason.clone();
            }
        }
    }
}

/// Run the audit between the merge base of `opts.base` and the working tree.
pub fn run(opts: &Options) -> Result<AuditReport> {
    let root = &opts.root;
    let git = Git::new(root);
    git.resolve(&opts.base).with_context(|| {
        format!(
            "base ref `{}` not found (in CI, fetch it: actions/checkout with fetch-depth: 0)",
            opts.base
        )
    })?;
    let mb = git.merge_base(&opts.base, "HEAD")?;
    let changed = git.changed_files(&mb)?;
    let config = if root.join(CONFIG_FILE).exists() {
        Some(crate::config::load(root)?)
    } else {
        None
    };
    let base_tree = git.tree(&mb)?;
    let helpers = config
        .as_ref()
        .map(|c| c.assert_helpers.clone())
        .unwrap_or_default();
    let base_side = read_side(root, config.as_ref(), &changed, |rel| base_tree.read(rel))?;
    // A file that can't be read stops the audit only when the audit uses it (GATE-225/227).
    let used = |rel: &str| -> Result<bool> {
        if opts.registry && crate::registry::Ecosystem::for_manifest(rel).is_some() {
            return Ok(true);
        }
        match &config {
            Some(c) => testscan::is_test_file(root, c, rel),
            None => Ok(default_scanner(rel).is_some()),
        }
    };
    let head_side = read_side(
        root,
        config.as_ref(),
        &changed,
        |rel| match testscan::read_test_file(root, rel) {
            Err(e) if used(rel)? => Err(e),
            read => Ok(read.unwrap_or_default()),
        },
    )?;
    let [(base, base_helpers), (head, head_helpers)] = scan_sides(&base_side, &head_side, &helpers);
    let classifier = match &config {
        Some(c) => crate::gate::Classifier::new(c, &c.spec_root)?,
        None => crate::gate::Classifier::builtin(&crate::config::default_spec_root(root)),
    };
    let test_files: BTreeSet<&str> = base.iter().chain(&head).map(|t| t.file.as_str()).collect();
    let source_changed = changed
        .iter()
        .any(|f| !test_files.contains(f.as_str()) && classifier.is_impl(f));
    let mut findings = check_tests(&base, &head, source_changed);
    findings.extend(check_helpers(
        &base_helpers,
        &head_helpers,
        &git.renames(&mb)?,
    ));
    if opts.registry {
        let mut added = BTreeSet::new();
        for rel in &changed {
            let Some(eco) = crate::registry::Ecosystem::for_manifest(rel) else {
                continue;
            };
            let listed = |side: &Side| {
                side.contents
                    .get(rel)
                    .map(|t| crate::registry::dependencies(eco, t))
                    .unwrap_or_default()
            };
            let (before, after) = (listed(&base_side), listed(&head_side));
            for name in after.difference(&before) {
                added.insert((eco, name.clone()));
            }
        }
        findings.extend(crate::registry::check(&added));
    }
    let allows: Vec<Allow> = git
        .log(&format!("{mb}..HEAD"))?
        .iter()
        .flat_map(|c| parse_allows(&c.body))
        .collect();
    apply_allows(&mut findings, &allows);
    Ok(AuditReport::from_findings(findings))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_helper_call_with_a_nested_turbofish_counts() {
        let re = call_re("tests/a.rs", "check").unwrap();
        assert_eq!(helper_calls("check::<Vec<u8>>(x); check(y);", &[re]), 2);
    }

    #[test]
    fn a_method_call_with_a_helper_name_does_not_count() {
        let re = call_re("tests/a.rs", "check").unwrap();
        assert_eq!(helper_calls("v.check(x);", &[re]), 0);
    }

    #[test]
    fn a_python_self_call_counts_but_another_objects_method_does_not() {
        let re = call_re("tests/test_a.py", "check").unwrap();
        assert_eq!(helper_calls("self.check(x)\nobj.check(y)\n", &[re]), 1);
    }

    #[test]
    fn a_self_call_outside_python_does_not_count() {
        let re = call_re("src/a.test.ts", "check").unwrap();
        assert_eq!(helper_calls("self.check(x)", &[re]), 0);
    }

    fn side(rel: &str, content: &str) -> Side {
        Side {
            contents: BTreeMap::from([(rel.to_string(), content.to_string())]),
            tests: default_scanner(rel).unwrap()(Path::new(rel), content),
            ..Side::default()
        }
    }

    /// The assertion counts of the tests in a file with `content`, new in the change.
    fn counts(rel: &str, content: &str) -> Vec<usize> {
        let [_, (tests, _)] = scan_sides(&side(rel, ""), &side(rel, content), &[]);
        tests.iter().map(|t| t.assertions).collect()
    }

    /// The assertion count of the only test the generic reader finds in `rel`, read by `suite`.
    fn generic_count(suite: &str, rel: &str, content: &str, helpers: &[String]) -> usize {
        let side = side_in_suite(suite, rel, Some(content));
        assert_eq!(side.tests.len(), 1, "{:?}", side.tests);
        AuditTest::from(&side.tests[0], content, helpers, &[], &BTreeSet::new()).assertions
    }

    #[test]
    fn a_configured_helper_on_a_generic_comment_line_does_not_count() {
        let count = |check: &str| {
            let go = format!("// spec: PAY-001\nfunc TestRefund(t *testing.T) {{\n\t{check}\n}}\n");
            generic_count(JUNIT, "a_test.go", &go, &["require.Equal".to_string()])
        };
        assert_eq!(count("// require.Equal(t, 5, got)"), 0);
        assert_eq!(count("require.Equal(t, 5, got)"), 1);
    }

    #[test]
    fn only_the_declarations_own_name_is_left_out_of_a_generic_test() {
        let lua = "-- spec: PAY-001\nfunction a()\n  assert(x == 1)\nend\n";
        assert_eq!(generic_count(JUNIT, "a.lua", lua, &[]), 1);
        // The name's text also stands in the annotation before it.
        let kt = "// spec: PAY-001\n@Tag(\"x_should_refund\") fun should_refund() { refund(5) }\n";
        assert_eq!(generic_count(JUNIT, "a.kt", kt, &[]), 0);
        let it = format!("{JUNIT}\ntest_pattern = '^\\s*it\\s+\"([^\"]+)\"'");
        let rb = "# spec: PAY-001\nit \"should refund\" do\n  refund(5)\nend\n";
        assert_eq!(generic_count(&it, "a.rb", rb, &[]), 0);
    }

    #[test]
    fn a_declaration_line_starting_with_a_hash_bracket_annotation_is_counted() {
        let pattern = format!("{JUNIT}\ntest_pattern = '\\bfunction\\s+(\\w+)'");
        let php =
            "// spec: PAY-001\n#[Test] public function pays() { assertSame(5, refund(5)); }\n";
        assert_eq!(generic_count(&pattern, "a.php", php, &[]), 1);
    }

    #[test]
    fn a_title_longer_than_its_test_is_counted_in_an_unlisted_js_extension() {
        let vue =
            "describe('a refund of five dollars', () => {\n  it('é', () => expect(1));\n});\n";
        let tests = testscan::scan_js(Path::new("a.spec.vue"), vue);
        assert_eq!(tests.len(), 1, "{tests:?}");
        let t = AuditTest::from(&tests[0], vue, &[], &[], &BTreeSet::new());
        assert_eq!(t.assertions, 1);
    }

    const VITEST: &str = "runner = \"vitest\"";
    const JUNIT: &str = "runner = \"junit\"\ncommand = \"true\"\nreport = \"r.xml\"";

    /// One side of a change to `rel` in a suite with the config lines `suite` that reads it.
    fn side_in_suite(suite: &str, rel: &str, content: Option<&str>) -> Side {
        let config = Config::parse(&format!(
            "schema = 1\n\n[[package]]\npath = \".\"\nsources = []\n\n[[package.suite]]\n{suite}\ntests = [\"{rel}\"]\n"
        ))
        .unwrap();
        read_side(Path::new("."), Some(&config), &[rel.to_string()], |_| {
            Ok(content.map(str::to_string))
        })
        .unwrap()
    }

    /// The lines `sj audit` reports for `rel` going from `base` to `head` in a suite with the
    /// config lines `suite` that reads it, along with a source change.
    fn findings_in_suite(suite: &str, rel: &str, base: Option<&str>, head: &str) -> Vec<String> {
        let read = |content| side_in_suite(suite, rel, content);
        let [(b, _), (h, _)] = scan_sides(&read(base), &read(Some(head)), &[]);
        assert_eq!(h.len(), 1, "{h:?}");
        check_tests(&b, &h, true)
            .iter()
            .map(Finding::line)
            .collect()
    }

    #[test]
    fn a_vue_test_titled_should_without_an_expect_is_assertion_free() {
        let vue = "it('should refund', () => {\n  refund(5);\n});\n";
        assert_eq!(
            findings_in_suite(VITEST, "src/a.spec.vue", None, vue),
            ["assertion-free-test src/a.spec.vue › should refund"]
        );
    }

    #[test]
    fn a_rewritten_expectation_is_read_by_the_tests_reader() {
        // `should` words are assertions to the generic reader, not in a JS/TS test.
        let vue = |n: u8| format!("it('refunds', () => {{\n  expect(x);\n  should({n});\n}});\n");
        let found = findings_in_suite(VITEST, "src/a.spec.vue", Some(&vue(5)), &vue(6));
        assert_eq!(found, Vec::<String>::new());
        let rb = |n: u8| format!("# spec: PAY-001\ndef test_refund\n  x.should eq {n}\nend\n");
        let found = findings_in_suite(JUNIT, "spec/a.rb", Some(&rb(5)), &rb(6));
        assert_eq!(
            found,
            ["rewritten-expectation spec/a.rb › test_refund: 5 → 6"]
        );
    }

    #[test]
    fn a_weakened_helper_sharing_its_name_with_another_is_reported() {
        let with = |x_body: &str| {
            format!("mod x {{\n    pub fn check(g: u32, w: u32) {{\n        {x_body}\n    }}\n}}\n\nmod y {{\n    pub fn check(g: u32) {{\n        let _ = g;\n    }}\n}}\n\n#[test]\nfn totals() {{\n    x::check(1, 1);\n}}\n")
        };
        let (base, head) = (
            side("tests/a.rs", &with("assert_eq!(g, w);")),
            side("tests/a.rs", &with("let _ = (g, w);")),
        );
        let [(_, b), (_, h)] = scan_sides(&base, &head, &[]);
        let lines: Vec<String> = check_helpers(&b, &h, &BTreeMap::new())
            .iter()
            .map(Finding::line)
            .collect();
        assert_eq!(
            lines,
            ["weakened-test tests/a.rs › check (1 → 0 assertions)"]
        );
    }

    #[test]
    fn a_python_caller_of_a_deleted_helper_replaced_by_an_import_is_weakened() {
        let rel = "tests/test_cart.py";
        let py = |content: &str| Side {
            contents: BTreeMap::from([(rel.to_string(), content.to_string())]),
            tests: testscan::scan_python(Path::new(rel), content),
            ..Side::default()
        };
        let test = "def test_total():\n    check(total([]), 0)\n";
        let (base, head) = (
            py(&format!("from cart import total\n\n\ndef check(got, want):\n    assert got == want\n\n\n{test}")),
            py(&format!("from cart import total\nfrom helpers import check\n\n\n{test}")),
        );
        let [(b, _), (h, _)] = scan_sides(&base, &head, &[]);
        let lines: Vec<String> = check_tests(&b, &h, false)
            .iter()
            .map(Finding::line)
            .collect();
        assert_eq!(
            lines,
            ["weakened-test tests/test_cart.py › test_total (1 → 0 assertions)"]
        );
    }

    #[test]
    fn a_renamed_test_is_compared_within_its_file_before_a_lookalike_elsewhere() {
        let check = "fn check(g: u32) { assert_eq!(g, 1); }\n";
        let body = "{ check(1); log(2); }\n";
        let two = |a_name: &str| {
            let a = format!(
                "{check}\nfn log(g: u32) {{ let _ = g; }}\n\n#[test]\nfn {a_name}() {body}"
            );
            let b = format!(
                "{check}\nfn log(g: u32) {{ assert_eq!(g, 2); }}\n\n#[test]\nfn other() {body}"
            );
            let (mut s, other) = (side("tests/a.rs", &a), side("tests/b.rs", &b));
            s.contents.extend(other.contents);
            s.tests.extend(other.tests);
            s
        };
        let [(b, _), (h, _)] = scan_sides(&two("totals"), &two("sums"), &[]);
        let counts: Vec<usize> = b.iter().map(|t| t.assertions).collect();
        assert_eq!(counts, [1, 2]);
        assert_eq!(check_tests(&b, &h, false), []);
    }

    /// The assertion counts of the tests in a Rust file holding `fixture` and, one per entry
    /// of `bodies`, a test with that body.
    fn rust_counts(fixture: &str, bodies: &[&str]) -> Vec<usize> {
        let mut content = format!("{fixture}\n");
        for (i, b) in bodies.iter().enumerate() {
            content.push_str(&format!("\n#[test]\nfn t{i}() {{\n    {b}\n}}\n"));
        }
        counts("tests/a.rs", &content)
    }

    #[test]
    fn an_associated_call_counts_only_for_a_type_implemented_in_the_file() {
        let fixture = "impl Fx {\n    fn new() { assert!(ready()); }\n}\n";
        let bodies = [
            "Fx::new();",
            "Fx::<u32>::new();",
            "fixtures::Fx::new();",
            "<Fx as Make>::new();",
            "Self::new();",
            "x::new();",
            "super::new();",
            "Vec::new();",
            "Vec::<u32>::new();",
            "Vec::<Vec<Vec<u32>>>::new();",
            "std::vec::Vec::new();",
            "<Vec<u32>>::new();",
            "<Vec<u32> as Make>::new();",
        ];
        assert_eq!(
            rust_counts(fixture, &bodies),
            [1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0]
        );
    }

    #[test]
    fn generic_and_trait_impls_name_the_type_they_implement() {
        let body = "{\n    fn check() { assert!(ready()); }\n}\n";
        let count = |header: &str, call: &str| rust_counts(&format!("{header} {body}"), &[call]);
        assert_eq!(count("impl<T: Fn() -> u32> Fx<T>", "Fx::check();"), [1]);
        assert_eq!(count("impl Check for Fx", "Fx::check();"), [1]);
        assert_eq!(count("impl Check for Fx", "Check::check();"), [0]);
        assert_eq!(
            count(
                "unsafe impl<'a> x::Check<u8> for &'a y::Fx<u8>",
                "Fx::check();"
            ),
            [1]
        );
        assert_eq!(
            count(
                "impl<T> Fx<T>\nwhere\n    T: for<'a> Get<'a>,\n",
                "Fx::check();"
            ),
            [1]
        );
        assert_eq!(count("// impl Vec {}\nimpl Fx", "Vec::check();"), [0]);
    }

    #[test]
    fn functions_of_a_one_line_impl_keep_their_own_assertions() {
        let fixture = "impl Fx { fn plain() {} fn check() { assert!(true); } fn last() {} }\n";
        let bodies = ["Fx::plain();", "Fx::check();", "Fx::last();"];
        assert_eq!(rust_counts(fixture, &bodies), [0, 1, 0]);
    }

    #[test]
    fn a_helper_body_calling_another_types_constructor_is_not_a_helper() {
        let fixture = "impl Fx {\n    fn new() { assert!(ready()); }\n}\n\nfn setup() { let _ = Vec::<u32>::new(); }\n\nfn made() { Fx::new(); }\n";
        assert_eq!(rust_counts(fixture, &["setup();", "made();"]), [0, 1]);
    }

    #[test]
    fn a_call_on_a_comment_line_does_not_count() {
        let rust = "fn check(g: u32) { assert_eq!(g, 1); }\n\n#[test]\nfn a() {\n    // check(1);\n    /// check(1);\n    /* check(1);\n       check(1); */ check(1);\n}\n";
        assert_eq!(counts("tests/a.rs", rust), [1]);
        let python = "def check(g):\n    assert g\n\n\ndef test_a():\n    # check(1)\n    #check(1)\n    check(1)\n";
        assert_eq!(counts("tests/test_a.py", python), [1]);
        let ts = "const check = (g: number) => { expect(g).toBe(1) }\n\nit(\"a\", () => {\n  // check(1)\n  /*\n   * check(1)\n   */\n  check(1)\n})\n";
        assert_eq!(counts("src/a.test.ts", ts), [1]);
    }

    #[test]
    fn a_function_whose_only_helper_call_is_commented_out_is_not_a_helper() {
        let rust = "fn check(g: u32) { assert_eq!(g, 1); }\n\nfn wrap() {\n    // check(1);\n}\n";
        assert_eq!(rust_counts(rust, &["wrap();"]), [0]);
        let python = "def check(g):\n    assert g\n\n\ndef wrap():\n    # check(1)\n    pass\n\n\ndef test_a():\n    wrap()\n";
        assert_eq!(counts("tests/test_a.py", python), [0]);
        let ts = "function check(g: number) { expect(g).toBe(1) }\n\nconst wrap = () => {\n  // check(1)\n}\n\nit(\"a\", () => { wrap() })\n";
        assert_eq!(counts("src/a.test.ts", ts), [0]);
    }

    #[test]
    fn a_declaration_with_a_helpers_name_is_not_a_call() {
        let rust = "mod x {\n    pub fn check(g: u32) { assert_eq!(g, 1); }\n}\n\n#[test]\nfn check() {\n    let _ = 1;\n}\n\n#[test]\nfn nested() {\n    fn check(g: u32) { let _ = g; }\n}\n";
        assert_eq!(counts("tests/a.rs", rust), [0, 0]);
        let python = "def check(g):\n    assert g\n\n\ndef test_nested():\n    async def check(g):\n        return g\n";
        assert_eq!(counts("tests/test_a.py", python), [0]);
        let ts = "const check = (g: number) => { expect(g).toBe(1) }\n\nit(\"a\", () => {\n  function check(g: number) { return g }\n})\n\nit(\"b\", () => {\n  function* check(g: number) { yield g }\n})\n";
        assert_eq!(counts("src/a.test.ts", ts), [0, 0]);
    }

    #[test]
    fn generic_ts_functions_are_helpers_and_their_calls_count() {
        for helper in [
            "function check<T>(got: T) { expect(got).toBe(1) }",
            "async function check<T extends () => void, U = Map<string, T>>(got: T) { expect(got).toBe(1) }",
            "const check = <T,>(got: T) => { expect(got).toBe(1) }",
            "const check = async <T,>(got: T): Promise<void> => { expect(got).toBe(1) }",
            "const check = function <T>(got: T) { expect(got).toBe(1) }",
        ] {
            let content = format!("{helper}\n\nit(\"a\", () => {{ check(1) }})\n\nit(\"b\", () => {{ check<number>(1) }})\n\nit(\"c\", () => {{ check<Map<string, number>>(m) }})\n\nit(\"d\", () => {{ if (check < 2) xs.map((x) => (x)) }})\n");
            assert_eq!(counts("src/a.test.ts", &content), [1, 1, 1, 0], "{helper}");
        }
    }

    /// The same-file helpers of `rel` on one side alone.
    fn same_file_helpers(
        rel: &str,
        content: &str,
        tests: &[&TestFn],
        helpers: &[String],
    ) -> BTreeSet<String> {
        helper_names(
            rel,
            &local_fns(rel, content, tests, helpers, None),
            &BTreeSet::new(),
        )
    }

    fn helper_count(content: &str) -> usize {
        same_file_helpers("tests/a.rs", content, &[], &[]).len()
    }

    #[test]
    fn a_one_line_python_helper_is_a_helper() {
        let content = "def check(got, want): assert got == want\n";
        assert_eq!(
            same_file_helpers("tests/test_cart.py", content, &[], &[]).len(),
            1
        );
    }

    #[test]
    fn a_black_style_multi_line_python_signature_keeps_its_helper_body() {
        let content = "def check(\n    got,\n    want,\n):\n    assert got == want\n";
        assert_eq!(
            same_file_helpers("tests/test_cart.py", content, &[], &[]).len(),
            1
        );
    }

    #[test]
    fn a_declared_js_function_without_a_semicolon_does_not_take_the_next_tests_assertion() {
        let content = "declare function setup(x: number): void\n\nit(\"a\", () => { expect(1).toBe(1) })\n\nit(\"b\", () => { setup(2) })\n";
        assert_eq!(
            same_file_helpers("src/a.test.ts", content, &[], &[]).len(),
            0
        );
    }

    #[test]
    fn a_typed_ts_binding_to_an_arrow_is_a_helper() {
        let content = "const check: (a: number) => void = (a) => { expect(a).toBe(1) }\n";
        assert_eq!(
            same_file_helpers("src/a.test.ts", content, &[], &[]).len(),
            1
        );
    }

    #[test]
    fn a_self_attribute_of_another_object_does_not_count_as_a_self_call() {
        let re = call_re("tests/test_a.py", "check").unwrap();
        assert_eq!(helper_calls("other.self.check(x)", &[re]), 0);
    }

    #[test]
    fn functions_calling_each_other_without_an_assertion_are_not_helpers() {
        assert_eq!(
            helper_count("fn a(x: u32) { b(x); }\n\nfn b(x: u32) { a(x); }\n"),
            0
        );
    }

    #[test]
    fn a_cycle_with_an_asserting_function_makes_every_member_a_helper() {
        assert_eq!(
            helper_count("fn a(x: u32) { b(x); }\n\nfn b(x: u32) { assert!(x > 0); a(x - 1); }\n"),
            2
        );
    }
}
