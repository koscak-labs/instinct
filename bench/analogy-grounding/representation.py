"""Replay the frozen 64-case representation check, with and without apparatus metadata."""
import argparse
from collections import Counter
import hashlib
import json
import os
import subprocess
import tempfile
import random
from pathlib import Path

ARMS = ("base", "reorder", "rename", "rename_reorder", "distractors",
        "ambiguous", "target_proxy", "source_target_proxy")


def symbols(seed, lane):
    rng = random.Random(f"pr56-representation-{lane}-{seed}")
    keys = "a b d d2 proxy x y z u leaf f g h left right junk out".split()
    values = rng.sample(range(0x100000, 0xfffffe), len(keys))
    return dict(zip(keys, [f"{lane[0]}{v:06x}" for v in values]))


def draw(names, proxy=False, distract=False, ambiguous=False):
    first = ([("a", "left", "proxy"), ("proxy", "right", "b")]
             if proxy else [("a", "f", "b")])
    branches = [("b", "g", "d"), ("d", "h", "d")]
    if ambiguous:
        branches += [("b", "g", "d2"), ("d2", "h", "d2")]
    if distract:
        branches += [("x", "junk", "y"), ("y", "junk", "z"), ("z", "junk", "x"),
                     ("u", "junk", "u"), ("a", "junk", "leaf")]
    return [[names[v] for v in row] for row in first + branches]


def build():
    cases = []
    for seed in range(7101, 7109):
        src = symbols(seed, "source")
        for arm in ARMS:
            dst = symbols(seed, "base" if arm in ("base", "reorder") else "renamed")
            source_proxy = arm == "source_target_proxy"
            target_proxy = arm in ("target_proxy", "source_target_proxy")
            facts = draw(dst, target_proxy, arm == "distractors", arm == "ambiguous")
            if arm not in ("base", "rename"):
                shuffled = facts.copy()
                random.Random(f"{seed}-{arm}-ordered").shuffle(shuffled)
                if shuffled == facts:
                    shuffled = facts[1:] + facts[:1]
                facts = shuffled
            desired = [[dst["a"], dst["out"], dst["d"]]]
            if arm == "ambiguous":
                desired.append([dst["a"], dst["out"], dst["d2"]])
            case = f"{seed}-{arm}"
            cases.append(dict(
                case=case, arm=arm, seed=seed,
                learn=dict(id="r1", domain="d0", context=draw(src, source_proxy),
                           observed=[src["a"], src["out"], src["d"]],
                           evidence="Synthetic example fixed before target evaluation."),
                discover=dict(domain="d1",case=case,facts=facts,outcome_relation=dst["out"]),
                semantic_schema={k: dst[k] for k in ("f", "g", "h", "left", "right")},
                proxy=dst["proxy"] if target_proxy else None,
                expected={"decision":"abstain" if len(desired) > 1 else "hypothesis",
                          "possible_claims":sorted(desired)}))
    return cases


FROZEN_SHA256 = "d3f48c7a7b9a2ff1baeea90a7743c44306951c496f20fdd2a2c1ae9dec529505"


def request(binary, bank, op, payload, env):
    result = subprocess.run(
        [str(binary), "analogy", op, "--store", str(bank), "--input", "-"],
        input=json.dumps(payload), text=True, capture_output=True, timeout=15, env=env,
    )
    if result.returncode:
        raise RuntimeError(f"{op} exited {result.returncode}: {result.stderr.strip()}")
    return json.loads(result.stdout)


def replay(binary):
    rows = build()
    serialized = (json.dumps(rows, indent=2) + "\n").encode()
    if hashlib.sha256(serialized).hexdigest() != FROZEN_SHA256:
        raise ValueError("generated fixture differs from the original frozen representation trial")
    env = {k: v for k, v in os.environ.items() if not k.startswith("INSTINCT_")}
    counters = {"legacy": Counter(), "grounded": Counter()}
    receipts = []
    for row in rows:
        possible = row["expected"]["possible_claims"]
        for mode in counters:
            lesson, query = dict(row["learn"]), dict(row["discover"])
            if mode == "grounded":
                observation = lesson["observed"]
                lesson["grounding"] = {"intervention": observation[0], "measurement": observation[2]}
                # Every visible real entity is eligible for either role, even distractors.
                # The apparatus excludes its bookkeeping node without identifying any answer.
                observable = sorted({v for s, _, o in query["facts"] for v in (s, o)
                                     if v != row["proxy"]})
                query["grounding"] = {"intervention": observable, "measurement": observable}
            with tempfile.TemporaryDirectory() as work:
                bank = Path(work) / "scratch.hxdb"
                learned = request(binary, bank, "learn", lesson, env)
                actual = request(binary, bank, "discover", query, env)
            if learned["decision"] != "learned":
                raise ValueError(f"{row['case']}: lesson not accepted")
            claim = actual.get("claim")
            if actual["decision"] == "hypothesis":
                if actual["source"].get("grounding") != lesson.get("grounding"):
                    raise ValueError(f"{row['case']}: source grounding changed")
                score = "exact" if [claim] == possible else "wrong_claim"
            elif actual["decision"] == "abstain":
                score = "correct_abstain" if len(possible) > 1 else "missed"
            else:
                raise ValueError(f"{row['case']}: unexpected decision")
            expected = "exact"
            if row["arm"] == "ambiguous":
                expected = "correct_abstain"
            elif row["arm"] == "target_proxy":
                expected = "wrong_claim" if mode == "legacy" else "missed"
            if score != expected:
                raise ValueError(f"{row['case']} {mode}: {score}, expected {expected}")
            if row["arm"] == "ambiguous" and actual.get("reason") != "ambiguous":
                raise ValueError(f"{row['case']}: wrong abstention reason")
            if score == "wrong_claim" and claim != [row["proxy"], *possible[0][1:]]:
                raise ValueError(f"{row['case']}: baseline failure changed")
            counters[mode][score] += 1
            receipts.append(dict(case=row["case"], mode=mode, decision=actual["decision"],
                                 claim=claim, reason=actual.get("reason"), score=score,
                                 expected_semantic_claims=possible))
    return dict(binary_sha256=hashlib.sha256(binary.read_bytes()).hexdigest(),
                fixture_sha256=FROZEN_SHA256, totals=counters, cases=receipts)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", required=True, type=Path)
    parser.add_argument("--out", type=Path, help="write the 128 case scores as JSON")
    args = parser.parse_args()
    result = replay(args.binary.resolve(strict=True))
    if args.out:
        args.out.write_text(json.dumps(result, indent=2) + "\n")
    print(json.dumps(result["totals"], sort_keys=True))


if __name__ == "__main__":
    main()
