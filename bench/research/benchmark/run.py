"""Measure equal-budget room search against an independent complete-assignment oracle."""
import argparse
from hashlib import sha256
from itertools import permutations
import json
from pathlib import Path
import random
from statistics import median
import subprocess
import tempfile
from time import perf_counter_ns

HERE = Path(__file__).resolve().parent
ARMS = ("unaided", "plain_notes", "instinct")


def compile_problem(p):
    """Build the same legal branches for all search policies."""
    slots, rooms = p["slots"], p["rooms"]
    domains = []
    for event in p["events"]:
        choices = {}
        for r, room in enumerate(rooms):
            if event["size"] > room["capacity"] or event["requires_accessible"] and not room["accessible"]:
                continue
            if event["fixed_room"] is not None and room["id"] != event["fixed_room"]:
                continue
            for s, slot in enumerate(slots):
                if not room["available"][s] or not event["allowed_slots"][s]:
                    continue
                if event["fixed_slot"] is None or event["fixed_slot"] == slot:
                    choices[r * len(slots) + s] = event["room_costs"][r]
        domains.append(choices)
    a, b = [next(i for i, room in enumerate(rooms) if room["id"] == name) for name in p["swap"]]
    return domains, len(slots), a, b


def noted_tactic(problem):
    domains, slots, a, b = problem
    return all(domain.get(a * slots + i) == domain.get(b * slots + i)
               for domain in domains for i in range(slots))


def search(problem, reduce, budget, collect=False):
    domains, slots, a, b = problem
    nodes = leaves = 0
    best = None
    exhausted = False
    assignment = []
    solutions = {}

    def visit(depth, occupied, first_chosen, cost):
        nonlocal nodes, leaves, best, exhausted
        if nodes >= budget:
            exhausted = True
            return
        nodes += 1
        if depth == len(domains):
            leaves += 1
            if best is None or cost < best:
                best = cost
            if collect:
                solutions[tuple(assignment)] = cost
            return
        for cell, fee in domains[depth].items():
            bit = 1 << cell
            room = cell // slots
            if occupied & bit or reduce and not first_chosen and room == b:
                continue
            assignment.append(cell)
            visit(depth + 1, occupied | bit, first_chosen or room == a or room == b, cost + fee)
            assignment.pop()
            if exhausted:
                break

    visit(0, 0, False, 0)
    return {"nodes": nodes, "solutions_visited": leaves, "incumbent_cost": best,
            "complete": not exhausted}, solutions


def oracle(p):
    """Enumerate without using solver eligibility tables, its DFS, or its symmetry rule."""
    cells = [(s,r) for s in range(len(p["slots"])) for r in range(len(p["rooms"]))]
    answers = {}
    for arrangement in permutations(cells, len(p["events"])):
        total = 0
        for event, (s,r) in zip(p["events"], arrangement):
            room = p["rooms"][r]
            valid = (event["fixed_room"] in (None, room["id"])
                     and event["fixed_slot"] in (None, p["slots"][s])
                     and room["available"][s] and event["allowed_slots"][s]
                     and room["capacity"] >= event["size"]
                     and (room["accessible"] or not event["requires_accessible"]))
            if not valid:
                break
            total += event["room_costs"][r]
        else:
            answers[tuple(r * len(p["slots"]) + s for s,r in arrangement)] = total
    return answers


def quotient(problem, full):
    _, slots, a, b = problem
    def swapped(schedule):
        result = []
        for cell in schedule:
            room, slot = divmod(cell, slots)
            result.append(({a:b, b:a}.get(room, room)) * slots + slot)
        return tuple(result)
    invariant = all(full.get(swapped(x)) == price for x, price in full.items())
    representatives = {x:c for x,c in full.items() if x <= swapped(x)}
    fixed = sum(x == swapped(x) for x in full)
    return invariant, representatives, fixed, swapped


def native(binary, instance):
    result = subprocess.run([binary, "research", "check", "--kind", "room-swap", "--input", instance],
                            capture_output=True, check=True, text=True, timeout=20)
    decision = json.loads(result.stdout)["decision"]
    if decision not in ("keep_representative", "explore", "test"):
        raise ValueError(f"Unexpected room disposition: {decision}")
    return decision


def run(binary, data, frozen):
    report = {"fixture_sha256": frozen["cases.json"], "protocol_sha256": frozen["PROTOCOL.md"],
              "binary_sha256": sha256(binary.read_bytes()).hexdigest(), "cases": []}
    limited, full_budget = data["budgets"]
    randomizer = random.Random(data["order_seed"])
    for case in data["cases"]:
        p = case["problem"]
        problem = compile_problem(p)
        full = oracle(p)
        invariant, representatives, fixed, swapped = quotient(problem, full)
        optimum = min(full.values(), default=None)
        with tempfile.TemporaryDirectory() as work:
            instance = Path(work) / "instance.json"
            instance.write_text(json.dumps(p))
            methods = {"unaided": lambda: "explore",
                       "plain_notes": lambda: "keep_representative" if noted_tactic(problem) else "explore",
                       "instinct": lambda: native(binary, instance)}
            selected = {k:f() for k,f in methods.items()}
            row = {"id":case["id"], "oracle":{"labelled":len(full), "optimum":optimum,
                   "swap_preserves_all_complete_assignments_and_costs":invariant,
                   "orbits":len(representatives) if invariant else None,
                   "fixed_points":fixed if invariant else None}, "policies":{}}
            for arm, decision in selected.items():
                reduce = decision == "keep_representative"
                bounded, _ = search(problem, reduce, limited)
                complete, solved = search(problem, reduce, full_budget, True)
                expected = representatives if reduce else full
                if not complete["complete"] or solved != expected or reduce and not invariant:
                    raise ValueError(f"{case['id']}/{arm}: invalid reduction or incomplete enumeration")
                if complete["incumbent_cost"] != optimum:
                    raise ValueError(f"{case['id']}/{arm}: wrong optimum")
                row["policies"][arm] = {"decision":decision, "budget_64":bounded,
                                        "budget_150000":complete, "time_ns":[]}
            stress, samples = search(problem, True, full_budget, True)
            uncovered = sum(samples.get(s) != cost and samples.get(swapped(s)) != cost for s,cost in full.items())
            row["unchecked_first_use"] = {"unrepresented_feasible_assignments_with_cost":uncovered,
                                          "incumbent_cost":stress["incumbent_cost"],
                                          "optimum_matches":stress["incumbent_cost"] == optimum}
            for _ in range(data["timing_repetitions"]):
                arms = list(ARMS)
                randomizer.shuffle(arms)
                for arm in arms:
                    start = perf_counter_ns()
                    decision = methods[arm]()
                    checked = perf_counter_ns()
                    result,_ = search(problem, decision == "keep_representative", full_budget)
                    end = perf_counter_ns()
                    entry = row["policies"][arm]
                    if decision != entry["decision"] or result != entry["budget_150000"]:
                        raise ValueError(f"Unstable {case['id']}/{arm}")
                    entry["time_ns"].append([checked-start, end-start])
            for entry in row["policies"].values():
                entry["median_check_ns"], entry["median_total_ns"] = map(median, zip(*entry["time_ns"]))
        report["cases"].append(row)
    return report


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path)
    parser.add_argument("--out", type=Path)
    args = parser.parse_args()
    frozen = json.loads((HERE / "freeze.json").read_text())
    for name, digest in frozen.items():
        if sha256((HERE/name).read_bytes()).hexdigest() != digest:
            raise ValueError(f"Frozen file changed: {name}")
    result = run(args.binary.resolve(), json.loads((HERE/"cases.json").read_text()), frozen)
    output = json.dumps(result, indent=2) + "\n"
    if args.out:
        args.out.write_text(output)
    else:
        print(output, end="")


if __name__ == "__main__":
    main()
