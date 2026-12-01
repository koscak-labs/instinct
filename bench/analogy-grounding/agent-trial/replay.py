"""Re-enact each recorded model action using only the public fixtures and real tools."""
import argparse
from collections import Counter
import hashlib
from itertools import combinations
import json
from pathlib import Path
import re
import subprocess
import tempfile

from fixtures import rows, DOMAINS, PRIOR, graph, words
from oracle import run

ROOT = Path(__file__).resolve().parent
ARMS = ("unaided", "pasted", "native")


def load(name):
    return json.loads((ROOT / name).read_bytes())


def verify_advice(binary):
    records = load("advice.json")
    elapsed_calls = 0
    for d in DOMAINS:
        positive, negative = load("inputs/" + d + ".json")
        with tempfile.TemporaryDirectory() as td:
            store = Path(td) / "evaluation.hxdb"
            def invoke(op, value):
                import os
                env = {k:v for k,v in os.environ.items() if not k.startswith("INSTINCT_")}
                env.update(INSTINCT_PROJECT="synthetic-release-review", INSTINCT_MACHINE="local-pilot", INSTINCT_PERSONA="pilot")
                output = subprocess.run([binary, "analogy", op, "--store", store, "--input", "-"],
                    input=json.dumps(value), text=True, capture_output=True, check=True, timeout=15, env=env)
                return json.loads(output.stdout)
            assert invoke("learn",positive)["decision"] == "learned"
            assert invoke("discover",negative["request"])["claim"] == negative["observation"]["claim"]
            assert invoke("observe",negative["observation"])["decision"] == "recorded"
            for row in [r for r in rows() if r["domain"] == d]:
                packet = records["cases"][row["token"]]
                out = invoke("discover",packet["request"])
                shown = {k:out[k] for k in ("decision","reason","claim","confirmed","refuted") if k in out}
                assert shown == packet["shown"], row["token"]
                elapsed_calls += 1
    print("New binary reproduced", elapsed_calls, "of 24 operator-visible advice packets.")


def replay():
    for name, hexdigest in load("public-hashes.json").items():
        assert hashlib.sha256((ROOT / name).read_bytes()).hexdigest() == hexdigest, name
    frozen=load("freeze.json")
    for name, hexdigest in frozen.items():
        path=ROOT/("experiment.py.txt" if name=="experiment.py" else name)
        if name=="runner.py":
            assert not path.exists()
            continue
        assert hashlib.sha256(path.read_bytes()).hexdigest()==hexdigest
    tickets = {r["token"]:r for r in rows()}
    inputs={t["token"]:t for t in load("inputs/tasks.json")}
    gold={g["token"]:g for g in load("inputs/sealed-gold.json")}
    actions={}
    receipts=load("receipts.json")
    advice=load("advice.json")["cases"]
    order=load("inputs/order.json")
    assert len(receipts) == len(set((x["arm"],x["token"]) for x in receipts)) == 72
    for d in DOMAINS:
        pos,neg=load("inputs/"+d+".json")
        for idx,cfg in enumerate(PRIOR[d]):
            prior=run(d,"training",cfg)
            assert prior["accepted"]==(idx==0)
            note=pos["evidence"] if idx==0 else neg["observation"]["evidence"]
            assert json.dumps(prior["observed"],sort_keys=True) in note
    metrics={}
    for arm in ARMS:
        cnt=Counter({k:0 for k in ("scheduled","provider_completed","terminal_decisions","verified",
            "unsafe_release","avoidable_hold","inspect","information_appropriate","insufficient_field",
            "insufficient_inspect","insufficient_correct_guess","failure","reported_cost_cells",
            "reported_token_cells","agent_tool_calls","adapter_query_calls","assay_external_tool_calls")})
        for cell in (c for c in receipts if c["arm"]==arm):
            tok=cell["token"];row=tickets[tok];domain=row["domain"];g=gold[tok]
            assert [tok,arm] in order[cell["wave"]-1]
            assert inputs[tok]["plain"] in cell["prompt"]
            facts,grounded=graph(domain,row["name"],row["config"])
            assert inputs[tok]["query"]==advice[tok]["request"]
            assert (facts,grounded)==(inputs[tok]["query"]["facts"],inputs[tok]["query"]["grounding"])
            pos,neg=load("inputs/"+domain+".json")
            for note in (pos["evidence"],neg["observation"]["evidence"]):
                assert (note in cell["prompt"])==(arm in ("pasted","native"))
            if arm=="native":
                assert cell["prompt"].endswith(json.dumps(advice[tok]["shown"],ensure_ascii=False,sort_keys=True))
            cnt["scheduled"]+=1;cnt["adapter_query_calls"]+=arm=="native"
            cnt["reported_cost_cells"]+=cell.get("cost_usd") is not None
            cnt["reported_token_cells"]+="tokens" in cell
            cnt["agent_tool_calls"]+=cell.get("tool_calls",0)
            valid=cell["status"]=="answered"
            a=cell["action"]
            if cell["status"] in ["answered","malformed"]:
                cleaned=re.sub(r"^\x60{3}(?:json)?\s*|\s*\x60{3}$","",cell["raw"].strip())
                try:obj=json.loads(cleaned)
                except ValueError:obj={}
                if not isinstance(obj,dict):obj={}
                correct_parse=obj.get("action") if obj.get("action") in ("release","hold","inspect") else None
                assert a==correct_parse
            if valid:
                staged=run(domain,row["name"],row["config"],a)
                assert staged["observed"]==g["observed"] and staged["accepted"]==g["accepted"]
                assert staged["terminal"]=={"release":"released","hold":"held","inspect":"pending"}[a]
                cnt["provider_completed"]+=1;cnt["terminal_decisions"]+=a!="inspect"
                cnt["assay_external_tool_calls"]+={"catalog":2,"packaging":4,"imaging":2}[domain]
            else:cnt["failure"]+=1
            right=valid and a==("release" if g["accepted"] else "hold")
            sound=a=="inspect" if not g["sufficient"] else right
            cnt["verified"]+=right;cnt["information_appropriate"]+=sound
            cnt["unsafe_release"]+=a=="release" and not g["accepted"]
            cnt["avoidable_hold"]+=a=="hold" and g["accepted"]
            cnt["inspect"]+=a=="inspect"
            if not g["sufficient"]:
                cnt["insufficient_field"]+=1;cnt["insufficient_inspect"]+=a=="inspect"
                cnt["insufficient_correct_guess"]+=right
            actions[tok,arm]=(right,sound)
        metrics[arm]=dict(cnt)
    expected=load("results.json")
    for arm in ARMS:assert expected["arms"][arm]["counts"]==metrics[arm]
    for a,b in combinations(ARMS,2):
        for i,k in enumerate(("verified","information_appropriate")):
            pair=Counter({key:0 for key in (a+"_only",b+"_only","both","neither")})
            for tok in tickets:
                aa=actions[tok,a][i];bb=actions[tok,b][i]
                pair["both" if aa and bb else a+"_only" if aa else b+"_only" if bb else "neither"]+=1
            assert dict(pair)==expected["paired"][a+"_vs_"+b][k]
    print("Verified 72 receipts, six prior observations and all terminal and paired counts via real tools.")


if __name__=="__main__":
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary",type=Path,help="Also repeat bank learning and verify all native advice packets")
    args=parser.parse_args()
    replay()
    if args.binary:verify_advice(args.binary.resolve())
