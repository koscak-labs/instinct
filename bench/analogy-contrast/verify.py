"""Withhold target outcomes while learning a condition, then check on an independent queue."""
from pathlib import Path
import argparse
import json
import os
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[2]

# (case, observed fallback category, substitute actually ready).
# The training split and the exceptional held-out outcome are fixed before execution.
EDITS = [("train-a","none",False), ("train-b","ready",True),
         ("blind-a","none",False), ("blind-b","ready",True),
         ("blind-c","ready",False), ("blind-d",None,True)]
TRAIN = 2

def run(binary, bank):
    calls = []
    def call(op, payload):
        command = [binary, "analogy", op, "--store", bank, "--input", "-"]
        result = subprocess.run(command, input=json.dumps(payload), text=True, capture_output=True,
                                check=True, env={k:v for k,v in os.environ.items() if not k.startswith("INSTINCT_")})
        return json.loads(result.stdout)
    source = json.loads((ROOT/"skills/instinct/references/analogy-demo.json").read_text())[0]["input"]
    call("learn", source)
    for case, category, actual_ready in EDITS:
        end_time = 17
        asset_arrival = 19
        actual_publication = min(asset_arrival, end_time) if actual_ready else asset_arrival
        target = {"domain":"publishing","case":case,"facts":[["issue","needs","layout"],["layout","needs","photo"]],
                  "outcome_relation":"held-up-by"}
        if category is not None:
            target["facts"].append(["issue","fallback-state",category])
        result = call("discover", target)
        assert result["decision"] == "hypothesis" and result["claim"] == ["issue","held-up-by","photo"], result
        calls.append({"id":result["id"], "domain":"publishing","case":case,"claim":result["claim"],
                      "confirmed":actual_publication>end_time, "evidence":f"Synthetic queue: deadline {end_time}, actual publication {actual_publication}."})
    query = {"domain":"publishing","id":source["id"],"measurements":["fallback-state"],"holdouts":[]}
    for record in calls[:TRAIN]:
        call("observe",record)
    before = call("contrast",query)
    assert before["decision"] == "candidate_condition" and len(before["candidates"]) == 1, before
    learned = before["candidates"][0]
    assert (learned["role"],learned["predicate"],learned["value"]) == ("subject","fallback-state","none"), learned
    for record in calls[TRAIN:]:
        call("observe",record)
    after = call("contrast",{**query,"holdouts":[x["case"] for x in calls[TRAIN:]]})
    blind, = after["candidates"]
    assert all(learned[k] == blind[k] for k in ("role","predicate","value","contrast_values","train_confirmed","train_refuted")), after
    assert (blind["holdout_hits"],blind["holdout_misses"],blind["holdout_abstentions"]) == (2,1,1), after
    return {"condition_before_holdout_outcomes":before, "replay_with_holdouts":after}

if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("binary",type=Path)
    p.add_argument("--out",type=Path)
    args = p.parse_args()
    with tempfile.TemporaryDirectory() as work:
        result = run(args.binary.resolve(strict=True),Path(work)/"study.hxdb")
    data = json.dumps(result, indent=2) + "\n"
    if args.out:
        args.out.write_text(data)
    else:
        print(data,end="")
