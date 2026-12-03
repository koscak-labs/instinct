"""Score a local, opt-in JSONL episode ledger. Usage: python score.py LEDGER.jsonl"""
import collections
import json
import sys
from pathlib import Path


def score(lines):
    enrolled = {}
    outcomes = {}
    for number, line in enumerate(lines, 1):
        try:
            event = json.loads(line)
            episode = event['episode']
            if type(episode) is not int:
                raise ValueError('episode must be an integer')
            if event['event'] == 'enroll':
                if episode != len(enrolled) + 1 or event.get('consent') is not True:
                    raise ValueError('enroll consenting episodes in consecutive order')
                issue = event['issue']
                if not isinstance(issue, str) or not issue.strip():
                    raise ValueError('issue category required')
                enrolled[episode] = issue
            elif event['event'] == 'outcome':
                verdict = event['first_answer']
                if episode not in enrolled or episode in outcomes or verdict not in ('resolved','miss','unverifiable'):
                    raise ValueError('expected one valid first-answer outcome per enrolled episode')
                outcomes[episode] = verdict
            else:
                raise ValueError('unknown event')
        except (ValueError, KeyError, TypeError) as error:
            raise ValueError(f'line {number}: {error}') from error
    mix = collections.Counter(enrolled.values())
    counts = collections.Counter(outcomes.values())
    total = len(enrolled)
    return dict(enrolled=total, resolved=counts['resolved'], missed=counts['miss'],
                unverifiable=counts['unverifiable'], pending=total-len(outcomes), issue_mix=dict(mix),
                first_answer_fraction=counts['resolved']/total if total else None)


if __name__ == '__main__':
    with Path(sys.argv[1]).open() as source:
        print(json.dumps(score(source), indent=2))
