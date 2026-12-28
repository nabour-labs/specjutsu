## ADDED Requirements

### Requirement: JSX, regex literals and stray quotes don't hide a test
When reading vitest, Jest and Playwright files the system SHALL find a test that follows or surrounds the JSX tags, regex literals, apostrophes and unclosed quotes, backticks and slashes of the scenarios below.

#### Scenario: TRACE-050 A JSX closing tag is not a regex
- **WHEN** a test is `it("AUTH-001 x", () => { render(<div>x</div>) });`, the same with `render(<>x</>)`, or written without semicolons on the line after `const ui = <p>x</p>` inside a `describe` or after `const ui = <App />`
- **THEN** the trace links AUTH-001 to the test `AUTH-001 x`

#### Scenario: TRACE-051 A regex after a condition or a block is read as a regex
- **WHEN** inside `it("AUTH-002 y", …)`, a ``/\(/`` follows `if (x)`, `while (x)`, `for await (a of b)` or `with (o)`, or stands first on its line after a block's `}`
- **THEN** the trace links AUTH-002 to `AUTH-002 y`, as it does when the call holds `((a) / 2) / 3`, `(x.if(a) / 2) / 3`, `({a}/{b}) / 2`, `({n}` then `/ total) / 2` on the next line, or `{xs.map(() => <A b={x}` then `/>)}</ul>`

#### Scenario: TRACE-052 An apostrophe in JSX text is not a string
- **WHEN** a test is `it("AUTH-003 z", () => { render(wrap(<p>don't</p>)); t('a') });`, or one whose body is `return'a('`
- **THEN** the trace links AUTH-003 to `AUTH-003 z`

#### Scenario: TRACE-053 A quote, backtick or slash with no closer is a plain character
- **WHEN** a lone backtick stands in JSX text above `it("AUTH-004 w", …)`, or its call holds `<p>"</p>)`, JSX text `(/ month)` on a line of its own or as `<p>(/ month)</p>`, or a `'…(…'` string continued with `\` over an LF or CRLF line break
- **THEN** the trace links AUTH-004 to `AUTH-004 w`, and an `it(` inside a template literal closed on a later line is still not a test
