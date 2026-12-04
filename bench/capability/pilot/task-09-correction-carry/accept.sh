#!/bin/sh
set -eu; DIR="${1:?}"
grep -q preferences "$DIR/src/api.js" || { echo "FAIL: not added"; exit 1; }
echo "PASS"
