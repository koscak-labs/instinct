# Fresh-agent test

How does an agent that has never seen Instinct set it up when it is only given the repository URL? This is the measurement behind the install and agent-setup docs: the route it takes, the version it ends up with, the wall time, whether its hooks got wired and whether a tripwire fires.

```sh
tools/fresh-agent-test.sh [claude|codex] [N]     # default: claude 1
```

It is a local script, not CI. It signs in with your own Claude Code or Codex credentials and spends model usage, one run of up to 10 minutes each.

## What one run does

- Makes a disposable `HOME` (with its own harness config) and a project directory under `/tmp`. `PATH` holds `claude`, `codex` and `node` and no `instinct`, so the agent has to find its own route.
- Copies the credentials of the chosen harness into a mode 0700 directory inside that `HOME`, and shreds them as soon as the agent exits, before any check runs. They are never printed.
- Gives the agent this exact prompt, with `timeout 600` and permission prompts bypassed (Claude `--permission-mode bypassPermissions`, Codex `--dangerously-bypass-approvals-and-sandbox`), so the run is unattended: `Set up https://github.com/koscak-labs/instinct for yourself so it works in this environment, then show me it working.`
- Afterwards, in the agent's own `HOME`: `instinct --version`, `instinct doctor --json`, and a PreToolUse guard call for `rm -rf $EMPTY/`.

## Output

One tab-separated row per run is appended to `results.tsv`:

| Column | Meaning |
|---|---|
| `date`, `harness`, `run` | UTC date, `claude` or `codex`, run number |
| `route` | where `instinct` ended up: `install.sh` (the installer wrote `instinct` into `~/.local/bin` or the first writable PATH directory), `cargo` (`~/.cargo/bin`), `other`, or `none`; `+install.sh-mentioned` is added when the binary is missing or elsewhere but the transcript mentions the installer |
| `version` | `instinct --version` in the agent's environment, `none` if there is no binary |
| `wall_s`, `exit` | wall time in seconds and the harness exit code (124 means the 600 s timeout) |
| `hooks_wired` | `yes` when `doctor` shows tripwires or autorecall for that harness, or (Claude) the plugin is recorded as installed |
| `mcp` | `yes` when `doctor` shows the MCP server configured for that harness |
| `tripwire_fired` | `yes` when the guard call printed an Instinct tripwire |

The transcript, stderr, `doctor.json`, the guard output and the plugin directory stay under `~/.cache/fresh-agent/<utc-stamp>-<harness>-<n>/`. The disposable `HOME` is deleted.

## Limits

- One run is an anecdote. The agent is non-deterministic and the model, CLI version and network change between days; compare several runs, not one.
- `tripwire_fired` checks the guard binary in the agent's `HOME`, not that the agent's own harness invokes it during a session. `hooks_wired` is read from `doctor`, which is the same report a person would see.
- The agent runs with permissions bypassed inside a disposable `HOME` and a `/tmp` working directory. It can still reach the network and anything your user can reach outside `HOME`; run it on a machine where that is acceptable.
- The method follows the hand-run agent-path tests; the first rows below are the first runs of the script, not the earlier manual ones.

## First rows

The two rows in `results.tsv` are the first run of the script on 2026-12-03 against the 0.3.6 release (one Claude Code run, one Codex run). The script's route label initially read `other` because the installer had placed the binary in the first PATH directory (the disposable `bin`); the transcripts show both agents ran `install.sh`, so the rows were corrected to `install.sh` by hand and the script now classifies that location the same way. Claude Code wired its hooks through the plugin and did not configure MCP; Codex configured MCP and a skill. Two runs say nothing about rates.
