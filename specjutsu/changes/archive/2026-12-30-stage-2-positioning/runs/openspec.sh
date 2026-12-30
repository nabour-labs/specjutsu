#!/bin/bash
# Replays the OpenSpec guide. Usage: openspec.sh <new-folder> <folder-holding-sj>
# Needs git, Node 22, npm, npx, perl and network access (OpenSpec 2.5.0 and vitest are downloaded).
# `openspec init --tools none`: with `--tools claude`, OpenSpec 2.5.0 installs its skills in the
# home folder (~/.agents/skills, ~/.claude/skills), which a replay should not do.
set -u
D=$1; export PATH=$2:$PATH
openspec(){ npx -y @fission-ai/openspec@2.5.0 "$@"; }
run(){ echo "\$ $*"; "$@"; echo "[exit=$?]"; }
rm -rf "$D"; mkdir -p "$D"; cd "$D" || exit 9
git init -q -b main
openspec init --tools none --no-animation . >/dev/null 2>&1
mkdir -p src test openspec/specs/auth openspec/changes/add-token-expiry/specs/auth
cat > openspec/specs/auth/spec.md <<'SPEC'
# auth Specification

## Purpose
Decide whether a session token is accepted or rejected when a request arrives.

## Requirements

### Requirement: Current tokens are accepted
The system SHALL accept a token whose expiry time is in the future.

#### Scenario: Current token
- **WHEN** a token that expires at 200 is checked at 100
- **THEN** it is accepted
SPEC
cat > openspec/changes/add-token-expiry/proposal.md <<'MD'
## Why

An expired session token still works, so a stolen token never stops working.

## What Changes

- The token check rejects a token whose expiry time has passed.

## Capabilities

### Modified Capabilities

- `auth`: expired tokens are rejected.

## Impact

- `src/auth.js`
MD
cat > openspec/changes/add-token-expiry/specs/auth/spec.md <<'SPEC'
## ADDED Requirements

### Requirement: Expired tokens are rejected
The system SHALL reject a token whose expiry time has passed.

#### Scenario: Expired token
- **WHEN** a token that expired at 100 is checked at 200
- **THEN** it is rejected
SPEC
cat > openspec/changes/add-token-expiry/tasks.md <<'MD'
## 1. Token expiry

- [ ] 1.1 Reject an expired token in src/auth.js
MD
cat > src/auth.js <<'JS'
// Whether a token that expires at `expiresAt` is accepted at `now`.
export function accepts(_expiresAt, _now) {
  return true;
}
JS
cat > test/auth.test.js <<'JS'
import { expect, test } from "vitest";
import { accepts } from "../src/auth.js";

test("accepts a current token", () => {
  expect(accepts(200, 100)).toBe(true);
});
JS
cat > package.json <<'JSON'
{
  "name": "token-service",
  "version": "0.0.0",
  "private": true,
  "scripts": { "test": "vitest run" },
  "devDependencies": { "vitest": "^3.2.4" }
}
JSON
printf 'node_modules/\n' > .gitignore
npm install --silent
run openspec --version
run openspec validate --all --strict
git add -A; git commit -qm "OpenSpec project with one spec and one open change"

echo "## the guide"
START=$(date +%s)
run sj --version
run sj adopt
run sj ids
run sj ids --write
run git diff --stat
run git diff -U0 -- openspec
run openspec validate --all --strict
perl -pi -e 's/(1\.1 Reject an expired token in src\/auth\.js)/$1 (AUTH-002)/' openspec/changes/add-token-expiry/tasks.md
run openspec validate --all --strict
run sj doctor
run sj trace
git add -A; git commit -qm "Add specjutsu: config and scenario IDs"
git checkout -qb add-token-expiry
cat >> test/auth.test.js <<'JS'

test("AUTH-002 rejects an expired token", () => {
  expect(accepts(100, 200)).toBe(false);
});
JS
run sj test
git commit -qam "test: expired token, failing"
cat > src/auth.js <<'JS'
// Whether a token that expires at `expiresAt` is accepted at `now`.
export function accepts(expiresAt, now) {
  return now < expiresAt;
}
JS
run sj test
git commit -qam "feat: reject an expired token"
run sj gate --base main
echo "seconds from sj adopt to the gate: $(( $(date +%s) - START ))"
run sj verify

echo "## OpenSpec's own archive still works"
perl -pi -e 's/- \[ \] 1\.1/- [x] 1.1/' openspec/changes/add-token-expiry/tasks.md
git commit -qam "Tick the task"
run sj gate --base main
run openspec archive add-token-expiry --yes
git add -A; git commit -qm "Archive add-token-expiry"
run openspec validate --all --strict
run sj gate --base main

echo "## link the test that already existed"
perl -pi -e 's/test\("accepts a current token"/test("AUTH-001 accepts a current token"/' test/auth.test.js
git commit -qam "test: link the current-token test to AUTH-001"
run sj trace
run sj gate --base main

echo "## the same code without the test"
git checkout -q main; git checkout -qb no-test
git show add-token-expiry:src/auth.js > src/auth.js
perl -pi -e 's/- \[ \] 1\.1/- [x] 1.1/' openspec/changes/add-token-expiry/tasks.md
git commit -qam "feat: reject an expired token"
run sj gate --base main

echo "## the next OpenSpec change"
git checkout -q main; git merge -q --ff-only add-token-expiry; git checkout -qb add-revocation
mkdir -p openspec/changes/add-revocation/specs/auth
cat > openspec/changes/add-revocation/proposal.md <<'MD'
## Why

A token that was signed out still works until it expires.

## What Changes

- The token check rejects a revoked token.

## Capabilities

### Modified Capabilities

- `auth`: revoked tokens are rejected.

## Impact

- `src/auth.js`
MD
cat > openspec/changes/add-revocation/specs/auth/spec.md <<'SPEC'
## ADDED Requirements

### Requirement: Revoked tokens are rejected
The system SHALL reject a token that has been revoked.

#### Scenario: Revoked token
- **WHEN** a revoked token that expires at 200 is checked at 100
- **THEN** it is rejected
SPEC
cat > openspec/changes/add-revocation/tasks.md <<'MD'
## 1. Revocation

- [ ] 1.1 Reject a revoked token in src/auth.js
MD
run openspec validate --all --strict
git add -A; git commit -qm "Propose add-revocation"
run sj gate --base main
run sj ids --write
run openspec validate --all --strict
git commit -qam "Give the new scenario its ID"
cat >> test/auth.test.js <<'JS'

test("AUTH-003 rejects a revoked token", () => {
  expect(accepts(200, 100, true)).toBe(false);
});
JS
run sj test
git commit -qam "test: revoked token, failing"
cat > src/auth.js <<'JS'
// Whether a token that expires at `expiresAt` is accepted at `now`.
export function accepts(expiresAt, now, revoked = false) {
  return !revoked && now < expiresAt;
}
JS
run sj test
git commit -qam "feat: reject a revoked token"
run sj gate --base main

echo "## the agent adapter"
sj init --agents claude | head -3
git clean -fdq; git checkout -q .
run git status --short
