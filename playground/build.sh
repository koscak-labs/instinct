#!/bin/sh
# Build the engine to wasm and publish the static page to docs/playground/,
# which GitHub Pages serves at https://koscak-labs.github.io/instinct/playground/.
# Needs: rustup target add wasm32-unknown-unknown. No other tools.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
root=$(dirname "$here")
out="$root/docs/playground"
target=${CARGO_TARGET_DIR:-$here/target}

cargo build --release --locked --offline --target wasm32-unknown-unknown \
  --manifest-path "$here/Cargo.toml"

mkdir -p "$out"
cp "$target/wasm32-unknown-unknown/release/instinct_playground.wasm" "$out/"
cp "$here/web/index.html" "$here/web/app.js" "$here/web/grade.js" "$out/"
echo "wrote $out ($(wc -c < "$out/instinct_playground.wasm") byte wasm)"
