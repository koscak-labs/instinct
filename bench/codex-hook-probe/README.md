# Do Codex PreToolUse hooks fire for shell commands inside a code-mode cell?

Yes (codex-cli 0.172.0, checked 2026-12-03). `mock.mjs` is a local stand-in for the model API; `run.sh` starts it, points a
throwaway `CODEX_HOME` at it (no account, no network, nothing in `~/.codex` is read or written) and runs one `codex exec`
turn with a logging PreToolUse hook.

```sh
bench/codex-hook-probe/run.sh fn   18431 false   # control: a plain exec_command function call
bench/codex-hook-probe/run.sh cell 18432 true    # code mode: a JavaScript exec cell calling tools.exec_command
```

Result, from each run's `hook.log` under `${TMPDIR:-/tmp}/codex-hook-probe/<mode>/`:

| Run | Hook calls | `tool_name` | `tool_input` |
| --- | ---: | --- | --- |
| plain `exec_command` call | 1 | `Bash` | `{"command":"echo HOOKPROBE_FN"}` |
| code-mode cell, one call | 1 | `Bash` | `{"command":"echo HOOKPROBE_CELL"}` |
| code-mode cell, two calls (one a template with `${d}`) | 2 | `Bash`, `Bash` | `echo ONE /tmp`, `echo TWO` |

The hook sees the evaluated command, so tripwires and fix rewrites reach Codex code mode exactly as they reach a plain call.
`instinct scan` reads the cell source instead, so an interpolation stays as written there. It needs `node` and `codex`.
