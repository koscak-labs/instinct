"""Compare two Instinct CLI binaries against a frozen, synthetic changed-brief holdout."""

import argparse
from hashlib import sha256
import json
import os
from pathlib import Path
import subprocess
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


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('candidate', type=Path)
    parser.add_argument('--base', type=Path)
    parser.add_argument('--fixture', type=Path, default=HERE / 'cases.json',
                        help='case file with adjacent SHA256SUMS (default: first holdout)')
    parser.add_argument('--require-all', action='store_true', help='exit 1 for any remaining candidate miss')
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
    return int(args.require_all and result['candidate']['passed'] < result['candidate']['total'])


if __name__ == '__main__':
    raise SystemExit(main())
