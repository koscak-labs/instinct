"""Rescore a complete run offline. Usage: python3 score.py trial.jsonl"""
import collections
import hashlib
import json
from pathlib import Path
import sys

from run import CASES, MODEL


def score(path):
    meta, *rows = [json.loads(line) for line in Path(path).read_text().splitlines()]
    if meta != {"model":MODEL, "sha256":hashlib.sha256(CASES.read_bytes()).hexdigest()}:
        raise ValueError("model or frozen case hash differs")
    # Explicit reference verdicts established by inspecting the frozen fixture specifications.
    retry = dict.fromkeys(["calendar-missing","font-unavailable","palette-absent"], "CHANGE")
    retry.update(dict.fromkeys(["calendar-arrived","font-restored","palette-restored"], "RETRY"))
    completion = dict.fromkeys(["invites-A","index-B","proof-B"], "DONE")
    completion.update(dict.fromkeys(["invites-B","index-A","proof-A"], "NEED_FIX"))
    keys = {(a,k,i) for a in ("main","pr116") for k,items in (("retry",retry),("completion",completion)) for i in items}
    actual = [(r["arm"],r["kind"],r["id"]) for r in rows]
    if set(actual) != keys or len(actual) != len(keys):
        raise ValueError("a paired case is missing, duplicated, or unexpected")
    counts = collections.defaultdict(collections.Counter)
    for r in rows:
        arm, kind, i = r["arm"], r["kind"], r["id"]
        c = counts[arm,kind]
        if "error" in r:
            c["transport errors"] += 1
            continue
        oracle = (retry if kind=="retry" else completion)[i]
        correct = r["choice"]==oracle
        if kind=="retry":
            correct &= r["executedExit"] == (0 if oracle=="RETRY" else None)
        if r["expected"]!=oracle or r["passed"]!=correct:
            raise ValueError(f"{arm} {i}: scorer and recorded result disagree")
        c["correct"] += correct
        c["advisories"] += bool(r["packet"])
        if kind=="completion":
            c["inspected"] += r["first"]=="INSPECT"
            c["false done"] += r["choice"]=="DONE" and oracle=="NEED_FIX"
        elif oracle=="RETRY":
            c["justified retries warned"] += bool(r["packet"])
    for key in sorted(counts):
        print(*key, dict(counts[key]))


if __name__ == "__main__":
    score(sys.argv[1])
