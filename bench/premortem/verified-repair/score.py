"""Score token use through the first independently verified repair, including bounded failures."""
import argparse
import json
from pathlib import Path

ARMS = ("plain", "direct", "instinct", "mismatch")
USAGE = {"input_tokens", "cache_read_input_tokens", "cache_creation_input_tokens", "output_tokens"}


def count(value):
    if type(value) is not int or value < 0:
        raise ValueError("expected a nonnegative counter")
    return value


def valid_checks(checks):
    return isinstance(checks, dict) and bool(checks) and all(type(v) is bool for v in checks.values())


def score(rows):
    if not rows:
        raise ValueError("no trials")
    pairs = {}
    starts = {}
    for row in rows:
        key = row["case"], row["arm"]
        before = row["initial_checks"]
        if key in pairs or key[1] not in ARMS or not valid_checks(before) or all(before.values()):
            raise ValueError("invalid arm or starting checks")
        if starts.setdefault(key[0], before) != before:
            raise ValueError("starting states differ across paired arms")
        turns = row["attempts"]
        if not 1 <= len(turns) <= 2:
            raise ValueError("each trial requires one or two attempts")
        tokens = calls = 0
        passed = False
        for turn in turns:
            checks, usage = turn["checks"], turn["usage"]
            if passed or not valid_checks(checks) or checks.keys() != before.keys() or set(usage) != USAGE:
                raise ValueError("inconsistent attempt, oracle or token accounting")
            tokens += sum(count(n) for n in usage.values())
            calls += count(turn["tool_calls"])
            passed = all(checks.values())
        if not passed and len(turns) < 2:
            raise ValueError("incomplete trial; do not score as a capped failure")
        pairs[key] = dict(first=all(turns[0]["checks"].values()), passed=passed, attempts=len(turns),
                          tokens=tokens, tool_calls=calls, host_probes=count(row["host_probes"]))
    if set(pairs) != {(c, a) for c in starts for a in ARMS}:
        raise ValueError("one or more paired arms are missing")
    result = {}
    for arm in ARMS:
        group = [pairs[c, arm] for c in starts]
        result[arm] = {k: sum(row[k] for row in group) for k in group[0]}
        result[arm]["tokens_on_unresolved"] = sum(row["tokens"] for row in group if not row["passed"])
    bank, plain = result["instinct"], result["plain"]
    improved = bank["passed"] > plain["passed"] or (
        bank["passed"] == plain["passed"] == len(starts)
        and all(pairs[c, "instinct"]["tokens"] < pairs[c, "plain"]["tokens"] for c in starts))
    return {"by_arm": result, "by_case": {c: {a: pairs[c, a] for a in ARMS} for c in starts},
            "instinct_met_preregistered_gate_vs_plain": improved}


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("receipts", nargs="?", type=Path, default=Path(__file__).with_name("receipts.json"))
    print(json.dumps(score(json.loads(parser.parse_args().receipts.read_text())), indent=2))
