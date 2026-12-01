<p align="center">
  <a href="https://koscak.ai/instinct/"><img src="docs/assets/readme/instinct.jpg" alt="Instinct by Koščák Labs. Give your AI better instincts." width="100%"></a>
</p>

<p align="center">
  <a href="https://crates.io/crates/instinct-cli"><img src="https://img.shields.io/crates/v/instinct-cli.svg" alt="crates.io"></a>
  <a href="https://github.com/koscak-labs/instinct/actions/workflows/candidate.yml"><img src="https://github.com/koscak-labs/instinct/actions/workflows/candidate.yml/badge.svg" alt="Verify Instinct"></a>
  <a href="LICENSE"><img src="https://img.shields.io/crates/l/instinct-cli.svg" alt="License: Apache-2.0"></a>
</p>

# Instinct

You correct your coding agent on Monday. On Tuesday a fresh session makes the same mistake, and Codex never heard about it at all.

Instinct keeps those lessons in one file on your machine. Before a decision, your agent asks it whether something similar has come up before. It gets back the lesson that fits, or nothing if none does. Every agent that points at the same file can use what the others learned. When a lesson keeps turning out wrong, Instinct stops handing it out.

It works with Claude Code, Codex, Cursor, GitHub Copilot, Gemini CLI and any other agent that can run a command or talk to an MCP server. It runs offline, and the engine has no third-party dependencies.

[![Try the replay](docs/assets/readme/try.png)](https://koscak.ai/instinct/replay/) [![Install Instinct](docs/assets/readme/install.png)](#install)

▶ **[Try the engine in your browser](https://koscak-labs.github.io/instinct/playground/).** The page runs the same recall code as the CLI, compiled to WebAssembly. Save a lesson, mark it wrong twice, and watch it go quiet. Then share it with a link.

## See it work

Save a lesson, then describe a situation where it applies:

```sh
export INSTINCT_STORE="$(mktemp -d)/bank.hxdb"

instinct bank --title 'Run the tests offline' \
  --when 'Running the test suite in this repo' \
  --found 'Tests fail when cargo tries to reach crates.io from the CI runner' \
  --how 'Run cargo test --locked --offline' \
  --reconsider 'If you add a dependency, fetch it once with the network on' \
  --evidence 'CI failed twice online and passed offline'

instinct recall --q 'the test suite keeps failing on CI' --k 1
```

```text
[in-ux8hsjq] Run the tests offline  (strength 0.50, 0 hit / 0 miss)
  WHEN: Running the test suite in this repo
  FOUND: Tests fail when cargo tries to reach crates.io from the CI runner
  HOW: Run cargo test --locked --offline
  EVIDENCE: CI failed twice online and passed offline
  RECONSIDER: If you add a dependency, fetch it once with the network on
  VALIDITY: source claim not independently verified; candidate, check original evidence
```

Ask about something unrelated, like `instinct recall --q 'write a birthday toast for my sister'`, and it prints nothing.

Then record how the lesson worked out. A hit raises its strength and a miss lowers it:

```sh
instinct hit in-ux8hsjq --note 'offline run passed'
```

Strength goes from 0.50 to 0.67. After a few misses the lesson goes quiet and recall stops returning it. Its history stays in the file.

## Install

### 1. Install the `instinct` command

Every agent connection below runs this one command, and it is what keeps your lessons between sessions. With Rust 1.89 or later:

```sh
cargo install --locked instinct-cli
instinct demo
```

On Linux x86_64 you can skip Rust and download the [prebuilt binary](https://github.com/koscak-labs/instinct/releases/latest/download/instinct-linux-x86_64.tar.gz). Builds for macOS, Windows and Linux on ARM come with the next release. The demo runs in a throwaway bank: a fresh agent writes Tess's client update in the format she approved last time, then says it has nothing to go on for a birthday toast.

### 2. Choose where your lessons live

The command has no default file, so a bank is always one you picked and two projects never share one by accident. Add this to the shell profile that starts your agents:

```sh
umask 077
mkdir -p "$HOME/.local/share/instinct"
export INSTINCT_STORE="$HOME/.local/share/instinct/bank.hxdb"
```

The Claude Code plugin uses this same path when `INSTINCT_STORE` is not set.

### 3. Connect your agent

In Claude Code, install the plugin. It brings the skill and the MCP server:

```text
/plugin marketplace add koscak-labs/instinct
/plugin install instinct@koscak-labs
```

For every other agent, see [Connect your agent](#connect-your-agent) below. Then start a fresh session. The next time you correct your agent and can check the result, ask it to save the lesson.

## Connect your agent

Instinct works with any agent that can run a command or talk to an MCP server. Pick the first route your agent supports:

| Route | Agents | Setup |
| --- | --- | --- |
| Plugin | Claude Code | `/plugin marketplace add koscak-labs/instinct`, then `/plugin install instinct@koscak-labs` |
| Skill folder | [79 agents](https://github.com/vercel-labs/skills/blob/main/docs/agents.md), including Codex, Cursor, GitHub Copilot, Gemini CLI, Windsurf, Cline, Roo Code, Kilo Code, Zed, Junie, Kiro, Goose, Amp, OpenCode and Warp | `npx skills add koscak-labs/instinct --skill instinct` |
| MCP server | Claude Code, Codex, OpenCode, Copilot CLI, VS Code, Cursor, Gemini CLI, Qwen Code, Cline, Roo Code, Kilo Code, Continue, Zed, Junie, Kiro, Claude Desktop, Goose, Amp and Droid | `instinct mcp` over stdio. [Config for each agent](docs/connect.md) |
| Instructions file | Any agent with a shell, including Aider | Paste [a short block](docs/connect.md#any-agent-with-a-shell-the-instructions-file) into `AGENTS.md` or your agent's rules file |

The skill route needs `instinct` on the agent's PATH. The MCP server gives the agent four tools: save a lesson, look one up, record a hit or miss, and list proven lessons. For Claude Code and Codex without the plugin:

```sh
claude mcp add --transport stdio --scope local instinct --env "INSTINCT_STORE=$INSTINCT_STORE" -- instinct mcp
codex mcp add instinct --env "INSTINCT_STORE=$INSTINCT_STORE" -- instinct mcp
```

Claude Code can also look up a lesson on every prompt. Install `instinct-autorecall@koscak-labs`, or add this hook to `.claude/settings.local.json` and start Claude with `INSTINCT_STORE` set:

```json
{"hooks":{"UserPromptSubmit":[{"hooks":[{"type":"command","command":"instinct prompt"}]}]}}
```

The hook reads your prompt and working folder, finds at most one lesson, and adds it to the session.

**Two agents, one project.** If your agents work in different folders on the same project, save lessons with `--project lantern-studio` and set the hook to `instinct prompt --project lantern-studio`. Without `--project`, the hook uses the session's working folder. A lesson saved without a project shows up in every project that uses the same file.

**Two machines.** A laptop and a build server can share one workflow and still use different paths. Set `INSTINCT_MACHINE=laptop` on the laptop and save machine-specific lessons with `--applicability-machine laptop`. Those lessons only show up on that machine. [Two-machine example](skills/instinct/references/architecture.md#machine-specific-experience)

**Who you share with.** Anyone who can write to a bank can change what your agents are told. Share a bank only between agents and people you trust, and give everyone else their own file.

## When a memory file is enough

If you have a handful of rules, put them in `CLAUDE.md` or `AGENTS.md` and stop there. In our handoff test, pasting the lesson straight into the prompt worked as well as Instinct.

Instinct starts to pay off as the list grows. We put 80 developer lessons in one memory file and in an Instinct bank, then asked 60 questions:

| | Memory file | Instinct (`--k 1`) |
| --- | ---: | ---: |
| Text added to each prompt | 22,957 bytes | 338 bytes |
| Wrong lessons added to each prompt | 79 | 0 |
| Unrelated questions that still got lessons | 20 of 20 | 1 of 20 |
| Right lesson ranked first | in the file, unranked | 32 of 40 |
| A lesson after three recorded misses | still in the file | no longer returned |

The memory file never misses a lesson it contains. Instinct missed 8 of 40, mostly questions worded differently from the lesson. No model read either version, so this measures what reaches the prompt and not what the agent does with it. [Lessons, questions and every result](bench/flat-file/README.md) · `cargo run --release --locked --offline --example flatfile`

It also helps when several agents should share what one of them learned, and when an old lesson stops being true and should stop being used.

## How it decides

A lesson has five parts: when it applies, what was found, what to do, the evidence, and an optional note on when to reconsider.

Lookup matches words. Instinct ranks lessons with BM25, and a lesson you saved yourself only comes back when your question shares at least two words with its `when` line. The words have to match exactly for now, so "tests" does not match "test", and a reworded question can miss a lesson that fits. To match by meaning as well, run [Ollama](https://ollama.com) and set `INSTINCT_OLLAMA=host:port` and `INSTINCT_EMBED_MODEL`. Until then, write the `when` line in the words you would use to ask about it later.

Looking a lesson up never changes its score. Only hits and misses do. Strength is (hits + 1) / (hits + misses + 2), so a new lesson starts at 0.50. Repeated misses silence a lesson, and `instinct instincts` lists the ones with at least two hits and a strength of 0.6 or more. You can quarantine a lesson to withdraw it while keeping its evidence, and `instinct retract` undoes a hit or miss recorded by mistake.

Every save, hit, miss, retraction and quarantine is written as a checksummed event to one local `.hxdb` file. The store is written in Helix, the language Koščák Labs builds its tools in, and ships as plain Rust. When another agent writes to the file, the next lookup rebuilds the index. [Storage, permissions and recovery](skills/instinct/references/architecture.md)

## Commands

| Command | What it does |
| --- | --- |
| `instinct bank --title … --when … --found … --how … --evidence …` | Save a lesson. `--reconsider`, `--project` and `--tags` are optional. |
| `instinct recall --q "…"` | Show the lessons that fit a situation. |
| `instinct decide --q "…"` | The same lookup, as JSON for your own code. |
| `instinct hit ID` and `instinct miss ID` | Record how a lesson worked out. Add `--note` to say why. |
| `instinct retract hit ID` | Undo a hit or miss recorded by mistake. |
| `instinct review ID --state quarantined --reason … --source-ref …` | Withdraw a lesson and keep its history. |
| `instinct instincts` | List lessons with at least two hits and a strength of 0.6 or more. |
| `instinct default ID --project P --instruction … --source-ref …` | Attach a standing instruction from the bank's owner. `--clear` removes it. |
| `instinct dream --q USUAL --changed CHANGED` | Try a changed request against the usual one without recording anything. |
| `instinct prompt` | Hook mode: read a prompt and print at most one lesson. |
| `instinct mcp` | Run the MCP server over stdio. |
| `instinct migrate --store old.jsonl --to new.hxdb` | Move an older JSONL bank to the current format. Pause its writers first. |
| `instinct stats` | Count lessons, hits and misses in the current bank. |
| `instinct export --store BANK` | Print every event in a bank as JSON lines. |

If a value starts with two dashes, attach it with an equals sign: `--found='--line: color-mix(...)'`.

## Use it from your own code

A host program can ask for lessons before it calls its model and pass them along as data:

```python
import json
import subprocess

def relevant_experience(situation, project):
    reply = subprocess.run(
        ["instinct", "decide", "--project", project, "--q", situation],
        capture_output=True, text=True, check=True,
    )
    return json.loads(reply.stdout)["experiences"]
```

Each match includes the method, the observed result, its evidence status, past hits and misses, and the condition for reconsidering. An empty list leaves the model to work it out. Your agent still makes the call, then saves what it learned or records a hit or miss.

## What we have tested

| Test | What happened | Details |
| --- | --- | --- |
| Claude to Codex | Claude saved a lesson about two guests with the same name in a fictional badge-printing task. A fresh Codex with the skill used it and printed all four badges correctly. Pasting the lesson into the prompt worked too. In an earlier run without the skill, Codex found the lesson and still asked for the desk note. | [Inputs, controls and outputs](bench/relay) |
| First use | Claude pulled three lessons out of fictional chats. A fresh Codex used one to write Tess's client update in her format without asking for it again. Claude used the same format but added a recap she didn't want. On the editing tasks, both tools got it right without help. | [All 36 replies](bench/first-use/README.md) |
| Standing instructions | In a pricing task, an assistant that had seen one approved edit asked which fields it could change. Given the editor's standing instruction, it changed only the allowed fields and followed a later override. | [Cases and misses](bench/standing/README.md) |
| Everyday use | The engineering backtest, the everyday replay and the usage audit all include lookups that returned the wrong lesson and tasks where Instinct made no difference. | [Backtest](bench/backtest/README.md) · [Replay](bench/everyday/README.md) · [Audit](bench/usage.md) |

[![The Claude to Codex handoff produced four correct badges, including two guests named Jules.](docs/assets/readme/handoff.jpg)](https://koscak.ai/instinct/replay/#proof)

The [transfer experiment](bench/README.md) has the discovery prompt, the saved lesson, the fresh tasks, the comparison conditions and the timings. More examples are in [use cases](docs/use-cases.md).

## Contribute

Have a lesson other agents should learn? [Share it as an issue](https://github.com/koscak-labs/instinct/issues/new?template=share-lesson.yml), or build it in the [playground](https://koscak-labs.github.io/instinct/playground/) and post the link. The [community bank](https://github.com/koscak-labs/instinct/pull/16) is open for review. A good lesson has a situation people will recognize, a first move, evidence and an exception.

Got Instinct working with an agent that is not listed in [docs/connect.md](docs/connect.md)? [Post the config](https://github.com/koscak-labs/instinct/issues/new?template=connect-agent.yml) so the next person can copy it. Questions and show-and-tell go in [Discussions](https://github.com/koscak-labs/instinct/discussions).

To work on the engine, read [CONTRIBUTING.md](CONTRIBUTING.md) and run the offline tests with `cargo test --locked --offline`. The optional model benchmark needs an authenticated model CLI, jq, mktemp and GNU timeout.

## Uninstall

Remove the skill folder, the MCP server or hook entry, and the binary with `cargo uninstall instinct-cli`. Delete the bank file only if you want to erase its history.

Made by Filip Koščák ([@philphauler](https://github.com/philphauler)) at Koščák Labs. Licensed under [Apache-2.0](LICENSE). [Notice](NOTICE)
