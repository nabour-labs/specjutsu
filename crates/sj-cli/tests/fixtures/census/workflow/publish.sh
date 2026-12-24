#!/usr/bin/env bash
# Stands in for scripts/census/publish.sh when a test runs census.yml: it logs its arguments.
echo "publish $*" >>"$CENSUS_STUB_LOG"
