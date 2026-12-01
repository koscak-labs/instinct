"""Score explicit changes of brief against a CLI's demo and native decision output."""

import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

HERE = Path(__file__).resolve().parent
FIXTURE = HERE / 'fixtures.json'
DISCOVERIES = HERE.parent / 'first-use/discoveries.json'


def digest(data):
    return hashlib.sha256(data).hexdigest()


def binary_path(value):
    executable = shutil.which(value)
    if executable is None:
        raise ValueError(f'Cannot find executable {value!r}')
    return Path(executable).resolve()


def lessons(fixture):
    first_use = json.loads(DISCOVERIES.read_bytes())['bank']
    result = {}
    for key, spec in fixture['lessons'].items():
        if 'from_first_use' in spec:
            record, = (r for r in first_use if r['title'] == spec['from_first_use'])
        else:
            record = spec
        result[key] = record
    return result


def evaluate(executable):
    fixture = json.loads(FIXTURE.read_bytes())
    records = lessons(fixture)
    with tempfile.TemporaryDirectory(prefix='instinct-changed-brief-') as tmp:
        store = Path(tmp) / 'bank.hxdb'
        env = {k: v for k, v in os.environ.items() if not k.startswith('INSTINCT_')}
        env.update(INSTINCT_STORE=str(store), INSTINCT_PROJECT='changed-brief')

        def run(*args):
            result = subprocess.run([executable, *args], env=env, cwd=tmp, encoding='utf-8',
                                    capture_output=True, timeout=30, check=False)
            if result.returncode:
                raise RuntimeError(f'{args[0]} returned {result.returncode}: {result.stderr.strip()}')
            return result.stdout

        for record in records.values():
            args = ['bank']
            for k, v in record.items():
                args.extend((f'--{k}', v))
            run(*args)
        by_title = {r['title']: r['id'] for r in (json.loads(l) for l in run('export').splitlines())}
        aliases = {by_title[r['title']]: alias for alias, r in records.items()}
        # Seed nonzero feedback so an accidental reset would also fail the byte check.
        example = by_title[records['invoice-totals']['title']]
        run('hit', example, '--outcome-id', 'checked-order-A')
        run('miss', example, '--outcome-id', 'mismatched-order-B')
        before = store.read_bytes()
        journal_before = run('export')
        demo_alias = fixture['demo_lesson']
        marker = records[demo_alias]['how']
        scores = []
        for case in fixture['cases']:
            response = json.loads(run('decide', '--q', case['q']))
            found = sorted(aliases[row['id']] for row in response['experiences'])
            expected = sorted(case['expected'])
            row = {'id': case['id'], 'expected': expected, 'found': found, 'decide_pass': found == expected}
            if case.get('check_demo'):
                text = run('demo', case['q'])
                advice = [s.strip().removeprefix('Try first: ') for s in text.splitlines()
                          if s.strip().startswith('Try first: ')]
                if not advice and 'No applicable experience.' not in text:
                    raise RuntimeError(f"Unrecognized demo output for {case['id']}")
                row['demo_recommended_tess'] = marker in advice
                row['demo_pass'] = (demo_alias in expected) == row['demo_recommended_tess']
            scores.append(row)
        unchanged = before == store.read_bytes() and journal_before == run('export')
        passed = sum(row['decide_pass'] and row.get('demo_pass', True) for row in scores)
        return {'version': run('--version').strip(), 'binary_sha256': digest(executable.read_bytes()),
                'native_and_journal_unchanged': unchanged, 'passed': passed, 'total': len(scores), 'cases': scores}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('binary', type=binary_path)
    parser.add_argument('--baseline', type=binary_path, help='score the same fixtures through an older CLI')
    parser.add_argument('--json', action='store_true', help='emit the machine-readable receipt')
    args = parser.parse_args()
    result = {'fixtures_sha256': digest(FIXTURE.read_bytes()), 'published_discoveries_sha256': digest(DISCOVERIES.read_bytes())}
    if args.baseline:
        result['baseline'] = evaluate(args.baseline)
    result['candidate'] = evaluate(args.binary)
    if args.json:
        print(json.dumps(result, indent=2))
    else:
        for label in ('baseline', 'candidate'):
            if label in result:
                report = result[label]
                print(f"{label}: {report['passed']}/{report['total']} cases; bank unchanged: {report['native_and_journal_unchanged']}")
                for row in report['cases']:
                    if not (row['decide_pass'] and row.get('demo_pass', True)):
                        print(f"  {row['id']}: expected {row['expected']}, found {row['found']}, demo_pass={row.get('demo_pass')}")
    candidate = result['candidate']
    return 0 if candidate['passed'] == candidate['total'] and candidate['native_and_journal_unchanged'] else 1


if __name__ == '__main__':
    raise SystemExit(main())
