# Instinct

**Give your next agent the instincts your last one earned.**

Ever spend a whole chat teaching an AI how to get one thing right, then watch the next chat make the same mistake? Instinct gives that hard-won lesson somewhere to go. It remembers the situation, the move that worked, the evidence and the reason to do something different next time.

Instinct is local-first **decision memory for AI agents**. Its retrieval-augmented generation (RAG) engine finds relevant experience before an agent chooses its next move. Claude Code, Codex and custom MCP clients can share one private Helix DB bank. Methods that depend on a particular machine can stay scoped to it.

```sh
cargo install --locked instinct-cli
instinct demo
```

The demo runs offline with a disposable bank. Try `instinct skill` for the portable agent instructions or `instinct skill --guide` to connect a persistent bank. The engine is written in Rust and Helix with zero third-party Rust dependencies.

In one published handoff, Claude learned from a badge reprint. A fresh Codex received a different roster and produced four correct badges, including two people named Jules. The inputs, outcomes and cases where memory made no difference are public. [Inspect the experiment](https://github.com/koscak-labs/instinct/tree/main/bench/relay)

[Try Instinct in your browser](https://koscak.ai/instinct/) · [Get the agent skill](https://github.com/koscak-labs/instinct/tree/main/skills/instinct) · [Contribute to Instinct and Helix DB](https://github.com/koscak-labs/instinct/blob/main/CONTRIBUTING.md)

Created by Filip Koščák at Koščák Labs. Distributed under Apache-2.0.
