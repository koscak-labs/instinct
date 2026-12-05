"""Decide all one-vertex extensions of a fixed K4/J7 coloring, using stdlib."""

import argparse
import itertools
import json
from pathlib import Path
import sys

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / 'certificates'))
from verify import check, load


def extension_clauses(graph):
    n = graph['n']
    adjacent = [0] * n
    for a, b in graph['red_edges']:
        adjacent[a] |= 1 << b
        adjacent[b] |= 1 << a
    # x_i is true when the new vertex joins i by a red edge.
    positive, negative = set(), set()
    for a, b, c in itertools.combinations(range(n), 3):
        if adjacent[a] & (1 << b) and adjacent[a] & adjacent[b] & (1 << c):
            negative.add((1 << a) | (1 << b) | (1 << c))

    def six(start, mask, left, red_count):
        if left == 0:
            if red_count == 1:
                positive.add(mask)
            else:
                # Every five of these six must include a red spoke.
                for vertex in range(n):
                    if mask & (1 << vertex):
                        positive.add(mask ^ (1 << vertex))
            return
        for i in range(start, n - left + 1):
            count = red_count + (adjacent[i] & mask).bit_count()
            if count <= 1:
                six(i + 1, mask | (1 << i), left - 1, count)

    six(0, 0, 6, 0)
    return sorted(positive), sorted(negative)


def neighborhoods(pos, neg, n, stats):
    """Yield every complete spoke coloring exactly once after unit propagation."""
    masks = pos + neg
    mentions = [sum(1 << j for j, clause in enumerate(masks) if clause & (1 << i)) for i in range(n)]
    positives = (1 << len(pos)) - 1
    universe = (1 << n) - 1

    def visit(active, assigned, red):
        stats['search_nodes'] += 1
        while active:
            best = None
            remaining = active
            while remaining:
                bit = remaining & -remaining
                remaining ^= bit
                free = masks[bit.bit_length() - 1] & ~assigned
                size = free.bit_count()
                if not size:
                    stats['contradictory_leaves'] += 1
                    return
                if size == 1:
                    break
                if best is None or size < best[0]:
                    best = (size, free)
            else:
                choice = best[1] & -best[1]
                idx = choice.bit_length() - 1
                for color in (True, False):
                    satisfied = mentions[idx] & (positives if color else ~positives)
                    yield from visit(active & ~satisfied, assigned | choice, red | (choice if color else 0))
                return
            idx = free.bit_length() - 1
            need_red = bool(bit & positives)
            assigned |= free
            if need_red:
                red |= free
            active &= ~(mentions[idx] & (positives if need_red else ~positives))
        free = universe ^ assigned
        subset = free
        while True:
            yield red | subset
            if subset == 0:
                break
            subset = (subset - 1) & free

    yield from visit((1 << len(masks)) - 1, 0, 0)


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument('witness', type=Path)
    ap.add_argument('--dimacs', type=Path)
    args = ap.parse_args()
    g = load(args.witness)
    if (g['red_clique'], g['blue_near_clique']) != (4, 7) or not check(g)['valid']:
        ap.error('expected a valid K4/J7 base')
    pos, neg = extension_clauses(g)
    if args.dimacs:
        with args.dimacs.open('w') as f:
            print('p cnf', g['n'], len(pos) + len(neg), file=f)
            for clauses, sign in ((pos, 1), (neg, -1)):
                for mask in clauses:
                    print(*(sign * (i + 1) for i in range(g['n']) if mask & (1 << i)), 0, file=f)
    stats = {'search_nodes': 0, 'contradictory_leaves': 0}
    solution = next(neighborhoods(pos, neg, g['n'], stats), None)
    result = {'extendible': solution is not None, 'base_order': g['n'], 'positive_clauses':len(pos), 'negative_clauses':len(neg), **stats}
    if solution is not None:
        n = g['n']; edges = g['red_edges'] + [[i,n] for i in range(n) if solution & (1 << i)]
        witness = {**g,'n':n+1,'red_edges':sorted(edges)}
        assert check(witness)['valid']
        result['witness'] = witness
    print(json.dumps(result))

if __name__ == '__main__':
    main()
