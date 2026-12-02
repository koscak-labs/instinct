# Native / WebAssembly runtime parity

The existing browser module compiles the engine but does not expose the new check operations. A successful browser-module build therefore did not exercise the checker. This benchmark compiles the exact shipped `json`, `kernel`, `digest` and `receipt` source into a small WASM ABI harness and invokes it with Node's WebAssembly runtime. No UI, browser storage or deployed page is changed.

Requirements: Rust with the `wasm32-unknown-unknown` target installed, Node.js, and the repository's generated Rust. No npm dependencies or private Helix compiler are needed to reproduce.

```text
cargo build --locked --offline --target-dir target
rustc --edition 2021 --target wasm32-unknown-unknown --crate-type cdylib -O bench/capability/wasm_check.rs -o target/check-kernel.wasm
rustc --edition 2021 bench/capability/wasm_parity.rs -o target/wasm-parity
target/wasm-parity target/check-kernel.wasm target/debug/instinct bench/capability/cases.json
```

The runner compares exact serialized responses, not just verdicts:

- 15 frozen development fixtures across run, validate, explain and receipt;
- replay for the 12 valid fixture requests;
- malformed, duplicate-key and oversized inputs;
- 5 additional exact-integer and Unicode controls;
- all 18 two-input three-valued `all`/`any` combinations and 3 `not` cases.

Measured locally: **101 comparisons, 0 mismatches**, including 26 extra semantic controls. WASM SHA256: `08d5c670fb070c80c8076b85fd5a4d0d77a1e06f287b6b89945e9237cd4d20e9` (compiler-dependent identity, not a required reproducible hash).

These are development cases and share the evaluator implementation. They establish runtime agreement on these inputs, not an independent proof of correctness, comprehensive fuzz coverage, or browser performance. The kernel's existing independent contract tests remain necessary. The raw pointer ABI is a test harness for a trusted caller, not a network API.
