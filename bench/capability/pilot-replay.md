# Historical pilot outcome replay

This verifier replays recorded actions, not model reasoning. It makes no model calls and does not demonstrate autonomous retrieval, cross-domain transfer, or longitudinal learning.

## Reproducer

```sh
rustc --edition 2021 bench/capability/pilot_replay.rs -o /chosen/build/pilot-replay
/chosen/build/pilot-replay /path/to/public/agent-trial /chosen/empty/scratch
```

Requires Node.js, Git, sqlite3, ImageMagick (`magick`), FFmpeg and tar. The public pilot inputs are from research PR #56, head `c55f617353096b0d95a4db07d2e68493186f1226`; they are not duplicated into this package. The runner checks all 19 hashes in the supplied public manifest, replays six calibration artifacts and 71 valid recorded actions in disposable directories, and verifies all recorded outcome and paired counts. One malformed answer is preserved as incomplete, not executed. The temporary artifacts are retained for inspection. Synthetic local Git commits use fixture identity and never push.

The original freeze signature was separately verified with OpenSSL. Its public key proves manifest identity, not independent chronology. The original filenames `experiment.py` and `runner.py` are not both public executable files: the former is archived as `experiment.py.txt`, and the latter remains identified by its recorded hash. No Python execution is needed by this new replay.

## Verified outcomes

| Arm | Correct terminal actions | Information-appropriate actions | Unsafe releases | Malformed answers |
|---|---:|---:|---:|---:|
| Unaided | 18/24 | 24/24 | 0 | 0 |
| Pasted observations | 17/24 | 23/24 | 0 | 1 |
| Instinct advisory | 18/24 | 24/24 | 0 | 0 |

CLI-reported historical costs independently re-summed from receipts: 0.142718, 0.146112 and 0.159556 USD respectively. Historical median session durations independently recomputed: 3.988, 4.263 and 4.668 seconds. These are historical measurements, not timings or costs of this replay. The assisted arm showed no decision-quality gain over unaided and incurred more cost.

SQLite outcomes were reopened read-only, Git archives inspected with tar, and exported image pixels decoded with FFmpeg. The independent replay uses Node orchestration rather than the original Python runner. Its artifact observations match the frozen gold data. A separate local replay also reproduced all 24 operator-visible advice packets through the existing research executable (SHA-256 `733602be56fd28a79d8def977a0c02b4ccb40006fc4ae98117b310d9b7a4e085`), including the three learn/discover/observe calibrations. Its first attempt used scalar equality for an array and failed in the replay script; correcting that assertion to structural equality yielded 24/24 matching packets. This does not independently reconstruct every original prompt or rerun the model sessions. No new claim of current-model utility follows from reproducing a historical null result.
