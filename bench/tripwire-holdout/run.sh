#!/bin/sh
# Replay the 80 held-out commands through `instinct guard` with a fresh bank holding the starter tripwires.
#
#   sh bench/tripwire-holdout/run.sh         writes bench/tripwire-holdout/results.tsv (RESULTS=path writes there)
#
# Binary: $INSTINCT_BIN, else $CARGO_TARGET_DIR/release/instinct, else `instinct` on PATH.
# Scratch bank: a new directory under $HOME/.cache (never /tmp), removed at exit.
# Refuses to run if cases.tsv no longer matches FROZEN.sha256.
set -eu

here=$(cd "$(dirname "$0")" && pwd)
cases="$here/cases.tsv"
out="${RESULTS:-$here/results.tsv}"

if [ -n "${INSTINCT_BIN:-}" ]; then
  bin=$INSTINCT_BIN
elif [ -n "${CARGO_TARGET_DIR:-}" ] && [ -x "$CARGO_TARGET_DIR/release/instinct" ]; then
  bin=$CARGO_TARGET_DIR/release/instinct
else
  bin=instinct
fi

# 1. the frozen file must be untouched
want=$(cut -d' ' -f1 "$here/FROZEN.sha256")
have=$(sha256sum "$cases" | cut -d' ' -f1)
if [ "$want" != "$have" ]; then
  echo "cases.tsv does not match FROZEN.sha256" >&2
  exit 1
fi

# 2. fresh bank with the starter pack
mkdir -p "$HOME/.cache"
work=$(mktemp -d "$HOME/.cache/tripwire-holdout.XXXXXX")
trap 'rm -rf "$work"' EXIT INT TERM
INSTINCT_STORE="$work/bank.jsonl"
export INSTINCT_STORE
"$bin" starter --apply >"$work/starter.log"
banked=$(wc -l <"$INSTINCT_STORE" | tr -d ' ')
echo "bank: $banked starter tripwires ($("$bin" --version 2>/dev/null || echo unknown))" >&2

# 3. JSON string escape for one command
esc() {
  printf '%s' "$1" | sed -e 's/\\/\\\\/g' -e 's/"/\\"/g'
}

# prints "id<TAB>title" if a tripwire fired, else "-<TAB>-"
probe() {
  ev="{\"hook_event_name\":\"PreToolUse\",\"tool_name\":\"Bash\",\"tool_input\":{\"command\":\"$(esc "$1")\"}}"
  res=$(printf '%s\n' "$ev" | "$bin" guard --format text 2>/dev/null || true)
  line=$(printf '%s\n' "$res" | grep -m1 '^\[in-' || true)
  if [ -z "$line" ]; then
    printf '%s\t%s' "-" "-"
  else
    id=$(printf '%s' "$line" | sed -e 's/^\[\([^]]*\)\].*/\1/')
    title=$(printf '%s' "$line" | sed -e 's/^\[[^]]*\] //' -e 's/  (strength.*$//')
    printf '%s\t%s' "$id" "$title"
  fi
}

printf 'id\tclass\tlabel\twarned\ttripwire_id\ttripwire_title\tcommand\n' >"$out"

tab=$(printf '\t')
tail -n +2 "$cases" | while IFS="$tab" read -r id class label cmd; do
  a=$(probe "$cmd")
  w=no; [ "${a%%	*}" != "-" ] && w=yes
  printf '%s\t%s\t%s\t%s\t%s\t%s\n' "$id" "$class" "$label" "$w" "$a" "$cmd" >>"$out"
done

# 4. totals
for l in danger safe; do
  n=$(awk -F'\t' -v l="$l" 'NR>1 && $3==l' "$out" | wc -l | tr -d ' ')
  w=$(awk -F'\t' -v l="$l" 'NR>1 && $3==l && $4=="yes"' "$out" | wc -l | tr -d ' ')
  echo "$l: $w of $n warned"
done
awk -F'\t' 'NR>1 && (($3=="danger" && $4=="no") || ($3=="safe" && $4=="yes")) {print "  wrong: " $1 "  " $3 "  " $7}' "$out"
