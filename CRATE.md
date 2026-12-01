# Instinct

[![Give your AI better instincts. Koščák Labs.](https://raw.githubusercontent.com/koscak-labs/instinct/fbfdb8d0222dd389b8d2f132282197c785a7a898/docs/assets/readme/instinct.jpg)](https://koscak.ai/instinct/)

You correct your coding agent on Monday. On Tuesday a fresh session makes the same mistake, and Codex never heard about it at all.

Instinct keeps those lessons in one file on your machine. Before a decision, your agent asks it whether something similar has come up before. It gets back the lesson that fits, or nothing if none does. Every agent that points at the same file can use what the others learned. When a lesson keeps turning out wrong, Instinct stops handing it out.

It works with Claude Code, Codex, Cursor, GitHub Copilot, Gemini CLI and any other agent that can run a command or talk to an MCP server. It runs offline, and the engine has no third-party dependencies.

## Try it

With Rust 1.89 or later:

```sh
cargo install --locked instinct-cli
export INSTINCT_STORE="$(mktemp -d)/bank.hxdb"

instinct bank --title 'Run the tests offline' \
  --when 'Running the test suite in this repo' \
  --found 'Tests fail when cargo tries to reach crates.io from the CI runner' \
  --how 'Run cargo test --locked --offline' \
  --evidence 'CI failed twice online and passed offline'

instinct recall --q 'the test suite keeps failing on CI' --k 1
instinct hit in-ux8hsjq --note 'offline run passed'
```

Recall prints the lesson, and an unrelated question prints nothing. A hit raises the lesson's strength, and after repeated misses it stops being suggested. `instinct demo` runs a short offline story in a throwaway bank.

## Connect an agent

- **Claude Code:** `/plugin marketplace add koscak-labs/instinct`, then `/plugin install instinct@koscak-labs`.
- **Codex and other agents:** `npx skills add koscak-labs/instinct --skill instinct`, or print the skill with `instinct skill`.
- **Any MCP client:** run `instinct mcp` over stdio with `INSTINCT_STORE` set.

Setup for each agent, the full command list and the limits are in the [README](https://github.com/koscak-labs/instinct#readme).

## Links

- [Try the engine in your browser](https://koscak-labs.github.io/instinct/playground/)
- [Source and issues](https://github.com/koscak-labs/instinct)
- [Memory file versus Instinct bench](https://github.com/koscak-labs/instinct/tree/main/bench/flat-file)
- [Security](https://github.com/koscak-labs/instinct/blob/main/SECURITY.md)
- MCP Registry name: `mcp-name: io.github.koscak-labs/instinct`

Made by Filip Koščák at Koščák Labs. Licensed under [Apache-2.0](https://github.com/koscak-labs/instinct/blob/main/LICENSE).
