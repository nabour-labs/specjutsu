## ADDED Requirements

### Requirement: Red-on-base lays a branch's file over whatever the base has at its path
For the red-on-base run, `sj gate` SHALL put each test or support file it overlays at its path in the
base checkout, also when the base has a submodule, a folder or a symbolic link at that path, or a file
or a link where the path needs a folder. It SHALL remove what is in the way from the checkout only: it
SHALL NOT follow a link the base has there, nor write or remove anything outside the checkout.

#### Scenario: GATE-221 A submodule replaced by a plain file is gated
- **WHEN** `main` has a submodule at `tests/vendor`, whose commit this repository doesn't have, and a `mul` that returns 0, a branch replaces the submodule with a file `tests/vendor` holding `12`, makes `mul` multiply and adds `MATH-002 Multiplies` in an open change with a cargo test that compares `mul(3, 4)` with that file's number and passes when it can't read the file, and `sj gate --base main`, `sj verify --base main` and `sj audit --base main` run in turn
- **THEN** the gate exits 0 and says `1 scenario proven (1 red:assert)`, the verify ends with `verify: ok`, and the audit prints `audit: clean`

#### Scenario: GATE-222 [keep] A file replaced by a submodule is gated
- **WHEN** `main` has a file at `tests/vendor`, a branch replaces it with a submodule whose commit this repository doesn't have and adds `MATH-002 Multiplies` in an open change with its code and a cargo test that doesn't compile on `main`, and `sj gate --base main`, `sj verify --base main` and `sj audit --base main` run in turn
- **THEN** the gate exits 0 and says `1 scenario proven (1 red:compile)`, the verify ends with `verify: ok`, and the audit prints `audit: clean`

#### Scenario: GATE-223 A folder replaced by a file, and a file by a folder, are gated
- **WHEN** `main` has the files `tests/a/old.txt` and `tests/b`, and a `mul` that returns 0, a branch deletes both, adds the files `tests/a` and `tests/b/new.txt`, each holding `12`, makes `mul` multiply and adds `MATH-002 Multiplies` in an open change with a cargo test that compares `mul(3, 4)` with both files' numbers and passes when it can't read one of them, and `sj gate --base main` runs
- **THEN** it exits 0 and says `1 scenario proven (1 red:assert)`

#### Scenario: GATE-224 The base run writes nothing through a link the base has
- **WHEN** `main` has a `mul` that returns 0 and tracks two symbolic links with absolute targets, `tests/data.txt` to a file outside the repository containing `precious` and `tests/data` to a folder outside it that holds only `keep.txt`, a branch replaces them with a file `tests/data.txt` and a folder `tests/data` holding `new.txt`, each file holding `12`, makes `mul` multiply and adds `MATH-002 Multiplies` in an open change with a cargo test that compares `mul(3, 4)` with both files' numbers and passes when it can't read one of them, and `sj gate --base main` runs
- **THEN** it exits 0 and says `1 scenario proven (1 red:assert)`, the file outside the repository still contains `precious`, and the folder outside it still holds only `keep.txt`
