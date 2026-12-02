#!/bin/sh
# Renders docs/assets/social/scan-demo.mp4 (1280x720, 25 s) from docs/assets/readme/scan.svg.
# Needs: node 22+, ffmpeg, and ~/.claude/tools/see-page.mjs. No server: frames are file:// pages.
# Run after: sh tools/make-scan-demo.sh && node docs/assets/readme/make-scan-demo-svg.mjs
set -eu
here=$(cd "$(dirname "$0")" && pwd)
see="node $HOME/.claude/tools/see-page.mjs"
fps=6
secs=25
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

node "$here/make-scan-frames.mjs" "$tmp" "$fps" "$secs" >/dev/null
n=0
for page in "$tmp"/f*.html; do
  png=${page%.html}.png
  $see --url "file://$page" --size 1280x720 --shot "$png" >/dev/null &
  n=$((n + 1))
  if [ $((n % 6)) -eq 0 ]; then wait; fi
done
wait

# the last frame holds for 2 more seconds
last=$(ls "$tmp"/f*.png | tail -n 1)
ffmpeg -v error -y -framerate "$fps" -i "$tmp/f%04d.png" -loop 1 -t 2 -framerate "$fps" -i "$last" \
  -filter_complex "[0][1]concat=n=2:v=1:a=0,fps=25,format=yuv420p[v]" -map "[v]" \
  -c:v libx264 -preset slow -crf 24 -movflags +faststart "$here/scan-demo.mp4"
ls -l "$here/scan-demo.mp4"
