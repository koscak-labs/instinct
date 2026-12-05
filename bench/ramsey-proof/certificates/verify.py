"""Check a two-color Ramsey graph using common-neighborhood clique search."""

import json
import sys
from itertools import combinations
from pathlib import Path


def distinct_fields(pairs):
    obj = {}
    for key, value in pairs:
        if key in obj:
            raise ValueError(f"duplicate field {key!r}")
        obj[key] = value
    return obj


def validate(graph):
    if not isinstance(graph, dict) or graph.keys() != {"n", "red_clique", "blue_near_clique", "red_edges"}:
        raise ValueError("expected n, red_clique, blue_near_clique and red_edges")
    for key, minimum in (("n", 1), ("red_clique", 2), ("blue_near_clique", 3)):
        if type(graph[key]) is not int or not minimum <= graph[key] <= 256:
            raise ValueError(f"{key} must be an integer in {minimum}..256")
    if not isinstance(graph["red_edges"], list):
        raise ValueError("red_edges must be an array")
    previous = [-1, -1]
    for edge in graph["red_edges"]:
        if (not isinstance(edge, list) or len(edge) != 2 or any(type(v) is not int for v in edge)
                or not 0 <= edge[0] < edge[1] < graph["n"] or edge <= previous):
            raise ValueError("expected distinct ordered vertex pairs in lexicographic order")
        previous = edge


def find_clique(adj, candidates, needed):
    if needed == 0:
        return []
    while candidates.bit_count() >= needed:
        bit = candidates & -candidates
        vertex = bit.bit_length() - 1
        candidates ^= bit
        rest = find_clique(adj, candidates & adj[vertex], needed - 1)
        if rest is not None:
            return [vertex, *rest]
    return None


def check(graph):
    validate(graph)
    n = graph["n"]
    red = [0] * n
    for left, right in graph["red_edges"]:
        red[left] |= 1 << right
        red[right] |= 1 << left
    all_vertices = (1 << n) - 1
    bad = find_clique(red, all_vertices, graph["red_clique"])
    if bad is not None:
        return {"valid": False, "forbidden": "red_clique", "vertices": bad}
    blue = [all_vertices ^ neighbors ^ (1 << u) for u, neighbors in enumerate(red)]
    # The potential missing edge has endpoints a and b. Every other required
    # vertex lies in their common blue neighborhood and forms a blue clique.
    for a, b in combinations(range(n), 2):
        rest = find_clique(blue, blue[a] & blue[b], graph["blue_near_clique"] - 2)
        if rest is not None:
            return {"valid": False, "forbidden": "blue_near_clique", "vertices": sorted([a, b, *rest])}
    return {"valid": True, "n": n, "red_edges": len(graph["red_edges"])}


def load(path):
    return json.loads(Path(path).read_text(), object_pairs_hook=distinct_fields)


if __name__ == "__main__":
    try:
        if len(sys.argv) != 2:
            raise ValueError("usage: python3 verify.py GRAPH.json")
        report = check(load(sys.argv[1]))
    except (OSError, ValueError, RecursionError) as error:
        print(json.dumps({"error": str(error)}))
        sys.exit(2)
    print(json.dumps(report))
    sys.exit(0 if report["valid"] else 1)
