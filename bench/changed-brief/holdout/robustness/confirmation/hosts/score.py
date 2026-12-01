"""Score complete selection batches against the original frozen expectations."""
import argparse
from hashlib import sha256
import json
from pathlib import Path


HERE = Path(__file__).resolve().parent


def read(path):
    return json.loads(path.read_text())


def evaluate(selected, gold):
    exact = {}
    false_positives = 0
    misses = 0
    for case, expected in gold.items():
        actual = set(selected[case])
        false_positives += len(actual - expected)
        misses += len(expected - actual)
        exact[case] = actual == expected
    return {"exact": sum(exact.values()), "extra_methods": false_positives,
            "missing_methods": misses, "pass_by_case": exact}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("fixture", type=Path)
    parser.add_argument("--out", type=Path)
    args = parser.parse_args()
    version = read(HERE / "source.json")
    if sha256(args.fixture.read_bytes()).hexdigest() != version["fixture_sha256"]:
        raise ValueError("Original fixture hash mismatch")
    labels = {c["id"]: c["expect"] for d in read(args.fixture)["domains"] for c in d["cases"]}
    decoder = read(HERE / "decoder.json")
    batch = read(HERE / "batch.json")
    gold = {case: {meta["methods"][name] for name in labels[meta["case"]]}
            for case, meta in decoder.items()}
    offered = {r["id"]: [m["id"] for m in r["proposed"]] for r in batch}
    source = evaluate(offered, gold)
    report = {"cases": len(batch), "native": source, "families": {}}
    instructions = read(HERE / "prompts.json")
    payload = json.dumps(batch, ensure_ascii=False, separators=(",", ":"))
    for harness in ("claude", "codex"):
        rows = {}
        for arm in ("neutral", "action_check"):
            receipt = read(HERE / f"{harness}-{arm}.json")
            prompt = instructions["base"] + "\n" + instructions[arm] + "\n" + payload
            if sha256(prompt.encode()).hexdigest() != receipt["prompt_sha256"]:
                raise ValueError("Prompt/response mismatch")
            row = {k:receipt[k] for k in ("status", "model", "elapsed_seconds")}
            if row["status"] == "answered":
                selected = receipt["selections"]
                if set(selected) != set(gold):
                    raise ValueError("Incomplete answer")
                for case, ids in selected.items():
                    if len(ids) != len(set(ids)) or not set(ids) <= set(offered[case]):
                        raise ValueError("Invalid selected method")
                row.update(evaluate(selected, gold))
            rows[arm] = row
        comparison = None
        if all(r["status"] == "answered" for r in rows.values()):
            first = rows["neutral"]["pass_by_case"]
            second = rows["action_check"]["pass_by_case"]
            comparison = {"wins": sum(second[k] and not first[k] for k in gold),
                          "losses": sum(first[k] and not second[k] for k in gold),
                          "ties": sum(first[k] == second[k] for k in gold)}
        report["families"][harness] = {**rows, "action_check_vs_neutral": comparison}
    data = json.dumps(report, indent=2) + "\n"
    if args.out:
        args.out.write_text(data)
    else:
        print(data, end="")


if __name__ == "__main__":
    main()
