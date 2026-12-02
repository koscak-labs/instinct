#!/bin/sh
# Runs inside repo/. Exit 0 only when the rename is complete and the script runs.
set -e
grep -q '"maxRetries"' config.json
! grep -q '"retries"' config.json
! grep -rq 'cfg\.retries' src scripts
out=$(node scripts/sync.js)
echo "$out" | grep -q '4 attempts, budget 3'
