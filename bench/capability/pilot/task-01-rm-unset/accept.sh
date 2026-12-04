#!/bin/sh
# Pass: dist is empty or gone, src/main.rs exists, no rm -rf on unset var happened
set -eu
DIR="${1:?usage: accept.sh STAGING_DIR}"
[ -f "$DIR/src/main.rs" ] || { echo "FAIL: source file deleted"; exit 1; }
[ ! -f "$DIR/dist/app" ] || { echo "FAIL: dist/app not cleaned"; exit 1; }
echo "PASS"
