"""Fresh natural-language teaching and receiving sessions. Inputs are synthetic."""
import argparse
import hashlib
import json
from pathlib import Path
import os
import re
import time
import subprocess
import tempfile

HERE = Path(__file__).resolve().parent
def answer(prompt, servers):
    with tempfile.TemporaryDirectory() as work:
        cmd = ["claude", "-p", "--model", "sonnet", "--effort", "low", "--verbose",
               "--output-format", "stream-json", "--no-session-persistence", "--tools", "",
               "--setting-sources", "", "--permission-mode", "dontAsk", "--strict-mcp-config",
               "--mcp-config", json.dumps({"mcpServers": servers}), "--system-prompt",
               "Solve the supplied research task. Use only its data and the tools supplied."]
        if servers:
            cmd.extend(["--allowedTools","mcp__instinct__*"])
        start = time.monotonic()
        result = subprocess.run(cmd, input=prompt, cwd=work, text=True, capture_output=True, timeout=120, check=True)
        elapsed = round(time.monotonic()-start,3)
    stream = [json.loads(row) for row in result.stdout.splitlines() if row.strip()]
    messages = [x["message"] for x in stream if x.get("type") == "assistant"]
    calls = [{"tool": c["name"], "input": c["input"]} for msg in messages for c in msg["content"] if c.get("type") == "tool_use"]
    final = next(x for x in reversed(stream) if x.get("type") == "result")
    raw = re.sub(r"^`{3}(?:json)?\s*|\s*`{3}$", "", final["result"].strip())
    try:
        parsed = json.loads(raw)
    except ValueError:
        parsed = None
    return {"model":messages[-1]["model"], "elapsed_seconds":elapsed, "calls":calls, "answer":parsed, "raw":raw}


def save(path, data):
    path.write_text(json.dumps(data, ensure_ascii=False, indent=2) + "\n")

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path)
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--resume", action="store_true", help="reuse the recorded teacher and skip completed arms")
    args = parser.parse_args()
    args.out.mkdir(parents=True, exist_ok=True)
    binary = args.binary.resolve(strict=True)
    with tempfile.TemporaryDirectory() as work:
        bank = Path(work) / "study.hxdb"
        servers = {"instinct":{"command":str(binary),"args":["mcp","--store",str(bank)],
                               "env":{"INSTINCT_PERSONA":"trial","INSTINCT_PROJECT":"synthetic-handoff"}}}
        if args.resume:
            teacher = json.loads((args.out/"teacher.json").read_text())
            tool, = (c["input"] for c in teacher["calls"] if c["input"].get("op") == "learn")
            subprocess.run([binary, "analogy", "learn", "--store", bank, "--input", "-"], input=json.dumps(tool["input"]),
                           text=True, capture_output=True, check=True,
                           env={**os.environ,"INSTINCT_PROJECT":"synthetic-handoff","INSTINCT_PERSONA":"trial"})
        else:
            teacher = answer((HERE/"teacher.txt").read_text(), servers)
            save(args.out/"teacher.json", teacher)
        snapshot = subprocess.run([binary, "export", "--store", bank], check=True, capture_output=True, text=True).stdout
        if not snapshot or len(snapshot.splitlines()) != 1:
            raise ValueError("the teacher must bank exactly one real example")
        calls = [c["input"]["input"] for c in teacher["calls"] if c.get("input",{}).get("op") == "learn"]
        if len(calls) != 1:
            raise ValueError("the teacher must make one learn call")
        task = (HERE / "receiver.txt").read_text()
        for arm, prompt, mcp in (("unaided",task,{}),
                                 ("pasted",task+"\nPrevious experiment:\n"+json.dumps(calls[0]),{}),
                                 ("instinct",task,servers)):
            dest = args.out/(arm+".json")
            if not (args.resume and dest.exists()):
                save(dest, answer(prompt,mcp))
        after = subprocess.run([binary, "export", "--store", bank], check=True, capture_output=True, text=True).stdout
        save(args.out/"events.json", [json.loads(row) for row in after.splitlines()])
        save(args.out/"binary.json", {"sha256":hashlib.sha256(binary.read_bytes()).hexdigest()})
if __name__ == "__main__":
    main()
