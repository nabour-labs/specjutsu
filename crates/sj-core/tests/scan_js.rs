//! vitest, Jest and Playwright tests: TRACE-009..012 from specjutsu/changes/polyglot-trace,
//! TRACE-050..053 and AUDIT-083 from specjutsu/changes/js-tokenizer-jsx.

mod support;

use std::path::Path;

use sj_core::audit::{self, Options};
use sj_core::spec::parse_scenarios;
use sj_core::testscan::{scan_js, TestFn};
use sj_core::trace::build_report;

fn scan(src: &str) -> Vec<TestFn> {
    scan_js(Path::new("a.test.ts"), src)
}

fn names(tests: &[TestFn]) -> Vec<&str> {
    tests.iter().map(|t| t.name.as_str()).collect()
}

fn spec(ids: &[&str]) -> Vec<sj_core::spec::Scenario> {
    let mut md = String::from("### Requirement: R\nThe system SHALL work.\n\n");
    for id in ids {
        md.push_str(&format!(
            "#### Scenario: {id} Case\n- **WHEN** x\n- **THEN** y\n\n"
        ));
    }
    parse_scenarios(Path::new("spec.md"), &md)
}

#[test]
fn trace_009_id_in_an_it_title() {
    let src = "import { it } from 'vitest'\n\n\
               it(\"AUTH-003 rejects expired token\", () => {\n  expect(1).toBe(1)\n})\n";
    let tests = scan(src);
    assert_eq!(names(&tests), ["AUTH-003 rejects expired token"]);
    assert_eq!(tests[0].line, 3);
    assert_eq!(tests[0].name_ids, ["AUTH-003"]);
    assert!(!tests[0].skipped);

    let r = build_report(&spec(&["AUTH-003"]), &tests);
    assert_eq!(r.mapped.len(), 1);
    assert_eq!(r.mapped[0].tests[0].name, "AUTH-003 rejects expired token");
    assert_eq!(r.mapped[0].tests[0].file, Path::new("a.test.ts"));
    assert_eq!(r.mapped[0].tests[0].line, 3);
}

#[test]
fn trace_010_id_in_a_describe_title_applies_to_every_test_inside() {
    let src = r#"
describe("AUTH-004 refresh", () => {
  it("issues a new token", () => {})
  it('revokes the old one', async () => {
    await revoke()
  })
})
it("outside", () => {})
"#;
    let tests = scan(src);
    assert_eq!(
        names(&tests),
        [
            "AUTH-004 refresh > issues a new token",
            "AUTH-004 refresh > revokes the old one",
            "outside"
        ]
    );
    assert_eq!(tests[0].name_ids, ["AUTH-004"]);
    assert_eq!(tests[1].name_ids, ["AUTH-004"]);
    assert!(tests[2].name_ids.is_empty());
    assert_eq!(
        build_report(&spec(&["AUTH-004"]), &tests).mapped[0]
            .tests
            .len(),
        2
    );
}

#[test]
fn trace_010_nested_and_playwright_describes() {
    let src = r#"
test.describe("CHAT-001 chat", () => {
  test.describe.serial(`history`, () => {
    test("loads", async ({ page }) => {})
  })
})
describe.each([[1], [2]])("UNIT-001 table %s", (n) => {
  it.each([1, 2])("case %d", (x) => {})
})
"#;
    let tests = scan(src);
    assert_eq!(
        names(&tests),
        [
            "CHAT-001 chat > history > loads",
            "UNIT-001 table %s > case %d"
        ]
    );
    assert_eq!(tests[0].name_ids, ["CHAT-001"]);
    assert_eq!(tests[1].name_ids, ["UNIT-001"]);
}

#[test]
fn trace_011_spec_comment_above_a_playwright_test() {
    let src = r#"
import { test } from '@playwright/test'

// spec: CHAT-002, CHAT-003
test("sends a message", async ({ page }) => {
  await page.goto('/')
})

// spec: CHAT-009
test.describe("group", () => {
  // a note
  test.only("inner", async () => {})
})
"#;
    let tests = scan(src);
    assert_eq!(names(&tests), ["sends a message", "group > inner"]);
    assert_eq!(tests[0].comment_ids, ["CHAT-002", "CHAT-003"]);
    assert_eq!(tests[1].comment_ids, ["CHAT-009"]);
    let r = build_report(&spec(&["CHAT-002", "CHAT-003"]), &tests[..1]);
    assert_eq!(r.mapped.len(), 2);
}

#[test]
fn trace_012_skipped_tests_are_found_and_marked() {
    let src = r#"
it.skip("AUTH-005 pending case", () => {})
xit("AUTH-006 x", () => {})
it.todo("AUTH-007 later")
describe.skip("off", () => { it("inner", () => {}) })
test.fixme("broken", async () => {})
it.only("focused", () => {})
"#;
    let tests = scan(src);
    let skipped: Vec<_> = tests.iter().map(|t| (t.name.as_str(), t.skipped)).collect();
    assert_eq!(
        skipped,
        [
            ("AUTH-005 pending case", true),
            ("AUTH-006 x", true),
            ("AUTH-007 later", true),
            ("off > inner", true),
            ("broken", true),
            ("focused", false),
        ]
    );
    let r = build_report(&spec(&["AUTH-005"]), &tests);
    assert!(r.mapped[0].tests[0].skipped);
}

#[test]
fn trace_012_non_tests_are_ignored() {
    let src = r#"
// it("commented out", () => {})
/* test("block comment", () => {}) */
const re = /it\("in a regex"\)/g
const s = "it('in a string')"
const t = `test("in a template ${x}")`
foo.it("method on another object", () => {})
it(name, () => {})
it(`dynamic ${x}`, () => {})
test.skip()
function Button() { return <div>it("jsx text")</div> }
const ok = items.filter((x) => x.test("y"))
it("real", () => { const r = /}/; const q = '}'; })
it("after", () => {})
"#;
    assert_eq!(names(&scan(src)), ["real", "after"]);
}

/// The trace of `src` against the one scenario `id` links it to the test `name` and no other.
fn assert_links(id: &str, name: &str, src: &str) {
    let report = build_report(&spec(&[id]), &scan(src));
    let linked: Vec<&str> = report
        .mapped
        .iter()
        .flat_map(|m| &m.tests)
        .map(|t| t.name.as_str())
        .collect();
    assert_eq!(linked, [name], "source: {src:?}");
}

#[test]
fn trace_050_a_jsx_closing_tag_is_not_a_regex() {
    for src in [
        r#"it("AUTH-001 x", () => { render(<div>x</div>) });"#,
        r#"it("AUTH-001 x", () => { render(<>x</>) });"#,
        "const ui = <App />\nit(\"AUTH-001 x\", () => {\n  render(ui)\n})\n",
    ] {
        assert_links("AUTH-001", "AUTH-001 x", src);
    }
    let in_describe = r#"
describe("ui", () => {
  const ui = <p>x</p>
  it("AUTH-001 x", () => {
    render(ui)
  })
})
"#;
    assert_links("AUTH-001", "ui > AUTH-001 x", in_describe);
}

#[test]
fn trace_051_a_regex_after_a_condition_or_a_block_is_read_as_a_regex() {
    let call = |body: &str| format!("it(\"AUTH-002 y\", () => {{ {body} }});\n");
    // A `/` that is division, or ends a tag, takes no `)` or `}` with it.
    for body in [
        "((a) / 2) / 3",
        "(x.if(a) / 2) / 3",
        "({a}/{b}) / 2",
        "({n}\n/ total) / 2",
        "return <ul>{xs.map(() => <A b={x}\n/>)}</ul>",
        // design.md: `while`, `for` and `with` as `.` members open no condition either.
        "(x.while(a) / 2) / 3",
        "(x.for(a) / 2) / 3",
        "(x.with(a) / 2) / 3",
        // design.md: `await (` is a condition only after `for`, and parentheses inside a
        // condition are not one themselves.
        "(await (a) / 2) / 3",
        "if (((a) / 2) / 3) {}",
        // design.md: a `/>` first on its line, with another `/` later on that line.
        "return <ul>{xs.map(() => <A b={x}\n/>)} and/or</ul>",
    ] {
        assert_links("AUTH-002", "AUTH-002 y", &call(body));
    }
    for body in [
        r"if (x) /\(/.test(s);",
        r"while (x) /\(/.test(s);",
        r"for await (a of b) /\(/.test(s);",
        r"with (o) /\(/.test(s);",
        // First on its line after a block's `}`, with LF and CRLF line breaks.
        "\n  if (x) {\n    f();\n  }\n  /\\(/.test(s);\n",
        "\r\n  if (x) {\r\n    f();\r\n  }\r\n  /\\(/.test(s);\r\n",
        // design.md: a plain `for`, and a condition that holds parentheses of its own.
        r"for (a of b) /\(/.test(s);",
        r"if (f(x)) /\(/.test(s);",
    ] {
        assert_links("AUTH-002", "AUTH-002 y", &call(body));
    }
}

#[test]
fn trace_052_an_apostrophe_in_jsx_text_is_not_a_string() {
    for src in [
        r#"it("AUTH-003 z", () => { render(wrap(<p>don't</p>)); t('a') });"#,
        r#"it("AUTH-003 z", () => { return'a(' });"#,
    ] {
        assert_links("AUTH-003", "AUTH-003 z", src);
    }
    // design.md: the words after which a touching `'` still opens a string.
    for word in [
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
    ] {
        let src = format!("it(\"AUTH-003 z\", () => {{ {word}'a(' }});");
        assert_links("AUTH-003", "AUTH-003 z", &src);
    }
}

#[test]
fn trace_053_a_quote_backtick_or_slash_with_no_closer_is_a_plain_character() {
    for src in [
        // A lone backtick in JSX text above the test.
        "const a = <p>`</p>;\nit(\"AUTH-004 w\", () => {});\n",
        // A lone quote in the call's JSX text.
        r#"it("AUTH-004 w", () => { render(<p>"</p>) });"#,
        r#"it("AUTH-004 w", () => { render(<p>'</p>) });"#,
        // `(/ month)` on a line of its own, and before a closing tag, named or not.
        "it(\"AUTH-004 w\", () => {\n  render(\n    <p>\n      (/ month)\n    </p>\n  );\n});\n",
        r#"it("AUTH-004 w", () => { render(<p>(/ month)</p>) });"#,
        r#"it("AUTH-004 w", () => { render(<>(/ month)</>) });"#,
        r#"it("AUTH-004 w", () => { render(<Card.Price>(/ month)</Card.Price>) });"#,
        // design.md: a `/` after `<` that begins no closing tag still closes its regex.
        r#"it("AUTH-004 w", () => { s.replace(/\(</g, "&lt;") });"#,
        // A string continued with `\` over an LF or CRLF line break has a closer, and runs on
        // to it: the `(` on either line is string text.
        "it(\"AUTH-004 w\", () => {\n  t('a (\\\n(b');\n});\n",
        "it(\"AUTH-004 w\", () => {\r\n  t('a (\\\r\n(b');\r\n});\r\n",
        "it(\"AUTH-004 w\", () => {\r\n  t(\"a (\\\r\n(b\");\r\n});\r\n",
    ] {
        assert_links("AUTH-004", "AUTH-004 w", src);
    }
    // A backtick closed on a later line still opens a template literal.
    for src in [
        "const t = `\nit(\"AUTH-004 in a template\", () => {})\n`;\nit(\"AUTH-004 w\", () => {});\n",
        "const t = `${x}\nit(\"AUTH-004 in a template\", () => {})\n`;\nit(\"AUTH-004 w\", () => {});\n",
    ] {
        assert_eq!(names(&scan(src)), ["AUTH-004 w"], "source: {src:?}");
    }
}

/// The `sj audit` findings, as kind and target, for a change that adds the test file `src`.
fn audit_new_test_file(src: &str) -> Vec<(String, String)> {
    let repo = support::Repo::with_lib("");
    repo.branch("feature");
    repo.write("a.test.tsx", src);
    repo.commit("add tests");
    let report = audit::run(&Options {
        root: repo.path().to_path_buf(),
        base: "main".to_string(),
        registry: false,
    })
    .unwrap();
    report
        .findings
        .into_iter()
        .map(|f| (f.kind, f.target))
        .collect()
}

#[test]
fn audit_083_a_jsx_helper_without_a_semicolon_takes_no_later_assertion() {
    for body in [
        "<p>x</p>",
        "<>x</>",
        "<App />",
        // design.md: a closing tag's name may hold `.`, `-` or `:`.
        "<Card.Price>x</Card.Price>",
        "<my-card>x</my-card>",
        "<svg:g>x</svg:g>",
    ] {
        let src = format!(
            "const ui = () => {body}\n\
             it('adds', () => {{ expect(1).toBe(1) }})\n\
             it('A-1 renders', () => {{ render(ui()) }})\n"
        );
        assert_eq!(
            audit_new_test_file(&src),
            [(
                "assertion-free-test".to_string(),
                "a.test.tsx › A-1 renders".to_string()
            )],
            "source: {src:?}"
        );
    }
    // design.md: a comparison wrapped after `>` goes on to the next line, so the helper keeps
    // the assertion there. A `/` further back than the `>` makes no tag of it without a `<`.
    for body in [
        "n >",
        "n.length >",
        "n / max >",
        "n / limits.max >",
        "n < max || n >",
    ] {
        let src = format!(
            "const check = (n) => {body}\n  \
             0 && expect(n).toBe(1)\n\
             it('A-2 compares', () => {{ check(1) }})\n"
        );
        assert_eq!(audit_new_test_file(&src), [], "source: {src:?}");
    }
}
