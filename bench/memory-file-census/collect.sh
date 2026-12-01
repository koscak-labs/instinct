#!/bin/bash
# usage: collect.sh label query
label="$1"; q="$2"; out="list_$label.tsv"; : > "$out"
for p in 1 2 3 4 5 6 7 8 9 10; do
  for try in 1 2 3 4 5 6; do
    resp=$(gh api -i -X GET search/code -f q="$q" -f per_page=100 -f page=$p 2>&1)
    code=$(echo "$resp" | head -1 | grep -o ' [0-9][0-9][0-9]' | head -1 | tr -d ' ')
    if [ "$code" = "200" ]; then break; fi
    if [ "$code" = "403" ] || [ "$code" = "429" ]; then sleep 65; continue; fi
    echo "$label p$p code=$code" >> errors.log; break
  done
  body=$(echo "$resp" | sed -n '/^\r\?$/,$p' | tail -n +2)
  n=$(echo "$body" | jq -r '.items|length' 2>/dev/null)
  [ -z "$n" ] || [ "$n" = "null" ] && { echo "$label p$p no items code=$code" >> errors.log; break; }
  echo "$body" | jq -r '.items[]|select(.repository.fork==false)|[.repository.full_name,.path,.repository.default_branch // ""]|@tsv' >> "$out"
  [ "$n" -lt 100 ] && break
  sleep 7
done
sort -u "$out" -o "$out"; echo "$label $(wc -l < $out)" >> collected.log
