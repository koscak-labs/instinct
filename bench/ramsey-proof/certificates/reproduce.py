"""Rebuild and certify Exoo's calibration graph with two offline checkers."""

import argparse
import json
import os
import subprocess
import sys
import tempfile
from itertools import combinations
from pathlib import Path

sys.dont_write_bytecode = True
from neighborhood import count as neighborhood_count
from reconstruct import reconstruct
from verify import check, load

HERE = Path(__file__).resolve().parent


def require(condition, message):
    if not condition:
        raise ValueError(message)


def run_checker(program, path, expected_exit):
    run = subprocess.run([*program, path], capture_output=True, text=True, timeout=60)
    require(run.returncode == expected_exit, f"{program} returned {run.returncode}: {run.stdout} {run.stderr}")
    return json.loads(run.stdout)


def count_red(graph, vertices):
    edges = set(map(tuple, graph['red_edges']))
    return sum(pair in edges for pair in combinations(sorted(vertices), 2))


def validate_report(graph, report):
    if report['valid']:
        require(report['n'] == graph['n'] and report['red_edges'] == len(graph['red_edges']), report)
        return
    kind = report['forbidden']
    require(kind in ('red_clique', 'blue_near_clique'), report)
    vertices = report['vertices']
    require(all(type(v) is int and 0 <= v < graph['n'] for v in vertices), report)
    size = graph[kind]
    require(len(vertices) == len(set(vertices)) == size, report)
    edges = count_red(graph, vertices)
    require(edges == size * (size - 1) // 2 if kind == 'red_clique' else edges <= 1, report)


def exact_small_verdict(graph):
    # Deliberately count every pair in every unpruned subset, entirely separately.
    for kind in ('red_clique', 'blue_near_clique'):
        size = graph[kind]
        for vertices in combinations(range(graph['n']), size):
            reds = count_red(graph, vertices)
            if (kind == 'red_clique' and reds == size * (size - 1) // 2) or (kind == 'blue_near_clique' and reds <= 1):
                return False
    return True


def calibrate(binary, scratch):
    graph = load(HERE / 'witness.json')
    require(graph == reconstruct(), 'witness differs from reconstructed source')
    python_cli = [sys.executable, HERE / 'verify.py']
    cpp_cli = [binary]
    require(graph['n'] == 36 and len(graph['red_edges']) == 261, 'unexpected order or size')
    for program in (python_cli, cpp_cli):
        result = run_checker(program, HERE / 'witness.json', 0)
        validate_report(graph, result)
        require(result['valid'], result)
    print('Exoo 36 vertices, 261 red edges: both verifiers accept.')
    original = set(map(tuple, graph['red_edges']))
    for fixture in load(HERE / 'broken.json'):
        edge = tuple(fixture['flip'])
        require((edge in original) == (fixture['from'] == 'red'), fixture)
        changed = dict(graph, red_edges=[list(e) for e in sorted(original ^ {edge})])
        scratch.write_text(json.dumps(changed))
        validate_report(changed, dict(fixture, valid=False))
        for program in (python_cli, cpp_cli):
            result = run_checker(program, scratch, 1)
            require(not result['valid'] and result['forbidden'] == fixture['forbidden'], result)
            validate_report(changed, result)
        print(f"Flip {edge}: both reject; {fixture['forbidden']} on {fixture['vertices']}.")
    extension = run_checker([binary, '--extend'], HERE / 'witness.json', 0)
    require(extension['valid_extensions'] == 0 and extension['invalid_extensions'] == 2**36, extension)
    print(f"Fixed Exoo extension: all {extension['invalid_extensions']:,} assignments rejected.")
    scaffold_run = subprocess.run([binary, '--scaffolds', HERE / 'witness.json'],
                                  capture_output=True, text=True, timeout=60, check=True)
    rows = [json.loads(line) for line in scaffold_run.stdout.splitlines()]
    require(len({tuple(row['deleted']) for row in rows}) == len(rows) == 38, 'unexpected deletion representatives')
    for losses, total in ((1, 4), (2, 1792)):
        group = [row for row in rows if len(row['deleted']) == losses]
        # Check that rotation orbits cover each raw deletion set exactly once.
        all_deletions = set()
        for row in group:
            orbit = {tuple(sorted(v // 18 * 18 + (v + i) % 18 for v in row['deleted'])) for i in range(18)}
            require(all_deletions.isdisjoint(orbit), 'overlapping orbit')
            all_deletions.update(orbit)
        require(all_deletions == set(combinations(range(36), losses)), 'incomplete deletion coverage')
        require(sum(row['tested'] for row in group) == total, 'candidate count changed')
        require(all(row['valid'] == 0 and row['recovered36'] > 0 for row in group), group)
        print(f"Delete {losses}: all {len(all_deletions)} deletions covered, {total} 37-vertex candidates rejected.")
    # Brute-force every assignment on small bases covering several densities,
    # including a positive all-blue K6 and a case with a red triangle.
    pairs6 = list(combinations(range(6), 2))
    for mask in (0, 1, 0x23, 0x147, 0x2aae):
        edges = [list(pair) for bit, pair in enumerate(pairs6) if mask & (1 << bit)]
        base = dict(n=6, red_clique=4, blue_near_clique=7, red_edges=edges)
        require(check(base)['valid'], base)
        scratch.write_text(json.dumps(base))
        expected = 0
        for choice in range(64):
            spokes = [[v, 6] for v in range(6) if choice & (1 << v)]
            expected += exact_small_verdict(dict(base, n=7, red_edges=sorted(edges + spokes)))
        result = run_checker([binary, '--extend'], scratch, 0)
        require((result['valid_extensions'], result['invalid_extensions']) == (expected, 64 - expected), result)
    neighborhood = neighborhood_count(graph)
    require(neighborhood['one_flip_total'] == 630 and neighborhood['one_flip_valid'] == 0, neighborhood)
    require(neighborhood['two_flip_total'] == 198135 and neighborhood['two_flip_valid'] == 0, neighborhood)
    print('Fixed order: zero valid one-edge or two-edge perturbations in all 198,765 candidates.')
    # Cover missing edges, all-blue cliques, and red cliques in all 1024 labeled K5 colorings.
    possible = list(combinations(range(5), 2))
    for mask in range(1 << len(possible)):
        edges = [list(pair) for bit, pair in enumerate(possible) if mask & (1 << bit)]
        small = dict(n=5, red_clique=3, blue_near_clique=4, red_edges=edges)
        expected = exact_small_verdict(small)
        scratch.write_text(json.dumps(small))
        cpp = run_checker(cpp_cli, scratch, 0 if expected else 1)
        for result in (check(small), cpp):
            require(result['valid'] == expected, f"disagreement on mask {mask:#x}: {result}")
            validate_report(small, result)
    print('All 1024 K5 colorings agree with unpruned enumeration for (K3, K4−e).')
    for malformed in (dict(graph, n=True), dict(graph, red_edges=[[0, 0]]),
                      dict(graph, red_edges=[[0, 36]]), dict(graph, red_edges=[[0, 1], [0, 1]])):
        scratch.write_text(json.dumps(malformed))
        for program in (python_cli, cpp_cli):
            require('error' in run_checker(program, scratch, 2), malformed)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('candidate', nargs='?', type=Path, help='also cross-check this certificate')
    args = parser.parse_args()
    with tempfile.TemporaryDirectory(prefix='instinct-ramsey-cert-') as tmp:
        work = Path(tmp)
        binary = work / 'independent'
        subprocess.run([os.environ.get('CXX', 'c++'), '-std=c++17', '-O2', '-o', binary, HERE / 'independent.cpp'], check=True)
        calibrate(binary, work / 'graph.json')
        if args.candidate:
            graph = load(args.candidate)
            result = check(graph)
            independent = run_checker([binary], args.candidate, 0 if result['valid'] else 1)
            require(independent['valid'] == result['valid'], 'checker disagreement')
            for report in (result, independent):
                validate_report(graph, report)
            print(json.dumps({'python': result, 'cpp': independent}))
            return 0 if result['valid'] else 1
    return 0


if __name__ == '__main__':
    try:
        sys.exit(main())
    except (OSError, ValueError, subprocess.SubprocessError) as error:
        print(str(error), file=sys.stderr)
        sys.exit(2)
