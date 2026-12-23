#!/usr/bin/env bash
# Count the public repositories that use specjutsu, found by GitHub code search
# (DIST-010..013, DIST-024). Exits 1, printing no count, when the result can't be trusted
# (DIST-014..019).
# Usage: count.sh [--list]
# Our own repositories are those of GITHUB_REPOSITORY's owner and of the owners in
# CENSUS_OWN_OWNERS, separated by spaces. --list also prints each repository's name.
set -euo pipefail

list="${1-}"
ours="${GITHUB_REPOSITORY:-nabour-labs/specjutsu}"

fail() {
  echo "count.sh: $1" >&2
  exit 1
}

if [ "${GITHUB_ACTIONS-}" = true ] && [ -z "${GH_TOKEN-}" ]; then
  fail 'set the CENSUS_TOKEN secret'
fi

# gh's messages hold request URLs, which name repositories, so only the status is passed on.
errors=$(mktemp)
trap 'rm -f "$errors"' EXIT
status() {
  grep -Eo 'HTTP [0-9]{3}' "$errors" | head -n 1 | grep . ||
    echo 'no HTTP status (network or gh login?)'
}

lower() { tr '[:upper:]' '[:lower:]' <<<"$1"; }
owners=" $(lower "${ours%%/*} ${CENSUS_OWN_OWNERS-}") "

# For each page of the search, one `page <incomplete_results> <total_count>` line, then one
# `<repo> <encoded path>` line for each public file named exactly specjutsu.toml.
found=$(gh api -X GET search/code -f q=filename:specjutsu.toml -f per_page=100 --paginate \
  --jq '"page \(.incomplete_results) \(.total_count)",
    (.items[]
      | select(.name == "specjutsu.toml" and .repository.private == false)
      | "\(.repository.full_name) \(.path | split("/") | map(@uri) | join("/"))")' \
  2>"$errors") || fail "the search failed: $(status)"

matches=''
while read -r first second third; do
  if [ "$first" != page ]; then
    matches="$matches$first $second"$'\n'
    continue
  fi
  [ "$second" = false ] || fail 'search returned incomplete results'
  [ "$third" -le 1000 ] || fail 'search found more than 1000 results, which it cannot all return'
done <<<"$found"

case $'\n'"$(lower "$matches")" in
*$'\n'"$(lower "$ours") "*) ;;
*) fail "search did not find $ours" ;;
esac

own=0 external=0 counted=' ' names=''
while read -r repo path; do
  [ -n "$repo" ] || continue
  case $counted in *" $repo "*) continue ;; esac
  if ! content=$(gh api "repos/$repo/contents/$path" \
    -H 'Accept: application/vnd.github.raw+json' 2>"$errors"); then
    # The search index can still list a file that is gone.
    [ "$(status)" != 'HTTP 404' ] || continue
    fail "reading a matched file failed: $(status)"
  fi
  grep -Eq '^[[:space:]]*schema[[:space:]]*=' <<<"$content" || continue
  counted="$counted$repo "
  case $owners in
  *" $(lower "${repo%%/*}") "*) kind=own own=$((own + 1)) ;;
  *) kind=external external=$((external + 1)) ;;
  esac
  names="$names$kind $repo"$'\n'
done <<<"$matches"

echo "total=$((own + external)) own=$own external=$external"
if [ "$list" = --list ]; then printf '%s' "$names"; fi
