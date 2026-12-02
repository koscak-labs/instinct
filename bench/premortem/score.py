"""Rescore captured attempts without a model, local bank, or credentials."""
import argparse
import json
from pathlib import Path

HERE = Path(__file__).resolve().parent
ARMS = ("plain", "generic", "bank")


def score(cases, receipts):
    expected = {(c["id"], a): c["answer"] for c in cases for a in ARMS}
    by_key = {(r["case"], r["arm"]): r for r in receipts}
    if len(receipts) != len(by_key) or by_key.keys() != expected.keys():
        raise ValueError("Incomplete, duplicate, or unexpected arms")
    totals = {a: dict(first=0, final=0, reads=0, tokens=0, missing=0) for a in ARMS}
    rows = []
    for key, answer in expected.items():
        case, arm = key
        r = by_key[key]
        if "infrastructure_error" in r:
            totals[arm]["missing"] += 1
            continue
        attempts = r["attempts"]
        if not 1 <= len(attempts) <= 2 or (len(attempts) == 2 and attempts[0]["answer"] == answer):
            raise ValueError(f"Unexpected retry policy for {key}")
        row = dict(first=int(attempts[0]["answer"] == answer), final=int(attempts[-1]["answer"] == answer),
                   reads=sum(len(t["reads"]) for t in attempts),
                   tokens=sum(sum(t["usage"].values()) for t in attempts))
        for metric, value in row.items():
            totals[arm][metric] += value
        rows.append({"case": case, "arm": arm, **row})
    bank = totals["bank"]
    controls_quiet = all(by_key[c, "bank"].get("hint_bytes") == 0 for c in ("agenda", "palette"))
    advance = (controls_quiet and not any(x["missing"] for x in totals.values())
               and all(bank["first"] >= totals[a]["first"] and bank["tokens"] < totals[a]["tokens"]
                       for a in ("plain", "generic")))
    return {"by_arm": totals, "cases": rows, "controls_quiet": controls_quiet,
            "advance_to_larger_trial": advance}


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("receipts", nargs="?", type=Path, default=HERE / "receipts.json")
    path = parser.parse_args().receipts
    receipts = ([json.loads(p.read_text()) for p in sorted(path.glob("*.json"))]
                if path.is_dir() else json.loads(path.read_text()))
    print(json.dumps(score(json.loads((HERE / "cases.json").read_text())["cases"], receipts), indent=2))
