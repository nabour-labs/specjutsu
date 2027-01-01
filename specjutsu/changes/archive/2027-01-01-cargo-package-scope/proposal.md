## Why

`sj test <package path>` and `sj test <package>:cargo` don't narrow a Cargo run to that package.
In a project that also has another runner's suite, both run the whole workspace, so `sj test x`
also runs `y`'s tests. In a Cargo-only project, `<package>:cargo` also runs the whole workspace,
and `sj test crates/x` passes the path to `cargo test -p` and fails with `build failed` (`package ID specification ... looks like a file path`).

## What Changes

- A configured package path, and `<package>:cargo`, run only the Cargo members in that package.
- A member belongs to the package with the longest path holding it, among packages with a `cargo`
  suite.
- A package with a `cargo` suite that holds no member is an error (exit 2), not a workspace run.
- The Cargo run of a package scope is listed under that package.
- In a Cargo-only project, an unknown `<package>:<runner>` is an error (exit 2).
- The `sj test --help` text names the scope forms.

## Capabilities

### Modified Capabilities

- `run`

## Impact

`crates/sj-core/src/run/`, the help text in `crates/sj-cli/src/main.rs`, its CLI tests, README.md, site/manual.html, CHANGELOG.md.
