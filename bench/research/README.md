# Teach the next agent which branches it can skip

In one graph-coloring experiment, pinning a label silently turned a cost of 1 into 5. The researcher banked the exact mistake. A fresh scheduling agent then recalled it before deciding whether two rooms were interchangeable. Its tool calls, the original inputs, and the answers from two control sessions are available to replay. [Run the handoff](handoff/)

## Two decisions you can try

```sh
cargo build --release --locked --offline --bin instinct
target/release/instinct research check --kind room-swap --input bench/research/rooms/equivalent.json
target/release/instinct research check --kind ramsey-core --input bench/research/ramsey/core34.json
target/release/instinct research check --kind ramsey-core --input bench/research/ramsey/core33.json
```

| Decision | What it establishes |
| --- | --- |
| [Keep one representative](rooms/) | Swapping two rooms throughout a complete assignment preserves feasibility and total cost under the submitted model. Keep each fixed point and one orientation of every pair. |
| [Prune the matched 34-vertex branch](ramsey/) | An exact check matches the labeled fixed core against the pinned Exoo witness and the hypotheses of the computational result. Every extension of that branch to 37 vertices violates a forbidden-graph condition. |
| [Explore with 33 fixed vertices](ramsey/core33.json) | Removing one more fixed vertex puts the branch outside that result. Its feasibility is unknown to this checker. |

The Helix implementations and their generated Rust ship with the engine. A banked field note suggests which decision to test. A check can succeed on an empty bank, and a hundred recorded hits cannot extend a proof to a new case. The [skill guide](../../skills/instinct/references/research.md) covers saving your own discoveries, recording outcomes and integrating the checker with an MCP client.

## Results you can reproduce

- **Search work.** The same scheduling solver visited 111,757 states unaided and 55,915 with verified symmetry across 14 instances. A direct implementation of the written tactic matched Instinct. Both preserved the optimum and all feasible swap orbits. Always applying the shortcut made three feasible instances look impossible and raised a fourth optimum from 2 to 14. [Benchmark, raw measurements and independent oracle](benchmark/)
- **Agent handoff.** The unaided, pasted-note and Instinct sessions each got 3/3 decisions and costs right. The Instinct receiver made the four expected calls and was slower on these small tasks. [Prompts, outputs and replay](handoff/)
- **Research boundary.** Two independently implemented algorithms agreed across all 38 deletion classes covering 630 labeled two-vertex deletions. The search checker recognizes the pinned computational result. Independent mathematical review of that result is tracked in the upstream proof PR. [Proof and reproduction](ramsey/)

```sh
python3 -B bench/research/verify.py target/release/instinct
python3 -B bench/research/rooms/verify.py target/release/instinct
python3 -B bench/research/benchmark/run.py target/release/instinct --out /tmp/room-search-results.json
```
