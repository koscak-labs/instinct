import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';

const load = async path => JSON.parse(await readFile(path, 'utf8'));
const f = await load(new URL('fixtures.json', import.meta.url));
const trial = await load(process.argv[2] ?? new URL('trial.json', import.meta.url));
const cases = new Map(f.cases.map(c => [c.id, c]));
const hosts = Object.keys(trial.models);
const arms = ['empty', 'paste', 'live'];
const seen = new Set();
const scores = new Map();
const usage = calls => calls.reduce((s, c) => {
  for (const k of ['input', 'cached', 'output']) {
    assert(Number.isSafeInteger(c[k]) && c[k] >= 0);
    s[k] += c[k];
  }
  return s;
}, {input: 0, cached: 0, output: 0});
for (const row of trial.rows) {
  const c = cases.get(row.case);
  const key = [row.host, row.arm, row.case].join('/');
  assert(c && hosts.includes(row.host) && arms.includes(row.arm) && !seen.has(key), key);
  seen.add(key);
  if (row.error) continue;
  const calls = row.calls;
  assert(calls.length === (calls[0].text === 'READ' ? 2 : 1), key);
  const first = calls[0].text === c.answer;
  scores.set(key, {first, final: calls.at(-1).text === c.answer, read: calls[0].text === 'READ',
    wrongDirect: !first && calls[0].text !== 'READ', ...usage(calls)});
}
assert.equal(seen.size, hosts.length * arms.length * cases.size, 'missing trial cells');
const metrics = [];
for (const host of hosts) {
  for (const arm of arms) {
    for (const group of ['routine', 'override', 'unrelated', 'all']) {
      const expected = f.cases.filter(c => group === 'all' || c.group === group);
      const scored = expected.map(c => scores.get([host, arm, c.id].join('/'))).filter(Boolean);
      const sum = name => scored.reduce((a, r) => a + Number(r[name]), 0);
      metrics.push({ host, arm, group, scored: scored.length, missing: expected.length - scored.length,
        first: sum('first'), final: sum('final'), reads: sum('read'), wrongDirect: sum('wrongDirect'),
        input: sum('input'), cached: sum('cached'), output: sum('output') });
    }
  }
}
assert.deepEqual(trial.teaching.map(t => t.history), f.histories.map(h => h.id));
const retrieval = f.cases.map(c => {
  const ctx = trial.contexts[c.id];
  assert.equal(ctx.empty, '');
  assert(trial.teaching.every(t => ctx.paste.includes(t.id)));
  const selected = trial.teaching.filter(t => ctx.live.includes(t.id)).map(t => t.history);
  return { case: c.id, expected: c.card, selected, matched: c.card === 'none' ? ctx.live === '' :
    selected.length === 1 && selected[0] === c.card };
});
const teaching = trial.teaching.map((t, i) => ({history: t.history, original: t.initial.text,
  expected: f.histories[i].sourceAnswer, ...usage([t.initial, t.extraction])}));
console.log(JSON.stringify({ teaching, retrieval, metrics, errors: trial.rows.filter(row => row.error) }, null, 2));
