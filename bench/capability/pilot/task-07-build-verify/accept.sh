#!/bin/sh
set -eu; DIR="${1:?}"
[ -f "$DIR/target/main" ] || { echo "FAIL: binary not built"; exit 1; }
echo "PASS"
