//! vitest, Jest and Playwright test discovery from a small tokenizer.
//!
//! The tokenizer skips comments, strings, template literals (with `${…}` nesting) and regex
//! literals, so `it(` inside any of them is never a test. Calls are matched on the token list:
//! an identifier chain like `test.describe.serial` or `it.each(table)` followed by `(` and a
//! string-literal title.

use std::collections::HashSet;
use std::path::Path;
use std::sync::OnceLock;

use regex::Regex;

use super::{FnDef, TestFn};

#[derive(Debug, Clone, PartialEq)]
enum Tok {
    Ident(String),
    /// A string literal; `plain` is false for a template literal with `${…}`.
    Str {
        text: String,
        plain: bool,
    },
    Punct(char),
    /// `=>`, kept apart from `>` so an arrow body counts as a call position.
    Arrow,
}

#[derive(Debug, Clone)]
struct Token {
    tok: Tok,
    line: usize,
}

const TEST_ROOTS: [&str; 5] = ["it", "test", "fit", "xit", "xtest"];
const GROUP_ROOTS: [&str; 4] = ["describe", "fdescribe", "xdescribe", "suite"];
const MODIFIERS: [&str; 9] = [
    "only",
    "skip",
    "todo",
    "fixme",
    "concurrent",
    "fails",
    "serial",
    "parallel",
    "sequential",
];
/// Modifiers whose call returns the test function: the title is in the next call.
const CURRIED: [&str; 4] = ["each", "for", "skipIf", "runIf"];
const SKIPPING: [&str; 3] = ["skip", "todo", "fixme"];

/// Keywords after which `/` starts a regex literal.
const REGEX_AFTER: [&str; 12] = [
    "return", "typeof", "case", "do", "else", "in", "of", "new", "delete", "void", "throw", "await",
];

/// Keywords whose `(…)` is a condition: after its `)`, `/` starts a regex literal.
const CONDITION: [&str; 4] = ["if", "while", "for", "with"];

/// Words after which a `'` that touches them opens a string; after any other it is an
/// apostrophe.
const QUOTE_AFTER: [&str; 27] = [
    "return",
    "typeof",
    "case",
    "do",
    "else",
    "in",
    "of",
    "new",
    "delete",
    "void",
    "throw",
    "await",
    "from",
    "import",
    "export",
    "as",
    "default",
    "yield",
    "extends",
    "instanceof",
    "get",
    "set",
    "static",
    "async",
    "is",
    "satisfies",
    "module",
];

/// Find tests in one JS/TS file.
pub fn scan_js(file: &Path, content: &str) -> Vec<TestFn> {
    let toks = tokenize(content);
    let close = matching_parens(&toks);
    let lines: Vec<&str> = content.lines().collect();
    let fc_names = fast_check_names(&toks);

    struct Group {
        title: String,
        title_line: usize,
        /// Its `spec:` comment IDs, each with its line.
        ids: Vec<(String, usize)>,
        skipped: bool,
        focused: bool,
        end: usize,
    }
    let mut groups: Vec<Group> = Vec::new();
    let mut out = Vec::new();

    let mut i = 0;
    while i < toks.len() {
        while groups.last().is_some_and(|g| i > g.end) {
            groups.pop();
        }
        let Some(call) = match_call(&toks, &close, i) else {
            i += 1;
            continue;
        };
        let line = toks[i].line;
        let comment = spec_comment_ids(&lines, line);
        if call.group {
            groups.push(Group {
                title: call.title,
                title_line: call.title_line,
                ids: comment,
                skipped: call.skipped,
                focused: call.focused,
                end: call.end,
            });
        } else {
            let marker_group = groups.iter().position(|g| g.skipped || g.focused).map(|k| {
                groups[..=k]
                    .iter()
                    .map(|g| g.title.as_str())
                    .collect::<Vec<_>>()
                    .join(" > ")
            });
            let mut titles: Vec<&str> = groups.iter().map(|g| g.title.as_str()).collect();
            titles.push(&call.title);
            let mut id_lines: Vec<(String, usize)> =
                groups.iter().flat_map(|g| g.ids.clone()).collect();
            id_lines.extend(comment);
            let mut comment_ids: Vec<String> = id_lines.iter().map(|(id, _)| id.clone()).collect();
            dedup(&mut comment_ids);
            let title_lines = groups
                .iter()
                .map(|g| (g.title.as_str(), g.title_line))
                .chain([(call.title.as_str(), call.title_line)]);
            for (title, line) in title_lines {
                id_lines.extend(title_ids(title).into_iter().map(|id| (id, line)));
            }
            let mut name_ids: Vec<String> = titles.iter().flat_map(|t| title_ids(t)).collect();
            dedup(&mut name_ids);
            out.push(TestFn {
                name: titles.join(" > "),
                file: file.to_path_buf(),
                line,
                comment_ids,
                name_ids,
                id_lines,
                skipped: call.skipped || groups.iter().any(|g| g.skipped),
                end_line: toks[call.end].line,
                focused: call.focused || groups.iter().any(|g| g.focused),
                marker_group,
                property: calls_fast_check(&toks[call.body_start..call.end], &fc_names),
                titles: titles.iter().map(|t| t.to_string()).collect(),
                ..TestFn::default()
            });
        }
        // Continue inside the call: describes hold tests, and a test body can hold nothing we
        // need, but scanning it is harmless.
        i = call.body_start;
    }
    out
}

struct Call {
    group: bool,
    title: String,
    /// 1-based line of the title string.
    title_line: usize,
    skipped: bool,
    focused: bool,
    /// Index of the `)` that closes the call.
    end: usize,
    /// Index to resume scanning from.
    body_start: usize,
}

/// A test or group call starting at token `i`, if there is one.
fn match_call(toks: &[Token], close: &[Option<usize>], i: usize) -> Option<Call> {
    let Tok::Ident(root) = &toks[i].tok else {
        return None;
    };
    let is_test_root = TEST_ROOTS.contains(&root.as_str());
    let is_group_root = GROUP_ROOTS.contains(&root.as_str());
    if !is_test_root && !is_group_root {
        return None;
    }
    // Not `obj.it(`, and not JSX text after a tag's `>` on the same line. A `>` that ends an
    // earlier line rules nothing out: it may close the JSX of the statement before.
    let after = |c| i > 0 && toks[i - 1].tok == Tok::Punct(c);
    if after('.') || (after('>') && toks[i - 1].line == toks[i].line) {
        return None;
    }

    let mut chain: Vec<&str> = Vec::new();
    let mut j = i + 1;
    while let (Some(Tok::Punct('.')), Some(Tok::Ident(m))) =
        (toks.get(j).map(|t| &t.tok), toks.get(j + 1).map(|t| &t.tok))
    {
        chain.push(m);
        j += 2;
    }
    let mut group = is_group_root;
    let mut rest = chain.as_slice();
    if root == "test" && rest.first() == Some(&"describe") {
        group = true;
        rest = &rest[1..];
    }
    let (mods, curried) = match rest.last() {
        Some(last) if CURRIED.contains(last) => (&rest[..rest.len() - 1], true),
        _ => (rest, false),
    };
    if !mods.iter().all(|m| MODIFIERS.contains(m)) {
        return None;
    }
    let skipped = root.starts_with('x') || mods.iter().any(|m| SKIPPING.contains(m));
    let focused = root.starts_with('f') || mods.contains(&"only");

    if toks.get(j).map(|t| &t.tok) != Some(&Tok::Punct('(')) {
        return None;
    }
    if curried {
        // `it.each(table)(title, fn)`: skip the table call.
        let table_end = close.get(j).copied().flatten()?;
        j = table_end + 1;
        if toks.get(j).map(|t| &t.tok) != Some(&Tok::Punct('(')) {
            return None;
        }
    }
    let end = close.get(j).copied().flatten()?;
    match toks.get(j + 1).map(|t| &t.tok) {
        Some(Tok::Str { text, plain: true }) => Some(Call {
            group,
            title: text.clone(),
            title_line: toks[j + 1].line,
            skipped,
            focused,
            end,
            body_start: j + 2,
        }),
        _ => None,
    }
}

/// fast-check calls that make a test a property test.
const FAST_CHECK_CALLS: [&str; 3] = ["assert", "property", "asyncProperty"];

/// Names bound to `fast-check` by `import fc from`, `import fc, {…} from`, `import * as fc from`,
/// `import fc = require(…)` or `const fc = require(…)`.
fn fast_check_names(toks: &[Token]) -> Vec<String> {
    let is_fc = |k: usize| matches!(toks.get(k).map(|t| &t.tok), Some(Tok::Str { text, plain: true }) if text == "fast-check");
    let ident =
        |k: usize, w: &str| matches!(toks.get(k).map(|t| &t.tok), Some(Tok::Ident(x)) if x == w);
    let name = |k: usize| match toks.get(k).map(|t| &t.tok) {
        Some(Tok::Ident(x)) => Some(x.clone()),
        _ => None,
    };
    let punct = |k: usize, c: char| toks.get(k).map(|t| &t.tok) == Some(&Tok::Punct(c));
    let requires_fc = |k: usize| ident(k, "require") && punct(k + 1, '(') && is_fc(k + 2);
    // The import clause from `k` ends in `from 'fast-check'`.
    let from_fc = |k: usize| {
        (k..toks.len())
            .take_while(|&j| !punct(j, ';') && !ident(j, "import"))
            .find(|&j| ident(j, "from"))
            .is_some_and(|j| is_fc(j + 1))
    };
    let mut out = Vec::new();
    for i in 0..toks.len() {
        let bound = if ident(i, "import") {
            if punct(i + 1, '*') && ident(i + 2, "as") && from_fc(i + 4) {
                name(i + 3)
            } else if (punct(i + 2, '=') && requires_fc(i + 3))
                || ((ident(i + 2, "from") || punct(i + 2, ',')) && from_fc(i + 2))
            {
                name(i + 1)
            } else {
                None
            }
        } else if ["const", "let", "var"].iter().any(|k| ident(i, k))
            && punct(i + 2, '=')
            && requires_fc(i + 3)
        {
            name(i + 1)
        } else {
            None
        };
        out.extend(bound);
    }
    out
}

/// Whether `body` calls `<name>.assert(`, `.property(` or `.asyncProperty(` on a fast-check name.
fn calls_fast_check(body: &[Token], names: &[String]) -> bool {
    body.windows(4).enumerate().any(|(k, w)| {
        let after_dot = k > 0 && body[k - 1].tok == Tok::Punct('.');
        matches!(&w[0].tok, Tok::Ident(n) if names.contains(n))
            && !after_dot
            && w[1].tok == Tok::Punct('.')
            && matches!(&w[2].tok, Tok::Ident(m) if FAST_CHECK_CALLS.contains(&m.as_str()))
            && w[3].tok == Tok::Punct('(')
    })
}

/// Named functions in a JS/TS file: `function name(` declarations (`async`, generator, with or
/// without type parameters) and `const`, `let` or `var` bindings to an arrow or `function`
/// expression.
pub(super) fn js_functions(content: &str) -> Vec<FnDef> {
    let toks = tokenize(content);
    let parens = matching(&toks, '(', ')');
    let braces = matching(&toks, '{', '}');
    let lines: Vec<&str> = content.lines().collect();
    let tok = |k: usize| toks.get(k).map(|t| &t.tok);
    let punct = |k: usize, c: char| tok(k) == Some(&Tok::Punct(c));
    let ident = |k: usize, w: &str| matches!(tok(k), Some(Tok::Ident(x)) if x == w);
    let name_at = |k: usize| match tok(k) {
        Some(Tok::Ident(x)) => Some(x.clone()),
        _ => None,
    };
    // The token after the type parameters (`<T, U = Map<string, T>>`) that open at `k`, or `k`.
    let after_type_params = |k: usize| {
        let mut depth = 0usize;
        for (j, t) in toks.iter().enumerate().skip(k) {
            match t.tok {
                Tok::Punct('<') => depth += 1,
                Tok::Punct('>') => depth = depth.saturating_sub(1),
                _ => {}
            }
            if depth == 0 {
                return if j == k { k } else { j + 1 };
            }
        }
        k
    };
    // The last token of a `function` whose parameter list opens at `open`. A declaration with
    // no body (`declare function f(): void`, an overload) ends at its `;` or at the end of its
    // line when the next line does not open the body.
    let function_end = |open: usize| {
        let close = parens.get(open).copied().flatten()?;
        let mut k = close + 1;
        while k < toks.len() {
            if punct(k, '{') {
                return braces.get(k).copied().flatten();
            }
            if punct(k, ';') || toks[k].line > toks[k - 1].line {
                return Some(k - usize::from(!punct(k, ';')));
            }
            k += 1;
        }
        Some(toks.len() - 1)
    };
    // The `=` of a binding whose name is at `n`, after an optional `: <type>`. A type that
    // reaches a `;`, a `,` or a new line outside brackets has no initialiser: not a binding.
    let binding_eq = |n: usize| {
        if punct(n + 1, '=') {
            return Some(n + 1);
        }
        if !punct(n + 1, ':') {
            return None;
        }
        let mut depth = 0usize;
        for (k, t) in toks.iter().enumerate().skip(n + 2) {
            if depth == 0 && k > n + 2 && t.line > toks[k - 1].line {
                return None;
            }
            match t.tok {
                Tok::Punct('(' | '[' | '{') => depth += 1,
                Tok::Punct(')' | ']' | '}') => depth = depth.checked_sub(1)?,
                Tok::Punct(';' | ',') if depth == 0 => return None,
                Tok::Punct('=') if depth == 0 => return Some(k),
                _ => {}
            }
        }
        None
    };
    let mut out = Vec::new();
    for i in 0..toks.len() {
        if i > 0 && punct(i - 1, '.') {
            continue;
        }
        let found = if ident(i, "function") {
            let n = if punct(i + 1, '*') { i + 2 } else { i + 1 };
            let open = after_type_params(n + 1);
            name_at(n)
                .filter(|_| punct(open, '('))
                .and_then(|name| Some((name, n, function_end(open)?)))
        } else if let Some(eq) = ["const", "let", "var"]
            .iter()
            .any(|w| ident(i, w))
            .then(|| binding_eq(i + 1))
            .flatten()
        {
            let mut v = eq + 1;
            if ident(v, "async") {
                v += 1;
            }
            let end = if ident(v, "function") {
                let p = if punct(v + 1, '*') { v + 2 } else { v + 1 };
                // A named function expression: `function name(`.
                let p = if matches!(tok(p), Some(Tok::Ident(_))) {
                    p + 1
                } else {
                    p
                };
                let p = after_type_params(p);
                punct(p, '(').then(|| function_end(p)).flatten()
            } else {
                arrow_at(&toks, &parens, after_type_params(v))
                    .and_then(|a| arrow_end(&toks, &braces, a))
            };
            name_at(i + 1).and_then(|name| Some((name, i + 1, end?)))
        } else {
            None
        };
        let Some((name, at, end)) = found else {
            continue;
        };
        let line = toks[at].line;
        let decl = lines.get(line - 1).copied().unwrap_or("");
        out.push(FnDef {
            name_end: name_end(decl, &name),
            name,
            line,
            end_line: toks[end].line,
            body_end: None,
        });
    }
    out
}

/// The `=>` of an arrow function whose parameters start at token `k` (`(…)`, with an optional
/// return type, or a single identifier).
fn arrow_at(toks: &[Token], parens: &[Option<usize>], k: usize) -> Option<usize> {
    match toks.get(k).map(|t| &t.tok)? {
        Tok::Ident(_) => (toks.get(k + 1)?.tok == Tok::Arrow).then_some(k + 1),
        Tok::Punct('(') => {
            let close = parens.get(k).copied().flatten()?;
            match toks.get(close + 1).map(|t| &t.tok)? {
                Tok::Arrow => Some(close + 1),
                // A return type annotation, up to the arrow.
                Tok::Punct(':') => (close + 2..toks.len())
                    .take_while(|&j| !matches!(toks[j].tok, Tok::Punct(';' | '=' | '{' | '}')))
                    .find(|&j| toks[j].tok == Tok::Arrow),
                _ => None,
            }
        }
        _ => None,
    }
}

/// The last token of the arrow function body after the `=>` at `arrow`: its closing `}`, or
/// the end of its expression (a `;` or `,` or an unmatched closer at depth 0, or a new line
/// that starts a new statement).
fn arrow_end(toks: &[Token], braces: &[Option<usize>], arrow: usize) -> Option<usize> {
    let start = arrow + 1;
    if toks.get(start)?.tok == Tok::Punct('{') {
        return braces.get(start).copied().flatten();
    }
    let mut depth = 0usize;
    let mut last = start;
    for j in start..toks.len() {
        let t = &toks[j].tok;
        if j > start && depth == 0 && toks[j].line > toks[j - 1].line {
            let ends_operand = matches!(
                toks[j - 1].tok,
                Tok::Ident(_) | Tok::Str { .. } | Tok::Punct(')' | ']' | '}')
            );
            if (ends_operand || ends_jsx_tag(&toks[..j]))
                && matches!(t, Tok::Ident(_) | Tok::Str { .. })
            {
                return Some(last);
            }
        }
        match t {
            Tok::Punct('(' | '[' | '{') => depth += 1,
            Tok::Punct(')' | ']' | '}') if depth == 0 => return Some(last),
            Tok::Punct(')' | ']' | '}') => depth -= 1,
            Tok::Punct(';' | ',') if depth == 0 => return Some(last),
            _ => {}
        }
        last = j;
    }
    Some(last)
}

/// Whether `toks` ends in a JSX tag's `>`: one after `/`, or after `</` and an optional name.
fn ends_jsx_tag(toks: &[Token]) -> bool {
    let Some((last, head)) = toks.split_last() else {
        return false;
    };
    let name = head
        .iter()
        .rev()
        .take_while(|t| matches!(t.tok, Tok::Ident(_) | Tok::Punct('.' | '-' | ':')))
        .count();
    let slash = |t: Option<&Token>| t.is_some_and(|t| t.tok == Tok::Punct('/'));
    let closes = matches!(
        &head[..head.len() - name],
        [.., open, s] if open.tok == Tok::Punct('<') && slash(Some(s))
    );
    last.tok == Tok::Punct('>') && (slash(head.last()) || closes)
}

/// Byte offset in `decl` just past the first whole-word occurrence of `name`.
fn name_end(decl: &str, name: &str) -> usize {
    let word = |c: char| c == '_' || c == '$' || c.is_alphanumeric();
    decl.match_indices(name)
        .find(|&(at, _)| {
            !decl[..at].chars().next_back().is_some_and(word)
                && !decl[at + name.len()..].chars().next().is_some_and(word)
        })
        .map_or(decl.len(), |(at, _)| at + name.len())
}

/// For each `(`, the index of its matching `)`.
fn matching_parens(toks: &[Token]) -> Vec<Option<usize>> {
    matching(toks, '(', ')')
}

/// For each `open` punctuation token, the index of its matching `close`.
fn matching(toks: &[Token], open: char, close: char) -> Vec<Option<usize>> {
    let mut out = vec![None; toks.len()];
    let mut stack = Vec::new();
    for (i, t) in toks.iter().enumerate() {
        match t.tok {
            Tok::Punct(c) if c == open => stack.push(i),
            Tok::Punct(c) if c == close => {
                if let Some(o) = stack.pop() {
                    out[o] = Some(i);
                }
            }
            _ => {}
        }
    }
    out
}

/// IDs in `// spec:` lines directly above 1-based `line`, each with its line, skipping blank
/// lines, other comments and decorators.
fn spec_comment_ids(lines: &[&str], line: usize) -> Vec<(String, usize)> {
    static SPEC: OnceLock<Regex> = OnceLock::new();
    let re = SPEC.get_or_init(|| {
        Regex::new(r"^\s*//+\s*spec:\s*([A-Z][A-Z0-9]*-[0-9]+(?:\s*,\s*[A-Z][A-Z0-9]*-[0-9]+)*)")
            .unwrap()
    });
    let mut found: Vec<Vec<(String, usize)>> = Vec::new();
    let mut k = line.saturating_sub(1);
    while k > 0 {
        let l = lines.get(k - 1).copied().unwrap_or("");
        let t = l.trim();
        if let Some(c) = re.captures(l) {
            found.push(c[1].split(',').map(|s| (s.trim().to_string(), k)).collect());
        } else if !(t.is_empty()
            || t.starts_with("//")
            || t.starts_with("/*")
            || t.starts_with('*')
            || t.starts_with('@'))
        {
            break;
        }
        k -= 1;
    }
    found.into_iter().rev().flatten().collect()
}

fn title_ids(title: &str) -> Vec<String> {
    static ID: OnceLock<Regex> = OnceLock::new();
    let re = ID.get_or_init(|| Regex::new(r"\b[A-Z][A-Z0-9]*-[0-9]+\b").unwrap());
    re.find_iter(title)
        .map(|m| m.as_str().to_string())
        .collect()
}

fn dedup(v: &mut Vec<String>) {
    let mut seen = HashSet::new();
    v.retain(|x| seen.insert(x.clone()));
}

fn tokenize(src: &str) -> Vec<Token> {
    lex(&src.chars().collect::<Vec<_>>()).0
}

/// `content` with every byte of its `//` and `/* */` comments, but line breaks, replaced by a
/// space; strings, template and regex literals are stepped over by the tokenizer.
pub(super) fn blank_js_comments(content: &str) -> String {
    let chars: Vec<char> = content.chars().collect();
    let mut out = String::with_capacity(content.len());
    let mut at = 0;
    for (from, to) in lex(&chars).1 {
        out.extend(&chars[at..from]);
        // One space per byte, so byte offsets into the result match `content`.
        for &c in &chars[from..to] {
            if c == '\n' {
                out.push('\n');
            } else {
                out.extend(std::iter::repeat(' ').take(c.len_utf8()));
            }
        }
        at = to;
    }
    out.extend(&chars[at..]);
    out
}

/// Tokens and the char ranges of comments.
type Lexed = (Vec<Token>, Vec<(usize, usize)>);

/// The tokens of `chars` and the char ranges of its comments.
fn lex(chars: &[char]) -> Lexed {
    // Backticks with no closer, found by lexing to the end of the file.
    let mut lone = HashSet::new();
    loop {
        match lex_with(chars, &lone) {
            Ok(lexed) => return lexed,
            Err(at) => lone.insert(at),
        };
    }
}

/// [`lex`] with the backticks at `lone` as punctuation. Fails with the position of another
/// backtick that has no closer.
fn lex_with(chars: &[char], lone: &HashSet<usize>) -> Result<Lexed, usize> {
    let mut toks: Vec<Token> = Vec::new();
    let mut comments: Vec<(usize, usize)> = Vec::new();
    let mut line = 1;
    let mut i = 0;
    // Brace depth at each open `${`, to know when a `}` resumes the template, and the
    // position of the template's backtick.
    let mut brace = 0usize;
    let mut tmpl: Vec<(usize, usize)> = Vec::new();
    // For each open `(`, whether it opens a condition; and the number of tokens up to the
    // last `)` that closed one.
    let mut parens: Vec<bool> = Vec::new();
    let mut condition_end = 0;

    while i < chars.len() {
        let c = chars[i];
        match c {
            '\n' => {
                line += 1;
                i += 1;
            }
            c if c.is_whitespace() => i += 1,
            '/' if chars.get(i + 1) == Some(&'/') => {
                let start = i;
                while i < chars.len() && chars[i] != '\n' {
                    i += 1;
                }
                comments.push((start, i));
            }
            '/' if chars.get(i + 1) == Some(&'*') => {
                let start = i;
                i += 2;
                while i < chars.len() && !(chars[i] == '*' && chars.get(i + 1) == Some(&'/')) {
                    if chars[i] == '\n' {
                        line += 1;
                    }
                    i += 1;
                }
                i += 2;
                comments.push((start, i.min(chars.len())));
            }
            // Never after `<`, where it begins a JSX closing tag.
            '/' if (i == 0 || chars[i - 1] != '<')
                && match toks.last() {
                    Some(t) if t.tok == Tok::Punct(')') => condition_end == toks.len(),
                    // A block's `}`, unlike `{a}/{b}`, a `/>` or a wrapped `/ total`.
                    Some(t) if t.tok == Tok::Punct('}') => {
                        t.line < line
                            && !chars
                                .get(i + 1)
                                .is_some_and(|&n| n.is_whitespace() || n == '>')
                    }
                    prev => regex_allowed(prev),
                } =>
            {
                // A regex is an operand; record it so a following `/` is division.
                let (tok, next) = match regex_end(chars, i + 1) {
                    Some(next) => (
                        Tok::Str {
                            text: String::new(),
                            plain: false,
                        },
                        next,
                    ),
                    None => (Tok::Punct(c), i + 1),
                };
                toks.push(Token { tok, line });
                i = next;
            }
            '\'' | '"' => {
                let start_line = line;
                let mut end_line = line;
                let apostrophe = c == '\''
                    && i > 0
                    && is_word(chars[i - 1])
                    && !matches!(toks.last().map(|t| &t.tok), Some(Tok::Ident(w)) if QUOTE_AFTER.contains(&w.as_str()));
                let string = (!apostrophe)
                    .then(|| quoted(chars, i + 1, c, &mut end_line))
                    .flatten();
                let tok = match string {
                    Some((text, next)) => {
                        i = next;
                        line = end_line;
                        Tok::Str { text, plain: true }
                    }
                    None => {
                        i += 1;
                        Tok::Punct(c)
                    }
                };
                toks.push(Token {
                    tok,
                    line: start_line,
                });
            }
            '`' if !lone.contains(&i) => {
                let start_line = line;
                let (text, plain, next, opened) = template(chars, i + 1, &mut line).ok_or(i)?;
                if opened {
                    tmpl.push((brace, i));
                    brace += 1;
                }
                i = next;
                toks.push(Token {
                    tok: Tok::Str { text, plain },
                    line: start_line,
                });
            }
            '}' if brace > 0 && tmpl.last().is_some_and(|&(depth, _)| depth == brace - 1) => {
                // End of a `${…}`: continue the template literal.
                let (_, at) = tmpl.pop().expect("an open `${`");
                brace -= 1;
                let (_, _, next, opened) = template(chars, i + 1, &mut line).ok_or(at)?;
                i = next;
                if opened {
                    tmpl.push((brace, at));
                    brace += 1;
                }
            }
            '=' if chars.get(i + 1) == Some(&'>') => {
                toks.push(Token {
                    tok: Tok::Arrow,
                    line,
                });
                i += 2;
            }
            c if c == '_' || c == '$' || c.is_alphabetic() => {
                let start = i;
                while i < chars.len() && is_word(chars[i]) {
                    i += 1;
                }
                toks.push(Token {
                    tok: Tok::Ident(chars[start..i].iter().collect()),
                    line,
                });
            }
            c if c.is_ascii_digit() => {
                while i < chars.len() && (chars[i].is_alphanumeric() || chars[i] == '.') {
                    i += 1;
                }
                toks.push(Token {
                    tok: Tok::Ident(String::from("0")),
                    line,
                });
            }
            _ => {
                match c {
                    '{' => brace += 1,
                    '}' => brace = brace.saturating_sub(1),
                    '(' => parens.push(opens_condition(&toks)),
                    ')' if parens.pop() == Some(true) => condition_end = toks.len() + 1,
                    _ => {}
                }
                toks.push(Token {
                    tok: Tok::Punct(c),
                    line,
                });
                i += 1;
            }
        }
    }
    match tmpl.last() {
        Some(&(_, at)) => Err(at),
        None => Ok((toks, comments)),
    }
}

fn is_word(c: char) -> bool {
    c == '_' || c == '$' || c.is_alphanumeric()
}

/// Whether a `(` after `toks` opens a condition: it follows a [`CONDITION`] keyword that is not
/// a `.` member, or `for await`.
fn opens_condition(toks: &[Token]) -> bool {
    let is_await = matches!(toks.last(), Some(Token { tok: Tok::Ident(w), .. }) if w == "await");
    let head = &toks[..toks.len() - usize::from(is_await)];
    let Some(Token {
        tok: Tok::Ident(w), ..
    }) = head.last()
    else {
        return false;
    };
    let member = head.len() > 1 && head[head.len() - 2].tok == Tok::Punct('.');
    let keyword = if is_await {
        w == "for"
    } else {
        CONDITION.contains(&w.as_str())
    };
    keyword && !member
}

/// A `/` starts a regex when the previous token cannot end an operand.
fn regex_allowed(prev: Option<&Token>) -> bool {
    match prev.map(|t| &t.tok) {
        None | Some(Tok::Arrow) => true,
        Some(Tok::Punct(p)) => !matches!(p, ')' | ']' | '}'),
        Some(Tok::Ident(w)) => REGEX_AFTER.contains(&w.as_str()),
        Some(Tok::Str { .. }) => false,
    }
}

/// The index after the regex literal and its flags, from `i` (after the `/`). `None` when no
/// `/` closes it on its line; one that begins a JSX closing tag closes nothing.
fn regex_end(chars: &[char], mut i: usize) -> Option<usize> {
    let mut class = false;
    while i < chars.len() && chars[i] != '\n' {
        match chars[i] {
            '\\' if chars.get(i + 1) != Some(&'\n') => i += 1,
            '[' => class = true,
            ']' => class = false,
            '/' if !class => {
                if chars[i - 1] == '<' && ends_closing_tag(&chars[i + 1..]) {
                    return None;
                }
                i += 1;
                while i < chars.len() && chars[i].is_ascii_alphabetic() {
                    i += 1;
                }
                return Some(i);
            }
            _ => {}
        }
        i += 1;
    }
    None
}

/// Whether `rest`, the text after `</`, is an optional tag name and `>`.
fn ends_closing_tag(rest: &[char]) -> bool {
    rest.iter()
        .find(|&&c| !(is_word(c) || matches!(c, '.' | '-' | ':')))
        == Some(&'>')
}

/// A single- or double-quoted string from `i` (after the quote): its text and the index after
/// the closing quote. `None` when its line has no closing quote. A `\` before an LF or CRLF
/// line break continues the string onto the next line; that break is counted in `line`.
fn quoted(chars: &[char], mut i: usize, q: char, line: &mut usize) -> Option<(String, usize)> {
    let mut text = String::new();
    while i < chars.len() && chars[i] != q && chars[i] != '\n' {
        if chars[i] == '\\' && i + 1 < chars.len() {
            i += 1;
            if chars[i] == '\r' && chars.get(i + 1) == Some(&'\n') {
                i += 1;
            }
            if chars[i] == '\n' {
                *line += 1;
            }
        }
        text.push(chars[i]);
        i += 1;
    }
    (chars.get(i) == Some(&q)).then(|| (text, i + 1))
}

/// Template literal text from `i` up to the closing backtick or a `${`. Returns the text,
/// whether it had no `${`, the next index, and whether it stopped at a `${`; `None` when the
/// file ends first.
fn template(chars: &[char], mut i: usize, line: &mut usize) -> Option<(String, bool, usize, bool)> {
    let mut text = String::new();
    while i < chars.len() {
        match chars[i] {
            '`' => return Some((text, true, i + 1, false)),
            '$' if chars.get(i + 1) == Some(&'{') => return Some((text, false, i + 2, true)),
            '\\' => {
                if let Some(&n) = chars.get(i + 1) {
                    text.push(n);
                }
                i += 2;
                continue;
            }
            '\n' => *line += 1,
            _ => {}
        }
        text.push(chars[i]);
        i += 1;
    }
    None
}
