"""Replay a measured counterexample through real Make and Ninja projects."""
import argparse
from collections import Counter
import hashlib
import json
import os
from pathlib import Path
import subprocess
import tempfile

MODES = ("copy", "uppercase", "byte_count", "order_only")
ORDERS = {"failure_first": (2, 3, 0, 1), "success_first": (0, 1, 2, 3)}
COMMANDS = {"copy": "cat", "uppercase": "tr a-z A-Z", "byte_count": "wc -c", "order_only": "cat"}


def run(args, cwd, payload=None):
    env = {k: v for k, v in os.environ.items()
           if not k.startswith("INSTINCT_") and k not in {"MAKEFLAGS", "MAKEFILES", "GNUMAKEFLAGS", "MFLAGS"}}
    return subprocess.run(args, cwd=cwd, input=payload, text=True, capture_output=True,
                          env=env, check=True, timeout=30).stdout


def call(binary, bank, op, request):
    args = [binary, "analogy", op, "--store", bank, "--input", "-"]
    return json.loads(run(args, bank.parent, json.dumps(request)))


def settings(mode):
    return {"recipe": "copy" if mode == "order_only" else mode,
            "dependency": "order_only" if mode == "order_only" else "normal"}


def measure(folder, engine, mode):
    folder.mkdir()
    raw, artifact = folder / "raw", folder / "artifact"
    raw.write_bytes(b"fern\n")
    action = COMMANDS[mode] + " < stage > artifact"
    if engine == "make":
        first = "| raw" if mode == "order_only" else "raw"
        (folder / "Makefile").write_text(f"artifact: stage\n\t@{action}\nstage: {first}\n\t@cat raw > stage\n")
        argv = ["make", "--no-print-directory", "-rR", "artifact"]
    else:
        first = "|| raw" if mode == "order_only" else "raw"
        (folder / "build.ninja").write_text(
            f"rule copy\n  command = cat raw > stage\nrule transform\n  command = {action}\n"
            f"build stage: copy {first}\nbuild artifact: transform stage\n")
        argv = ["ninja", "-j1", "artifact"]
    # Deterministic mtimes for the edited input, without sleeping or dating it in the future.
    stamp = raw.stat().st_mtime_ns - 30_000_000_000
    os.utime(raw, ns=(stamp, stamp))
    run(argv, folder)
    before = artifact.read_bytes()
    for seq, filename in enumerate(("stage", "artifact"), start=1):
        instant = stamp + seq * 2_000_000_000
        os.utime(folder / filename, ns=(instant, instant))
    run(argv, folder)
    assert artifact.read_bytes() == before
    raw.write_bytes(b"iris\n")
    run(argv, folder)
    after = artifact.read_bytes()
    return {"changed": before != after, "sha256": [hashlib.sha256(v).hexdigest() for v in (before, after)]}


def source(folder):
    folder.mkdir()
    first, last = folder / "first", folder / "last"
    root = folder / "root"
    root.write_bytes(b"fern\n")
    first.symlink_to(root.name)
    last.symlink_to(first.name)
    before = last.read_bytes()
    root.write_bytes(b"iris\n")
    after = last.read_bytes()
    assert before != after
    return {"id": "relay", "domain": "links",
            "context": [["root", "exposed-by", "first"], ["first", "exposed-by", "last"]],
            "observed": ["root", "changes-bytes-at", "last"],
            "evidence": f"Edited root. The outer symlink read {before!r}, then {after!r}.",
            "grounding": {"intervention": "root", "measurement": "last", "conditions": settings("copy")}}


def stream(binary, bank, engine, order, lesson, observations, grounded):
    call(binary, bank, "learn", lesson if grounded else {k: v for k, v in lesson.items() if k != "grounding"})
    phases = []
    for phase in range(2):
        counts = Counter()
        for position, mode_index in enumerate(order):
            mode = MODES[mode_index]
            case = f"{phase}-{position}"
            target = {"domain": engine, "case": case, "facts": [["raw", "feeds", "stage"], ["stage", "feeds", "file"]],
                      "outcome_relation": "changes-bytes-at"}
            if grounded:
                target["grounding"] = {"intervention": "raw", "measurement": "file", "conditions": settings(mode)}
            result = call(binary, bank, "discover", target)
            if result["decision"] == "abstain":
                counts["abstained"] += 1
                continue
            assert result["decision"] == "hypothesis" and result["claim"] == ["raw", "changes-bytes-at", "file"]
            if grounded:
                assert result["endpoint_basis"] == "declared_roles"
            measurement = observations[mode]
            counts["correct" if measurement["changed"] else "wrong"] += 1
            call(binary, bank, "observe", {"id": result["id"], "domain": engine, "case": case,
                 "claim": result["claim"], "confirmed": measurement["changed"],
                 "evidence": "Artifact SHA-256 before and after the edit: " + " / ".join(measurement["sha256"])})
        phases.append({k: counts[k] for k in ("correct", "wrong", "abstained")})
    return phases


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path)
    parser.add_argument("--legacy-binary", type=Path, help="optionally measure the prior binary on ungrounded input")
    parser.add_argument("--out", type=Path, help="save the measured byte hashes and both phases for every order")
    args = parser.parse_args()
    binary = args.binary.resolve(strict=True)
    results = {}
    with tempfile.TemporaryDirectory() as work:
        folder = Path(work)
        lesson = source(folder / "links")
        for engine in ("make", "ninja"):
            samples = {mode: measure(folder / f"{engine}-{mode}", engine, mode) for mode in MODES}
            assert [samples[m]["changed"] for m in MODES] == [True, True, False, False]
            results[engine] = {"observations": samples}
            for label, sequence in ORDERS.items():
                for arm, exe, grounded in (("current", binary, True),
                                           ("legacy", args.legacy_binary, False)):
                    if exe is None:
                        continue
                    bank = folder / f"{engine}-{label}-{arm}.hxdb"
                    scores = stream(exe.resolve(strict=True), bank, engine, sequence, lesson, samples, grounded)
                    results[engine][f"{label}_{arm}"] = scores
                    if grounded:
                        assert scores[0] == {"correct": 2, "wrong": 2, "abstained": 0}, scores
                        assert scores[1] == {"correct": 2, "wrong": 0, "abstained": 2}, scores
    report = json.dumps(results, indent=2, sort_keys=True) + "\n"
    if args.out:
        args.out.write_text(report)
    print(report, end="")


if __name__ == "__main__":
    main()
