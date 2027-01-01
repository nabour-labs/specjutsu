## Context

`run/mod.rs` plans a package or suite scope with `Scope::All`, so Cargo gets `--workspace`.
The Cargo-only path passes the scope text to `cargo test -p`.
`run/affected.rs` already reads member folders from `cargo metadata`.

## Goals / Non-Goals

Goal: a package scope runs that package's members. Non-goal: changing `--affected`, scenario
runs, `sj gate` or `sj verify`.

## Decisions

- Pick members by folder from `cargo metadata`, shared with `affected`. Rejected: reading only
  `<path>/Cargo.toml`, which misses a package path that holds several crates. A member whose folder
  is the package path is in it (the rule of `owns` in `config.rs`, not `in_package`).
- Ownership counts only packages with a `cargo` suite. Rejected: all packages, which would leave
  a crate under a JS package (such as `src-tauri`) with no scope that selects it.
- Members that depend on the package don't run. Rejected: `--affected`'s closure, which answers
  a different question.

## Risks / Trade-offs

Someone relying on `sj test <path>` to run the whole workspace now runs less; `sj test` does that.
In a virtual workspace where every member is in a deeper package, `sj test .` now exits 2.
