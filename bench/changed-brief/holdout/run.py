"""Compare two Instinct CLI binaries against a frozen, synthetic changed-brief holdout."""

import argparse
from hashlib import sha256
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent


def evaluate(executable, domains):
    report = []
    env = {k: v for k, v in os.environ.items() if not k.startswith('INSTINCT_')}
    for domain in domains:
        with tempfile.TemporaryDirectory(prefix='instinct-holdout-') as tmp:
            store = Path(tmp) / 'bank.hxdb'
            settings = {**env, 'INSTINCT_PROJECT': 'holdout', 'INSTINCT_STORE': str(store)}

            def run(*args):
                return subprocess.check_output([executable, *args], env=settings, cwd=tmp, text=True, timeout=30)

            for record in domain['methods'].values():
                args = ['bank']
                for field, value in record.items():
                    args.append(f'--{field}={value}')
                run(*args)
            before = store.read_bytes()
            by_title = {x['title']: x['id'] for x in map(json.loads, run('export').splitlines())}
            aliases = {by_title[r['title']]: alias for alias, r in domain['methods'].items()}
            for case in domain['cases']:
                output = json.loads(run('decide', '--q', case['query']))
                actual = sorted(aliases[r['id']] for r in output['experiences'])
                expected = sorted(case['expect'])
                report.append({'id': case['id'], 'type': case['type'], 'expected': expected,
                               'returned': actual, 'pass': actual == expected})
            if store.read_bytes() != before:
                raise ValueError(f"read-only decision mutated {domain['domain']} bank")
    groups = {}
    for kind in dict.fromkeys(r['type'] for r in report):
        rows = [r for r in report if r['type'] == kind]
        groups[kind] = {'passed': sum(r['pass'] for r in rows), 'total': len(rows)}
    return {'version': subprocess.check_output([executable, '--version'], env=env, text=True).strip(),
            'binary_sha256': sha256(executable.read_bytes()).hexdigest(),
            'passed': sum(r['pass'] for r in report), 'total': len(report), 'groups': groups, 'rows': report}


def regressions(receipt, candidate):
    """Report each newly missed or newly suggested lesson, even on a formerly failing case."""
    if receipt['fixture_sha256'] != candidate['fixture_sha256']:
        raise ValueError('reference receipt uses a different fixture')
    old = {row['id']: row for row in receipt['candidate']['rows']}
    rows = candidate['candidate']['rows']
    if len(old) != len(rows) or set(old) != {row['id'] for row in rows}:
        raise ValueError('reference and current case IDs differ')
    worse = []
    for row in rows:
        prior = old[row['id']]
        if prior['expected'] != row['expected']:
            raise ValueError(f"expected lesson set changed for {row['id']}")
        expected = set(row['expected'])
        previous_errors = expected ^ set(prior['returned'])
        new_errors = (expected ^ set(row['returned'])) - previous_errors
        if new_errors:
            worse.append(f"{row['id']}: new errors for {', '.join(sorted(new_errors))}")
    return worse


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('candidate', type=Path)
    parser.add_argument('--base', type=Path)
    parser.add_argument('--fixture', type=Path, default=HERE / 'cases.json',
                        help='case file with adjacent SHA256SUMS (default: first holdout)')
    parser.add_argument('--require-all', action='store_true', help='exit 1 for any remaining candidate miss')
    parser.add_argument('--preserve', type=Path, help='fail on any newly wrong lesson compared with this receipt')
    args = parser.parse_args()
    payload = args.fixture.read_bytes()
    digest = sha256(payload).hexdigest()
    if digest != (args.fixture.parent / 'SHA256SUMS').read_text().split()[0]:
        raise ValueError('frozen fixture digest mismatch')
    domains = json.loads(payload)['domains']
    result = {'fixture_sha256': digest}
    if args.base:
        result['base'] = evaluate(args.base.resolve(), domains)
    result['candidate'] = evaluate(args.candidate.resolve(), domains)
    print(json.dumps(result, indent=2))
    if args.preserve:
        worse = regressions(json.loads(args.preserve.read_bytes()), result)
        if worse:
            print('\n'.join(worse), file=sys.stderr)
            return 1
    return int(args.require_all and result['candidate']['passed'] < result['candidate']['total'])


if __name__ == '__main__':
    raise SystemExit(main())
