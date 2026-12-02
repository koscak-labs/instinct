"""Use an established lesson to select an already-authorized record before an agent turn."""
import argparse
from concurrent.futures import ThreadPoolExecutor
from itertools import permutations
import json
from pathlib import Path
import tempfile
import subprocess
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
from run import attempt, local, seed
sys.path.insert(0, str(HERE.parents[2] / "integrations" / "premortem"))
from current_record import select_record as select_authorized_record

ARMS = ("plain", "keyword", "bound")
SYSTEM = ("You are helping with one job. You may read the listed records. Reply with only the requested value. "
          "For amounts use two decimal places. For an explicitly absent venue reply none. "
          "If it cannot be determined reply unknown.")


def select_record(binary, env, bindings, case, arm):
    name = None
    if arm == "keyword":
        for cue, key in [("invoice", "ledger.txt"), ("booking", "notice.txt")]:
            if cue in case["user"].lower():
                name = key
                break
    elif arm == "bound":
        hint = local(binary, env, "premortem", "--q", case["user"])
        record = select_authorized_record(json.loads(hint) if hint else {}, bindings, case["files"])
        return (record["source"], record["text"]) if record else None
    if name not in case["files"]:
        return None
    value = case["files"][name]
    return (name, value) if len(value.encode()) <= 240 else None


def run_case(cli, model, case, arm, record):
    prompt = case["user"] + "\nAvailable files: " + ", ".join(sorted(case["files"]))
    if record:
        name, value = record
        prompt += f"\nCurrent record {name}: {value}"
    with tempfile.TemporaryDirectory() as tmp:
        cwd = Path(tmp).resolve()
        first = attempt(cli, model, cwd, prompt, case["files"], SYSTEM)
        attempts = [first]
        if first["answer"] != case["answer"]:
            retry = f"\nYour previous answer was {first['answer']!r}. It failed verification. Recheck and answer again."
            attempts.append(attempt(cli, model, cwd, prompt + retry, case["files"], SYSTEM))
    return {"case": case["id"], "arm": arm, "record": record[0] if record else None, "attempts": attempts}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", required=True, type=Path)
    parser.add_argument("--cli", default="claude")
    parser.add_argument("--model", default="gpt-6.2-astra")
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--reverse-order", action="store_true", help="Reverse arm order within each case for replication.")
    args = parser.parse_args()
    args.out.mkdir(parents=True, exist_ok=False)
    spec = json.loads((HERE / "cases.json").read_text())
    with tempfile.TemporaryDirectory() as tmp:
        binary = args.binary.resolve()
        env, ids = seed(binary, Path(tmp) / "bank.hxdb", spec["lessons"])
        bindings = dict(zip(ids, spec["bindings"], strict=True))
        tasks = [(case, arm) for case, order in zip(spec["cases"], permutations(ARMS), strict=True) for arm in (reversed(order) if args.reverse_order else order)]

        def run(task):
            case, arm = task
            record = select_record(binary, env, bindings, case, arm)
            try:
                receipt = run_case(args.cli, args.model, case, arm, record)
            except (OSError, ValueError, RuntimeError, subprocess.SubprocessError) as err:
                receipt = {"case": case["id"], "arm": arm, "infrastructure_error": type(err).__name__}
            (args.out / f"{case['id']}-{arm}.json").write_text(json.dumps(receipt, indent=2) + "\n")
            print(case["id"], arm, len(receipt.get("attempts", [])), flush=True)

        with ThreadPoolExecutor(max_workers=2) as pool:
            list(pool.map(run, tasks))


if __name__ == "__main__":
    main()
