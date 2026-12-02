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
    parser.add_argument("--require-pass", action="store_true")
    args = parser.parse_args()
    spec = json.loads((HERE / "cases.json").read_text())
    totals = {"correct_selection": 0, "correct_silence": 0, "missed": 0, "unwanted": 0}
    with tempfile.TemporaryDirectory() as tmp:
        binary = args.binary.resolve()
        env, ids = seed(binary, Path(tmp) / "bank.hxdb", spec["lessons"])
        bindings = dict(zip(ids, spec["sources"], strict=True))
        for previous, correction, expected in spec["cases"]:
            packet = {"previous_task": previous, "correction": correction, "bindings": bindings}
            out = subprocess.check_output([sys.executable, args.adapter.resolve(), "--binary", binary, "--select-source"],
                                          input=json.dumps(packet), env=env, text=True, cwd=tmp)
            actual = json.loads(out)["source"] if out else None
            if actual == expected:
                totals["correct_silence" if actual is None else "correct_selection"] += 1
            else:
                totals["missed" if actual is None else "unwanted"] += 1
                print(f"{previous!r} / {correction!r}: expected {expected!r}, got {actual!r}", file=sys.stderr)
    print(json.dumps(totals))
    if args.require_pass and (totals["missed"] or totals["unwanted"]):
        raise SystemExit(1)

if __name__ == "__main__":
    main()
