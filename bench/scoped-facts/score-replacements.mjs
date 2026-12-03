// Offline scorer. Run with one or more JSONL receipts from run.mjs replacements.
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';

const cases = JSON.parse(readFileSync(new URL('./replacement-cases.json', import.meta.url)));
const expected = new Map(cases.map(c => [c.id, c.expected]));
const scores = new Map();
assert.ok(process.argv.length > 2, 'supply a JSONL receipt');
for (const path of process.argv.slice(2)) {
  for (const line of readFileSync(path, 'utf8').trim().split('\n')) {
    const row = JSON.parse(line);
    assert.ok(expected.has(row.case) && ['baseline','candidate'].includes(row.arm) && ['codex','claude'].includes(row.reader),
      'unknown case, skill or reader');
    const exact = row.delivered === true && row.answer === expected.get(row.case);
    assert.equal(row.exact, exact);
    const key = row.reader + '/' + row.arm;
    if (!scores.has(key)) scores.set(key, new Map());
    const results = scores.get(key);
    assert.ok(!results.has(row.case), 'duplicate case in ' + key);
    results.set(row.case, exact);
  }
}
for (const reader of new Set([...scores.keys()].map(k => k.split('/')[0]))) {
  for (const arm of ['baseline','candidate']) {
    const key = reader + '/' + arm;
    const results = scores.get(key);
    assert.equal(results?.size, cases.length, 'incomplete ' + key);
    const successes = [...results.values()].filter(Boolean).length;
    console.log(key, successes + '/' + cases.length);
  }
}
