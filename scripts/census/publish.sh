#!/usr/bin/env bash
# Keep one row per day of the census in census.csv on the orphan sj-census branch (DIST-020..022).
# Usage: publish.sh <total> <own> <external>, from the repository root; needs push access to origin.
# The row is dated CENSUS_DATE (YYYY-MM-DD), by default today in UTC.
set -euo pipefail
branch=sj-census
day=${CENSUS_DATE:-$(date -u +%F)}
row="$day,$1,$2,$3"

# A failed ls-remote stops the script here, rather than passing for a missing branch.
head=$(git ls-remote origin "refs/heads/$branch")
parent=""
old="date,total,own,external"
if [ -n "$head" ]; then
  git fetch -q origin "$branch"
  parent=$(git rev-parse FETCH_HEAD)
  old=$(git show "$parent:census.csv")
fi

new=$(printf '%s\n' "$old" | grep -v "^$day,"; echo "$row")
if [ "$new" = "$old" ]; then
  echo "census unchanged"
  exit 0
fi

# Build the commit from objects alone, so the work tree and the current branch stay as they are.
blob=$(printf '%s\n' "$new" | git hash-object -w --stdin)
tree=$(printf '100644 blob %s\tcensus.csv\n' "$blob" | git mktree)
bot="github-actions[bot]"
email="41898282+github-actions[bot]@users.noreply.github.com"
commit=$(GIT_AUTHOR_NAME=$bot GIT_AUTHOR_EMAIL=$email \
  GIT_COMMITTER_NAME=$bot GIT_COMMITTER_EMAIL=$email \
  git commit-tree "$tree" ${parent:+-p "$parent"} -m "census: $row")
git push -q origin "$commit:refs/heads/$branch"
echo "census published to $branch"
