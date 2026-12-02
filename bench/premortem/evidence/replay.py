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

        def select(case, records, project="practice"):
            data = {"correction": case["user"], "bindings": bindings, "records": records}
            out = subprocess.check_output([sys.executable, ADAPTER, "--binary", binary,
                                           "--project", project], env=env, input=json.dumps(data), text=True)
            return json.loads(out) if out else None

        for capture in ("receipts.json", "repeat.json"):
            rows = {r["case"]: r["record"] for r in json.loads((HERE / capture).read_text()) if r["arm"] == "bound"}
            for case in spec["cases"]:
                name = rows[case["id"]]
                expected = {"source": name, "text": case["files"][name]} if name else None
                if select(case, case["files"]) != expected:
                    raise ValueError(f"{capture}: selection changed on {case['id']}")
        first = spec["cases"][0]
        if any((select(first, {}), select(first, {"ledger.txt": "é" * 121}),
                select(first, first["files"], "other-project"))):
            raise ValueError("Missing, oversized or out-of-scope evidence escaped")
    print("Both recorded blocks replayed. Missing, oversized and out-of-scope records stayed quiet.")


if __name__ == "__main__":
    main()
