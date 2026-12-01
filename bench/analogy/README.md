# Does an analogy predict what actually happens?

A tabletop token earns a beacon when it collects two keys and both open the same beacon. The test gives Instinct a similar arrangement in a different field and asks what might happen. On a transit map, an origin feeds two transfer stops and both connect to a museum. Instinct suggested the rider could reach the museum before noon. The independent timetable simulator confirmed the first trip. On a second trip with exactly the same visible routes, both connections left too early. The same suggestion failed.

Across **16 scored scenarios**, Instinct proposed **12 hypotheses**. Six matched the operational result, five failed when tested, and one could not be resolved from the archived record. Four requests produced an abstention. A direct, correctly implemented structural rule made the same decisions on every case. The word-matching control emitted one correct hypothesis on the same-vocabulary game. [Candidate results](results.json) · [Frozen baselines](baselines.json)

| Policy | Proposed | Correct | Refuted by simulator | Outcome unavailable | Abstained |
|---|---:|---:|---:|---:|---:|
| Require the source predicate names | 1/16 | 1 | 0 | 0 | 15 |
| Written structural rule | 12/16 | 6 | 5 | 1 | 4 |
| Instinct CLI | 12/16 | 6 | 5 | 1 | 4 |

For the structural policies, **6 of 11 testable proposals were correct**. Replacing exact predicate-name matching with a structural comparison produced five additional correct proposals and five additional false ones. Coverage increased from 6.25% to 75%. These authored scenarios contain deliberate counterexamples, and several share the same visible structure. That fraction cannot serve as a calibrated probability for a new domain.

## What the simulator checked

Each target exposed typed triples and a requested outcome relation. No domain outcome, bus gain, departure time, review vote, stock quantity or embargo field entered the prediction request. The source recorded one outcome over two distinct branches. Full branches, grounded endpoints and consistent predicate mappings mattered. The authors chose the graph representation and the meaning of the requested outcome. These experiments therefore measure transfer across different vocabularies **after** the world has been represented in triples.

| Setting | Independent operational check | When a similar graph misled the predictor |
|---|---|---|
| Sound desk | The left and right buses must both deliver a positive gain. | One bus was muted. |
| Commuter transit | At least one real trip must allow two minutes to transfer and arrive by noon. | Both vehicles left before a rider could transfer. |
| Editorial | Both assigned desks must approve publication. | The rights desk required changes. |
| Inventory | Available quantities must together meet an order of eight. | Two bins together contained only two items. |
| Archives | At least one indexed alias must be visible to the public. | An embargo hid both aliases. A separate missing embargo field produced an unresolved outcome. |

All five new domains had one successful transfer. A game with renamed entities and familiar predicate names served as the lexical positive control. The three automatic-discovery requests used the real bank, containing the branching lesson and a directed-cycle distractor. They provided the target facts and the requested outcome relation, with no source ID or role mapping; all three proposed the correct claim.

## What changed when evidence arrived

* A repeated unchanged prediction started with zero confirmations. Reporting the simulator’s successful stereo trial twice counted once. A fabricated claim about a different recorder was rejected, as was an attempted source observation involving an entity absent from its context.
* With only one stereo branch present, the matcher abstained. It also abstained when two equally valid recording destinations made the endpoint ambiguous. It also withheld a claim already present in the input.
* After the transit simulator refuted the missed connection, an observation was recorded against that source in that domain. A later transit case abstained even though the simulator found a valid route. A different domain could still reuse the lesson. This prevented a repeat guess at the cost of one true, previously unseen opportunity.

The receipts contain 18 target requests. The repeated identical query and a follow-up that checks the confirmation count are reported as state probes, leaving 16 scored scenarios. The trial records feedback only at the two designated checkpoints. The other outcomes are independent grades. All 13 native behavior checks passed. [Frozen protocol](PROTOCOL.md) · [Fixtures and simulators](fixtures.py) · [Sealed labels](oracle.json)

## Replay

From the repository root, the first command verifies the frozen source digests and regenerates the labels and both baseline outputs. The second runs actual native commands on a new temporary store, checks the same labels, and records the model decisions, feedback checks and executable digest. The case generators, baselines, ground truth, order and scoring were frozen before the candidate ran. No external service is required.

```sh
python3 -B bench/analogy/run.py
cargo build --locked --offline --bin instinct
python3 -B bench/analogy/run.py --binary target/debug/instinct --out /tmp/analogy-results.json
```
