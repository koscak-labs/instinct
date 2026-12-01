"""Reproduce the sealed analogy trial or inspect the two pre-candidate baselines."""
import argparse
from hashlib import sha256
from itertools import permutations
import json
from pathlib import Path
import subprocess
import tempfile

from fixtures import CASES, DISTRACTOR, SOURCE, make

HERE = Path(__file__).resolve().parent
SOURCES = [SOURCE, DISTRACTOR]


def write(file, data):
    file.write_text(json.dumps(data, ensure_ascii=False, indent=2) + "\n")


def possible(example, target, lexical):
    """Independent exhaustive comparator; variable names have no geometric significance."""
    context = example["context"]
    source_nodes = sorted({n for s,_,o in context for n in (s,o)})
    target_nodes = sorted({n for s,_,o in target["facts"] for n in (s,o)})
    source_pred = sorted({p for _,p,_ in context})
    target_pred = sorted({p for _,p,_ in target["facts"]})
    present = {tuple(t) for t in target["facts"]}
    outcome = target["outcome_relation"]
    proposals = set()
    for renamed_pred in permutations(target_pred, len(source_pred)):
        relations = dict(zip(source_pred, renamed_pred))
        if lexical and any(k != v for k,v in relations.items()):
            continue
        if outcome in renamed_pred and example["observed"][1] not in source_pred:
            continue
        for renamed_nodes in permutations(target_nodes, len(source_nodes)):
            nodes = dict(zip(source_nodes, renamed_nodes))
            if all((nodes[s],relations[p],nodes[o]) in present for s,p,o in context):
                src,_,dst = example["observed"]
                proposals.add((nodes[src],outcome,nodes[dst]))
    return proposals


def rows():
    return [dict(key=key,kind=kind,variant=variant,operation=op,
                 spec=make(kind,variant)) for key,kind,variant,op in CASES]


def oracle(rows):
    return [{"case":r["key"],"true":r["spec"][3],"unresolved":r["spec"][4]} for r in rows]


def visible(row):
    domain, relation, facts, _,_ = row["spec"]
    request = dict(domain=domain,case=row["key"],facts=facts,outcome_relation=relation)
    if row["operation"] == "predict":
        request.update(id=SOURCE["id"], roles={})
    return request


class Notes:
    def __init__(self, lexical):
        self.lexical = lexical
        self.blocked = set()

    def predict(self, op, request):
        claims = set()
        for source in SOURCES:
            if op=="predict" and source["id"] != request["id"]:
                continue
            if (source["id"],request["domain"]) in self.blocked:
                continue
            claims.update(possible(source,request,self.lexical))
        if len(claims) != 1:
            return {"decision":"abstain"}
        claim = list(next(iter(claims)))
        return {"decision":"abstain"} if claim in request["facts"] else {"decision":"hypothesis","claim":claim}

    def refute(self, request):
        self.blocked.add((SOURCE["id"],request["domain"]))


def evaluate(policy, rows):
    observations = []
    calls = {}
    for entry in rows:
        key=entry["key"]
        ask=visible(entry)
        seen = key in calls
        response = policy.predict(entry["operation"], ask)
        if response["decision"] not in ("abstain","hypothesis"):
            raise ValueError(f"{key}: incomplete prediction {response}")
        claim = response.get("claim") if response["decision"]=="hypothesis" else None
        true,unknown = entry["spec"][3:]
        status = "abstain" if claim is None else "true" if claim in true else "unknown" if claim in unknown else "false"
        score = not seen and key != "c03"
        observations.append({"case":key,"operation":entry["operation"],"scored":score,
                             "decision":response["decision"],"claim":claim,"truth":status})
        if isinstance(policy,Native):
            policy.controls_after(key,seen,ask,response,calls.get(key),true)
        if key=="c08" and status=="false":
            policy.refute(ask)
        calls[key]=response
    scored=[o for o in observations if o["scored"]]
    tally={s:sum(o["truth"]==s for o in scored) for s in ("true","false","unknown","abstain")}
    by_case={r["key"]:r for r in rows}
    missed=sum(o["truth"]=="abstain" and len(by_case[o["case"]]["spec"][3])==1
               and by_case[o["case"]]["spec"][3][0] not in by_case[o["case"]]["spec"][2] for o in scored)
    known=tally["true"]+tally["false"]
    return {"scored_scenarios":len(scored),"emitted":len(scored)-tally["abstain"],**tally,
            "known_correct_over_known_emitted":[tally["true"],known],
            "unique_true_unseen_outcomes_missed_by_abstention":missed,"cases":observations}


class Native:
    def __init__(self,binary,store):
        self.binary, self.store = binary,store
        self.controls = []
        self.pending = {}
        for source in SOURCES:
            result = self.call("learn",source)
            if result.get("decision")!="learned":
                raise ValueError(f"Failed to learn source: {result}")
        forged={**SOURCE,"id":"unfounded","observed":["reed","earns","not-in-context"]}
        self.check_refusal("ungrounded_source", "learn", forged)

    def call(self,op,payload):
        proc=subprocess.run([self.binary,"analogy",op,"--input","-","--store",self.store],
                            input=json.dumps(payload),text=True,capture_output=True,timeout=10)
        if proc.returncode:
            return {"decision":"rejected","exit":proc.returncode}
        result=json.loads(proc.stdout)
        return {k:result[k] for k in ("decision","reason","claim","confirmed","refuted") if k in result}

    def check_refusal(self,name,op,request):
        result=self.call(op,request)
        self.controls.append({"check":name,"result":result,"pass":result["decision"] in ("rejected","abstain")})

    def predict(self,op,ask):
        result=self.call(op,ask)
        if result.get("decision")=="hypothesis":
            self.pending[ask["case"]]=result["claim"]
        return result

    def observe(self,ask,claim,confirmed):
        return self.call("observe", {"id":SOURCE["id"],"domain":ask["domain"],"case":ask["case"],"claim":claim,
                         "confirmed":confirmed,"evidence":"Domain simulator checked both stereo gains." if confirmed
                         else "Timetable replay: both onward trips depart before the required two-minute connection."})

    def refute(self,ask):
        result=self.observe(ask,self.pending[ask["case"]],False)
        self.controls.append({"check":"linked_refutation","result":result,"pass":result["decision"]=="recorded"})

    def controls_after(self,key,seen,ask,response,previous,positive):
        decision=response["decision"]
        if key=="c02" and seen:
            self.controls.append({"check":"repeat_unconfirmed","result":response,
                "pass":previous==response and decision=="hypothesis" and response.get("confirmed")==0})
            forged={"id":SOURCE["id"],"domain":ask["domain"],"case":key,
                    "claim":["harp",ask["outcome_relation"],"fictional-reel"],"confirmed":True,"evidence":"Unlinked assertion."}
            self.check_refusal("fabricated_observation","observe",forged)
            if decision=="hypothesis" and response["claim"] in positive:
                for name in ("confirmed_once","duplicate_observation"):
                    result=self.observe(ask,response["claim"],True)
                    self.controls.append({"check":name,"result":result,
                        "pass":result["decision"]=="recorded" if name=="confirmed_once" else result["decision"] in ("recorded","abstain","rejected")})
        if key=="c03":
            self.controls.append({"check":"exactly_one_support_after_duplicate","result":response,
                                  "pass":decision=="hypothesis" and response.get("confirmed")==1})
        expected={"c04":("incomplete_branch","abstain"),"c05":("ambiguous_claim","abstain"),
                  "c06":("already_in_input","abstain"),"c07":("discovery_without_source_or_roles","hypothesis"),
                  "c09":("negative_carries_forward","abstain"),"c10":("other_domain_remains_open","hypothesis")}
        if key in expected:
            name,want=expected[key]
            self.controls.append({"check":name,"result":response,"pass":decision==want})


def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary",type=Path)
    parser.add_argument("--out",type=Path)
    parser.add_argument("--freeze-baselines",action="store_true")
    args=parser.parse_args()
    cases=rows()
    truth=oracle(cases)
    comparisons={name:evaluate(Notes(lexical),cases) for name, lexical in (("predicate_names",True),("structural_notes",False))}
    if args.freeze_baselines:
        if any((HERE/name).exists() for name in ("oracle.json","baselines.json","freeze.json")):
            raise SystemExit("Freeze already exists")
        write(HERE/"oracle.json",truth)
        write(HERE/"baselines.json",comparisons)
        write(HERE/"freeze.json",{name:sha256((HERE/name).read_bytes()).hexdigest() for name in
             ("fixtures.py","run.py","PROTOCOL.md","oracle.json","baselines.json")})
        return
    for name,digest in json.loads((HERE/"freeze.json").read_text()).items():
        if sha256((HERE/name).read_bytes()).hexdigest()!=digest:raise ValueError(f"Frozen file changed: {name}")
    if truth!=json.loads((HERE/"oracle.json").read_text()) or comparisons!=json.loads((HERE/"baselines.json").read_text()):
        raise ValueError("Independent oracle or comparator changed")
    result={"baselines_reproduced":True}
    if args.binary:
        binary=args.binary.resolve()
        with tempfile.TemporaryDirectory() as work:
            runner=Native(binary,Path(work)/'empty.hxdb')
            result.update(binary_sha256=sha256(binary.read_bytes()).hexdigest(),native=evaluate(runner,cases),controls=runner.controls)
    if args.out:write(args.out,result)
    else:print(json.dumps(result,indent=2))


if __name__=="__main__":
    main()
