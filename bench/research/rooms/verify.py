#!/usr/bin/env python3
"""Compare the CLI certificate with an independent complete-schedule enumeration."""
import argparse
import copy
import itertools
import json
from pathlib import Path
import random
import subprocess

HERE = Path(__file__).resolve().parent


def classify(binary, model):
    raw = model if isinstance(model, str) else json.dumps(model)
    result = subprocess.run(
        [binary, "research", "check", "--kind", "room-swap", "--input", "-"],
        input=raw, text=True, capture_output=True, check=False,
    )
    if result.returncode:
        return "error"
    return json.loads(result.stdout)["decision"]


def enumerate_schedules(model):
    slots, rooms, events = model["slots"], model["rooms"], model["events"]
    places = list(itertools.product(range(len(slots)), range(len(rooms))))
    schedules = {}
    for solution in itertools.product(places, repeat=len(events)):
        if len(set(solution)) != len(solution):
            continue
        total = 0
        for event, (slot, room_idx) in zip(events, solution):
            room = rooms[room_idx]
            if (not room["available"][slot] or not event["allowed_slots"][slot]
                    or event["size"] > room["capacity"]
                    or (event["requires_accessible"] and not room["accessible"])
                    or event["fixed_room"] not in (None, room["id"])
                    or event["fixed_slot"] not in (None, slots[slot])):
                break
            total += event["room_costs"][room_idx]
        else:
            schedules[solution] = total
    return schedules


def orbit_audit(binary, model, expected=None):
    decision = classify(binary, model)
    assert decision in {"keep_representative", "explore"}, decision
    if expected:
        assert decision == expected, (model, expected, decision)
    schedules = enumerate_schedules(model)
    rooms = [r["id"] for r in model["rooms"]]
    image = list(range(len(rooms)))
    a, b = [rooms.index(r) for r in model["swap"]]
    image[a], image[b] = image[b], image[a]

    def swap(schedule):
        return tuple((slot, image[room]) for slot, room in schedule)

    symmetric = all(schedules.get(swap(schedule)) == cost
                    for schedule, cost in schedules.items())
    if decision == "keep_representative":
        assert symmetric, ("unsafe certificate", model)
        kept = {s for s in schedules if s <= swap(s)}
        assert kept | {swap(s) for s in kept} == schedules.keys()
        assert all((s in kept) + (swap(s) in kept) == 1 for s in schedules if s != swap(s))
        assert all(s in kept for s in schedules if s == swap(s))
        if schedules:
            assert min(schedules[s] for s in kept) == min(schedules.values())
        return decision, symmetric, len(schedules), len(kept)
    return decision, symmetric, len(schedules), None


def changed(model, *changes):
    result = copy.deepcopy(model)
    for path, value in changes:
        parent = result
        for component in path[:-1]:
            parent = parent[component]
        parent[path[-1]] = value
    return result


def generated(base, seed):
    rng = random.Random(seed)
    m = copy.deepcopy(base)
    # Include a third event that can collide with either original event.
    if seed % 3 == 0:
        m["events"].append(dict(copy.deepcopy(m["events"][0]), id="clinic"))
    for room in m["rooms"]:
        room["capacity"] = rng.choice([8, 12, 16])
        room["accessible"] = rng.choice([False, True])
        room["available"] = [rng.random() < 0.8 for _ in m["slots"]]
    for event in m["events"]:
        event["requires_accessible"] = rng.random() < 0.4
        event["allowed_slots"] = [rng.random() < 0.9 for _ in m["slots"]]
        event["fixed_slot"] = rng.choice([None, None, None, *m["slots"]])
        event["fixed_room"] = rng.choice([None, None, None, "A", "B", "C"])
        event["room_costs"] = [rng.randint(-2, 2) for _ in m["rooms"]]
    if seed % 2 == 0:
        m["rooms"][1] = dict(copy.deepcopy(m["rooms"][0]), id="B")
        for event in m["events"]:
            event["room_costs"][1] = event["room_costs"][0]
            if event["fixed_room"] != "C":
                event["fixed_room"] = None
    return m


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", help="path to the instinct executable")
    binary = parser.parse_args().binary
    base = json.loads((HERE / "equivalent.json").read_text())
    keep, explore = "keep_representative", "explore"
    assert orbit_audit(binary, base, keep)[2:] == (30, 16)

    # Every listed negative has a concrete complete-schedule or cost witness.
    negatives = [
        json.loads((HERE / "different-cost.json").read_text()),
        json.loads((HERE / "locked-event.json").read_text()),
        changed(base, (("rooms", 1, "available", 1), False)),
        changed(base, (("events", 1, "size"), 25)),
        changed(base, (("rooms", 1, "accessible"), False)),
        changed(base, (("swap",), ["C", "A"])),
    ]
    for m in negatives:
        assert orbit_audit(binary, m, explore)[1] is False

    # The only changed cost/availability is outside the affected event's support.
    off_support = changed(base, (("events", 1, "room_costs", 1), 99),
                          (("events", 1, "fixed_room"), "C"),
                          (("events", 0, "fixed_slot"), "morning"),
                          (("rooms", 1, "available", 1), False))
    assert orbit_audit(binary, off_support, keep)[2] > 0
    singleton_only = changed(base, (("events", 0, "fixed_room"), "C"),
                             (("events", 1, "fixed_room"), "C"))
    assert orbit_audit(binary, singleton_only, keep)[2:] == (2, 2)

    # A unary discrepancy can be irrelevant through occupancy (same globally empty support).
    both_locked = changed(base, (("events", 0, "fixed_room"), "A"),
                          (("events", 1, "fixed_room"), "A"),
                          (("events", 0, "fixed_slot"), "morning"),
                          (("events", 1, "fixed_slot"), "morning"))
    assert orbit_audit(binary, both_locked, explore)[1:3] == (True, 0)
    # The same conflict in a third room is symmetric. Certification does not solve feasibility.
    third_locked = changed(both_locked, (("events", 0, "fixed_room"), "C"),
                           (("events", 1, "fixed_room"), "C"))
    assert orbit_audit(binary, third_locked, keep)[2:] == (0, 0)

    raw = (HERE / "equivalent.json").read_text()
    missing = copy.deepcopy(base)
    del missing["events"][1]["fixed_room"]
    malformed = [
        missing,
        changed(base, (("schema",), "rooms/v2")),
        changed(base, (("walk_time",), [])),
        changed(base, (("events", 1, "teacher"), "x")),
        changed(base, (("rooms", 0, "closed_for"), [])),
        changed(base, (("slots", 1), "morning")),
        changed(base, (("events", 1, "id"), "lecture")),
        changed(base, (("rooms", 1, "id"), "A")),
        changed(base, (("slots", 0), "  ")),
        changed(base, (("swap",), ["A", "A"])),
        changed(base, (("events", 1, "fixed_room"), "absent")),
        changed(base, (("events", 1, "fixed_slot"), "absent")),
        changed(base, (("rooms", 0, "available"), [True])),
        changed(base, (("events", 1, "allowed_slots"), [1, True])),
        changed(base, (("events", 1, "room_costs"), [1, 1])),
        changed(base, (("events", 0, "room_costs", 0), 2**31)),
        changed(base, (("rooms", 0, "capacity"), -1)),
        changed(base, (("events", 0, "size"), True)),
        raw.replace('"capacity": 20', '"capacity": 20.00000000000000000001'),
        raw.replace('"capacity": 20', '"capacity": 2e1'),
        raw.replace('"size": 8', '"size": 8, "size": 8'),
        # An early difference must never suppress validation of a later event.
        changed(base, (("events", 0, "fixed_room"), "B"),
                (("events", 1, "room_costs", 2), "bad")),
    ]
    assert all(classify(binary, m) == "error" for m in malformed)
    trials = [orbit_audit(binary, generated(base, seed)) for seed in range(128)]
    certified = sum(d == keep for d, *_ in trials)
    assert 0 < certified < len(trials)
    print(f"Checked 128 generated models ({certified} certificates), 11 specified models, "
          f"and {len(malformed)} rejected inputs. Base: 30 schedules, 16 representatives.")


if __name__ == "__main__":
    main()
