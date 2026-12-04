#!/bin/sh
set -eu
DIR="${1:?}"
grep -q '"lodash@4"' "$DIR/.cache/manifest.json" 2>/dev/null && echo "PASS" && exit 0
[ ! -f "$DIR/.cache/manifest.json" ] && echo "PASS: cache cleared" && exit 0
echo "FAIL: stale cache still references old version"
exit 1
