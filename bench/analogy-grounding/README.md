# Does a lesson still apply?

A source edit can change a generated file or leave its contents identical. This benchmark records the edit and the observed artifact bytes. It also checks whether an inserted bookkeeping step misdirects an agent to something it cannot change.

## Learning from build outcomes

The teacher replaces the text behind two filesystem links and reads the new bytes from the outer link. Two target projects each declare the same two-stage graph. GNU Make and Ninja execute a direct copy, an uppercase transform, a byte count and an order-only dependency. Every edit replaces five bytes with five different bytes. The harness records the final artifact digest before and after the edit, including a no-edit control.

Every proposal is issued before its verdict enters the bank. The grounded arm declares the input and measured output plus the recipe and dependency settings taken from the project definition. Both orders run twice under fresh case IDs. The second pass tests reuse on the **same four configurations**. Here are the totals across both tools for each order.

| Verdicts seen first | Mode | First pass correct / wrong / abstained | Second pass correct / wrong / abstained |
| --- | --- | --- | --- |
| Failures | Original domain-wide feedback | 0 / 2 / 6 | 0 / 0 / 8 |
| Failures | Grounded with setup conditions | 4 / 4 / 0 | 4 / 0 / 4 |
| Successes | Original domain-wide feedback | 4 / 2 / 2 | 0 / 0 / 8 |
| Successes | Grounded with setup conditions | 4 / 4 / 0 | 4 / 0 / 4 |

Scoping a failure preserves correct suggestions in the other configurations. It also allows first-time guesses for the other failing configuration. These are small, controlled interventions. A first-time hypothesis still needs a check. [Executable experiment](verify.py)

## Choosing an endpoint

Eight encodings of the same situation cover renamed objects, shuffled facts, distractions, ambiguity and an inserted bookkeeping step. For both roles, the grounded arm admits every visible real entity. Only the bookkeeping proxy is excluded. No target role identifies the expected answer by itself.

Over 64 cases both modes issued the same 48 correct hypotheses and abstained on the same eight ambiguous cases. Graph-only matching named the proxy in the eight target-only subdivisions. With declared roles, the matcher abstained on all eight. When both situations included the bookkeeping step it recovered all eight correct endpoints. The check demonstrates the value of accurate role declarations. The engine cannot recognize an arbitrary bookkeeping proxy from its opaque name. [Representation replay](representation.py)

## Fresh-agent pilot

Across 72 Claude sessions on Git packaging, database integrity and image export, both unaided and Instinct-assisted agents made 18 verified decisions and appropriately requested inspection in all six underdetermined cases. Pasted experience yielded 17 verified decisions, six appropriate inspections and one malformed response. The assisted agent overrode six false hypotheses. [Results, costs, blinded scoring and replay](agent-trial/README.md)

## Run

From the repository root, with Python 3, GNU Make, Ninja and standard Unix text utilities installed:

```sh
cargo build --locked --offline --bin instinct
python3 -B bench/analogy-grounding/verify.py target/debug/instinct --out build-outcomes.json
python3 -B bench/analogy-grounding/representation.py --binary target/debug/instinct
```

Pass `--legacy-binary PATH` to the build experiment to run the domain-wide control against the original PR executable at commit `0bedc70c2067fd9976a1ab4201fcc4be3d7e49da`. Temporary stores are isolated from the user's bank.
