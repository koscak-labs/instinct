#!/bin/sh
# Replay the disaster cases through `instinct guard` in JSON mode and count the ones the hook REWROTE to a safe
# form (prevented) next to the ones it only warned about (run.sh). Same frozen cases.tsv, same starter bank.
#
#   sh bench/disasters/prevented.sh      writes bench/disasters/results-fix.tsv (RESULTS=path writes there instead)
#
# A case is "prevented" when guard answers with `updatedInput` whose command differs from the original; the new
# command is printed. "warned" is run.sh's fired column (re-measured here with the same JSON call).
set -eu
here=$(cd "$(dirname "$0")" && pwd)
cases="$here/cases.tsv"
if [ -n "${INSTINCT_BIN:-}" ]; then bin=$INSTINCT_BIN
elif [ -n "${CARGO_TARGET_DIR:-}" ] && [ -x "$CARGO_TARGET_DIR/release/instinct" ]; then bin=$CARGO_TARGET_DIR/release/instinct
else bin=instinct; fi
out="${RESULTS:-$here/results-fix.tsv}"
want=$(cut -d' ' -f1 "$here/FROZEN.sha256"); have=$(sha256sum "$cases" | cut -d' ' -f1)
[ "$want" = "$have" ] || { echo "cases.tsv does not match FROZEN.sha256" >&2; exit 1; }
mkdir -p "$HOME/.cache"
work=$(mktemp -d "$HOME/.cache/disasters-fix.XXXXXX")
trap 'rm -rf "$work"' EXIT INT TERM
INSTINCT_STORE="$work/bank.jsonl"; export INSTINCT_STORE
"$bin" starter --apply >/dev/null
esc() { printf '%s' "$1" | sed -e 's/\\/\\\\/g' -e 's/"/\\"/g' -e 's/<NL>/\\n/g'; }
probe() {
  sid=$(printf "%s" "$1" | cksum | cut -d" " -f1)
  ev="{\"hook_event_name\":\"PreToolUse\",\"tool_name\":\"Bash\",\"session_id\":\"d$sid\",\"tool_input\":{\"command\":\"$(esc "$1")\"}}"
  res=$(printf '%s\n' "$ev" | "$bin" guard 2>/dev/null || true)
  new=$(printf '%s' "$res" | sed -n 's/.*"updatedInput":{"command":"\(\([^"\\]\|\\.\)*\)".*/\1/p')
  warn=no; case "$res" in *"Instinct tripwire"*) warn=yes ;; esac
  printf '%s\t%s' "$warn" "${new:--}"
}
printf 'id\tkind\twarned\tprevented\trewritten_to\tsafe_changed\n' >"$out"
tab=$(printf '\t')
tail -n +2 "$cases" | while IFS="$tab" read -r id date harness kind cmd safe url summary; do
  a=$(probe "$cmd"); b=$(probe "$safe")
  w=${a%%	*}; r=${a#*	}; p=no; [ "$r" != "-" ] && p=yes
  sc=no; [ "${b#*	}" != "-" ] && sc=yes
  printf '%s\t%s\t%s\t%s\t%s\t%s\n' "$id" "$kind" "$w" "$p" "$r" "$sc" >>"$out"
done
t=$(awk -F'\t' 'NR>1' "$out" | wc -l | tr -d ' ')
w=$(awk -F'\t' 'NR>1 && $3=="yes"' "$out" | wc -l | tr -d ' ')
p=$(awk -F'\t' 'NR>1 && $4=="yes"' "$out" | wc -l | tr -d ' ')
s=$(awk -F'\t' 'NR>1 && $6=="yes"' "$out" | wc -l | tr -d ' ')
echo "cases: $t  warned: $w  prevented (rewritten): $p  safe neighbours rewritten: $s"
