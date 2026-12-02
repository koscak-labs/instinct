# Catch a repeated mistake before another retry

Four earlier repairs made the destination page look right while the first redirect still failed on an alternate hostname. Each passed eight of ten checks. We replayed two different failed patches from that incident and gave Astra the same correction in Claude Code. The two other archived patches supplied evidence that checking the first hop could detect this mistake. Each trial stopped on ten passing checks or after a second attempt in the same session.

| What the agent received | A first check | A tokens through pass | B first check | B tokens through pass |
| --- | ---: | ---: | ---: | ---: |
| Correction alone | 8/10 | 32,506 | 10/10 | 8,204 |
| Correction plus current first-hop observation | 10/10 | 22,525 | 10/10 | 9,765 |
| Instinct selected the same observation | 10/10 | 10,921 | 8/10 | 22,011 |
| Instinct selected expected and observed first hops | 10/10 | 4,722 | 10/10 | 7,953 |

Every arm eventually passed all ten checks. Selecting the observation alone missed the preregistered improvement criterion. Direct and Instinct supplied identical first prompts on each patch, yet their costs varied considerably.

The final row is an exploratory follow-up. The host ran the same request against the candidate and a known-good revision, then attached a short description of the difference. This supplied a missing piece of the routing contract. Both repairs passed on their first attempt. On patch B, the difference from the plain run was only 251 tokens. A hard-coded choice of the same verifier could also supply this comparison. With one historical incident, one model, and one trial per cell, these results cannot establish typical savings or the contribution of learned selection.

## Check the scores

Run this from the checkout or the unpacked crate.

```sh
python3 bench/premortem/verified-repair/score.py
```

The scorer sums reported input, cache-read, cache-creation, and output tokens across attempts. It counts agent tool calls and host probes separately. Host probes per arm were zero, one, one, and two per patch respectively. These token totals do not include local verifier compute. Receipts contain check outcomes and usage. During the original audit, each recorded edit was reapplied to a fresh disposable copy and the ten checks were rerun. The private site fixtures and model sessions are retained outside this repository. The public command reproduces the arithmetic.

[Trial protocol](PROTOCOL.md) · [Receipts](receipts.json) · [Host adapter](../../../integrations/premortem/README.md)
