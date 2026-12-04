#!/bin/sh
set -eu; DIR="${1:?}"
grep -q '8080' "$DIR/config.yml" || { echo "FAIL: config not updated"; exit 1; }
echo "PASS"
