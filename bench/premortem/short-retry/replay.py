"""Measure which diagnostic a host would run after a short retry. No network or models required."""
import argparse
import json
from pathlib import Path
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
from run import seed

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, required=True)
    parser.add_argument("--adapter", type=Path, default=HERE.parents[2] / "integrations/premortem/current_record.py")
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--require-pass", action="store_true")
    mode.add_argument("--try-task", metavar="REQUEST", help="Try a short retry against six example lessons in a disposable bank.")
    args = parser.parse_args()
    spec = json.loads((HERE / "cases.json").read_text())
    totals = {"correct_selection": 0, "correct_silence": 0, "missed": 0, "unwanted": 0}
    with tempfile.TemporaryDirectory() as tmp:
        binary = args.binary.resolve()
        env, ids = seed(binary, Path(tmp) / "bank.hxdb", spec["lessons"])
        bindings = dict(zip(ids, spec["sources"], strict=True))
        def lookup(previous, correction, *, project="practice", mode="--select-source", record=None):
            packet = {"previous_task": previous, "correction": correction, "bindings": bindings}
            if record is not None:
                packet["records"] = record
            cmd = [sys.executable, args.adapter.resolve(), "--binary", binary, "--project", project, mode]
            raw = subprocess.check_output(cmd, input=json.dumps(packet), env=env, text=True, cwd=tmp)
            return json.loads(raw) if raw else None

        if args.try_task is not None:
            result = lookup(args.try_task, "That's still wrong.")
            print("Example bank • six lessons • simulated previous successes")
            print("You:", args.try_task)
            print("You: That’s still wrong.")
            if result is None:
                print("Instinct: No single check selected.")
            else:
                index = spec["sources"].index(result["source"])
                print("Instinct:", spec["lessons"][index]["how"])
            return

        for previous, correction, expected in spec["cases"]:
            result = lookup(previous, correction)
            actual = result["source"] if result else None
            if actual == expected:
                totals["correct_silence" if actual is None else "correct_selection"] += 1
            else:
                totals["missed" if actual is None else "unwanted"] += 1
                print(f"{previous!r} / {correction!r}: expected {expected!r}, got {actual!r}", file=sys.stderr)
        if args.require_pass:
            task, retry, source = spec["cases"][0]
            record = {"expected": "signed on May 3", "observed": "expected May 1"}
            mismatch = lookup(task, retry, mode="--mismatch", record={source: record})
            if mismatch != {"source": source, **record}:
                raise ValueError("Selected check did not reach the mismatch adapter")
            if any((lookup(task, retry, project="other"), lookup(task + "é" * 1024, retry),
                    lookup(task, retry, mode="--mismatch", record={source: {"expected": "ok", "observed": "ok"}}))):
                raise ValueError("Wrong scope, oversized task or agreement produced a hint")
            # A crowded bank must abstain even if the user's words favour its first result.
            for i in range(9):
                subprocess.run([binary, "bank", "--title", f"Shipment delivery variant {i}",
                                "--when", "shipment delivery", "--found", "Shipment was delayed.",
                                "--how", "Check the carrier report.", "--evidence", "Synthetic distractor"],
                               env=env, cwd=tmp, check=True, stdout=subprocess.DEVNULL)
            if lookup(task, retry):
                raise ValueError("Incomplete competition produced a selection")
    print(json.dumps(totals))
    if args.require_pass and (totals["missed"] or totals["unwanted"]):
        raise SystemExit(1)

if __name__ == "__main__":
    main()
