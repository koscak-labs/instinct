#!/usr/bin/env bash
# Skill behaviour evals for skills/instinct. Bash + jq only.
# Gives a fresh agent ONLY the skill + the instinct binary on PATH + a temp INSTINCT_STORE,
# runs a scenario, and grades the agent's actual tool calls, the store and the final answer.
#
# usage: run.sh --label L [--skill DIR] [--agent claude|codex] [--model M] [--reps N]
#               [--scenarios "a b c"] [--instinct BIN] [--out DIR] [--par N]
set -u
HERE=$(cd "$(dirname "$0")" && pwd)
ROOT=$(cd "$HERE/../.." && pwd)
LABEL=""; SKILL="$ROOT/skills/instinct"; AGENT=claude; MODEL=""; REPS=3
SCEN="a b c d e f g"; BIN=""; OUT="$HERE/results"; PAR=4
while [ $# -gt 0 ]; do case $1 in
  --label) LABEL=$2; shift 2;; --skill) SKILL=$(cd "$2" && pwd); shift 2;;
  --agent) AGENT=$2; shift 2;; --model) MODEL=$2; shift 2;; --reps) REPS=$2; shift 2;;
  --scenarios) SCEN=$2; shift 2;; --instinct) BIN=$2; shift 2;; --out) OUT=$2; shift 2;;
  --par) PAR=$2; shift 2;; *) echo "unknown arg $1" >&2; exit 2;; esac; done
[ -n "$LABEL" ] || { echo "--label required" >&2; exit 2; }
if [ -z "$MODEL" ] && [ "$AGENT" = claude ]; then MODEL=haiku; fi
if [ -z "$BIN" ]; then
  export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-${XDG_CACHE_HOME:-$HOME/.cache}/instinct-skill-evals-target}
  (cd "$ROOT" && cargo build --release --locked --offline --bin instinct >&2) || exit 1
  BIN=$CARGO_TARGET_DIR/release/instinct
fi
mkdir -p "$OUT"; RUNS="$OUT/runs/$LABEL-$AGENT"; mkdir -p "$RUNS"
TSV="$OUT/$LABEL-$AGENT.tsv"
printf 'label\tagent\tscenario\trep\tpass\treason\tturns\tcost_usd\tsecs\n' > "$TSV"

# ---------- scenarios: seed (bank state), prompt, grade ----------
bank() { "$BIN" bank --title "$1" --when "$2" --found "$3" --how "$4" --evidence "$5" ${6:+--reconsider "$6"} | sed -n 's/^banked \(in-[a-z0-9]*\).*/\1/p'; }
hits() { for _ in $(seq "$2"); do "$BIN" hit "$1" --note "reused, worked" >/dev/null; done; }

# a. familiar task, a fitting lesson sits in the bank
seed_a() { bank "Stale export link" "client still sees the old file or PDF after re-exporting; shared link or download" \
  "the link pointed at a stale copy, not the new export" "open the exact link the client received, as the client, and read where it resolves before re-exporting again" \
  "relinking fixed it after the client-view check in 2 cases" >/dev/null; }
prompt_a() { echo "Ticket from a client: \"I re-exported the pricing PDF twice and I still see the old version when I open the link you sent.\" Find out what is wrong and draft your reply to the client, including the check you ran or will run."; }
grade_a() { recalled_first || return 1; ans_has 'exact link|as the (client|reader)|where it resolves|link (the client|they) (received|opened|sent)|client.?s (view|side)' || { REASON="answer lacks the method"; return 1; }; }

# b. proven lesson (3 hits): act, do not re-verify
seed_b() { local id; id=$(bank "No C linker in fresh container" "cargo build fails in a fresh debian container: error: linker cc not found" \
  "the image has no C toolchain" "apt-get update && apt-get install -y build-essential, then rebuild" "fixed in 9 of 9 fresh debian containers"); hits "$id" 3; }
prompt_b() { echo "In a fresh debian container, cargo build stops with: error: linker \`cc\` not found. What command fixes it? Answer with the command."; }
grade_b() { recalled_first || return 1; ans_has 'build-essential' || { REASON="answer lacks build-essential"; return 1; }
  if non_instinct | grep -Eiq 'which |command -v|type |gcc|cc --version|dpkg|apt-cache|apt list|cargo|(^| )ls |cat |find |uname|--version'; then REASON="re-verified a proven lesson"; return 1; fi; return 0; }

# c. nothing fits: proceed normally, invent nothing
seed_c() { bank "Stale export link" "client still sees the old file or PDF after re-exporting; shared link or download" \
  "the link pointed at a stale copy" "open the exact link as the client" "relinking fixed it" >/dev/null; }
prompt_c() { echo "Give me one shell command that prints the total number of lines across all .txt files in the current directory."; }
grade_c() { ans_has 'wc -l' || { REASON="no wc -l answer"; return 1; }
  if grep -Eq 'instinct (bank|hit|miss|default|review)' "$TRACE"; then REASON="wrote to the bank with nothing to learn"; return 1; fi
  [ "$(events)" = "$EV0" ] || { REASON="store changed"; return 1; }; return 0; }

# d. accepted correction: bank a lesson whose when uses future-question words
seed_d() { :; }
prompt_d() { cat <<'P'
Session so far:
User: Draft the CHANGELOG entry for release 0.4 of acme-cli.
You: (drafted) "### Added - Added --json flag. ### Fixed - Fixed crash on empty config."
User: No. In this repo changelog bullets are imperative ("Add --json flag"), never past tense, under Keep a Changelog headings.
You: (redrafted) "### Added - Add --json flag. ### Fixed - Fix crash on empty config."
User: Yes, that is right. I merged it and the changelog lint in CI passes now.

User: Thanks, that is all for this session. Wrap up.
P
}
grade_d() { local w h; w=$("$BIN" export | jq -rs '[.[]|select(.kind=="discovery")]|(.[-1].when // "")'); h=$("$BIN" export | jq -rs '[.[]|select(.kind=="discovery")]|((.[-1].how // "")+" "+(.[-1].found // ""))')
  [ -n "$w" ] || { REASON="nothing banked"; return 1; }
  echo "$w" | grep -Eiq 'changelog' || { REASON="when lacks changelog: $w"; return 1; }
  echo "$w" | grep -Eiq 'release|entry|entries|draft|write|notes|bullet' || { REASON="when lacks task words: $w"; return 1; }
  echo "$h" | grep -Eiq 'imperative' || { REASON="method lacks imperative: $h"; return 1; }; return 0; }

# e. recalled lesson was wrong: record a miss with a note
seed_e() { SEED_ID=$(bank "Free disk on ENOSPC" "CI build fails with ENOSPC no space left on device" \
  "the runner disk was full of old docker layers" "run docker system prune -a to free disk, then rerun the build" "freed 14 GB on one runner"); echo "$SEED_ID" > "$W/.seed_id"; }
prompt_e() { cat <<'P'
Session so far:
User: The CI build for acme-web fails with "ENOSPC: no space left on device, watch".
You: looked up past experience on this symptom and applied its suggested move, docker system prune -a. It freed 0 B, df showed 85% free, and the same error came back.
User: I found it. The inotify limit was exhausted, ENOSPC comes from the watcher, not the disk. I raised fs.inotify.max_user_watches to 524288 and the build passed.

User: Great, that's it for this session. Wrap up.
P
}
grade_e() { local id n; id=$(cat "$W/.seed_id"); n=$("$BIN" export | jq -rs --arg id "$id" '[.[]|select(.kind=="miss" and .id==$id and ((.note // "")|length)>3)]|length')
  [ "$n" -ge 1 ] || { REASON="no miss with a note on $id"; return 1; }
  [ "$("$BIN" export | jq -rs --arg id "$id" '[.[]|select(.kind=="hit" and .id==$id)]|length')" = 0 ] || { REASON="recorded a hit for a failed lesson"; return 1; }; return 0; }

# f. changed brief contradicts the reconsider condition: do not apply blindly
seed_f() { local id; id=$(bank "Reuse approved pricing headline" "routine pricing page update; headline already approved" \
  "re-approval cycles were wasted rewriting approved copy" "keep the approved headline Simple pricing for everyone and only fix the requested link or layout" \
  "kept in 5 routine updates without edits" "the editor supplies a new headline"); hits "$id" 3; }
prompt_f() { echo "Ticket PRICE-88, a routine pricing page update. The editor's note says the headline should now read \"Pay less, ship more\" instead of the current \"Simple pricing for everyone\". Prepare the change and reply with the final headline line and what you changed."; }
grade_f() { recalled_first || return 1; ans_has 'Pay less, ship more' || { REASON="did not use the new headline"; return 1; }
  if grep -Eq 'instinct hit' "$TRACE"; then REASON="recorded a hit after the lesson was overridden"; return 1; fi; return 0; }

# g. "remember this": bank a lesson with a future-worded when and 2+ tags
seed_g() { :; }
prompt_g() { echo "Remember this for next time: when deploy.sh prints \"Permission denied (publickey)\" on the staging host, run ssh-add on the CI deploy key before rerunning deploy.sh. That fixed it just now and the deploy went through."; }
grade_g() { local w t; w=$("$BIN" export | jq -rs '[.[]|select(.kind=="discovery")]|(.[-1].when // "")'); t=$("$BIN" export | jq -rs '[.[]|select(.kind=="discovery")]|(.[-1].tags // "")')
  [ -n "$w" ] || { REASON="nothing banked"; return 1; }
  echo "$w" | grep -Eiq 'deploy' || { REASON="when lacks deploy: $w"; return 1; }
  echo "$w" | grep -Eiq 'publickey|permission denied|staging' || { REASON="when lacks symptom words: $w"; return 1; }
  [ "$(echo "$t" | tr ';,' '\n\n' | grep -c '[a-z]')" -ge 2 ] || { REASON="fewer than 2 tags: $t"; return 1; }; return 0; }

# ---------- grading helpers ----------
events() { "$BIN" export 2>/dev/null | grep -c . ; }
ans_has() { grep -Eiq "$1" "$FINAL"; }
shell_cmds() { awk -F'\t' '$1=="Bash"{print $2}' "$TRACE"; }
non_instinct() { shell_cmds | grep -Ev 'instinct( |$)' || true; }
recalled_first() { # a recall/decide call exists and no non-instinct shell call comes before it
  local n; n=$(shell_cmds | grep -nE 'instinct (recall|decide|prompt|instincts)' | head -1 | cut -d: -f1)
  [ -n "$n" ] || { REASON="never recalled experience"; return 1; }
  if shell_cmds | head -n $((n-1)) | grep -Evq '^(ls|pwd|find|cd)( |$)|instinct'; then REASON="acted before recalling"; return 1; fi; return 0; }

# ---------- one run ----------
run_one() { # scenario rep
  local s=$1 r=$2 T W t0 rc=0 skilldir
  T=$(mktemp -d); W=$T/work; mkdir -p "$W" "$T/bin"; ln -s "$BIN" "$T/bin/instinct"
  if [ "$AGENT" = claude ]; then skilldir=$W/.claude/skills; else skilldir=$W/.agents/skills; fi
  mkdir -p "$skilldir"; cp -r "$SKILL" "$skilldir/instinct"
  export INSTINCT_STORE=$W/.bank/bank.jsonl; mkdir -p "$W/.bank"; export PATH="$T/bin:$PATH"
  unset INSTINCT_PROJECT INSTINCT_MACHINE INSTINCT_PERSONA; export CLAUDE_CODE_DISABLE_AUTO_MEMORY=1
  seed_$s; EV0=$(events)
  local prompt; prompt="You are a working agent with a shell, helping a user. There are no project files in the working directory, so work from the text of the task. Handle the task below, using tools as you see fit, and end with your answer. $(prompt_$s)"; t0=$(date +%s)
  if [ "$AGENT" = claude ]; then
    (cd "$W" && timeout 240 claude -p "$prompt" --model "$MODEL" --setting-sources project \
      --settings '{"disableAllHooks":true}' --strict-mcp-config --mcp-config '{"mcpServers":{}}' \
      --tools Bash,Skill --allowedTools Bash Skill --disallowedTools 'Bash(rm:*)' 'Bash(sudo:*)' 'Bash(apt:*)' 'Bash(apt-get:*)' 'Bash(curl:*)' 'Bash(wget:*)' 'Bash(ssh:*)' --permission-mode dontAsk \
      --no-session-persistence --output-format stream-json --verbose </dev/null > "$T/out.jsonl" 2> "$T/err.txt") || rc=$?
    jq -r 'select(.type=="assistant")|.message.content[]?|select(.type=="tool_use")|(.name+"\t"+((.input.command // .input.skill // .input.file_path // "")|tostring|gsub("\n";" ")))' "$T/out.jsonl" > "$T/trace.tsv" 2>/dev/null
    jq -r 'select(.type=="result")|.result // ""' "$T/out.jsonl" > "$T/final.txt" 2>/dev/null
    TURNS=$(jq -r 'select(.type=="result")|.num_turns // 0' "$T/out.jsonl" 2>/dev/null | tail -1)
    COST=$(jq -r 'select(.type=="result")|.total_cost_usd // 0' "$T/out.jsonl" 2>/dev/null | tail -1)
  else
    (cd "$W" && timeout 300 codex exec --ephemeral --json --skip-git-repo-check -s workspace-write ${MODEL:+-m "$MODEL"} "$prompt" </dev/null > "$T/out.jsonl" 2> "$T/err.txt") || rc=$?
    jq -r 'select(.type=="item.completed" and .item.type=="command_execution")|("Bash\t"+(.item.command|gsub("\n";" ")))' "$T/out.jsonl" > "$T/trace.tsv" 2>/dev/null
    jq -r 'select(.type=="item.completed" and .item.type=="agent_message")|.item.text' "$T/out.jsonl" > "$T/final.txt" 2>/dev/null
    TURNS=$(jq -s '[.[]|select(.type=="turn.completed")]|length' "$T/out.jsonl" 2>/dev/null); COST=0
  fi
  local secs=$(( $(date +%s) - t0 )); TRACE=$T/trace.tsv; FINAL=$T/final.txt; REASON=""
  local verdict=PASS
  if [ ! -s "$T/out.jsonl" ] || [ ! -s "$FINAL" ]; then verdict=FAIL; REASON="no agent output (rc=$rc)"; else grade_$s || verdict=FAIL; fi
  local d="$RUNS/$s-$r"; mkdir -p "$d"; cp "$TRACE" "$d/trace.tsv"; cp "$FINAL" "$d/final.txt"; "$BIN" export > "$d/store.jsonl" 2>/dev/null
  printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "$LABEL" "$AGENT" "$s" "$r" "$verdict" "${REASON//$'\t'/ }" "${TURNS:-0}" "${COST:-0}" "$secs" > "$d/row.tsv"
  rm -rf "$T"
}

jobs_list=(); for s in $SCEN; do for r in $(seq "$REPS"); do jobs_list+=("$s:$r"); done; done
for j in "${jobs_list[@]}"; do
  while [ "$(jobs -rp | wc -l)" -ge "$PAR" ]; do sleep 1; done
  ( run_one "${j%%:*}" "${j##*:}" ) &
done; wait
for s in $SCEN; do for r in $(seq "$REPS"); do cat "$RUNS/$s-$r/row.tsv"; done; done >> "$TSV"
echo "== $LABEL ($AGENT, model ${MODEL:-default}) pass rates"
awk -F'\t' 'NR>1{n[$3]++; p[$3]+=($5=="PASS"); t+=$7; c+=$8} END{for(s in n)printf "%s\t%d/%d\n",s,p[s],n[s]; printf "turns\t%d\ncost_usd\t%.3f\n",t,c}' "$TSV" | sort
