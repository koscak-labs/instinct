"""Count valid labeled colorings at Hamming distances 1 and 2 from a witness."""

import argparse
import json
from itertools import combinations
from math import comb
from pathlib import Path

from verify import check, load


def count(graph):
    if not check(graph)['valid']:
        raise ValueError('expected a valid base coloring')
    original = set(map(tuple, graph['red_edges']))
    pairs = list(combinations(range(graph['n']), 2))

    def verdict(flips):
        edges = sorted(original.symmetric_difference(flips))
        return check(dict(graph, red_edges=[list(e) for e in edges]))

    # A forbidden subgraph survives any flip outside its own vertex set. Save
    # one certified obstruction after each invalid first flip to discard pairs.
    destroyed_by = {}
    singles = []
    for first in pairs:
        result = verdict([first])
        if result['valid']:
            singles.append(first)
        else:
            destroyed_by[first] = set(combinations(sorted(result['vertices']), 2))
    doubles = []
    checked = 0
    for a, b in combinations(pairs, 2):
        if (a in destroyed_by and b not in destroyed_by[a]) or (b in destroyed_by and a not in destroyed_by[b]):
            continue
        checked += 1
        if verdict([a, b])['valid']:
            doubles.append([a, b])
    return {'vertices': graph['n'], 'one_flip_total': len(pairs), 'one_flip_valid': len(singles),
            'two_flip_total': comb(len(pairs), 2), 'two_flip_checked_after_pruning': checked,
            'two_flip_valid': len(doubles), 'valid_single_flips': singles, 'valid_double_flips': doubles}


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('witness', type=Path)
    args = parser.parse_args()
    print(json.dumps(count(load(args.witness))))
