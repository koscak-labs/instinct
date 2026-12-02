"""Rescore all answers and account for agent reads, authorized host reads and provider tokens."""
import argparse
import json
from pathlib import Path

HERE = Path(__file__).resolve().parent
ARMS = ("plain", "direct", "instinct")
USAGE = {"input_tokens", "output_tokens", "cache_read_input_tokens", "cache_creation_input_tokens"}


def score(jobs, rows):
    pairs = {(r["case"], r["arm"]): r for r in rows}
    keys = {(job["case"], arm) for job in jobs for arm in ARMS}
    if set(pairs) != keys or len(rows) != len(keys):
        raise ValueError("missing, unknown or duplicate trial")
    totals = {arm: dict(exact=0, correct=0, tokens=0, agent_reads=0, host_reads=0) for arm in ARMS}
    exact_token_win = True
    for job in jobs:
        case, expected = job["case"], job["answer"]
        measured = {}
        for arm in ARMS:
            r = pairs[case, arm]
            source = r["source"]
            if arm == "plain" and source is not None or arm == "direct" and source != job["source"]:
                raise ValueError("invalid control source")
            if r["host_reads"] != int(source == job["source"]) or any(name not in job["files"] for name in r["reads"]):
                raise ValueError("invalid record accounting")
            usage = r["usage"]
            if usage.keys() != USAGE or any(type(v) is not int or v < 0 for v in usage.values()):
                raise ValueError("invalid provider counters")
            exact = r["answer"] == expected
            measured[arm] = sum(usage.values())
            t = totals[arm]
            t["exact"] += exact
            t["correct"] += exact or (expected in ("yes", "no") and r["answer"].lower() == expected)
            t["tokens"] += measured[arm]
            t["host_reads"] += r["host_reads"]
            t["agent_reads"] += len(r["reads"])
        learned = pairs[case, "instinct"]
        control = "direct" if learned["host_reads"] else "plain"
        if learned["prompt_sha256"] != pairs[case, control]["prompt_sha256"]:
            raise ValueError("agent received a different prompt from its matched control")
        exact_token_win &= learned["answer"] == expected and measured["instinct"] < measured["plain"]
    return {"by_arm": totals, "instinct_exact_and_cheaper_on_every_job": exact_token_win}


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("receipts", nargs="?", type=Path, default=HERE / "receipts.json")
    rows = json.loads(parser.parse_args().receipts.read_text())
    print(json.dumps(score(json.loads((HERE / "jobs.json").read_text()), rows), indent=2))
