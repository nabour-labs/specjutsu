## Context

`feature_folders` in `crates/sj-core/src/import/speckit.rs` matches `^\d+-(.+)$` and keeps only
the capture as the feature's name. That name is used for the capability folder, the change folder,
the `[ids.prefixes]` lookup and the derived ID prefix.

`sj` already accepts names with digits (`sj spec new 193-x`), and `derive_prefix` keeps letters
only, so a numbered name needs no change outside the importer.

## Goals / Non-Goals

**Goals:** a reference by number resolves after an import or a migration.

**Non-Goals:** renaming features an earlier version already imported; `sj spec show 193` with a
bare number; a flag that drops the number.

## Decisions

- **The name is the folder name, unchanged.** Rejected: the bare name plus the number as
  metadata. It needs a new field in spec or proposal files, `sj spec show` and `sj spec archive`
  would have to read and keep it, and the number would not show in `ls`, links or commit paths.
- **Every number is kept as written**, leading zeros and Spec Kit's timestamp form
  (`20260101-120000-name`, today named `120000-name`) included. Rejected: normalising to `193`
  or `001`, which changes what documents already cite.
- **`[ids.prefixes]` is looked up by the capability's name only.** Rejected: falling back to the
  bare name. Every other command keys prefixes by the capability folder, so a second key would
  work at import and nowhere else.
- **The path clash check stays.** With numbers in the names it can only fire for two folders that
  differ in ASCII case (`001-portal`, `001-Portal`) on a case-sensitive disk, where the import
  would otherwise write a tree macOS and Windows can't check out.

## Risks / Trade-offs

- [`001-portal` and `007-portal` share the prefix `PORTAL`] → IDs stay unique through one run of
  numbers. `sj spec new --capability 001-portal` then asks for an `[ids.prefixes]` entry, as for
  any two capabilities with one prefix.
- [A repository an earlier version imported without removing `specs/`] → importing again now
  writes numbered copies beside the bare ones, with new IDs. It exits 2 only when
  `principles.md` is already there, and `--force` then overwrites it. The CHANGELOG says so.
