#!/bin/bash
# Replays the Spec Kit guide. Usage: spec-kit.sh <new-folder> <folder-holding-sj>
# Needs git, Node 22, npm, uvx, curl, perl and network access (Spec Kit v1.5.1, vitest and the
# latest sj release are downloaded; the release goes to <new-folder>-bin and is only asked its version).
set -u
D=$1; export PATH=$2:$PATH
run(){ echo "\$ $*"; "$@"; echo "[exit=$?]"; }
rm -rf "$D" "$D-init" "$D-bin"; mkdir -p "$(dirname "$D")"; cd "$(dirname "$D")" || exit 9
uvx --from "git+https://github.com/github/spec-kit.git@v1.5.1" specify init "$(basename "$D")" \
  --integration claude --non-interactive --ignore-agent-tools >/dev/null 2>&1
cd "$D" || exit 9
grep speckit_version .specify/init-options.json
mkdir -p specs/001-token-expiry src test
cat > specs/001-token-expiry/spec.md <<'SPEC'
# Feature Specification: Token expiry

**Feature Branch**: `001-token-expiry`

**Created**: 2026-12-30

**Status**: Draft

**Input**: User description: "Reject expired session tokens"

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Expired tokens are refused (Priority: P1)

A signed-in user whose session token has expired must sign in again.

**Why this priority**: An expired token that still works is a security hole.

**Independent Test**: Call the token check with an expired and a current token.

**Acceptance Scenarios**:

1. **Given** a token that expired at 100, **When** it is checked at 200, **Then** it is rejected
2. **Given** a token that expires at 200, **When** it is checked at 100, **Then** it is accepted

---

### Edge Cases

- What happens when the token expires at exactly the current time?

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: System MUST reject a token whose expiry time has passed
- **FR-002**: System MUST accept a token whose expiry time is in the future

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: No request with an expired token reaches a protected route
SPEC
cat > specs/001-token-expiry/tasks.md <<'TASKS'
# Tasks: Token expiry

## Phase 1: User Story 1 - Expired tokens are refused (Priority: P1)

- [ ] T001 [US1] Write the token check in src/auth.js
- [ ] T002 [US1] Test the token check in test/auth.test.js
TASKS
cat > src/auth.js <<'JS'
// Whether a token that expires at `expiresAt` is accepted at `now`.
export function accepts(_expiresAt, _now) {
  throw new Error("not implemented: check the expiry");
}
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
git init -q -b main; git add -A; git commit -qm "Spec Kit project with one feature"

echo "## sj init in the same project (a copy)"
git clone -q . "$D-init"
(cd "$D-init" && run sj init && sj adopt --dry-run | grep -A1 'package.suite')

echo "## the installer, into its own folder"
curl -fsSL https://nabour-labs.github.io/specjutsu/install.sh | SJ_INSTALL_DIR="$D-bin" sh >/dev/null
run "$D-bin/sj" --version | sed "s|$D-bin/||"

echo "## the guide"
START=$(date +%s)
run sj --version
run sj adopt
run sj import speckit
run sj import speckit --write
run grep -A4 '^#### Scenario' specjutsu/changes/001-token-expiry/specs/001-token-expiry/spec.md
run sj doctor
run sj spec validate 001-token-expiry
perl -pi -e 's/(T001 \[US1\] Write the token check in src\/auth\.js)/$1 (TOKENEXPIRY-001, TOKENEXPIRY-002)/; s/(T002 \[US1\] Test the token check in test\/auth\.test\.js)/$1 (no-scenario: covered by T001)/' specjutsu/changes/001-token-expiry/tasks.md
perl -0pi -e 's/\n### Requirement: FR-001.*//s' specjutsu/changes/001-token-expiry/specs/001-token-expiry/spec.md
run sj spec validate 001-token-expiry
git add -A; git commit -qm "Add specjutsu: config and the imported feature"
git checkout -qb token-expiry
cat > test/auth.test.js <<'JS'
import { expect, test } from "vitest";
import { accepts } from "../src/auth.js";

test("TOKENEXPIRY-001 rejects an expired token", () => {
  expect(accepts(100, 200)).toBe(false);
});

test("TOKENEXPIRY-002 accepts a current token", () => {
  expect(accepts(200, 100)).toBe(true);
});
JS
run sj test
git add -A; git commit -qm "test: token expiry, failing"
cat > src/auth.js <<'JS'
// Whether a token that expires at `expiresAt` is accepted at `now`.
export function accepts(expiresAt, now) {
  return now < expiresAt;
}
JS
run sj test
git add -A; git commit -qm "feat: check the token expiry"
run sj trace
run sj gate --base main
echo "seconds from sj adopt to the gate: $(( $(date +%s) - START ))"
run sj verify
run git diff main~1 --stat -- specs .specify

echo "## finishing the feature"
git checkout -qb finish
perl -pi -e 's/- \[ \] T00/- [x] T00/' specjutsu/changes/001-token-expiry/tasks.md
git commit -qam "Tick the tasks"
run sj gate --base main
run sj spec archive 001-token-expiry
git add -A; git commit -qm "Archive 001-token-expiry"
run sj gate --base main
run git diff main~1 --stat -- specs .specify

echo "## the code with one of the two tests, tasks ticked"
git checkout -q main; git checkout -qb one-test
git show token-expiry:src/auth.js > src/auth.js
mkdir -p test
cat > test/auth.test.js <<'JS'
import { expect, test } from "vitest";
import { accepts } from "../src/auth.js";

test("TOKENEXPIRY-001 rejects an expired token", () => {
  expect(accepts(100, 200)).toBe(false);
});
JS
perl -pi -e 's/- \[ \] T00/- [x] T00/' specjutsu/changes/001-token-expiry/tasks.md
git add -A; git commit -qm "feat: check the token expiry, one test"
run sj gate --base main

echo "## the code with no tests"
git checkout -q main; git checkout -qb no-test
git show token-expiry:src/auth.js > src/auth.js
git commit -qam "feat: check the token expiry"
run sj gate --base main

echo "## an import left as it came: what sj verify and the gate say"
git checkout -q main~1; git checkout -qb as-imported
sj adopt >/dev/null; sj import speckit --write >/dev/null
git add -A; git commit -qm "Import as it came"
run sj verify
git checkout -q token-expiry

echo "## a second Spec Kit feature after the import"
mkdir specs/002-logout
sed 's/Token expiry/Logout/; s/001-token-expiry/002-logout/; s/expired at 100/signed in/; s/it is checked at 200/the user signs out/; s/it is rejected/the token is revoked/' specs/001-token-expiry/spec.md > specs/002-logout/spec.md
run sj import speckit --write
mkdir only2; cp -R specs/002-logout only2/
run sj import speckit --specs only2 --write
rm -rf only2
run sj import speckit --write --force
run git diff -U0 -- specjutsu/changes/001-token-expiry
git checkout -q .; git clean -fdq specs specjutsu

echo "## migrating after the import"
run sj migrate --from speckit --write

echo "## the agent adapter beside Spec Kit's skills"
sj init --agents claude | head -3
ls .claude/skills | tr '\n' ' '; echo
git clean -fdq; git checkout -q .
run git status --short
