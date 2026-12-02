#!/bin/sh
# Regenerate the per-file pin (<file>.sha256) for each given Helix source or export.
# Run from anywhere; paths are recorded relative to the repo root.
set -eu
[ $# -gt 0 ] || { echo "usage: tools/pin.sh FILE..." >&2; exit 2; }
root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root"
for f in "$@"; do
  case "$f" in "$root"/*) f=${f#"$root"/} ;; esac
  [ -f "$f" ] || { echo "pin: no such file: $f" >&2; exit 1; }
  sha256sum "$f" > "$f.sha256"
  echo "pinned $f"
done
