"""Run three fresh, paired agent arms on each of three everyday correction tasks."""
import argparse
from concurrent.futures import ThreadPoolExecutor
import hashlib
import json
from pathlib import Path
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
from run import attempt, seed

SYSTEM = "Answer the user's current correction using the supplied case records. Reply with the requested value only."
ARMS = ("plain", "direct", "instinct")

def run(args, jobs, spec, env, ids):
    binary = args.binary.resolve()
    adapter = HERE.parents[2] / "integrations/premortem/current_record.py"
    bindings = dict(zip(ids, spec["sources"], strict=True))

    def trial(job, arm):
        task, correction = job["task"], job["correction"]
        message = (f"Original user request: {task}\nPrior assistant answer: {job['previous_answer']}\n"
                   f"Current user correction: {correction}\nAvailable records: {', '.join(sorted(job['files']))}")
        source = None
        if arm == "direct":
            source = job["source"]
        elif arm == "instinct":
            request = json.dumps({"previous_task": task, "correction": correction, "bindings": bindings})
            result = subprocess.check_output([sys.executable, adapter, "--select-source", "--binary", binary],
                                             input=request, env=env, text=True, cwd=Path(env["INSTINCT_STORE"]).parent)
            source = json.loads(result)["source"] if result else None
        reads = 0
        if source:
            # Only the source registered for this job has an authorized reader.
            if source == job["source"]:
                message += "\nCurrent record (" + job["file"] + "): " + job["files"][job["file"]]
                reads = 1
        with tempfile.TemporaryDirectory() as tmp:
            result = attempt(args.cli, args.model, Path(tmp), message, job["files"], SYSTEM)
        return {"case": job["case"], "arm": arm, "source": source, "host_reads": reads,
                "prompt_sha256": hashlib.sha256(message.encode()).hexdigest(), **result}

    # Rotate which arm goes first and bound router concurrency.
    tasks = [(job, ARMS[(i+j) % 3]) for i, job in enumerate(jobs) for j in range(3)]
    if args.reverse:
        tasks.reverse()
    with ThreadPoolExecutor(2) as pool:
        return list(pool.map(lambda t: trial(*t), tasks))

if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", required=True, type=Path)
    parser.add_argument("--cli", default="claude")
    parser.add_argument("--model", default="gpt-6.2-astra")
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--reverse", action="store_true")
    args = parser.parse_args()
    if args.out.exists():
        parser.error("output already exists")
    jobs = json.loads((HERE / "jobs.json").read_text())
    spec = json.loads((HERE / "cases.json").read_text())
    with tempfile.TemporaryDirectory() as tmp:
        env, ids = seed(args.binary.resolve(), Path(tmp) / "bank.hxdb", spec["lessons"])
        rows = run(args, jobs, spec, env, ids)
    with args.out.open("x") as f:
        f.write(json.dumps(rows, indent=2) + "\n")
