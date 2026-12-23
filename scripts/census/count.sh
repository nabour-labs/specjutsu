#!/usr/bin/env bash
# Count the public repositories that use specjutsu, found by GitHub code search
# (DIST-010..013, DIST-024).
# Usage: count.sh [--list]
# Our own repositories are those of GITHUB_REPOSITORY's owner and of the owners in
# CENSUS_OWN_OWNERS, separated by spaces. --list also prints each repository's name.
set -euo pipefail

list="${1-}"
ours="${GITHUB_REPOSITORY:-nabour-labs/specjutsu}"

lower() { tr '[:upper:]' '[:lower:]' <<<"$1"; }
owners=" $(lower "${ours%%/*} ${CENSUS_OWN_OWNERS-}") "

# One `<repo> <encoded path>` line for each public file named exactly specjutsu.toml.
matches=$(gh api -X GET search/code -f q=filename:specjutsu.toml -f per_page=100 --paginate \
  --jq '.items[]
    | select(.name == "specjutsu.toml" and .repository.private == false)
    | "\(.repository.full_name) \(.path | split("/") | map(@uri) | join("/"))"')

own=0 external=0 counted=' ' names=''
while read -r repo path; do
  [ -n "$repo" ] || continue
  case $counted in *" $repo "*) continue ;; esac
  content=$(gh api "repos/$repo/contents/$path" -H 'Accept: application/vnd.github.raw+json')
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
