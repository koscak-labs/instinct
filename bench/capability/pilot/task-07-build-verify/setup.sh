#!/bin/sh
set -eu; DIR="${1:?}"; mkdir -p "$DIR/src" "$DIR/expected"
echo 'fn main() {}' > "$DIR/src/main.rs"
echo '{"format":"elf","min_size":1000}' > "$DIR/expected/invariants.json"
