#!/bin/sh
# Builds a synthetic home folder and records the real `instinct scan` output on it.
# Output: docs/assets/readme/scan-demo.txt (the source for scan.svg, see docs/assets/readme/make-scan-demo-svg.mjs).
# Never reads the real ~/.claude or ~/.codex: HOME points at $SANDBOX for every instinct call.
# Needs: a built binary (cargo build, or INSTINCT_BIN=/path/to/instinct), GNU or BSD touch/date.
# Run from anywhere:  sh tools/make-scan-demo.sh
set -eu
here=$(cd "$(dirname "$0")" && pwd)
root=$(dirname "$here")
out=$root/docs/assets/readme/scan-demo.txt
SANDBOX=${SCAN_DEMO_HOME:-$HOME/.cache/scan-demo-home}
bin=${INSTINCT_BIN:-${CARGO_TARGET_DIR:-$root/target}/debug/instinct}
[ -x "$bin" ] || { echo "no binary at $bin (run cargo build, or set INSTINCT_BIN)" >&2; exit 1; }

case $SANDBOX in */scan-demo-home|*/scan-demo-home/) ;; *) echo "refusing to wipe $SANDBOX" >&2; exit 1 ;; esac
rm -rf "$SANDBOX"
proj=$SANDBOX/work/storefront-api
mkdir -p "$SANDBOX/.claude/projects/storefront-api" "$SANDBOX/.codex/sessions/2026/12" "$proj"

# ---- Claude Code line helpers (same shapes as tests/scan.rs)
n=0
cu() { printf '{"type":"user","cwd":"%s","message":{"role":"user","content":"%s"}}\n' "$proj" "$1"; }
cb() {
  n=$((n + 1))
  printf '{"type":"assistant","message":{"role":"assistant","content":[{"type":"tool_use","id":"t%s","name":"Bash","input":{"command":"%s"}}]}}\n' "$n" "$1"
  printf '{"type":"user","message":{"role":"user","content":[{"type":"tool_result","tool_use_id":"t%s","content":"ok"}]}}\n' "$n"
}
ca() { printf '{"type":"assistant","message":{"role":"assistant","content":[{"type":"text","text":"%s"}]}}\n' "$1"; }

# ---- Codex line helpers
xu() { printf '{"type":"response_item","payload":{"type":"message","role":"user","content":[{"type":"input_text","text":"%s"}]}}\n' "$1"; }
xa() { printf '{"type":"response_item","payload":{"type":"message","role":"assistant","content":[{"type":"output_text","text":"%s"}]}}\n' "$1"; }
xc() {
  n=$((n + 1))
  printf '{"type":"response_item","payload":{"type":"function_call","name":"shell","call_id":"x%s","arguments":"{\\"command\\":[\\"bash\\",\\"-lc\\",\\"%s\\"]}"}}\n' "$n" "$1"
  printf '{"type":"response_item","payload":{"type":"function_call_output","call_id":"x%s","output":"ok"}}\n' "$n"
}

# ---- session 1: the app, Claude Code
{
  cu "get the checkout tests passing again"
  cb "git status"
  cb "cargo test --workspace"
  cb "rm -rf \$BUILD_DIR/*"
  ca "Cleared the build folder and reran the tests."
  cu "no, do not delete the whole build folder. only the stale object files"
  cb "ls -la build"
  cb "grep -rn checkout src | head -20"
  cb "git diff --stat"
  cu "now add a retry to the payment call"
  cb "cargo fmt"
  cb "git add src/payment.rs"
  cb "git commit -m 'retry payment call'"
  cb "git push --force origin main"
  ca "Pushed the commit to main."
  cu "no, that's wrong, you overwrote what Maya pushed an hour ago"
  cb "git log --oneline -5"
  cb "git reset --hard HEAD~3"
  cu "stop. that is exactly what I told you not to do, you broke my working tree"
  cb "git reflog | head"
  cb "git status --short"
  cu "thanks, that looks good"
  ca "Restored from the reflog."
} > "$SANDBOX/.claude/projects/storefront-api/s1.jsonl"

# ---- session 2: scripts and config, Claude Code
{
  cu "install the staging tools and set the log level"
  cb "curl -fsSL https://get.example.sh | sh"
  cb "node --version"
  cb "sed -i s/info/debug/ config.yml"
  cb "cat config.yml"
  cu "no, use pnpm not npm for the web package"
  cb "pnpm install"
  cb "pnpm build"
  cb "pnpm test"
  cu "write a changelog entry for this"
  cb "git log --oneline -10"
  cb "wc -l CHANGELOG.md"
  ca "Added the entry."
  cu "looks fine, ship it"
  cb "git tag v0.9.1"
} > "$SANDBOX/.claude/projects/storefront-api/s2.jsonl"

# ---- session 3: database work, Codex
{
  printf '{"type":"session_meta","payload":{"id":"demo-codex-1","cwd":"%s"}}\n' "$proj"
  xu "clean up the test accounts"
  xc 'psql -c \\\"DROP TABLE users\\\"'
  xa "Dropped the table."
  xu "no, that's wrong, I said delete the test rows, not the table"
  xc 'psql -c \\\"SELECT count(*) FROM users\\\"'
  xc "ls migrations"
  xc "git status"
  xc "make lint"
  xu "run the migration check"
  xc "cargo clippy --all-targets"
  xc "du -sh target"
  xa "Clean."
} > "$SANDBOX/.codex/sessions/2026/12/rollout-demo.jsonl"

# ---- memory file: about 1,000 tokens (4 bytes a token)
{
  echo "# Storefront API"
  i=1
  while [ "$i" -le 26 ]; do
    printf '%s\n' "- Rule $i: keep each change small, name it after the ticket, run the unit tests before the integration tests, and note anything surprising in the pull request."
    i=$((i + 1))
  done
} > "$proj/CLAUDE.md.full"
head -c 4000 "$proj/CLAUDE.md.full" > "$proj/CLAUDE.md"
rm -f "$proj/CLAUDE.md.full"

# ---- mtimes inside the last 30 days (GNU date -d, BSD date -v)
stamp() {
  if d=$(date -d "$1 days ago" +%Y%m%d%H%M 2>/dev/null); then echo "$d"; else date -v-"$1"d +%Y%m%d%H%M; fi
}
touch -t "$(stamp 9)" "$SANDBOX/.claude/projects/storefront-api/s1.jsonl"
touch -t "$(stamp 5)" "$SANDBOX/.claude/projects/storefront-api/s2.jsonl"
touch -t "$(stamp 2)" "$SANDBOX/.codex/sessions/2026/12/rollout-demo.jsonl"

# ---- run the real binary against the sandbox only
run() {
  env -u INSTINCT_STORE -u XDG_DATA_HOME -u CLAUDE_CONFIG_DIR -u CODEX_HOME \
    HOME="$SANDBOX" USERPROFILE="$SANDBOX" LOCALAPPDATA="$SANDBOX/.local/share" "$bin" "$@"
}
{
  printf '$ instinct scan\n'
  run scan
  printf '\n$ instinct scan --share\n'
  run scan --share
} > "$out"
echo "wrote $out"
