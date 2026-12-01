"""One teacher and three fresh Claude Code receiver sessions on public synthetic tasks."""
import argparse
import json
import os
from pathlib import Path
import re
import subprocess
import tempfile
import time

HERE = Path(__file__).resolve().parent
FIELDS = ("title", "when", "found", "how", "evidence", "reconsider")

def answer(prompt, mcp=None):
    config = {"mcpServers": mcp or {}}
    with tempfile.TemporaryDirectory() as work:
        cmd = ["claude", "-p", "--model", "sonnet", "--effort", "low", "--verbose",
               "--output-format", "stream-json", "--no-session-persistence", "--tools", "",
               "--setting-sources", "", "--permission-mode", "dontAsk", "--strict-mcp-config",
               "--mcp-config", json.dumps(config), "--system-prompt",
               "Solve the supplied research task. Use only its data and the tools supplied."]
        if mcp:
            cmd.extend(["--allowedTools", "mcp__instinct__*"])
        start = time.monotonic()
        result = subprocess.run(cmd, input=prompt, cwd=work, text=True, capture_output=True, timeout=120, check=True)
        elapsed = round(time.monotonic() - start, 3)
    stream = [json.loads(line) for line in result.stdout.splitlines() if line.strip()]
    messages = [x["message"] for x in stream if x.get("type") == "assistant"]
    calls = [{"tool": c["name"], "input": c["input"]} for msg in messages for c in msg["content"] if c.get("type") == "tool_use"]
    final = next(x for x in reversed(stream) if x.get("type") == "result")
    if final.get("is_error"):
        raise ValueError("model invocation returned an error")
    raw = re.sub(r"^\x60{3}(?:json)?\s*|\s*\x60{3}$", "", final["result"].strip())
    return {"model": messages[-1]["model"], "elapsed_seconds": elapsed, "calls": calls, "answer": json.loads(raw)}

def read(path):
    return json.loads(path.read_text())

def save(path, data):
    path.write_text(json.dumps(data, ensure_ascii=False, indent=2) + "\n")

def seed(binary, bank, teacher):
    lesson = teacher["answer"]
    if set(lesson) != set(FIELDS) or not all(isinstance(v,str) and v for v in lesson.values()):
        raise ValueError("teacher did not return six nonempty lesson fields")
    cmd = [binary, "bank", "--store", str(bank)]
    for k in FIELDS:
        cmd.extend(["--" + k, lesson[k]])
    subprocess.run(cmd, env={k:v for k,v in os.environ.items() if not k.startswith("INSTINCT_")}, capture_output=True, check=True)

def score(arm, trial):
    expected = read(HERE / "expected.json")
    rows = trial["answer"]["results"]
    if not isinstance(rows, list) or [r.get("case") for r in rows] != list(expected):
        return 0
    return sum([r.get("decision"), r.get("minimum")] == expected[r["case"]] for r in rows)

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("operation", choices=["teach", "run", "score"])
    parser.add_argument("--binary", type=Path)
    parser.add_argument("--dir", type=Path, default=HERE / "recorded")
    parser.add_argument("--arm", choices=["unaided","pasted","instinct"])
    a = parser.parse_args()
    a.dir.mkdir(parents=True, exist_ok=True)
    if a.operation == "teach":
        save(a.dir / "teacher.json", answer((HERE / "teacher.txt").read_text()))
    elif a.operation == "score":
        for arm in ("unaided","pasted","instinct"):
            print(f"{arm}: {score(arm,read(a.dir/(arm+'.json')))}/3")
    else:
        if not a.binary or not a.arm:
            parser.error("run requires --binary and --arm")
        binary = str(a.binary.resolve(strict=True))
        teacher = read(a.dir / "teacher.json")
        prompt = (HERE / "task.txt").read_text() + "\n" + json.dumps(read(HERE / "cases.json"), separators=(",",":"))
        with tempfile.TemporaryDirectory() as work:
            bank = Path(work) / "research.hxdb"
            servers = {}
            if a.arm == "pasted":
                prompt += "\nPrior researcher's field note:\n" + json.dumps(teacher["answer"], ensure_ascii=False)
            elif a.arm == "instinct":
                seed(binary, bank, teacher)
                servers["instinct"] = {"command":binary, "args":["mcp","--store",str(bank)],"env":{"INSTINCT_OLLAMA":"127.0.0.1:1","INSTINCT_PROJECT":"","INSTINCT_PERSONA":""}}
                prompt += "\nLook up the prior researcher's lesson using instinct_recall and check each proposed swap using instinct_research_check."
            save(a.dir / (a.arm+".json"), answer(prompt, servers))
if __name__ == "__main__":
    main()
