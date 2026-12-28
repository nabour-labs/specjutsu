## Context

`testscan/js.rs` finds tests from a small tokenizer, not a parser: it matches `it(` chains and pairs
parentheses, so one swallowed `(` or `)` drops the call. It decides "regex or division" from the
previous token alone, and a quote, backtick or regex with no closer consumes to the end of its
line or of the file.

## Goals / Non-Goals

**Goals:** the JSX and regex forms in the delta spec no longer hide tests; strings, templates,
comments and regexes that are read correctly today stay so.

**Non-Goals:** parsing JSX. JSX text is still tokenized as code.

## Decisions

- **`/` directly after `<` is punctuation.** `a </re/` with no space is not code anyone writes.
  Rejected: tracking open JSX tags, which needs a parser for generics versus tags.
- **A `>` rules out a call only on its own line.** `it(` right after `>` is JSX text today. With
  closing tags read as tags, `const ui = <p>x</p>` then `it(` on the next line would end in `>`.
  Accepted: an `it("…")` alone on a line of JSX text counts as a test.
- **A function body ends at a JSX tag's `>`** when the next line starts a new statement: a `>`
  that follows `/`, or `</` and an optional name. Rejected: any `>` at a line end, which would cut a
  comparison wrapped after `>`.
- **A `/` that begins a closing tag closes no regex:** one right after `<` and followed by an
  optional name and `>`. So `<p>(/ month)</p>` stays balanced, and `/</g` is still a regex.
- **Condition parentheses are remembered.** A stack notes whether each `(` follows `if`, `while`,
  `for` (also `for await`) or `with` (not as a `.` member), so its `)` lets a regex start.
  Rejected: allowing a regex after every `)`, which breaks `(a + b) / 2`.
- **After `}`, only a `/` that is first on its line and followed by neither a space nor `>`.**
  That keeps `{a}/{b}`, a `/>` on its own line and a wrapped `/ total` as division.
  Rejected: telling block braces from object braces, which the token list can't do reliably.
- **No closer means punctuation,** for `'`, `"` and `/` on the line and for a backtick in the file.
  A quote's line runs on past a `\` at its end, LF or CRLF, as a string does.
- **A `'` touching a preceding word opens a string only after one of these words:** `return`,
  `typeof`, `case`, `do`, `else`, `in`, `of`, `new`, `delete`, `void`, `throw`, `await`, `from`,
  `import`, `export`, `as`, `default`, `yield`, `extends`, `instanceof`, `get`, `set`, `static`,
  `async`, `is`, `satisfies`, `module`. So `don't … t('a')` on one line stays balanced.
- A JS-only parser (swc, oxc, tree-sitter) was rejected: a large dependency for a few lexing cases.

## Risks / Trade-offs

- [A backtick in JSX text that pairs with a later real backtick still swallows the code between] →
  accepted: fixing it needs JSX parsing; `{'`'}` in the source avoids it.
- [Two quotes on one line of JSX text, neither right after a letter, still pair] → accepted: the
  string ends with the line, though a swallowed parenthesis can still lose the enclosing call.
- [`//` in JSX text, as in `<a>http://x</a>`, is read as a comment to the end of the line] →
  accepted: telling text from a comment needs JSX parsing.
- [A regex after the `}` of `${…}` or later on the same line as a block's `}` is still read as
  division] → accepted: rare.
