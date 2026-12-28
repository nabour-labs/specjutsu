## Why

`sj test <ID>` and `sj trace` report a real vitest, Jest or Playwright test as missing ("no mapped
test", a gap) when the tokenizer misreads code before it or inside it. The common case is JSX:
`it("AUTH-001 x", () => { render(<div>x</div>) });` is a gap, because the `/` of `</div>` is read
as the start of a regex that eats the call's closing `)`. A regex holding a quote after `)` or `}`,
and an apostrophe or backtick in JSX text, do the same by opening a string that isn't there.

## What Changes

- A `/` right after `<` never starts a regex, so JSX closing tags and `</>` are read as tags.
- A `/` after the `)` of an `if`, `while`, `for` or `with` condition, or first on its line after a
  `}`, starts a regex when the line holds its closing `/`.
- A `'` or `"` with no closing quote on its line, a backtick with no closing backtick in the file,
  and a `/` with no closing `/` on its line are read as plain characters.
- A `'` right after a word that isn't a keyword (`don't`, `it's`) is an apostrophe, not a string.

## Capabilities

### Modified Capabilities

- `trace`: how TypeScript and JavaScript files are read when finding tests.
- `audit`: where a JS function with a JSX body ends, which decides what counts as an assertion helper.

## Impact

`crates/sj-core/src/testscan/js.rs` (the tokenizer, also used to blank comments for
`test_pattern` suites and by `js_functions`, which finds function extents) and its tests. No new flag, config key or API.
