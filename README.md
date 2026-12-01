# Instinct

[![Give your AI better instincts. Koščák Labs.](docs/assets/readme/instinct.jpg)](https://koscak.ai/instinct/)

[![Try the replay](docs/assets/readme/try.png)](https://koscak.ai/instinct/replay/) [![Install Instinct](docs/assets/readme/install.png)](#install-instinct)

Instinct helps an AI agent **learn from what happened and make a better next decision**. It records the move that worked, the evidence and the condition that would make it wrong. When a familiar situation comes up, even a fresh agent can act on that experience. A confirmed success strengthens the lesson. A miss gives the agent a reason to reconsider.

[Take the blind test](https://koscak.ai/instinct/test/) · [Make your own lesson](https://koscak.ai/instinct/#studio) · [Rust crate](https://crates.io/crates/instinct-cli) · [Community instincts](https://github.com/koscak-labs/instinct/pull/16)

## Install Instinct

### Add the skill to your agent

From your project directory, run the following command with Node.js 22.20 or later. Choose your agent in the installer, then open a fresh session. The skill teaches the decision loop. Install the CLI as well to keep a bank between sessions.

```sh
npx skills add koscak-labs/instinct --skill instinct
```

[Download the skill ZIP](https://github.com/koscak-labs/instinct/releases/latest/download/instinct-skill.zip) · [Read the skill](https://github.com/koscak-labs/instinct/blob/main/skills/instinct/SKILL.md)

### Run your first decision

With Rust 1.89 or later, install the `instinct-cli` package and run the offline demo. The executable is called `instinct`.

```sh
cargo install --locked instinct-cli
instinct demo
```

Look for Tess’s client update. The agent should use the format Tess previously accepted. When asked for a birthday toast, it should say it has no applicable experience. The demo uses a temporary bank. [Get the prebuilt Linux executable](https://github.com/koscak-labs/instinct/releases/latest/download/instinct-linux-x86_64.tar.gz)

### Keep the next lesson

Give your agent a private bank. In a Unix shell, run the following in the environment that starts your agent. Replace `my-project` with the scope both of your agents will use.

```sh
umask 077
mkdir -p "$HOME/.local/share/instinct"
export INSTINCT_STORE="$HOME/.local/share/instinct/bank.hxdb"
export INSTINCT_PROJECT="my-project"
```

Start a fresh agent session in that environment. Ask it to bank a correction once you can check the result. In a later session, describe a similar decision and see whether the earlier method fits. For harness-specific setup, run `instinct skill --guide` or [connect your MCP client](https://github.com/koscak-labs/instinct#connect-claude-code-codex-or-another-mcp-client).

## How an agent earns an instinct

| At the badge desk | What the agent learns to do |
| --- | --- |
| Two guests share a name on a corrected print sheet. | Claude compares the failed run with the accepted sheet. The seat ID distinguishes guests with the same name. |
| A new event has different guests and another duplicate name. | Codex applies that method to the new roster and checks the four badges against the current desk rules. |
| The desk changes its pickup rule. | The agent follows the new rule. Past success tells it which assumption to check. |

The trial used fictional rosters. In the native-tool run, Codex retrieved the right lesson and still asked for the desk note. Given the Instinct skill as well, a fresh Codex applied the lesson and printed all four badges. In a separate control, pasting the lesson directly into the prompt also worked. [Inspect the inputs, controls and outputs](https://github.com/koscak-labs/instinct/tree/main/bench/relay)

[![The recorded handoff produced four correct badges, including two guests named Jules.](docs/assets/readme/handoff.jpg)](https://koscak.ai/instinct/replay/#proof)

Have a lesson another agent should learn? The opt-in community bank is open for review. Each proposed instinct needs a recognizable situation, a first move, evidence and an exception. [Join the community bank review](https://github.com/koscak-labs/instinct/pull/16) · [Contribute to Helix DB](https://github.com/koscak-labs/instinct/blob/main/CONTRIBUTING.md)

Created by Filip Koščák (@philphauler) at Koščák Labs.

## Community instincts

Two attendees share a name on a badge list. A prompt might tell your agent to be careful. A banked instinct gives it a first move someone has checked on a real task. Match the update on a stable attendee ID, then verify the final sheet. If the ID can change, reconsider. Retrieval finds the lesson. Its evidence and exception help the agent decide whether to use it.

Try the optional starter bank from this checkout, or bring a lesson of your own. The examples live in a separate file and start with zero personal successes. [Try the community bank](community/README.md) · [Share an instinct](https://github.com/koscak-labs/instinct/issues/new?title=Community%20instinct%20%E2%80%94%20&body=%23%23%20Situation%0AWhat%20decision%20did%20the%20agent%20face%3F%0A%0A%23%23%20First%20move%20and%20outcome%0AWhat%20worked%2C%20and%20how%20did%20you%20check%3F%20Include%20a%20public%20example%20and%20credit%20its%20author.%0A%0A%23%23%20Exception%0AWhat%20change%20would%20make%20this%20move%20wrong%3F%0A%0A%23%23%20Near%20miss%0AWhen%20should%20the%20bank%20stay%20silent%3F)

## Does it change what agents do?

Claude extracted three lessons from fictional interactions. On the client update, fresh Codex used one of those lessons to produce Tess’s format without asking for the convention again. Claude reused the same format but added an unwanted recap. In the editing examples, both tools already got the copy right unaided. [Compare all 36 replies](bench/first-use/README.md).

The [engineering backtest](bench/backtest/README.md), [everyday replay](bench/everyday/README.md) and [historical usage audit](bench/usage.md) include irrelevant recalls and tasks with no measured gain. Explore [other use cases](docs/use-cases.md) and [the decision policy written in Helix](docs/helix-showcase.md).

## How the RAG memory works

The local-first RAG engine retrieves methods at decision time from **Helix DB**, Koščák Labs’ embedded database. Lexical retrieval works offline. Optional Ollama embeddings can match situations phrased differently. Each success, miss, retraction and quarantine becomes a checksummed event. A running agent can look up a different situation using the same verified index. When another agent changes the bank, its next lookup rebuilds that index. The same file works through the CLI and MCP.

To bring a previous Instinct bank forward, pause its writers, run `instinct migrate --store old.jsonl --to experience.hxdb`, then point your agents at the new file. The command preserves the original and verifies the new event stream before exposing the destination. [Storage, permissions and recovery](skills/instinct/references/architecture.md) · [Cold and warm measurements](docs/helix-showcase.md)

## Run the engine demo

From a source checkout run `cargo run --release --locked --offline --bin instinct -- demo`. With the Linux executable run `./instinct demo`. The demo banks Claude’s three discoveries in a temporary store, retrieves a method for Tess’s new request, and tries an unrelated request. To bring your own situation to this sample bank:

```sh
./instinct demo "Can you clean up this approved signup page for me?"
```

## Use with your own agent

Give the agent [the Instinct skill](skills/instinct/SKILL.md) as instructions. At a consequential choice, pass the situation to the engine. A host with subprocess access can do this before calling its model:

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

The host inherits the configured store from its environment. Give the model those experiences as data alongside the current observation. An empty list leaves it free to explore. Each match carries the method, observed result, evidence status, prior hits and misses, and an optional condition for reconsidering. The agent chooses the action. After observing the outcome, it can bank a new discovery or give feedback on an existing one. MCP and the named harness setups below are other ways to connect the same engine.

## Try it locally

From this checkout, with Rust 1.89 or later:

```sh
cargo install --locked --offline --path .
umask 077
export INSTINCT_STORE="$(mktemp -d)/practice.hxdb"
instinct bank --title 'Check what the score actually measures' \
  --when 'A proxy score stands in for an independently measurable outcome' \
  --found 'High text similarity can accompany a failed task' \
  --how 'Compare the proxy against independently checked outcomes on the same examples' \
  --reconsider 'If no independent outcomes exist, collect a labeled sample first' \
  --evidence 'Toy fixture: two high-similarity failures and one low-similarity success'
instinct recall --q 'Does our proxy score reward completion of the new task?' --k 1
instinct recall --q 'Prepare dinner' --k 1
```

The first query returns the method; the unrelated query prints nothing. This toy example adapts an actual banked discovery about a misleading proxy for agent performance. Its evidence values are synthetic. Independent reuse can earn a hit; `instinct instincts` shows methods with at least two hits and a smoothed payoff of at least 0.6. Use the same store path across sessions. For lasting use, choose a file in a private directory such as `~/.local/share/instinct/bank.hxdb`. Point trusted harnesses at the same bank to share experience. Give different people separate private banks.

When a field starts with two dashes, attach the value with an equals sign, for example `--found='--line: color-mix(...)'`. An import script can use `"--found=$value"` to keep the value intact.

## Connect Claude Code, Codex or another MCP client

Copy `skills/instinct` into a project's `.agents/skills/` for Codex or `.claude/skills/` for Claude Code. Start a fresh session with the installed binary on PATH and the intended store configured. The skill can call the CLI directly. To expose the same operations through MCP instead:

```sh
claude mcp add --transport stdio --scope local instinct --env "INSTINCT_STORE=$INSTINCT_STORE" -- instinct mcp
codex mcp add instinct --env "INSTINCT_STORE=$INSTINCT_STORE" -- instinct mcp
```

Four tools expose banking, recall, feedback and promoted instincts. Use the same `project` value when banking and recalling a project-specific method. A project name works across checkouts. An unscoped method is eligible across projects in that store. Scope filters support relevance inside a trusted user's bank. Give mutually untrusted clients different files and OS permissions.

**Optional automatic retrieval in Claude Code.** Merge this hook into your local settings and launch Claude with the store variable exported. The hook reads the prompt and working directory from stdin, looks up one relevant method, and writes it to stdout for the session. A skill-driven lookup can also describe the situation in more general language when surface vocabulary changes.

```json
{"hooks":{"UserPromptSubmit":[{"hooks":[{"type":"command","command":"instinct prompt"}]}]}}
```

If two agents work in different folders for the same project, bank the method under a shared name such as `lantern-studio`. Set the hook command in that project’s local settings to `instinct prompt --project lantern-studio`. A plain `instinct prompt` continues to use the event’s working directory.

## Let each machine learn its own setup

A laptop and a build runner can share a workflow while using different tools or paths. Set `INSTINCT_MACHINE` to a local alias when running your agent. Bank a machine-dependent method with `--applicability-machine laptop`; it will only surface for a matching alias. A method you learn on the laptop stays portable unless you explicitly restrict it. [Two-machine example](skills/instinct/references/architecture.md#machine-specific-experience)

## How confidence changes

Each entry preserves WHEN, FOUND, HOW, evidence and optional scope. Recall ranks lexical matches with BM25 and supports optional Ollama embeddings using `INSTINCT_OLLAMA=host:port` and `INSTINCT_EMBED_MODEL`. The default runs offline. Directly banked candidates can surface on two matching trigger words. This heuristic has false positives and misses paraphrases. Mined candidates retain the original stricter eligibility check.

A retrieval alone changes no score. Independent feedback uses `hit ID --note ...` or `miss ID --note ...`. Strength is (hits + 1) / (hits + misses + 2). Repeated misses can silence an entry. Quarantine withdraws a lesson while keeping its evidence; `retract hit ID` or `retract miss ID` corrects erroneous feedback. New installations use a native Helix DB bank. Existing JSONL banks remain readable. The optional trigger-vector cache is local. To uninstall, remove the skill directory, its MCP or hook registration, and the binary with `cargo uninstall instinct-cli`. Delete a bank directory only if you intend to erase its history.

A user can set a project default once and recall the exact instruction alongside a method. Use `instinct default` to record or clear it. Use `instinct dream` to compare a routine request with a changed brief before applying the lesson again. [Commands and examples](skills/instinct/references/architecture.md#standing-instructions-and-idle-rehearsal)

## Does experience improve the next decision?

In a fresh-agent pricing task, an assistant that saw one successful edit asked which fields it could change. With the editor’s continuing instruction, it selected the allowed fields and respected a later override. [Cases, controls and observed misses](bench/standing/README.md)

[Read the transfer experiment](bench/README.md). It includes the discovery prompt, the resulting bank entry, fresh decision tasks, comparison conditions and timings. A rendered lesson and an independently verified outcome are separate observations.

Run the offline regression suite with `cargo test --locked --offline`. The native Helix DB runtime, its resident retrieval index and the decision policy ship as Rust exports. The engine builds offline with no third-party Rust crates. The optional benchmark calls an authenticated model CLI and requires jq, mktemp and GNU timeout.

Instinct and its embedded Helix DB runtime are licensed under [Apache-2.0](LICENSE). [Attribution](NOTICE)
