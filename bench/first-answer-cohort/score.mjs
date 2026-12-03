// Score a local, opt-in JSONL episode ledger. Usage: node score.mjs LEDGER.jsonl
import { readFileSync } from 'node:fs';

export function score(lines) {
  const enrolled = new Map();
  const outcomes = new Map();
  let number = 0;
  for (const line of lines) {
    number += 1;
    try {
      const event = JSON.parse(line);
      const episode = event.episode;
      if (!Number.isInteger(episode)) throw new Error('episode must be an integer');
      if (event.event === 'enroll') {
        if (episode !== enrolled.size + 1 || event.consent !== true) throw new Error('enroll consenting episodes in consecutive order');
        const issue = event.issue;
        if (typeof issue !== 'string' || !issue.trim()) throw new Error('issue category required');
        enrolled.set(episode, issue);
      } else if (event.event === 'outcome') {
        const verdict = event.first_answer;
        if (!enrolled.has(episode) || outcomes.has(episode) || !['resolved', 'miss', 'unverifiable'].includes(verdict)) {
          throw new Error('expected one valid first-answer outcome per enrolled episode');
        }
        outcomes.set(episode, verdict);
      } else {
        throw new Error('unknown event');
      }
    } catch (error) {
      throw new Error(`line ${number}: ${error.message}`);
    }
  }
  const mix = {};
  for (const issue of enrolled.values()) mix[issue] = (mix[issue] ?? 0) + 1;
  const count = (v) => [...outcomes.values()].filter((x) => x === v).length;
  const total = enrolled.size;
  return {
    enrolled: total,
    resolved: count('resolved'),
    missed: count('miss'),
    unverifiable: count('unverifiable'),
    pending: total - outcomes.size,
    issue_mix: mix,
    first_answer_fraction: total ? count('resolved') / total : null,
  };
}

if (import.meta.url === `file://${process.argv[1]}`) {
  try {
    console.log(JSON.stringify(score(readFileSync(process.argv[2], 'utf8').split('\n').filter((l) => l.length)), null, 2));
  } catch (e) {
    console.error(e.message);
    process.exit(1);
  }
}
