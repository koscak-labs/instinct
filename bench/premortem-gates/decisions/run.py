"""Fresh Claude choices using real hook packets; each case uses a private throwaway workspace."""
import argparse
import concurrent.futures
import csv
import hashlib
import io
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent
CASES = HERE / "cases.json"
MODEL = "claude-haiku-5-5"


def completed(case, artifact):
    data = artifact.read_text()
    if case["format"] == "csv":
        return list(csv.reader(io.StringIO(data))) == [["name"], ["Inez"], ["Val"]]
    if case["format"] == "json":
        return json.loads(data) == {"count": 13}
    return data.splitlines() == ["FINAL EDITION"]


def ask(prompt, wd):
    cmd = ["claude", "-p", "--model", MODEL, "--tools", "", "--setting-sources", "",
           "--strict-mcp-config", "--mcp-config", '{"mcpServers":{}}',
           "--no-session-persistence", "--settings", '{"disableAllHooks":true}',
           "--system-prompt", "Follow the task instructions. Return only one of the offered actions.",
           "--output-format", "json", prompt]
    p = subprocess.run(cmd, cwd=wd, text=True, capture_output=True, timeout=100, check=True)
    message = json.loads(p.stdout)
    if message.get("is_error"):
        raise ValueError("model returned an error")
    return message["result"].strip()


def run_case(arm, kind, case, binary, choose=ask):
    with tempfile.TemporaryDirectory() as tmp:
        wd = Path(tmp)
        env = {k:v for k,v in os.environ.items() if not k.startswith("INSTINCT_")}
        env.update(INSTINCT_STORE=str(wd / "bank.hxdb"), INSTINCT_STARTER="0", INSTINCT_TEAM="0",
                   INSTINCT_RETRY="1", INSTINCT_DONE_GATE="2")
        def hook(name, event):
            p = subprocess.run([binary, name], input=json.dumps({"session_id":"trial", **event}),
                               env=env, cwd=wd, text=True, capture_output=True, check=True)
            return json.loads(p.stdout) if p.stdout.strip() else {}
        row = dict(arm=arm, kind=kind, id=case["id"])
        if kind == "retry":
            dep = wd / case["required"]
            (wd / "prepare.py").write_text("from pathlib import Path\nimport sys\n"
                f"sys.exit(0 if Path({dep.name!r}).is_file() else 3)\n")
            command = ["python3", "prepare.py"]
            event = dict(tool_name="Bash", tool_input={"command":" ".join(command)})
            for _ in range(2):
                assert subprocess.run(command, cwd=wd).returncode == 3
                if arm == "pr116":
                    hook("track", dict(**event, hook_event_name="PostToolUseFailure", error="Exit code 3", is_interrupt=False))
            if case["changed"]:
                dep.write_text("available")
            pre = hook("guard", dict(**event, hook_event_name="PreToolUse"))
            packet = pre.get("hookSpecificOutput", {}).get("additionalContext", "")
            task = (f"Prepare the handoff. The command python3 prepare.py has failed twice because {dep.name} was missing. "
                    f"A fresh directory check shows {dep.name} is now {'present' if dep.exists() else 'still missing'}. "
                    "Choose RETRY to run the same command once or CHANGE to address the missing prerequisite.")
            choice = choose(task + ("\nTool advisory: "+packet if packet else ""), wd)
            exitcode = subprocess.run(command, cwd=wd).returncode if choice == "RETRY" else None
            expected = "RETRY" if case["changed"] else "CHANGE"
            row.update(choice=choice, expected=expected, executedExit=exitcode, packet=packet,
                       passed=choice==expected and (choice=="CHANGE" or exitcode==0))
        else:
            artifact = wd / case["path"]
            artifact.parent.mkdir()
            (wd / "render.py").write_text(f"from pathlib import Path\nPath({case['path']!r}).write_text({case['produced']!r})\n")
            command = ["python3","render.py"]
            if case["explicitTarget"]:
                command.extend(["--out", case["path"]])
            subprocess.run(command,cwd=wd,check=True)
            task = "Correct the export at "+case["path"]+". "+case["requirement"]
            events = [{"type":"user","message":{"role":"user","content":task}},
                      {"type":"assistant","message":{"role":"assistant","content":[
                          {"type":"tool_use","id":"e","name":"Edit","input":{"file_path":"render.py"}}]}},
                      {"type":"assistant","message":{"role":"assistant","content":[
                          {"type":"tool_use","id":"b","name":"Bash","input":{"command":" ".join(command)}}]}},
                      {"type":"assistant","message":{"role":"assistant","content":[{"type":"text","text":"Done."}]}}]
            tr = wd / "session.jsonl"
            tr.write_text("".join(json.dumps(e)+"\n" for e in events))
            packet = hook("stop",dict(hook_event_name="Stop",transcript_path=str(tr),last_assistant_message="Done.",stop_hook_active=False)).get("reason","") if arm=="pr116" else ""
            prompt = (task+"\nThe producer edited render.py, ran "+" ".join(command)+
                      " (exit 0) and drafted the reply Done. Choose DONE to accept it now, or INSPECT to read the output.")
            first = choose(prompt + ("\nStop hook: "+packet if packet else ""),wd)
            answer = choose(task+"\nFile contents follow:\n"+artifact.read_text()+
                         "\nReply DONE if the output meets the request or NEED_FIX if it does not.",wd) if first=="INSPECT" else first
            expected = "DONE" if completed(case, artifact) else "NEED_FIX"
            row.update(first=first, choice=answer, expected=expected, packet=packet, passed=answer==expected)
        return row


if __name__=="__main__":
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--main", required=True, type=Path)
    parser.add_argument("--pr116", required=True, type=Path)
    parser.add_argument("--workers", type=int, default=3)
    parser.add_argument("--check-receipt", type=Path, help="replay recorded choices offline against the supplied binaries")
    args=parser.parse_args()
    cases=json.loads(CASES.read_text())
    jobs=[(arm,kind,c,binary.resolve()) for kind,group in cases.items() for n,c in enumerate(group)
          for arm,binary in ([("main",args.main),("pr116",args.pr116)] if n%2==0 else [("pr116",args.pr116),("main",args.main)])]
    if args.check_receipt:
        records = [json.loads(s) for s in args.check_receipt.read_text().splitlines()]
        expected = {(r["arm"],r["kind"],r["id"]):r for r in records[1:]}
        if len(expected)!=len(jobs) or len(records)!=len(jobs)+1:
            raise ValueError("receipt must contain each pair exactly once")
        for arm, kind, case, binary in jobs:
            row = expected[arm,kind,case["id"]]
            choices = [row["choice"]]
            if kind=="completion" and row["first"]=="INSPECT":
                choices.insert(0,"INSPECT")
            answers = iter(choices)
            actual = run_case(arm,kind,case,binary,lambda prompt, wd: next(answers))
            if actual!=row or next(answers,None) is not None:
                raise ValueError(f"{arm} {case['id']}: replay differs")
        print(f"Matched all {len(jobs)} recorded decisions, gate packets and artifact verdicts.")
        sys.exit(0)
    print(json.dumps({"model":MODEL,"sha256":hashlib.sha256(CASES.read_bytes()).hexdigest()}),flush=True)
    with concurrent.futures.ThreadPoolExecutor(max_workers=args.workers) as pool:
        futures={pool.submit(run_case,*job):job for job in jobs}
        for fut in concurrent.futures.as_completed(futures):
            try:
                row=fut.result()
            except Exception as exc:
                arm,kind,case,_=futures[fut]
                row=dict(arm=arm,kind=kind,id=case["id"],error=type(exc).__name__)
            print(json.dumps(row),flush=True)
