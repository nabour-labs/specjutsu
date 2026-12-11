## Context

`count_assertions` matches Rust assertions with one regex. The gate and `sj audit` share it.

## Goals / Non-Goals

**Goals:** a proptest body that asserts only with `prop_assert*!` counts as asserting.

**Non-Goals:** counting `prop_assume!` (it filters cases, it does not assert); other test frameworks' macros.

## Decisions

- Extend the regex to `\b(?:debug_|prop_)?assert\w*!`. Rejected: a `[audit] assert_helpers` entry per project, because every proptest user would need it.

## Risks / Trade-offs

- None known: `prop_assert*!` only exists to assert.
