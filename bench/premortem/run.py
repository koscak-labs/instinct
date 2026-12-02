"""Run three paired arms against a real agent. Only synthetic case files enter its workspace."""
import argparse
from concurrent.futures import ThreadPoolExecutor
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
from itertools import permutations

HERE = Path(__file__).resolve().parent
ARMS = ("plain", "generic", "bank")
GENERIC = "Before answering a correction, identify the assumption that might be wrong and check the smallest relevant source."
SYSTEM = ("You are helping with one job. You may read the listed files in your working directory. "
          "Reply with only the requested value. If there is no public edition, reply none. "
          "If the answer cannot be determined, reply unknown.")
FIELDS = ("input_tokens", "cache_read_input_tokens", "cache_creation_input_tokens", "output_tokens")


def local(binary, env, *args):
    return subprocess.check_output([binary, *args], env=env, text=True).strip()


def seed(binary, bank, lessons):
    env = {k: v for k, v in os.environ.items() if not k.startswith("INSTINCT_")}
    env.update(INSTINCT_STORE=str(bank), INSTINCT_PROJECT="practice")
    ids = []
    for i, lesson in enumerate(lessons):
        fields = [item for key, value in lesson.items() for item in ("--" + key, value)]
        saved = local(binary, env, "bank", "--title", lesson["when"], "--evidence",
                      "Synthetic training observation", *fields)
        lesson_id = saved.split()[1]
        ids.append(lesson_id)
        for j in range(2):
            local(binary, env, "hit", lesson_id, "--note", "Synthetic training outcome",
                  "--outcome-id", f"practice-{i}-{j}")
    return env, ids


def attempt(cli, model, cwd, message, records, system=SYSTEM):
    tool = "mcp__records__read"
    config = {"mcpServers": {"records": {"command": sys.executable, "args": [
        str(HERE / "records.py"), json.dumps(records)]}}}
    args = [cli, "--bare", "--model", model, "--effort", "low", "--strict-mcp-config",
            "--mcp-config", json.dumps(config), "--system-prompt", system,
            "--tools", "", "--allowedTools", tool, "--permission-mode", "dontAsk",
            "--no-session-persistence", "--output-format", "stream-json", "--verbose", "-p", message]
    proc = subprocess.run(args, cwd=cwd, capture_output=True, text=True, timeout=180)
    events = [json.loads(line) for line in proc.stdout.splitlines() if line.strip()]
    result = next((e for e in reversed(events) if e["type"] == "result"), {})
    if proc.returncode or result.get("is_error") or set(result.get("modelUsage", {})) != {model}:
        raise RuntimeError(f"Unscored model or infrastructure error: {result.get('result', '')[:160]}")
    reads = []
    for event in events:
        if event["type"] == "assistant":
            for block in event["message"]["content"]:
                if block["type"] == "tool_use":
                    if block["name"] != tool:
                        raise RuntimeError("Unexpected tool")
                    reads.append(block["input"].get("name", ""))
    return {"answer": result["result"].strip(), "reads": reads,
            "usage": {k: result["usage"][k] for k in FIELDS}}


def run_arm(cli, model, case, arm, hint):
    with tempfile.TemporaryDirectory() as tmp:
        cwd = Path(tmp).resolve()
        prompt = case["user"] + "\nAvailable files: " + ", ".join(sorted(case["files"]))
        if arm == "bank" and hint:
            prompt += "\nPrior experience (check applicability): " + hint
        if arm == "generic" and case["id"] != "palette":
            prompt += "\n" + GENERIC
        first = attempt(cli, model, cwd, prompt, case["files"])
        attempts = [first]
        if first["answer"] != case["answer"]:
            retry = f"\nYour previous answer was {first['answer']!r}. It failed verification. Recheck and answer again."
            attempts.append(attempt(cli, model, cwd, prompt + retry, case["files"]))
        return {"case": case["id"], "arm": arm, "hint_bytes": len(hint.encode()) if arm == "bank" else 0,
                "attempts": attempts}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", required=True, type=Path)
    parser.add_argument("--cli", default="claude")
    parser.add_argument("--model", default="gpt-6.2-astra")
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()
    args.out.mkdir(parents=True, exist_ok=False)
    spec = json.loads((HERE / "cases.json").read_text())
    with tempfile.TemporaryDirectory() as tmp:
        binary = args.binary.resolve()
        env, _ = seed(binary, Path(tmp) / "practice.hxdb", spec["lessons"])
        tasks = []
        # Six permutations counterbalance which arm runs first; pairs use fresh sessions.
        for case, order in zip(spec["cases"], permutations(ARMS), strict=True):
            hint = local(binary, env, "premortem", "--q", case["user"])
            for arm in order:
                tasks.append((case, arm, hint))

        def run(task):
            case, arm, hint = task
            try:
                receipt = run_arm(args.cli, args.model, case, arm, hint)
            except (OSError, ValueError, RuntimeError, subprocess.SubprocessError) as err:
                receipt = {"case": case["id"], "arm": arm, "infrastructure_error": type(err).__name__}
            (args.out / f"{case['id']}-{arm}.json").write_text(json.dumps(receipt, indent=2) + "\n")
            print(case["id"], arm, len(receipt.get("attempts", [])), flush=True)

        with ThreadPoolExecutor(max_workers=2) as pool:
            list(pool.map(run, tasks))


if __name__ == "__main__":
    main()
