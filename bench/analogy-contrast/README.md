# Which detail changes the prediction?

The original observation comes from a concert. In the target publishing task, every missing asset arrives at 19:00, two hours after the deadline. The independent queue simulator ships at 17:00 only when a substitute is actually ready. The assistant sees the editor's recorded fallback category, which may be missing or wrong.

The fixture first issues all six predictions. It reveals one training success and one training failure, asks the engine to identify a condition, and saves that response before releasing the remaining outcomes. A second call explicitly withholds those four case IDs from training and checks that the condition is the same. A stale record and an absent record make this a test of both failure and abstention. Each case uses a new ID. The inferred condition was “the issue has no fallback.” The four held-out editions yielded two correct decisions, one wrong decision when a ready flag was stale, and one abstention for a missing flag. The candidate remained a hypothesis. [Recorded results](results.json) · [Frozen protocol](protocol.sha256) · [Queue simulator and replay](verify.py)

```sh
python3 -B bench/analogy-contrast/verify.py target/debug/instinct
```
