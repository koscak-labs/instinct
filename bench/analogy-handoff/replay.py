"""Replay the captured teaching and receiving tool calls over the native stdio server."""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent
def read(name):
    return json.loads((HERE / "recorded" / name).read_text())

def main():
    binary = Path(sys.argv[1]).resolve(strict=True)
    env = {k:v for k,v in os.environ.items() if not k.startswith("INSTINCT_")}
    env.update(INSTINCT_PROJECT="synthetic-handoff", INSTINCT_PERSONA="trial")
    with tempfile.TemporaryDirectory() as work:
        bank = Path(work)/"study.hxdb"
        for name, op, decision in (("teacher","learn","learned"),("instinct","discover","hypothesis")):
            call, = read(name+".json")["calls"]
            assert call["tool"] == "mcp__instinct__instinct_analogy"
            assert call["input"]["op"] == op
            request = {"jsonrpc":"2.0","id":1,"method":"tools/call",
                       "params":{"name":"instinct_analogy","arguments":call["input"]}}
            result = subprocess.run([binary,"mcp","--store",bank],env=env,input=json.dumps(request)+"\n",
                                    text=True,capture_output=True,check=True)
            data = json.loads(result.stdout)["result"]
            assert not data["isError"],data
            receipt = json.loads(data["content"][0]["text"])
            assert receipt["decision"] == decision,receipt
            if op == "discover":
                assert receipt["claim"] == ["master plate","disables","poster"],receipt
                assert (receipt["confirmed"],receipt["refuted"]) == (0,0),receipt
        journal = subprocess.run([binary,"export","--store",bank],env=env,text=True,capture_output=True,check=True)
        assert [json.loads(row) for row in journal.stdout.splitlines()] == read("events.json")
        # A reviewer may share a bank between machines. Named partitions have their own outcomes.
        source = read("teacher.json")["calls"][0]["input"]["input"]
        query = read("instinct.json")["calls"][0]["input"]["input"]
        def scoped(machine, op, payload):
            cmd = [binary,"analogy",op,"--store",bank,"--input","-","--machine-scope",machine]
            result = subprocess.run(cmd, env=env,input=json.dumps(payload),text=True,capture_output=True,check=True)
            return json.loads(result.stdout)
        assert scoped("stage-b","discover",query)["decision"] == "abstain"
        assert scoped("stage-a","learn",source)["decision"] == "learned"
        proposal = scoped("stage-a","discover",query)
        assert proposal["decision"] == "hypothesis"
        outcome = {"id":source["id"],"domain":query["domain"],"case":query["case"],
                   "claim":proposal["claim"],"confirmed":False,"evidence":"Synthetic negative control UNIQUE-P17."}
        assert scoped("stage-a","observe",outcome)["decision"] == "recorded"
        unrelated = {"domain":query["domain"],"case":"unrelated","facts":[["mint","has","leaves"]],"outcome_relation":"has-scent"}
        reply = scoped("stage-a","discover",unrelated)
        assert reply["decision"] == "abstain" and "UNIQUE-P17" not in json.dumps(reply)
        assert scoped("stage-b","learn",source)["decision"] == "learned"
        assert scoped("stage-b","discover",query)["decision"] == "hypothesis"
        for arm in ("instinct","pasted"):
            item = read(arm+".json")
            # Both models returned an object followed by prose. Preserve this format failure.
            obj, end = json.JSONDecoder().raw_decode(item["raw"])
            assert item["raw"][end:].strip() and item["answer"] is None
            assert (obj["subject"],obj["object"],obj["status"]) == ("master plate","poster","hypothesis")
            assert "still be produced" in obj["falsifier"]
        assert read("unaided.json")["status"] == "unscorable"
    print("Teacher and receiver replayed in fresh processes; predicted endpoints and two bank events matched.")
if __name__ == "__main__":
    main()
