"""Reconstruct the witness and compare two exhaustive 34-core checks offline."""
import json
from pathlib import Path
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parent
CERT = ROOT / 'certificates'
WITNESS = CERT / 'witness.json'


def main():
    subprocess.run([sys.executable, CERT / 'reproduce.py'], check=True)
    with tempfile.TemporaryDirectory() as temp:
        exe = Path(temp) / 'checker'
        subprocess.run(['c++', '-std=c++17', '-O2', CERT / 'independent.cpp', '-o', exe], check=True)
        output = subprocess.check_output([exe, '--scaffolds', WITNESS], text=True)
    reference = {tuple(row['deleted']): row for row in map(json.loads, output.splitlines())}
    matched = set()
    for deleted in (1, 2):
        output = subprocess.check_output([sys.executable, ROOT / 'extension/scaffold.py', WITNESS,
                                          '--delete', str(deleted)], text=True)
        for row in map(json.loads, output.splitlines()):
            core = tuple(row['deleted'])
            other = reference[core]
            if (core in matched or row['witness'] is not None or other['valid'] != 0
                    or row['distinct_neighborhoods'] != other['single_spokes']):
                raise ValueError(f'checker disagreement for deletion {core}')
            matched.add(core)
    if matched != set(reference) or len(matched) != 38:
        raise ValueError('incomplete single- and double-deletion coverage')
    print('Independent exhaustive checkers agree for all 38 deletion classes.')


if __name__ == '__main__':
    main()
