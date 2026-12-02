# Checking a frozen hypothesis

**Development example, not held-out evidence.** This example runs from a clean clone and needs only the binary built from that clone. It does not learn a new rule or require an unmerged research engine.

`intuition-hypothesis.json` is frozen output from an earlier local run of the public two-world nested-relation example at research commit `6ed2a848c3647ab634756539796a228bf791db19`. Its input is retained in `intuition-bridge.json`. The fixture proposes four-step endpoints after composing a learned two-step relation. That proposal is data, not evidence that it is true.

The example independently traverses the target graph four times, then sends predicted and measured endpoint sets to `instinct_check` over MCP. Three controls:

1. Complete target evidence matches the frozen prediction → pass.
2. A deliberately supplied empty endpoint set models a hidden final stop → fail.
3. Completeness is not asserted → abstain.

The hidden stop is a synthetic negative control, not a physical intervention. The kernel labels these inputs caller-reported and authorization not evaluated. No hit, promotion or durable outcome is recorded. This demonstrates checking an already-supplied hypothesis, not autonomous intuition, cross-domain utility or economic gain.

From a clean checkout:

```text
cargo build --locked --offline
cargo run --locked --offline --example intuition-bridge -- target/debug/instinct
```

If `CARGO_TARGET_DIR` is customized, pass that target's actual binary path instead. The example invokes only that explicit executable, never commands from the prediction.

Expected output:

```text
observed target: hypothesis -> pass
hidden final stop: hypothesis -> fail
unmeasured target: hypothesis -> abstain
PASS 3 controls; demonstration only, no cross-domain utility or learning gain claimed
```

Fixture provenance: research binary SHA256 `3881ef0c6453ee739ec0d0e78cbb5ac3ca4dcc90d77e69a01a55bb1faca95894`, clean source checkout `6ed2a84`. This identifies the original local producer; it is not a reproducible-build attestation. Integrating accepted learning code remains separate work.
