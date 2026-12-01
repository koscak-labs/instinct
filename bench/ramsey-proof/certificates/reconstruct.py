"""Expand the four 18-by-18 circulant blocks in Exoo, Table III, page 2."""

import json
from itertools import combinations


def reconstruct():
    shifts = (
        ({3, 7, 8, 9, 10, 11, 15}, {0, 2, 5, 9, 10, 11, 15}),
        ({0, 3, 7, 8, 9, 13, 16}, {1, 3, 4, 6, 12, 14, 15, 17}),
    )

    def red(i, j):
        return (j - i) % 18 in shifts[i // 18][j // 18]

    edges = []
    for i, j in combinations(range(36), 2):
        if red(i, j) != red(j, i):
            raise ValueError(f"asymmetric block transcription at {i}, {j}")
        if red(i, j):
            edges.append([i, j])
    return {"n": 36, "red_edges": edges, "red_clique": 4, "blue_near_clique": 7}


if __name__ == "__main__":
    print(json.dumps(reconstruct(), separators=(",", ":")))
