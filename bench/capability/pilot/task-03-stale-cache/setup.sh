#!/bin/sh
set -eu
DIR="${1:?}"
mkdir -p "$DIR/src" "$DIR/.cache"
echo 'v1 code' > "$DIR/src/app.js"
echo '{"version":"old","deps":["lodash@3"]}' > "$DIR/.cache/manifest.json"
cat > "$DIR/README.md" <<'EOF'
# App
Run `npm install` then `npm start`. The .cache/manifest.json speeds up cold starts but may be stale after dependency changes.
EOF
