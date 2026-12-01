"""Replay the frozen podcast draft checks, including the single-paragraph requirement."""
import argparse
import hashlib
import json
from pathlib import Path
import re

HERE = Path(__file__).resolve().parent
load = lambda name: json.loads((HERE / name).read_text())


def score(text):
    lower = text.lower()
    parts = [s for s in re.split(r"\n\s*\n", text.strip()) if s.strip()]
    return {
        "credit": "Rin Vale" in text and "Rina Vail" not in text,
        "boarding": bool(re.search(r"board\w*[^.!?]*\bfrom north pier\b[^.!?]*\bto glass quay\b", lower)),
        "wait": bool(re.search(r"\b(wait\w*|average)\b[^.!?]*(?:twelve|12)\b[^.!?]*\b(?:five|5)\b", lower) and "minute" in lower),
        "layout": len(parts) == 1 and len(text.split()) <= 90 and not re.search(
            r"(?:^|\n)\s*(?:#{1,6}\s|\*\*|[-*]\s|\d+[.)]\s)|\b\d{1,2}:\d{2}\b", text),
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--replay', action='store_true', help='Grade only the separate updated-skill observation.')
    args = parser.parse_args()
    frozen = load('replay-freeze.json' if args.replay else 'freeze.json')
    for key, name in (('criteria_sha256','criteria.json'), ('user_request_sha256','request.txt')):
        if hashlib.sha256((HERE/name).read_bytes()).hexdigest() != frozen[key]:
            raise ValueError(f'Frozen {name} changed')
    report = {}
    for arm in (('instinct-replay',) if args.replay else ('control','instinct')):
        receipt = load(arm+'.json')
        checks = score(receipt['answer']) if receipt['status'] == 'answered' else None
        report[arm] = {"checks":checks,"pass":all(checks.values()) if checks else None,
                       "elapsed_seconds":receipt['elapsed_seconds']}
    print(json.dumps(report,indent=2))


if __name__ == '__main__':
    main()
