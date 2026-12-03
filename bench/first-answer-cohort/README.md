# Does Instinct resolve people's issues on the first attempt?

Use a local JSONL file for each opt-in trial cohort. Before seeing the answer, obtain consent, agree on the observable requirement, and enroll each consecutive reported episode. Keep the agreed check privately with the evaluator. Use a short category such as `repeated correction`. Omit names, prompts and client details.

Append one enrollment event before the agent attempts the task. After checking its first answer, append one outcome. A successful retry still counts as a first-answer miss. Use `unverifiable` when the check cannot be made. An enrolled episode without an outcome stays in the denominator as pending.

Synthetic example of the event format:

```jsonl
{"event":"enroll","episode":1,"consent":true,"issue":"missing project convention"}
{"event":"outcome","episode":1,"first_answer":"resolved"}
```

Run `python3 bench/first-answer-cohort/score.py LEDGER.jsonl`. Report resolved / enrolled, the issue mix and the pending and unverifiable counts. A zero denominator yields a null rate. A volunteer cohort measures its own cases; estimating coverage for a wider population requires a sample from that population. Compare matched tasks with and without Instinct separately to estimate benefit.
