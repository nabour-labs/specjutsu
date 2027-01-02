//! Test discovery: per-language scanners that find test functions and the scenario IDs they name.

pub(crate) mod bytes;
mod generic;
mod js;
mod python;

pub use generic::generic_functions;
pub(crate) use generic::is_comment_line;
use generic::{default_pattern, scan_generic};
pub use js::scan_js;
pub use python::scan_python;

use std::collections::BTreeSet;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use std::sync::OnceLock;

use anyhow::{anyhow, Result};
use regex::Regex;
use serde::Serialize;

use globset::{GlobBuilder, GlobSet, GlobSetBuilder};

use crate::config::{Config, Package, Runner, Suite};

/// A test found in source.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct TestFn {
    /// Function name (Rust, pytest `Class::func`) or titles joined with ` > ` (JS/TS).
    pub name: String,
    pub file: PathBuf,
    pub line: usize,
    /// Explicit IDs: `spec:` comments above the test and `@pytest.mark.spec` markers.
    pub comment_ids: Vec<String>,
    /// Implicit IDs read from the name or titles; they only count as orphans for known prefixes.
    pub name_ids: Vec<String>,
    /// Marked skip/todo/fixme (or inside a skipped group).
    pub skipped: bool,
    /// A property test: proptest (Rust), Hypothesis (Python) or fast-check (JS/TS).
    pub property: bool,
    /// Owning package path, when found through the project config.
    pub package: Option<String>,
    /// Suite runner, when found through the project config.
    pub suite: Option<Runner>,
    /// Index of the suite in its package, which tells apart suites of one runner.
    #[serde(skip)]
    pub suite_index: Option<usize>,
    /// Last line of the test (closing brace, closing paren, or last indented line), 1-based.
    #[serde(skip)]
    pub end_line: usize,
    /// Marked focused (`.only`, `fit`, `fdescribe`), directly or through its group (JS/TS).
    #[serde(skip)]
    pub focused: bool,
    /// The group whose marker skips or focuses this test, as its titles joined with ` > `.
    #[serde(skip)]
    pub marker_group: Option<String>,
    /// The group titles and then the test's own title (JS/TS), so a title holding ` > ` is
    /// not split; empty for other languages.
    #[serde(skip)]
    pub titles: Vec<String>,
    /// Byte range of the name in the test's first line, set by the generic reader only: `Some`
    /// marks a test in a language without a dedicated reader.
    #[serde(skip)]
    pub generic_name: Option<std::ops::Range<usize>>,
    /// Each ID in `comment_ids` and `name_ids` with the 1-based line it was read from: its
    /// `spec:` comment, marker, group title, class or the test's own line.
    #[serde(skip)]
    pub id_lines: Vec<(String, usize)>,
}

/// `ids`, each paired with the 1-based `line` it was read from.
pub(crate) fn at_line(ids: &[String], line: usize) -> impl Iterator<Item = (String, usize)> + '_ {
    ids.iter().map(move |id| (id.clone(), line))
}

/// Find test functions (`fn` items carrying a `#[...test...]` attribute) in one Rust file.
/// An `#[ignore]` attribute marks the test skipped. A test inside a `proptest!` block or
/// carrying a `#[proptest]` attribute is a property test.
pub fn scan_rust(file: &Path, content: &str) -> Vec<TestFn> {
    static ATTR: OnceLock<Regex> = OnceLock::new();
    static SPEC: OnceLock<Regex> = OnceLock::new();
    static PROPTEST_BLOCK: OnceLock<Regex> = OnceLock::new();
    static PROPTEST_ATTR: OnceLock<Regex> = OnceLock::new();
    let attr = ATTR.get_or_init(|| Regex::new(r"^\s*#\[").unwrap());
    let test_attr = |l: &str| attr.is_match(l) && l.contains("test") && !l.contains("cfg(test)");
    let fn_re = rust_fn_re();
    let spec_re = SPEC.get_or_init(|| {
        Regex::new(r"^\s*//+\s*spec:\s*([A-Z][A-Z0-9]*-[0-9]+(?:\s*,\s*[A-Z][A-Z0-9]*-[0-9]+)*)")
            .unwrap()
    });

    let proptest_block =
        PROPTEST_BLOCK.get_or_init(|| Regex::new(r"^\s*(?:proptest::)?proptest!").unwrap());
    let proptest_attr = PROPTEST_ATTR
        .get_or_init(|| Regex::new(r"^\s*#\[(?:[A-Za-z_][A-Za-z0-9_]*::)*proptest\b").unwrap());

    let mut out = Vec::new();
    // 1-based last line of the `proptest!` block being scanned, or 0 outside one.
    let mut block_end = 0;
    // State gathered from the run of attribute/comment/blank lines above the current line.
    let mut pending_test = false;
    let mut pending_ids: Vec<String> = Vec::new();
    let mut pending_lines: Vec<(String, usize)> = Vec::new();
    let mut pending_skip = false;
    let mut pending_property = false;
    // Matched against with string bodies and block comments blanked, so lines inside them are
    // not code.
    let blanked = blank_rust_strings_and_block_comments(content);
    for (i, line) in blanked.lines().enumerate() {
        if proptest_block.is_match(line) {
            block_end = rust_body_end(content, i);
            continue;
        }
        if let Some(c) = spec_re.captures(line) {
            let ids: Vec<String> = c[1].split(',').map(|s| s.trim().to_string()).collect();
            pending_lines.extend(at_line(&ids, i + 1));
            pending_ids.extend(ids);
            continue;
        }
        let t = line.trim();
        // Before `test_attr`: an ignore reason may contain the word "test".
        if t.strip_prefix("#[ignore")
            .and_then(|r| r.chars().next())
            .is_some_and(|c| matches!(c, ']' | '=' | '(') || c.is_whitespace())
        {
            pending_skip = true;
            continue;
        }
        if proptest_attr.is_match(line) {
            pending_test = true;
            pending_property = true;
            continue;
        }
        if test_attr(line) {
            pending_test = true;
            continue;
        }
        if t.is_empty() || t.starts_with("//") || attr.is_match(line) {
            continue;
        }
        if let Some(c) = fn_re.captures(line) {
            if pending_test {
                let name_ids = ids_in_name(&c[1]);
                let mut id_lines = std::mem::take(&mut pending_lines);
                id_lines.extend(at_line(&name_ids, i + 1));
                out.push(TestFn {
                    name: c[1].to_string(),
                    file: file.to_path_buf(),
                    line: i + 1,
                    end_line: rust_body_end(content, i),
                    comment_ids: std::mem::take(&mut pending_ids),
                    name_ids,
                    id_lines,
                    skipped: pending_skip,
                    property: pending_property || i < block_end,
                    ..TestFn::default()
                });
            }
        }
        pending_test = false;
        pending_skip = false;
        pending_property = false;
        pending_ids.clear();
        pending_lines.clear();
    }
    out
}

/// A Rust `fn` item header; group 1 is the name.
fn rust_fn_re() -> &'static Regex {
    static FN: OnceLock<Regex> = OnceLock::new();
    FN.get_or_init(|| {
        Regex::new(r#"^\s*(?:pub(?:\([^)]*\))?\s+)?(?:const\s+)?(?:async\s+)?(?:unsafe\s+)?(?:extern\s+(?:"[^"]*"\s+)?)?fn\s+([A-Za-z_][A-Za-z0-9_]*)"#)
            .unwrap()
    })
}

/// A function definition found in source, tests included.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FnDef {
    pub name: String,
    /// 1-based line of the declaration.
    pub line: usize,
    /// Byte offset in the declaration line just past the name, where the body's text starts.
    pub name_end: usize,
    /// 1-based last line of the body.
    pub end_line: usize,
    /// Byte offset in the last line just past the body; `None` when the body takes the whole
    /// line.
    pub body_end: Option<usize>,
}

/// Every function definition in one file with its extent, by the file's language (Rust,
/// Python, JS/TS); other languages list none.
pub fn functions(file: &Path, content: &str) -> Vec<FnDef> {
    match file.extension().and_then(|e| e.to_str()) {
        Some("rs") => rust_functions(content),
        Some("py") => python::python_functions(content),
        Some("ts" | "tsx" | "js" | "jsx" | "mts" | "cts" | "mjs" | "cjs") => {
            js::js_functions(content)
        }
        _ => Vec::new(),
    }
}

/// `content` with every comment character replaced by a space and line breaks kept, so
/// commented-out code is not read as code: Rust for `.rs`, Python for `.py`, and JS/TS for any
/// other file. Only tests a built-in reader found reach here, and a file that is neither `.rs` nor
/// `.py` is only read by [`scan_js`], which a Vitest, Jest or Playwright suite applies to any
/// extension (`.vue`, say), so the JS/TS lexer is the right one for it.
pub fn blank_comments(file: &str, content: &str) -> String {
    if file.ends_with(".rs") {
        blank_rust_comments(content)
    } else if file.ends_with(".py") {
        python::blank_python_comments(content)
    } else {
        js::blank_js_comments(content)
    }
}

/// Spaces for every byte in `b[from..to]` but line breaks.
fn blank(b: &mut [u8], from: usize, to: usize) {
    for x in &mut b[from..to] {
        if *x != b'\n' {
            *x = b' ';
        }
    }
}

/// A comment or the text inside a string literal in Rust source, as byte offsets.
enum RustSpan {
    Comment(usize, usize),
    StringBody(usize, usize),
}

/// The comments and string bodies of Rust source, stepping over char literals and lifetimes
/// as [`rust_item_end`] does. A string body excludes its quotes, prefix and `#`s.
fn rust_spans(b: &[u8]) -> Vec<RustSpan> {
    let ident = |c: u8| c == b'_' || c.is_ascii_alphanumeric() || c >= 0x80;
    let mut spans = Vec::new();
    let mut j = 0;
    while j < b.len() {
        let c = b[j];
        let next = match c {
            b'/' if b.get(j + 1) == Some(&b'/') => {
                let end = b[j..]
                    .iter()
                    .position(|&x| x == b'\n')
                    .map_or(b.len(), |n| j + n);
                spans.push(RustSpan::Comment(j, end));
                end
            }
            b'/' if b.get(j + 1) == Some(&b'*') => {
                let end = skip_block_comment(b, j);
                spans.push(RustSpan::Comment(j, end));
                end
            }
            b'"' => {
                let end = skip_string(b, j + 1);
                let closed = end > j + 1 && b[end - 1] == b'"';
                spans.push(RustSpan::StringBody(
                    j + 1,
                    if closed { end - 1 } else { end },
                ));
                end
            }
            b'\'' => skip_char_or_lifetime(b, j),
            _ if ident(c) && (j == 0 || !ident(b[j - 1])) => match skip_raw_string(b, j) {
                Some(end) => {
                    // Past the `b`/`c` and `r` prefix: the `#`s, then the opening quote.
                    let hashes_at = j + b[j..].iter().position(|&x| x == b'r').unwrap_or(0) + 1;
                    let hashes = b[hashes_at..].iter().take_while(|&&x| x == b'#').count();
                    let open = hashes_at + hashes + 1;
                    let close = end.saturating_sub(1 + hashes);
                    let closed = close >= open && b.get(close) == Some(&b'"');
                    spans.push(RustSpan::StringBody(open, if closed { close } else { end }));
                    end
                }
                None => j + b[j..].iter().take_while(|&&x| ident(x)).count(),
            },
            _ => j + 1,
        };
        j = next;
    }
    spans
}

/// `content` with the bytes of every span of [`rust_spans`] that `pick` selects replaced by
/// spaces, keeping line breaks, so offsets and line numbers don't change.
fn blank_rust_spans(content: &str, pick: impl Fn(&RustSpan) -> bool) -> String {
    let mut out = content.as_bytes().to_vec();
    for span in rust_spans(content.as_bytes()) {
        if pick(&span) {
            let (RustSpan::Comment(from, to) | RustSpan::StringBody(from, to)) = span;
            blank(&mut out, from, to);
        }
    }
    // Only whole comments and string bodies, which start and end at ASCII bytes, were replaced.
    String::from_utf8(out).expect("blanking keeps UTF-8")
}

/// [`blank_comments`] for Rust: `//` and nested `/* */` comments, stepping over strings, raw
/// strings and char literals.
fn blank_rust_comments(content: &str) -> String {
    blank_rust_spans(content, |s| matches!(s, RustSpan::Comment(..)))
}

/// `content` with every byte inside a Rust string literal (normal, raw and byte forms) replaced
/// by a space, keeping line breaks, the quotes and comments, so a `#[test]` or `fn` line inside a
/// string is not read as code and offsets and line numbers don't change.
#[cfg(test)]
fn blank_rust_strings(content: &str) -> String {
    blank_rust_spans(content, |s| matches!(s, RustSpan::StringBody(..)))
}

/// `content` with every byte inside a Rust string literal or a `/* */` comment replaced by a
/// space, keeping line breaks, so a `#[test]`, `#[ignore]` or `fn` line inside one is not read as
/// code. `//` comments stay: `// spec:` links are read from them.
pub fn blank_rust_strings_and_block_comments(content: &str) -> String {
    let b = content.as_bytes();
    blank_rust_spans(content, |s| match *s {
        RustSpan::StringBody(..) => true,
        RustSpan::Comment(from, _) => b[from..].starts_with(b"/*"),
    })
}

/// Every `fn` item in a Rust file, at any indent, and those on the line that opens their
/// `impl`, `trait` or `mod` block (`impl Fx { fn new() {} }`).
fn rust_functions(content: &str) -> Vec<FnDef> {
    static BLOCK: OnceLock<Regex> = OnceLock::new();
    static INNER: OnceLock<Regex> = OnceLock::new();
    let block = BLOCK.get_or_init(|| {
        Regex::new(r"^\s*(?:pub(?:\([^)]*\))?\s+)?(?:unsafe\s+)?(?:impl|trait|mod)\b").unwrap()
    });
    let inner = INNER.get_or_init(|| Regex::new(r"\bfn\s+([A-Za-z_][A-Za-z0-9_]*)").unwrap());
    // Names are matched with strings and comments blanked, so a `fn` inside one is not a
    // function; blanking keeps every byte offset, so ends are found on `content`.
    let code = blank_rust_spans(content, |_| true);
    let mut out = Vec::new();
    let mut from = 0;
    for (i, raw) in code.split_inclusive('\n').enumerate() {
        let re = if block.is_match(raw) {
            inner
        } else {
            rust_fn_re()
        };
        for name in re.captures_iter(raw).filter_map(|c| c.get(1)) {
            let end = rust_item_end(content, from + name.end());
            let before = &content[..end.unwrap_or(from)];
            let newlines = before.matches('\n').count();
            out.push(FnDef {
                name: name.as_str().to_string(),
                line: i + 1,
                name_end: name.end(),
                end_line: newlines + 1,
                body_end: end.map(|e| e - before.rfind('\n').map_or(0, |n| n + 1)),
            });
        }
        from += raw.len();
    }
    out
}

/// The 1-based line of the `}` closing the item whose header is on 0-based line `start`.
/// Falls back to `start + 1`.
fn rust_body_end(content: &str, start: usize) -> usize {
    let from: usize = content
        .split_inclusive('\n')
        .take(start)
        .map(str::len)
        .sum();
    rust_item_end(content, from).map_or(start + 1, |end| content[..end].matches('\n').count() + 1)
}

/// The byte offset just past the `}` closing the item whose header, or rest of it, starts at
/// byte `from`.
///
/// Lexes from the header to the end of the file, keeping string, raw string, char literal and
/// comment state across lines, so braces and quotes inside literals and comments are skipped.
/// An item with no body (`fn f(&self);`) ends at its `;`.
fn rust_item_end(content: &str, from: usize) -> Option<usize> {
    let b = &content.as_bytes()[from..];
    let ident = |c: u8| c == b'_' || c.is_ascii_alphanumeric() || c >= 0x80;
    let mut depth = 0usize;
    let mut opened = false;
    // Unclosed `(` and `[` before the body opens, so `[u8; 4]` in a signature is not its end.
    let mut nesting = 0usize;
    let mut j = 0;
    while j < b.len() {
        let c = b[j];
        match c {
            b'/' if b.get(j + 1) == Some(&b'/') => {
                while j < b.len() && b[j] != b'\n' {
                    j += 1;
                }
                continue;
            }
            b'/' if b.get(j + 1) == Some(&b'*') => {
                j = skip_block_comment(b, j);
                continue;
            }
            b'"' => {
                j = skip_string(b, j + 1);
                continue;
            }
            b'\'' => {
                j = skip_char_or_lifetime(b, j);
                continue;
            }
            b'(' | b'[' if !opened => nesting += 1,
            b')' | b']' if !opened => nesting = nesting.saturating_sub(1),
            b';' if !opened && nesting == 0 => {
                return Some(from + j + 1);
            }
            b'{' => {
                depth += 1;
                opened = true;
            }
            b'}' => {
                depth = depth.saturating_sub(1);
                if opened && depth == 0 {
                    return Some(from + j + 1);
                }
            }
            _ if ident(c) && (j == 0 || !ident(b[j - 1])) => {
                if let Some(end) = skip_raw_string(b, j) {
                    j = end;
                } else {
                    while j < b.len() && ident(b[j]) {
                        j += 1;
                    }
                }
                continue;
            }
            _ => {}
        }
        j += 1;
    }
    None
}

/// Index just past the `"` closing a normal string whose body starts at `j`.
fn skip_string(b: &[u8], mut j: usize) -> usize {
    while j < b.len() {
        match b[j] {
            b'\\' => j += 2,
            b'"' => return j + 1,
            _ => j += 1,
        }
    }
    b.len()
}

/// When a raw string (`r"…"`, `r#"…"#`, `br…`, `cr…`) starts at `j`, the index just past it.
fn skip_raw_string(b: &[u8], j: usize) -> Option<usize> {
    let mut k = j;
    if matches!(b.get(k), Some(b'b' | b'c')) {
        k += 1;
    }
    if b.get(k) != Some(&b'r') {
        return None;
    }
    k += 1;
    let hashes = b[k..].iter().take_while(|&&x| x == b'#').count();
    k += hashes;
    if b.get(k) != Some(&b'"') {
        return None;
    }
    k += 1;
    while k < b.len() {
        if b[k] == b'"' && b[k + 1..].iter().take_while(|&&x| x == b'#').count() >= hashes {
            return Some(k + 1 + hashes);
        }
        k += 1;
    }
    Some(b.len())
}

/// Index past a char literal (`'{'`, `'\''`, `'\u{7f}'`) at `j`, or past the `'` of a lifetime.
fn skip_char_or_lifetime(b: &[u8], j: usize) -> usize {
    if b.get(j + 1) == Some(&b'\\') {
        // An escape: the closing quote follows within a few bytes (`\u{10FFFF}` is the longest).
        if let Some(n) = b.iter().skip(j + 3).take(10).position(|&x| x == b'\'') {
            return j + 3 + n + 1;
        }
        return j + 1;
    }
    let width = match b.get(j + 1) {
        Some(&x) if x < 0x80 => 1,
        Some(&x) if x >= 0xF0 => 4,
        Some(&x) if x >= 0xE0 => 3,
        Some(_) => 2,
        None => return j + 1,
    };
    if b.get(j + 1 + width) == Some(&b'\'') {
        j + 2 + width
    } else {
        j + 1
    }
}

/// Index just past the `*/` closing the (possibly nested) block comment opening at `j`.
fn skip_block_comment(b: &[u8], mut j: usize) -> usize {
    let mut depth = 0usize;
    while j < b.len() {
        if b[j] == b'/' && b.get(j + 1) == Some(&b'*') {
            depth += 1;
            j += 2;
        } else if b[j] == b'*' && b.get(j + 1) == Some(&b'/') {
            depth -= 1;
            j += 2;
            if depth == 0 {
                return j;
            }
        } else {
            j += 1;
        }
    }
    b.len()
}

/// The text of the test file at the root-relative, `/`-separated `rel`, with each sequence that
/// isn't UTF-8 decoded as U+FFFD. `None` when no file is there: it is gone, or its path, or a
/// folder above it, is now something else.
pub fn read_test_file(root: &Path, rel: &str) -> Result<Option<String>> {
    read_at(&root.join(rel), rel)
}

/// [`read_test_file`] for a `path` as the walk found it, which `rel` can't name when it isn't
/// UTF-8.
fn read_at(path: &Path, rel: &str) -> Result<Option<String>> {
    Ok(read_bytes(path, rel)?.map(|b| bytes::decode(&b)))
}

/// The bytes of the test file at `rel`, to edit and write back: an error when no file is there.
pub(crate) fn read_to_edit(root: &Path, rel: &str) -> Result<Vec<u8>> {
    read_bytes(&root.join(rel), rel)?.ok_or_else(|| anyhow!("cannot read {rel}"))
}

fn read_bytes(path: &Path, rel: &str) -> Result<Option<Vec<u8>>> {
    match std::fs::read(path) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(e)
            if e.kind() == ErrorKind::NotFound
                || path.is_dir()
                || path.ancestors().skip(1).any(Path::is_file) =>
        {
            Ok(None)
        }
        Err(e) => Err(Unreadable(format!("cannot read {rel}: {e}")).into()),
    }
}

/// A test file is there but can't be read. Its own type, for a caller that goes on past other
/// errors but not past this one (LOOP-237).
#[derive(Debug)]
pub struct Unreadable(String);

impl std::fmt::Display for Unreadable {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Unreadable {}

/// The path of `path` relative to `root`, `/`-separated.
fn relative(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/")
}

/// Walk `root` for `*.rs` files (respecting .gitignore, skipping `target/` and `fixtures/`) and scan each.
pub fn scan_tree(root: &Path) -> Result<Vec<TestFn>> {
    let walker = ignore::WalkBuilder::new(root)
        .sort_by_file_path(|a, b| a.cmp(b))
        .filter_entry(|e| {
            e.depth() == 0
                || !(e.file_type().is_some_and(|t| t.is_dir())
                    && matches!(e.file_name().to_str(), Some("target" | "fixtures")))
        })
        .build();
    let mut out = Vec::new();
    for entry in walker {
        let entry = entry?;
        let path = entry.path();
        if entry.file_type().is_some_and(|t| t.is_file())
            && path.extension().is_some_and(|x| x == "rs")
        {
            if let Some(content) = read_at(path, &relative(root, path))? {
                out.extend(scan_rust(path, &content));
            }
        }
    }
    Ok(out)
}

/// Tests found through the project config, and the packages that have source files but no suite.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Scan {
    pub tests: Vec<TestFn>,
    pub unsuited: Vec<String>,
}

/// Directories never searched for tests.
const SKIP_DIRS: [&str; 6] = [
    "target",
    "node_modules",
    ".venv",
    "venv",
    "fixtures",
    ".git",
];

/// One suite's compiled globs, with the literal prefix length of each for tie-breaking, and
/// its compiled `test_pattern`.
struct SuiteGlobs {
    runner: Runner,
    set: GlobSet,
    prefixes: Vec<usize>,
    pattern: Option<Regex>,
}

/// Whether the root-relative, `/`-separated file `rel` is in one of the [`SKIP_DIRS`].
fn in_skipped_dir(rel: &str) -> bool {
    rel.split('/').rev().skip(1).any(|d| SKIP_DIRS.contains(&d))
}

/// Whether [`scan_project`] would scan the root-relative, `/`-separated `rel` for tests.
pub fn is_test_file(root: &Path, config: &Config, rel: &str) -> Result<bool> {
    Ok(!in_skipped_dir(rel) && matches!(Placer::new(root, config)?.place(rel), Place::Test(..)))
}

/// The suite of `config` that the test file at the root-relative `rel` belongs to, if any, with
/// `playwright_config` giving the text of a package's `playwright.config`.
pub(crate) fn suite_placer<'c>(
    config: &'c Config,
    playwright_config: impl Fn(&Package) -> Option<String>,
) -> Result<impl Fn(&str) -> Option<&'c Suite> + 'c> {
    let placer = Placer::with(config, playwright_config)?;
    Ok(move |rel: &str| match placer.place(rel) {
        Place::Test(idx, si, ..) => Some(&config.packages[idx].suites[si]),
        _ => None,
    })
}

/// Walk `root` once and scan every file that a suite of its owning package matches.
///
/// A file belongs to the package with the longest matching path. Within that package, the suite
/// whose matching glob has the longest literal prefix wins; config order breaks ties.
pub fn scan_project(root: &Path, config: &Config) -> Result<Scan> {
    let placer = Placer::new(root, config)?;
    let mut scan = Scan::default();
    let mut has_source = vec![false; config.packages.len()];
    for entry in walk(root) {
        let entry = entry?;
        if !entry.file_type().is_some_and(|t| t.is_file()) {
            continue;
        }
        let path = entry.path();
        let rel = relative(root, path);
        match placer.place(&rel) {
            Place::None => {}
            Place::Source(idx) => has_source[idx] = true,
            Place::Test(..) => {
                if let Some(content) = read_at(path, &rel)? {
                    scan.tests.extend(placer.scan(&rel, &content));
                }
            }
        }
    }
    scan.unsuited = config
        .packages
        .iter()
        .zip(has_source)
        .filter(|(_, has)| *has)
        .map(|(p, _)| p.path.clone())
        .collect();
    Ok(scan)
}

/// The test files, repository-relative, of the `runner` suite of the package at `package`,
/// with or without a test in them.
pub fn suite_files(
    root: &Path,
    config: &Config,
    package: &str,
    runner: Runner,
) -> Result<BTreeSet<String>> {
    let placer = Placer::new(root, config)?;
    let mut files = BTreeSet::new();
    for entry in walk(root) {
        let entry = entry?;
        if !entry.file_type().is_some_and(|t| t.is_file()) {
            continue;
        }
        let rel = relative(root, entry.path());
        if matches!(placer.place(&rel), Place::Test(i, _, r, _)
            if r == runner && config.packages[i].path == package)
        {
            files.insert(rel);
        }
    }
    Ok(files)
}

/// Every file under `root` that the scan reads, in path order.
pub(crate) fn walk(root: &Path) -> ignore::Walk {
    ignore::WalkBuilder::new(root)
        .sort_by_file_path(|a, b| a.cmp(b))
        .filter_entry(|e| {
            e.depth() == 0
                || !(e.file_type().is_some_and(|t| t.is_dir())
                    && e.file_name()
                        .to_str()
                        .is_some_and(|n| SKIP_DIRS.contains(&n)))
        })
        .build()
}

/// Scan listed repository-relative files (for example from a git tree) as [`scan_project`]
/// would, reading each matched file with `read`. Skipped directories are skipped here too.
pub fn scan_listed(
    root: &Path,
    config: &Config,
    paths: &[String],
    mut read: impl FnMut(&str) -> Result<String>,
) -> Result<Vec<TestFn>> {
    let placer = Placer::new(root, config)?;
    let mut tests = Vec::new();
    for rel in paths {
        if in_skipped_dir(rel) {
            continue;
        }
        if let Place::Test(..) = placer.place(rel) {
            tests.extend(placer.scan(rel, &read(rel)?));
        }
    }
    Ok(tests)
}

/// The pattern the generic reader reads each listed file with, for the files a suite reads
/// that way; other files are left out.
pub fn generic_patterns(
    root: &Path,
    config: &Config,
    paths: &[String],
) -> Result<std::collections::BTreeMap<String, Regex>> {
    let placer = Placer::new(root, config)?;
    Ok(paths
        .iter()
        .filter_map(|rel| match placer.place(rel) {
            Place::Test(.., Reader::Generic(pattern)) => Some((rel.clone(), pattern.clone())),
            _ => None,
        })
        .collect())
}

enum Place<'a> {
    None,
    /// A file of package `idx` with no suite; counts towards `unsuited` when it is a source.
    Source(usize),
    Test(usize, usize, Runner, Reader<'a>),
}

/// How a test file is read: a built-in language reader, or the generic reader with a pattern.
enum Reader<'a> {
    Builtin(fn(&Path, &str) -> Vec<TestFn>),
    Generic(&'a Regex),
}

/// Compiled suite and source globs: which suite, if any, scans a file.
struct Placer<'a> {
    config: &'a Config,
    suites: Vec<Vec<SuiteGlobs>>,
    sources: Vec<GlobSet>,
}

impl<'a> Placer<'a> {
    /// The placer of the checkout at `root`.
    fn new(root: &Path, config: &'a Config) -> Result<Placer<'a>> {
        Self::with(config, |p| checkout_playwright_config(root, p))
    }

    fn with(
        config: &'a Config,
        playwright_config: impl Fn(&Package) -> Option<String>,
    ) -> Result<Placer<'a>> {
        let mut suites: Vec<Vec<SuiteGlobs>> = Vec::with_capacity(config.packages.len());
        let mut sources: Vec<GlobSet> = Vec::with_capacity(config.packages.len());
        for p in &config.packages {
            let mut v = Vec::new();
            for s in &p.suites {
                let globs = if s.tests.is_empty() {
                    default_globs(p, s.runner, || playwright_config(p))
                } else {
                    s.tests.clone()
                };
                let (set, prefixes) = compile(&globs)?;
                // Validated when the config loads.
                let pattern = s.test_pattern.as_deref().map(Regex::new).transpose()?;
                v.push(SuiteGlobs {
                    runner: s.runner,
                    set,
                    prefixes,
                    pattern,
                });
            }
            suites.push(v);
            sources.push(compile(&p.sources)?.0);
        }
        Ok(Placer {
            config,
            suites,
            sources,
        })
    }

    fn place(&self, rel: &str) -> Place<'_> {
        // The shared folder's tests are its own repo's, not this one's (TRACE-049).
        let shared = self.config.shared.as_ref();
        if shared.is_some_and(|s| {
            rel.strip_prefix(&s.path)
                .is_some_and(|r| r.starts_with('/'))
        }) {
            return Place::None;
        }
        let Some(pkg) = self.config.package_for(rel) else {
            return Place::None;
        };
        let idx = self
            .config
            .packages
            .iter()
            .position(|p| std::ptr::eq(p, pkg))
            .unwrap_or_default();
        if self.suites[idx].is_empty() {
            return if self.sources[idx].is_match(rel) {
                Place::Source(idx)
            } else {
                Place::None
            };
        }
        let Some((si, suite)) = pick_suite(&self.suites[idx], rel) else {
            return Place::None;
        };
        let runner = suite.runner;
        let builtin: fn(&Path, &str) -> Vec<TestFn> = match runner {
            Runner::Cargo if rel.ends_with(".rs") => scan_rust,
            Runner::Cargo => return Place::None,
            Runner::Vitest | Runner::Jest | Runner::Playwright => scan_js,
            Runner::Pytest if rel.ends_with(".py") => scan_python,
            Runner::Pytest => return Place::None,
            // A generic JUnit suite can hold any language: pick by extension, else the generic
            // pattern reader with the suite's `test_pattern` or the default.
            Runner::Junit => match rel.rsplit('.').next() {
                Some("rs") => scan_rust,
                Some("py") => scan_python,
                Some("ts" | "tsx" | "js" | "jsx" | "mts" | "cts" | "mjs" | "cjs") => scan_js,
                _ => {
                    let pattern = suite.pattern.as_ref().unwrap_or_else(|| default_pattern());
                    return Place::Test(idx, si, runner, Reader::Generic(pattern));
                }
            },
        };
        Place::Test(idx, si, runner, Reader::Builtin(builtin))
    }

    fn scan(&self, rel: &str, content: &str) -> Vec<TestFn> {
        let Place::Test(idx, si, runner, reader) = self.place(rel) else {
            return Vec::new();
        };
        let pkg = &self.config.packages[idx];
        let file = Path::new(rel);
        match reader {
            Reader::Builtin(scan) => scan(file, content),
            Reader::Generic(pattern) => scan_generic(file, content, pattern),
        }
        .into_iter()
        .map(|mut t| {
            t.package = Some(pkg.path.clone());
            t.suite = Some(runner);
            t.suite_index = Some(si);
            t
        })
        .collect()
    }
}

/// The suite `rel` belongs to, with its index in `suites`.
fn pick_suite<'s>(suites: &'s [SuiteGlobs], rel: &str) -> Option<(usize, &'s SuiteGlobs)> {
    let mut best: Option<(usize, (usize, &SuiteGlobs))> = None;
    for (si, s) in suites.iter().enumerate() {
        let longest = s.set.matches(rel).into_iter().map(|i| s.prefixes[i]).max();
        if let Some(len) = longest {
            if best.map_or(true, |(b, _)| len > b) {
                best = Some((len, (si, s)));
            }
        }
    }
    best.map(|(_, s)| s)
}

/// The text of the package's `playwright.config` in the checkout at `root`.
pub(crate) fn checkout_playwright_config(root: &Path, pkg: &Package) -> Option<String> {
    crate::adopt::config_file(root, &pkg.path, "playwright.config")
        .and_then(|f| std::fs::read_to_string(f).ok())
}

/// A runner's default test globs under a package, relative to the repository root.
pub(crate) fn default_globs(
    pkg: &Package,
    runner: Runner,
    playwright_config: impl FnOnce() -> Option<String>,
) -> Vec<String> {
    let under = |g: &str| {
        if pkg.path == "." {
            g.to_string()
        } else {
            format!("{}/{g}", pkg.path)
        }
    };
    match runner {
        Runner::Cargo => vec![under("**/*.rs")],
        // No sensible default: a junit suite lists its test files.
        Runner::Junit => Vec::new(),
        Runner::Vitest | Runner::Jest => vec![under("**/*.{test,spec}.{ts,tsx,js,jsx,mts,cts}")],
        Runner::Pytest => vec![under("**/test_*.py"), under("**/*_test.py")],
        Runner::Playwright => {
            let test_dir = playwright_config()
                .and_then(|t| crate::adopt::playwright_test_dir(&t))
                .unwrap_or_else(|| "e2e".into());
            vec![under(&format!("{test_dir}/**/*.spec.ts"))]
        }
    }
}

fn compile(globs: &[String]) -> Result<(GlobSet, Vec<usize>)> {
    let mut b = GlobSetBuilder::new();
    let mut prefixes = Vec::with_capacity(globs.len());
    for g in globs {
        b.add(GlobBuilder::new(g).literal_separator(true).build()?);
        prefixes.push(g.find(['*', '?', '[', '{']).unwrap_or(g.len()));
    }
    Ok((b.build()?, prefixes))
}

/// Candidate IDs embedded in a test name: an alphabetic segment followed by a numeric segment,
/// e.g. `test_auth_003_x` → `AUTH-003`.
pub fn ids_in_name(name: &str) -> Vec<String> {
    let segs: Vec<&str> = name.split('_').collect();
    segs.windows(2)
        .filter(|w| {
            !w[0].is_empty()
                && w[0].chars().all(|c| c.is_ascii_alphabetic())
                && !w[1].is_empty()
                && w[1].chars().all(|c| c.is_ascii_digit())
        })
        .map(|w| format!("{}-{}", w[0].to_ascii_uppercase(), w[1]))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn breaks(s: &str) -> Vec<usize> {
        s.match_indices('\n').map(|(i, _)| i).collect()
    }

    #[test]
    fn blanking_rust_strings_keeps_quotes_comments_and_line_breaks() {
        let src = "let a = \"é\\\"x\"; // \"c\"\nlet b = br##\"\n#[test]\"#\n\"##; 'x';\n";
        let want = "let a = \"     \"; // \"c\"\nlet b = br##\"\n         \n\"##; 'x';\n";
        assert_eq!(blank_rust_strings(src), want);
    }

    #[test]
    fn blanking_comments_keeps_byte_length_and_line_breaks_with_non_ascii_text() {
        for (file, src) in [
            (
                "a.test.ts",
                "/* ✓ é */ it('a', () => {}) // ✓ done\n/* ✓\n✓ */ x()\n",
            ),
            ("a.rs", "/* ✓ é */ fn a() {} // ✓ done\n/* ✓\n✓ */ x()\n"),
            ("a.py", "def a(): pass  # ✓ é done\n# ✓\nx()\n"),
        ] {
            let out = blank_comments(file, src);
            assert_eq!(out.len(), src.len(), "{file}: {out:?}");
            assert_eq!(breaks(&out), breaks(src), "{file}: {out:?}");
            assert!(!out.contains('✓'), "{file}: {out:?}");
        }
    }
}
