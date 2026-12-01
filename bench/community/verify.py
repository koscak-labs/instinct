"""Check top-1 decisions and measure warm round trips against the public starter bank."""

import argparse
import json
import math
import os
import re
import statistics
import subprocess
import tempfile
import time
from pathlib import Path


def recall(child, request_id, cue):
    call = {"name": "instinct_recall", "arguments": {"q": cue, "k": 1}}
    request = {"jsonrpc": "2.0", "id": request_id, "method": "tools/call", "params": call}
    line = json.dumps(request) + "\n"
    start = time.perf_counter_ns()
    child.stdin.write(line)
    child.stdin.flush()
    reply = json.loads(child.stdout.readline())
    elapsed_us = (time.perf_counter_ns() - start) / 1000
    if reply.get("id") != request_id or reply.get("result", {}).get("isError"):
        raise ValueError(f"Unexpected MCP reply for {cue!r}: {reply}")
    text = reply["result"]["content"][0]["text"]
    if text == "(nothing banked matches)":
        return None, elapsed_us
    match = re.match(r"^\[([^\]]+)\]", text)
    if not match:
        raise ValueError(f"Unrecognized recall for {cue!r}: {text}")
    return match.group(1), elapsed_us


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", help="Path to the built Instinct executable")
    args = parser.parse_args()
    cues = json.loads(Path(__file__).with_name("cues.json").read_text())
    env = {k: v for k, v in os.environ.items() if not k.startswith("INSTINCT_")}
    timings = []
    with tempfile.TemporaryDirectory() as temp:
        bank = Path(temp, "starter.hxdb")
        subprocess.run([args.binary, "community", "--to", bank], env=env, check=True,
                       stdout=subprocess.DEVNULL)
        with subprocess.Popen([args.binary, "mcp", "--store", bank], env=env, text=True,
                              stdin=subprocess.PIPE, stdout=subprocess.PIPE) as child:
            try:
                recall(child, 0, next(iter(cues)))
                for _ in range(30):
                    for cue, expected in cues.items():
                        actual, elapsed = recall(child, len(timings) + 1, cue)
                        if actual != expected:
                            raise ValueError(f"{cue!r}: expected {expected!r}, got {actual!r}")
                        timings.append(elapsed)
            finally:
                child.stdin.close()
            if child.wait(timeout=10) != 0:
                raise RuntimeError("MCP process exited unsuccessfully")
    p95 = sorted(timings)[math.ceil(len(timings) * 0.95) - 1]
    print(f"{len(cues)} distinct cues, {len(timings)} correct decisions. "
          f"Warm p50 {statistics.median(timings):.1f} µs, p95 {p95:.1f} µs.")


if __name__ == "__main__":
    main()
