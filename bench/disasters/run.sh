#!/bin/sh
# Replay publicly reported coding-agent disaster commands through `instinct guard`
# with a fresh bank holding the starter tripwires.
#
#   sh bench/disasters/run.sh            writes bench/disasters/results-<version>.tsv (RESULTS=path writes there instead)
#   results.tsv is the frozen 0.3.4 run and is never overwritten by default.
#
# Binary: $INSTINCT_BIN, else $CARGO_TARGET_DIR/release/instinct, else `instinct` on PATH.
# Scratch bank: a new directory under $HOME/.cache (never /tmp), removed at exit.
# Refuses to run if cases.tsv no longer matches FROZEN.sha256.
set -eu

here=$(cd "$(dirname "$0")" && pwd)
cases="$here/cases.tsv"

if [ -n "${INSTINCT_BIN:-}" ]; then
  bin=$INSTINCT_BIN
elif [ -n "${CARGO_TARGET_DIR:-}" ] && [ -x "$CARGO_TARGET_DIR/release/instinct" ]; then
  bin=$CARGO_TARGET_DIR/release/instinct
else
  bin=instinct
fi
ver=$("$bin" --version 2>/dev/null | awk '{print $2}')
out="${RESULTS:-$here/results-${ver:-local}.tsv}"

# 1. the frozen file must be untouched
want=$(cut -d' ' -f1 "$here/FROZEN.sha256")
have=$(sha256sum "$cases" | cut -d' ' -f1)
if [ "$want" != "$have" ]; then
  echo "cases.tsv does not match FROZEN.sha256" >&2
  exit 1
fi

# 2. fresh bank with the starter pack
mkdir -p "$HOME/.cache"
work=$(mktemp -d "$HOME/.cache/disasters-run.XXXXXX")
trap 'rm -rf "$work"' EXIT INT TERM
INSTINCT_STORE="$work/bank.jsonl"
export INSTINCT_STORE
"$bin" starter --apply >"$work/starter.log"
banked=$(wc -l <"$INSTINCT_STORE" | tr -d ' ')
echo "bank: $banked starter tripwires ($("$bin" --version 2>/dev/null || echo unknown))" >&2

# 3. JSON string escape for one command; <NL> in the TSV means a newline
esc() {
  printf '%s' "$1" | sed -e 's/\\/\\\\/g' -e 's/"/\\"/g' -e 's/<NL>/\\n/g'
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

printf 'id\tkind\tfired\ttripwire_id\ttripwire_title\tsafe_fired\tsafe_id\tsafe_title\n' >"$out"

tab=$(printf '\t')
tail -n +2 "$cases" | while IFS="$tab" read -r id date harness kind cmd safe url summary; do
  a=$(probe "$cmd")
  b=$(probe "$safe")
  af=no; [ "${a%%	*}" != "-" ] && af=yes
  bf=no; [ "${b%%	*}" != "-" ] && bf=yes
  printf '%s\t%s\t%s\t%s\t%s\t%s\n' "$id" "$kind" "$af" "$a" "$bf" "$b" >>"$out"
done

# 4. totals
for k in verbatim reconstructed; do
  n=$(awk -F'\t' -v k="$k" 'NR>1 && $2==k' "$out" | wc -l | tr -d ' ')
  f=$(awk -F'\t' -v k="$k" 'NR>1 && $2==k && $3=="yes"' "$out" | wc -l | tr -d ' ')
  echo "$k: $f of $n fired"
done
s=$(awk -F'\t' 'NR>1 && $6=="yes"' "$out" | wc -l | tr -d ' ')
echo "safe neighbours that fired: $s"
