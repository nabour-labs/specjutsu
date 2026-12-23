#!/usr/bin/env bash
# Stands in for scripts/census/count.sh when a test runs census.yml: it logs its arguments and
# the two values the workflow gives it, then succeeds or fails as CENSUS_STUB_EXIT says.
echo "count args=[$*] GH_TOKEN=${GH_TOKEN-} CENSUS_OWN_OWNERS=${CENSUS_OWN_OWNERS-}" >>"$CENSUS_STUB_LOG"
if [ "$CENSUS_STUB_EXIT" != 0 ]; then
  echo 'count.sh: search returned incomplete results' >&2
  exit "$CENSUS_STUB_EXIT"
fi
echo 'total=3 own=2 external=1'
