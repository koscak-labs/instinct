"""Compare two local Instinct binaries on identical warmed, offline, 2,000-lesson lookups."""
import argparse
import json
import os
from pathlib import Path
from statistics import median
import subprocess
import tempfile
from time import perf_counter

TOPICS = ["delivery", "document", "booking", "report", "archive", "meeting", "page", "form"]


def situation(i):
    return f"check the {TOPICS[i % len(TOPICS)]} confirmation for ticket{i:04}"


def write_bank(path):
    with path.open("w", encoding="utf-8") as bank:
        for i in range(2000):
            cue = situation(i)
            key = f"in-item{i:04}"
            lesson = dict(kind="discovery", id=key, ts=1700000000 + i, title=cue, when=cue,
                          found="Draft was stale.", how="Open the signed receipt.", evidence="Synthetic.",
                          tags="", source="banked", state="candidate")
            print(json.dumps(lesson), file=bank)
            for j in range(2):
                hit = dict(kind="hit", id=key, ts=1800000000 + 2*i + j, outcome_id=f"{i}-{j}")
                print(json.dumps(hit), file=bank)


def compare(binaries, root):
    env = {k: v for k, v in os.environ.items() if not k.startswith("INSTINCT_")}
    bank = root / "bank.jsonl"
    env.update(INSTINCT_TEAM="0", INSTINCT_STORE=str(bank), INSTINCT_STARTER="0")
    write_bank(bank)
    jobs = [(situation(i), f"in-item{i:04}") for i in (0, 12, 225, 746, 1234, 1999)]
    jobs += [("pottery wheel instruction", None), ("unrelated oat pudding", None)]
    samples = [[], []]
    for cycle in range(3):
        for i, (query, expected) in enumerate(jobs):
            outputs = []
            for n in ((0, 1) if i % 2 == 0 else (1, 0)):
                start = perf_counter()
                output = subprocess.check_output([binaries[n], "decide", "--q", query], env=env, cwd=root)
                elapsed = 1000 * (perf_counter() - start)
                outputs.append(output)
                if cycle > 0:
                    samples[n].append(elapsed)
            if outputs[0] != outputs[1]:
                raise ValueError(f"Different packets for {query!r}")
            entries = json.loads(outputs[0])["experiences"]
            if (entries[0]["id"] if entries else None) != expected:
                raise ValueError(f"Incorrect selection for {query!r}")
    return {"paired_queries": 3 * len(jobs), "timed_pairs": len(samples[0]),
            "before_median_ms": round(median(samples[0]), 2), "after_median_ms": round(median(samples[1]), 2)}


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("before", type=Path)
    parser.add_argument("after", type=Path)
    args = parser.parse_args()
    with tempfile.TemporaryDirectory() as tmp:
        print(json.dumps(compare([args.before.resolve(), args.after.resolve()], Path(tmp))))
