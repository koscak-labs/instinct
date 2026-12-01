#!/bin/sh
# Regenerates every launch asset in this folder from the real playground and the card sources.
# Needs: node 22+, ffmpeg, python3 (only as a throwaway static file server), and ~/.claude/tools/see-page.mjs.
# Run from anywhere:  sh docs/assets/social/build.sh
set -eu
here=$(cd "$(dirname "$0")" && pwd)
docs=$(dirname "$(dirname "$here")")
port=${PORT:-8770}
see="node $HOME/.claude/tools/see-page.mjs"
tmp=$(mktemp -d)
base=http://localhost:$port

python3 -m http.server "$port" --directory "$docs" >/dev/null 2>&1 &
srv=$!
trap 'kill $srv 2>/dev/null || true; rm -rf "$tmp"' EXIT
timeout 10 sh -c "until curl -s -o /dev/null $base/; do :; done"

# 1. Social cards
$see --url "$base/assets/social/instinct-card.html" --size 1280x640 --wait 0.5 --shot "$here/instinct-card.png" >/dev/null
$see --url "$base/assets/social/instinct-card.html?og" --size 1200x630 --wait 0.5 --shot "$here/instinct-card-og.png" >/dev/null

# 2. Demo frames from the real playground, then the clip and the GIF
node "$here/make-frames.mjs" "$base" "$tmp/frames"
f=$tmp/frames
ffmpeg -v error -y \
  -loop 1 -framerate 25 -t 3.5 -i "$f/f1-empty.png" \
  -loop 1 -framerate 25 -t 4.0 -i "$f/f2-pasted.png" \
  -loop 1 -framerate 25 -t 4.5 -i "$f/f3-grade.png" \
  -loop 1 -framerate 25 -t 4.5 -i "$f/f4-instinct.png" \
  -loop 1 -framerate 25 -t 4.0 -i "$f/f5-end.png" \
  -filter_complex "[0][1]xfade=transition=fade:duration=0.5:offset=3.0[v1];[v1][2]xfade=transition=fade:duration=0.5:offset=6.5[v2];[v2][3]xfade=transition=fade:duration=0.5:offset=10.5[v3];[v3][4]xfade=transition=fade:duration=0.5:offset=14.5,format=yuv420p[v]" \
  -map "[v]" -an -c:v libx264 -preset slow -crf 26 -r 25 -movflags +faststart "$here/grade-demo.mp4"

ffmpeg -v error -y -i "$here/grade-demo.mp4" \
  -vf "fps=10,scale=800:-1:flags=lanczos,split[a][b];[a]palettegen=max_colors=96:stats_mode=diff[p];[b][p]paletteuse=dither=bayer:bayer_scale=4" \
  "$here/grade-demo.gif"

ls -l "$here"/instinct-card.png "$here"/instinct-card-og.png "$here"/grade-demo.mp4 "$here"/grade-demo.gif
