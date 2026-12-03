#!/usr/bin/env bash
# usage: run.sh MODE PORT CODEFLAG
set -u
MODE=$1; PORT=$2; CM=$3
HERE="$(cd "$(dirname "$0")" && pwd)"; D=${TMPDIR:-/tmp}/codex-hook-probe/$MODE; rm -rf "$D"; mkdir -p "$D/home" "$D/work"; cd "$D"
cat > home/config.toml <<EOT
model = "mock-model"
model_provider = "mock"
approval_policy = "never"
sandbox_mode = "danger-full-access"
[model_providers.mock]
name = "mock"
base_url = "http://127.0.0.1:$PORT/v1"
env_key = "MOCK_KEY"
wire_api = "responses"
[features]
code_mode = $CM
EOT
cat > hook.sh <<'EOT'
#!/usr/bin/env bash
cat >> "$(dirname "$0")/hook.log"; echo >> "$(dirname "$0")/hook.log"
EOT
chmod +x hook.sh
cat > home/hooks.json <<EOT
{"hooks":{"PreToolUse":[{"matcher":".*","hooks":[{"type":"command","command":"$D/hook.sh"}]}]}}
EOT
MODE=$MODE PORT=$PORT LOG=$D/mock.log node "$HERE/mock.mjs" &
SP=$!
sleep 1
CODEX_HOME=$D/home MOCK_KEY=x timeout 60 codex exec --dangerously-bypass-hook-trust --skip-git-repo-check -C $D/work "run the probe" </dev/null > $D/out.txt 2>&1
echo "codex exit $?" >> $D/out.txt
kill $SP 2>/dev/null
echo FINISHED >> $D/out.txt
