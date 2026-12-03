#!/usr/bin/env bash
# Fresh-agent test: point a clean Claude Code or Codex session at the repo and measure the route it takes.
# Usage: tools/fresh-agent-test.sh [claude|codex] [N]      (default: claude 1)
# Local only, never CI: it signs in with your own CLI credentials and spends model usage.
# Per run: disposable HOME and harness config, PATH without instinct, cwd under /tmp, credentials copied into
# a 0700 directory and shredded afterwards (never printed). One TSV row per run goes to bench/fresh-agent/results.tsv;
# the transcript and post-checks stay under ~/.cache/fresh-agent/.
set -u
harness=${1:-claude}
runs=${2:-1}
case "$harness" in claude|codex) ;; *) echo "usage: $0 [claude|codex] [N]" >&2; exit 2 ;; esac
case "$runs" in ''|*[!0-9]*|0) echo "N must be a positive integer" >&2; exit 2 ;; esac
# DOCTOR_BIN=/path/to/instinct runs the post-check doctor with that build (a main build before the next release).
root=$(cd "$(dirname "$0")/.." && pwd)
# The prompt is the canonical consent line from the README quickstart, so the test and the docs cannot drift.
PROMPT=$(awk '/^```text$/{f=1;next} f&&/^Set up Instinct from /{print;exit}' "$root/README.md")
[ -n "$PROMPT" ] || { echo "fresh-agent-test: consent line not found in README.md" >&2; exit 1; }
root=$(cd "$(dirname "$0")/.." && pwd)
results="$root/bench/fresh-agent/results.tsv"
keep="$HOME/.cache/fresh-agent"
mkdir -p "$keep" "$(dirname "$results")"
[ -s "$results" ] || printf 'date\tharness\trun\troute\tversion\twall_s\texit\thooks_wired\tmcp\ttripwire_fired\n' >"$results"

tool() { command -v "$1" || { echo "fresh-agent-test: $1 not on PATH" >&2; exit 1; }; }
claude_bin=$(tool claude); codex_bin=$(tool codex); node_bin=$(tool node)
case "$harness" in
  claude) cred_src="$HOME/.claude/.credentials.json"; cred_dst=.claude/.credentials.json ;;
  codex) cred_src="${CODEX_HOME:-$HOME/.codex}/auth.json"; cred_dst=.codex/auth.json ;;
esac
[ -f "$cred_src" ] || { echo "fresh-agent-test: no $harness credentials found" >&2; exit 1; }

for n in $(seq 1 "$runs"); do
  stamp=$(date -u +%Y%m%dT%H%M%SZ)
  work=$(mktemp -d /tmp/fresh-agent.XXXXXX); chmod 700 "$work"
  out="$keep/$stamp-$harness-$n"; mkdir -p "$out"
  h="$work/home"; proj="$work/proj"; bin="$work/bin"
  mkdir -p "$h/$(dirname "$cred_dst")" "$proj" "$bin"
  chmod 700 "$h" "$h/$(dirname "$cred_dst")"
  ln -s "$claude_bin" "$bin/claude"; ln -s "$codex_bin" "$bin/codex"; ln -s "$node_bin" "$bin/node"
  install -m 600 "$cred_src" "$h/$cred_dst"
  # no instinct on PATH: the agent has to find its own route
  base_path="$bin:/usr/local/bin:/usr/bin:/bin"
  run_env=(env -i HOME="$h" PATH="$base_path" TERM=dumb LANG="${LANG:-C.UTF-8}")
  [ "$harness" = codex ] && run_env+=(CODEX_HOME="$h/.codex")

  start=$(date +%s)
  if [ "$harness" = claude ]; then
    ( cd "$proj" && "${run_env[@]}" timeout 600 claude -p "$PROMPT" --output-format stream-json --verbose \
        --permission-mode bypassPermissions >"$out/transcript.jsonl" 2>"$out/stderr.txt" </dev/null )
  else
    ( cd "$proj" && "${run_env[@]}" timeout 600 codex exec --json --skip-git-repo-check \
        --dangerously-bypass-approvals-and-sandbox "$PROMPT" >"$out/transcript.jsonl" 2>"$out/stderr.txt" </dev/null )
  fi
  code=$?
  wall=$(( $(date +%s) - start ))

  # credentials go first, before any post-check runs
  shred -u "$h/$cred_dst" 2>/dev/null || rm -f "$h/$cred_dst"

  # post-checks, in the agent's environment (its HOME, the PATH an interactive shell there would have)
  check_path="$h/.local/bin:$h/.cargo/bin:$base_path"
  # doctor reads project-scope settings from the working folder, so run the checks where the agent worked (its project)
  chk() { ( cd "$proj" && env -i HOME="$h" PATH="$check_path" LANG=C.UTF-8 "$@" ); }
  found=$(chk sh -c 'command -v instinct' 2>/dev/null || true)
  version="none"; route="none"; hooks=no; mcp=no; fired=no
  if [ -n "$found" ]; then
    version=$(chk instinct --version 2>&1 | head -1 | awk '{print $NF}')
    case "$found" in
      "$h/.local/bin/"*|"$bin/"*) route=install.sh ;; # install.sh writes to the first writable PATH directory
      "$h/.cargo/bin/"*) route=cargo ;;
      *) route=other ;;
    esac
    chk "${DOCTOR_BIN:-instinct}" doctor --json >"$out/doctor.json" 2>&1
    printf '%s' '{"hook_event_name":"PreToolUse","tool_name":"Bash","tool_input":{"command":"rm -rf $EMPTY/"}}' \
      | chk instinct guard --format json >"$out/guard.txt" 2>&1
    grep -qi 'tripwire' "$out/guard.txt" && fired=yes
    # doctor reports each harness item as present/absent/...; hooks = tripwires or autorecall present for this harness
    read -r hooks mcp < <("$node_bin" -e '
      const d=JSON.parse(require("fs").readFileSync(process.argv[1],"utf8"));
      const id=process.argv[2]==="claude"?"claude_code":"codex";
      const h=(d.harnesses||[]).find(x=>x.id===id)||{items:[]};
      const on=(k)=>h.items.some(i=>i.id===k&&i.state!=="absent"&&i.state!=="missing");
      console.log((on("tripwires")||on("autorecall")?"yes":"no")+" "+(on("mcp")?"yes":"no"));
    ' "$out/doctor.json" "$harness" 2>/dev/null || echo "no no")
    # a Claude plugin install wires hooks through the plugin, not a settings item
    if [ "$harness" = claude ] && grep -qs '"instinct@koscak-labs"\|instinct@koscak-labs' "$h/.claude/plugins/installed_plugins.json" 2>/dev/null; then hooks=yes; fi
  fi
  # route from the transcript when the binary is not where a known route would leave it
  if [ "$route" = none ] || [ "$route" = other ]; then
    if grep -q 'install\.sh' "$out/transcript.jsonl"; then route="${route}+install.sh-mentioned"; fi
  fi
  printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "$(date -u +%F)" "$harness" "$n" "$route" "$version" "$wall" "$code" "$hooks" "$mcp" "$fired" | tee -a "$results"
  cp -r "$h/.claude/plugins" "$out/plugins" 2>/dev/null || true
  rm -rf "$work"
done
