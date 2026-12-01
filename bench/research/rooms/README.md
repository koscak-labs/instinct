# When can a scheduler search the same timetable once?

Two rooms have 20 and 30 seats. The largest class has 12 students, both rooms meet its access needs, and booking either costs the same. Can a scheduler pick one of the two ways to label those rooms? Run the example from the repository root.

```sh
cargo build --locked --bin instinct
target/debug/instinct research check --kind room-swap --input bench/research/rooms/equivalent.json
python3 bench/research/rooms/verify.py target/debug/instinct
```

The example has 30 feasible schedules. Fourteen pairs differ only by a complete exchange of rooms A and B. Two schedules use only room C and stay fixed. Keeping the smaller schedule in each pair and both fixed schedules leaves **16 schedules**, including a cheapest one. This count comes from the independent enumerator. The CLI certifies the exchange without enumerating schedules.

| Fixture | Decision | What changes |
| --- | --- | --- |
| [equivalent.json](equivalent.json) | `keep_representative` | Both rooms fit every event and have equal costs for each event. |
| [different-cost.json](different-cost.json) | `explore` | The seminar costs one more unit in room B. |
| [locked-event.json](locked-event.json) | `explore` | The seminar must use room B. |

## Model contract

`rooms/v1` assigns each labeled event exactly once to one room for one discrete time slot. Each room can hold at most one event per slot. The objective minimizes the sum of the chosen event/room costs. Use the certificate only when this describes the whole feasibility and objective model. A timetable with instructor conflicts, journeys, multi-slot events, or additional objectives is outside this contract.

| Field | Required contents |
| --- | --- |
| `schema` | The literal string `rooms/v1`. |
| `slots` | A nonempty ordered array of slot IDs. |
| `rooms` | An ordered array of rooms. Each room has an `id`, a nonnegative integer `capacity`, a boolean `accessible`, and one boolean `available` per slot. |
| `events` | A nonempty ordered array of events. Each has an `id`, a nonnegative integer `size`, a boolean `requires_accessible`, one boolean `allowed_slots` per slot, and one integer `room_costs` per room. |
| Event locks | Every event also supplies `fixed_room` and `fixed_slot`. Each holds either a declared ID in the corresponding list or explicit JSON `null`. |
| `swap` | An array naming two distinct declared rooms. |

All integers must fit in signed 32 bits and use integer literals. IDs are nonblank strings and unique within each list. Vectors use declaration order. The checker rejects missing fields, unknown fields, duplicate object keys, invalid IDs, and wrong types or lengths. A caller that omits an external constraint while describing a valid smaller model can only obtain a certificate about that smaller model.

## Why the whole swap preserves the answer

For an event `e`, slot `t` and room `r`, an individual placement is legal exactly when the room is available, the slot is allowed, its capacity and access satisfy the event, and both locks permit the placement. For **every** event and slot, the checker compares this predicate between the two rooms. Where both placements are legal, it also compares their event-specific costs. A mismatch returns `explore`; the caller keeps both branches. A local mismatch can be unreachable in a complete feasible schedule, so this test can abstain on a genuine global symmetry.

Let `T` exchange the two room labels for every event and keep each event's slot. When the checks pass, every individually legal placement maps to another legal placement with the same cost. Other rooms map to themselves. Because the room permutation is one-to-one, two events occupy the same room and slot after the swap exactly when they collided before. Each event still has one placement. Thus `T` maps every feasible complete schedule to another of the same cost. Applying `T` twice gives the original schedule, which proves the converse.

Every orbit therefore has one or two members. Encode a complete assignment as its sequence of `(slot index, room index)` pairs in event order and keep the lexicographically smaller of `x` and `T(x)`, including equality. Every feasible objective value survives and so does the minimum whenever a solution exists. Replacing just one event's room can create a collision. Deleting a whole branch of partial assignments requires a separate argument that a representative of every attainable complete orbit survives. The checker gives no feasibility verdict about an arbitrary model.

## Independent check

[verify.py](verify.py) scores every complete assignment of its small inputs, builds the full feasible set, applies the room permutation, and compares costs and orbit coverage. It exercises models with room locks, slot locks, capacity limits, access requirements, availability masks, negative and unequal costs, different swap pairs, fixed points, and empty feasible sets. It also checks that malformed data fails even when an earlier event already differs. The fixtures and seeded models are regression tests. The argument above supplies the certificate for larger inputs.
