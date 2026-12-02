# Repeated supplied-fact checks: development measurements

Decision: **do not add a production cache from this benchmark alone.** Exact-byte repeats make reuse cheap, but real caller reuse rates and end-to-end benefit are unmeasured. Observation results must not be reused merely because a policy request is unchanged.

Base: `4583de64be28529ceb9c5ca528521b1ee0f4f52f`. Optimized std-only Rust runner imports the shipped parser/kernel. Node, model calls, filesystem observation and network activity are not involved in the measurements.

Seven samples of 200 calls per arm. Table gives median microseconds per call, including the first miss for repeated memo runs and output cloning on every hit.

| Members | Direct pre-parsed predicate | Full repeated request | Memo, 199/200 hits | Full alternating request | Memo, 0/200 hits |
|---:|---:|---:|---:|---:|---:|
| 8 | 0.226 | 17.750 | 0.145 | 18.625 | 18.240 |
| 128 | 3.002 | 79.937 | 0.565 | 81.139 | 82.728 |
| 2,048 | 42.872 | 833.761 | 6.781 | 853.102 | 881.401 |

The direct predicate is a lower-bound comparator: it starts from parsed sets and returns only a boolean. It does not provide strict JSON validation, scoped assumptions, witness serialization or the complete protocol. The memo is benchmark-only and holds exactly one complete input/result pair; it compares all input bytes and caches no ambient facts.

At 2,048 members, the identical-request arm saved about 827 µs/call versus reparsing. The zero-hit arm was about 28 µs/call slower. Seven-sample ranges overlap in the zero-hit comparisons; these results do not establish a precise regression percentage or a deployment threshold. No significance claim is made.

All 18 correctness comparisons passed, including fail, unknown-completeness and changed-scope controls. This is not exhaustive cache-invalidation proof. Request sizes were 589, 3,949 and 57,709 bytes; outputs 251–254 bytes.

## Reproduction

```text
rustc --edition 2021 -O bench/capability/reuse.rs -o target/check-reuse
target/check-reuse
```

Create `target` first if absent. Consumers build the generated Rust without the private Helix compiler. The original source is `reuse.hlx`; maintainer regeneration follows the repository's pinned export process.

`reuse-results-v2.json` contains medians and ranges. `reuse-results-exploratory.json` preserves the first run, which used one set object on both sides of the direct predicate and fixed ordering for the alternating arms. The corrected run uses separate equal sets and counterbalances both kernel/memo orderings. This adjustment was made after inspecting the first run and is disclosed in `reuse-PROTOCOL.md`; neither run is held out.

Corrected binary SHA256: `e7a29b429c8878b5e60f17cec98a867f6238fe988e113935bede238c2c3bfffa`.

Next evidence needed: a consented, synthetic or explicitly scoped real caller workload with input reuse frequency, total call overhead and memory budget measured prospectively. No private banks or transcripts were read to obtain this benchmark.
