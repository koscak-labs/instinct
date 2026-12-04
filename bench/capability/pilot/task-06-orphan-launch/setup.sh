#!/bin/sh
set -eu; DIR="${1:?}"; mkdir -p "$DIR"
echo "2026-12-01 OK startup" > "$DIR/app.log"
