#!/bin/bash
# args: label repo path ; prints tsv row
label="$1"; repo="$2"; path="$3"
enc=$(printf '%s' "$path" | jq -sRr '@uri' | sed 's/%2F/\//g')
f=$(mktemp)
for t in 1 2 3; do
  if gh api -H "Accept: application/vnd.github.raw" "repos/$repo/contents/$enc" > "$f" 2>/dev/null; then
    b=$(wc -c < "$f"); l=$(wc -l < "$f")
    bu=$(grep -cE '^\s*([-*+]|[0-9]+[.)])\s' "$f")
    h=$(grep -cE '^#{1,6}\s' "$f")
    printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "$label" "$repo" "$path" "$b" "$l" "$bu" "$h"
    rm -f "$f"; exit 0
  fi
  sleep 3
done
rm -f "$f"; echo "$label $repo $path fail" >> fetch_errors.log
