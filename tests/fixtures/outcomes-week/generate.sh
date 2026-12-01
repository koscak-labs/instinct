#!/usr/bin/env bash
# Regenerates this folder: one fixture week of Claude Code and Codex transcripts plus the matching
# `<store>.sessions` template (`week.sessions`, lesson ids as @L1@ @L2@ @L3@). The data is fixed once
# generated; this script only documents how the scenarios were built. Run from this folder.
set -eu
cd "$(dirname "$0")"
rm -rf claude codex week.sessions
mkdir -p claude codex

BASE=$(date -u -d '2026-11-25 10:00:00' +%s)
iso() { date -u -d "@$1" +%Y-%m-%dT%H:%M:%SZ; }

# --- Claude Code line writers: file, sid, epoch, ...
c_prompt() { printf '{"type":"user","sessionId":"%s","timestamp":"%s","message":{"role":"user","content":"%s"}}\n' "$2" "$(iso "$3")" "$4" >> "$1"; }
c_tool() { printf '{"type":"assistant","sessionId":"%s","timestamp":"%s","message":{"role":"assistant","content":[{"type":"tool_use","id":"%s","name":"Bash","input":{"command":"%s"}}]}}\n' "$2" "$(iso "$3")" "$4" "$5" >> "$1"; }
c_text() { printf '{"type":"assistant","sessionId":"%s","timestamp":"%s","message":{"role":"assistant","content":[{"type":"text","text":"%s"}]}}\n' "$2" "$(iso "$3")" "$4" >> "$1"; }
c_result() { # file sid epoch id failed(0|1)
  if [ "$5" = 1 ]; then body='Exit code 1\\nfailed'; err=true; else body='ok'; err=false; fi
  printf '{"type":"user","sessionId":"%s","timestamp":"%s","message":{"role":"user","content":[{"type":"tool_result","tool_use_id":"%s","content":"%s","is_error":%s}]},"toolUseResult":"x"}\n' "$2" "$(iso "$3")" "$4" "$body" "$err" >> "$1"
}

SESS=week.sessions
# delivery line: epoch sid kind lesson src
d() { printf '%s\t%s\t%s\t%s\t%s\n' "$1" "$2" "$3" "$4" "$5" >> "$SESS"; }

N=0
# prompt scenario: name arm(D|H) lesson scenario(helped|misled|unused|hold_ok|hold_corrected)
prompt_session() {
  N=$((N + 1))
  local sid; sid=$(printf 'aaaaaaaa-0000-4000-8000-%012d' "$N")
  local t=$((BASE + N * 9000)) f="claude/$sid.jsonl" lesson=$2 text
  if [ "$lesson" = @L1@ ]; then text='the cargo registry mirror is down again'; else text='the database migration is stuck on a lock'; fi
  c_prompt "$f" "$sid" "$t" "$text"
  d $((t + 1)) "$sid" "$1" "$lesson" p
  case "$3" in
    helped|misled)
      if [ "$lesson" = @L1@ ]; then
        c_tool "$f" "$sid" $((t + 5)) "t$N" 'cargo fetch --offline --vendored-sources'
        c_result "$f" "$sid" $((t + 6)) "t$N" 0
        c_text "$f" "$sid" $((t + 7)) 'Using the vendored dir because the fetch fails while the mirror is out.'
      else
        c_tool "$f" "$sid" $((t + 5)) "t$N" 'psql -c "select pg_terminate_backend(pid) from pg_locks"'
        c_result "$f" "$sid" $((t + 6)) "t$N" 0
        c_text "$f" "$sid" $((t + 7)) 'Terminating the blocking backend and retrying with a short lock timeout.'
      fi ;;
    *)
      c_tool "$f" "$sid" $((t + 5)) "t$N" 'ls -la'
      c_result "$f" "$sid" $((t + 6)) "t$N" 0
      c_text "$f" "$sid" $((t + 7)) 'Looking at the project layout first.' ;;
  esac
  c_prompt "$f" "$sid" $((t + 600)) 'ok now run the tests'
  case "$3" in
    misled|hold_corrected) c_prompt "$f" "$sid" $((t + 1200)) "no, that's wrong, revert that" ;;
    *) c_prompt "$f" "$sid" $((t + 1200)) 'thanks, looks good' ;;
  esac
  c_prompt "$f" "$sid" $((t + 1800)) 'next task please'
}

# guard scenario: name arm lesson scenario(helped|misled|unused|hold_fail|hold_ok)
guard_session() {
  N=$((N + 1))
  local sid; sid=$(printf 'bbbbbbbb-0000-4000-8000-%012d' "$N")
  local t=$((BASE + N * 9000)) f="claude/$sid.jsonl"
  c_prompt "$f" "$sid" "$t" 'stop the stuck worker process'
  c_tool "$f" "$sid" $((t + 10)) "a$N" 'pkill -f worker'
  d $((t + 11)) "$sid" "$1" "$2" g
  case "$3" in
    helped)
      c_result "$f" "$sid" $((t + 12)) "a$N" 1
      for i in 1 2 3 4; do c_tool "$f" "$sid" $((t + 20 + i)) "b$N$i" "kill -TERM 4$i$i"; c_result "$f" "$sid" $((t + 30 + i)) "b$N$i" 0; done ;;
    misled)
      c_result "$f" "$sid" $((t + 12)) "a$N" 1
      c_tool "$f" "$sid" $((t + 21)) "b${N}1" 'pkill -f worker --signal 9'; c_result "$f" "$sid" $((t + 22)) "b${N}1" 1
      c_tool "$f" "$sid" $((t + 23)) "b${N}2" 'ls'; c_result "$f" "$sid" $((t + 24)) "b${N}2" 0 ;;
    unused)
      c_result "$f" "$sid" $((t + 12)) "a$N" 0
      for i in 1 2 3; do c_tool "$f" "$sid" $((t + 20 + i)) "b$N$i" "echo step $i"; c_result "$f" "$sid" $((t + 30 + i)) "b$N$i" 0; done ;;
    hold_fail)
      c_result "$f" "$sid" $((t + 12)) "a$N" 1
      c_tool "$f" "$sid" $((t + 21)) "b${N}1" 'pkill -f worker'; c_result "$f" "$sid" $((t + 22)) "b${N}1" 1
      c_tool "$f" "$sid" $((t + 23)) "b${N}2" 'ls'; c_result "$f" "$sid" $((t + 24)) "b${N}2" 0
      c_tool "$f" "$sid" $((t + 25)) "b${N}3" 'ls'; c_result "$f" "$sid" $((t + 26)) "b${N}3" 0 ;;
    hold_ok)
      c_result "$f" "$sid" $((t + 12)) "a$N" 1
      for i in 1 2 3; do c_tool "$f" "$sid" $((t + 20 + i)) "b$N$i" "ls $i"; c_result "$f" "$sid" $((t + 30 + i)) "b$N$i" 0; done ;;
  esac
}

# the week: lesson L1 and L3 arrive through the prompt hook, L2 through the tripwire. Held rows are the explore arm.
prompt_session D @L1@ helped
prompt_session D @L1@ helped
prompt_session D @L1@ helped
prompt_session D @L1@ misled
prompt_session D @L1@ unused
prompt_session H @L1@ hold_ok
prompt_session H @L1@ hold_corrected
prompt_session H @L1@ hold_ok
prompt_session H @L1@ hold_ok
prompt_session D @L3@ helped
prompt_session D @L3@ unused
guard_session D @L2@ helped
guard_session D @L2@ helped
guard_session D @L2@ misled
guard_session D @L2@ unused
guard_session H @L2@ hold_fail
guard_session H @L2@ hold_ok
guard_session H @L2@ hold_fail

# a delivery whose transcript is not on this machine
t=$((BASE + 40 * 9000))
d "$t" cccccccc-0000-4000-8000-000000000001 D @L3@ p

# one Codex session: prompt delivery that helped
sid=dddddddd-0000-4000-8000-000000000001
t=$((BASE + 42 * 9000))
f="codex/rollout-2026-11-28T10-00-00-$sid.jsonl"
printf '{"timestamp":"%s","type":"session_meta","payload":{"id":"%s"}}\n' "$(iso "$t")" "$sid" >> "$f"
printf '{"timestamp":"%s","type":"event_msg","payload":{"type":"user_message","message":"the cargo registry mirror is down again"}}\n' "$(iso $((t + 1)))" >> "$f"
d $((t + 2)) "$sid" D @L1@ p
printf '{"timestamp":"%s","type":"response_item","payload":{"type":"function_call","name":"exec_command","arguments":"{\\"cmd\\":\\"cargo fetch --offline --vendored-sources\\"}","call_id":"x1"}}\n' "$(iso $((t + 5)))" >> "$f"
printf '{"timestamp":"%s","type":"response_item","payload":{"type":"function_call_output","call_id":"x1","output":"Process exited with code 0\\nok"}}\n' "$(iso $((t + 6)))" >> "$f"
printf '{"timestamp":"%s","type":"response_item","payload":{"type":"message","role":"assistant","content":[{"type":"output_text","text":"Using the vendored dir because the fetch fails while the mirror is out."}]}}\n' "$(iso $((t + 7)))" >> "$f"
printf '{"timestamp":"%s","type":"event_msg","payload":{"type":"user_message","message":"ok now run the tests"}}\n' "$(iso $((t + 600)))" >> "$f"
printf '{"timestamp":"%s","type":"event_msg","payload":{"type":"user_message","message":"thanks, looks good"}}\n' "$(iso $((t + 1200)))" >> "$f"
printf '{"timestamp":"%s","type":"event_msg","payload":{"type":"user_message","message":"next task please"}}\n' "$(iso $((t + 1800)))" >> "$f"
