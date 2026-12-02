"""Reproduce the recorded selections through the public host adapter without calling a model."""
import argparse
import json
from pathlib import Path
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
from run import seed

ADAPTER = HERE.parents[2] / "integrations" / "premortem" / "current_record.py"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", required=True, type=Path)
    binary = parser.parse_args().binary.resolve()
    spec = json.loads((HERE / "cases.json").read_text())
    with tempfile.TemporaryDirectory() as tmp:
        env, ids = seed(binary, Path(tmp) / "bank.hxdb", spec["lessons"])
        bindings = dict(zip(ids, spec["bindings"], strict=True))

        def select(case, records=None, project="practice", allowed=None, *, mismatch=False):
            data = {"correction": case["user"], "bindings": bindings if allowed is None else allowed}
            cmd = [sys.executable, ADAPTER, "--binary", binary, "--project", project]
            if records is None:
                cmd.append("--select-source")
            else:
                data["records"] = records
                if mismatch:
                    cmd.append("--mismatch")
            out = subprocess.check_output(cmd, env=env, input=json.dumps(data), text=True)
            return json.loads(out) if out else None

        for capture in ("receipts.json", "repeat.json"):
            rows = {r["case"]: r["record"] for r in json.loads((HERE / capture).read_text()) if r["arm"] == "bound"}
            for case in spec["cases"]:
                name = rows[case["id"]]
                expected = {"source": name, "text": case["files"][name]} if name else None
                if select(case, case["files"]) != expected:
                    raise ValueError(f"{capture}: selection changed on {case['id']}")
                selected = select(case)
                if selected != ({"source": name} if name else None):
                    raise ValueError(f"{capture}: lazy selection changed on {case['id']}")
        first = spec["cases"][0]
        if any((select(first, {}), select(first, {"ledger.txt": "é" * 121}),
                select(first, first["files"], "other-project"))):
            raise ValueError("Missing, oversized or out-of-scope evidence escaped")
        if any((select(first, allowed={}), select(first, project="other-project"),
                select(first, allowed={ids[0]: "é" * 61}))):
            raise ValueError("Invalid source binding produced a diagnostic request")
        mismatch = {"ledger.txt": {"expected": "settled", "observed": "pending"}}
        if select(first, mismatch, mismatch=True) != {"source": "ledger.txt", **mismatch["ledger.txt"]}:
            raise ValueError("A verifier mismatch was lost")
        for record in ({"expected": "a", "observed": "a"}, {"expected": "a"}, {"expected": 1, "observed": "1"},
                       {"expected": "é" * 250, "observed": "mismatch"}, "unstructured"):
            if select(first, {"ledger.txt": record}, mismatch=True):
                raise ValueError("Invalid, equal or oversized comparison produced a message")
        if select(first, mismatch, project="other-project", mismatch=True):
            raise ValueError("An out-of-scope verifier comparison escaped")
    print("Both eager and lazy selections replayed. Missing, oversized and out-of-scope records stayed quiet.")


if __name__ == "__main__":
    main()
