// Score complete selection batches against the original frozen expectations.
// Node 22, standard library only. Port of the former Python script with the same arguments, stdout and exit codes.
// Floats keep their Python spelling (6.683, 7.0) through pyjson.mjs.
import { createHash } from 'node:crypto';
import { readFileSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { dumps, parse } from '../../../../../lib/pyjson.mjs';

const HERE = dirname(fileURLToPath(import.meta.url));
const USAGE = 'usage: score.mjs [-h] [--out OUT] fixture';
const sha256 = (data) => createHash('sha256').update(data).digest('hex');
const read = (path) => parse(readFileSync(path, 'utf8'));
const subset = (a, b) => [...a].every((x) => b.has(x));

function evaluate(selected, gold) {
  const exact = {};
  let falsePositives = 0;
  let misses = 0;
  for (const [id, expected] of Object.entries(gold)) {
    if (!Object.hasOwn(selected, id)) throw new Error(`KeyError: ${id}`);
    const actual = new Set(selected[id]);
    falsePositives += [...actual].filter((x) => !expected.has(x)).length;
    misses += [...expected].filter((x) => !actual.has(x)).length;
    exact[id] = actual.size === expected.size && subset(actual, expected);
  }
  return { exact: Object.values(exact).filter(Boolean).length, extra_methods: falsePositives,
    missing_methods: misses, pass_by_case: exact };
}

function main() {
  const argv = process.argv.slice(2);
  let fixture = null, out = null;
  for (let i = 0; i < argv.length; i++) {
    const a = argv[i];
    if (a === '--out') {
      if (i + 1 >= argv.length) { console.error(`${USAGE}\nscore.mjs: error: argument --out: expected one argument`); return 2; }
      out = argv[++i];
    } else if (a.startsWith('--out=')) out = a.slice(6);
    else if (a === '-h' || a === '--help') {
      console.log(`${USAGE}\n\nScore complete selection batches against the original frozen expectations.\n\npositional arguments:\n  fixture\n\noptions:\n  -h, --help  show this help message and exit\n  --out OUT`);
      return 0;
    } else if (fixture === null && (!a.startsWith('-') || a === '-')) fixture = a;
    else { console.error(`${USAGE}\nscore.mjs: error: unrecognized arguments: ${a}`); return 2; }
  }
  if (fixture === null) { console.error(`${USAGE}\nscore.mjs: error: the following arguments are required: fixture`); return 2; }
  const version = read(join(HERE, 'source.json'));
  if (sha256(readFileSync(fixture)) !== version.fixture_sha256) throw new Error('Original fixture hash mismatch');
  const labels = {};
  for (const d of read(fixture).domains) for (const c of d.cases) labels[c.id] = c.expect;
  const decoder = read(join(HERE, 'decoder.json'));
  const batch = read(join(HERE, 'batch.json'));
  const gold = {};
  for (const [id, meta] of Object.entries(decoder)) gold[id] = new Set(labels[meta.case].map((name) => meta.methods[name]));
  const offered = {};
  for (const r of batch) offered[r.id] = r.proposed.map((m) => m.id);
  const source = evaluate(offered, gold);
  const report = { cases: batch.length, native: source, families: {} };
  const instructions = read(join(HERE, 'prompts.json'));
  const payload = dumps(batch, { ensureAscii: false, separators: [',', ':'] });
  for (const harness of ['claude', 'codex']) {
    const rows = {};
    for (const arm of ['neutral', 'action_check']) {
      const receipt = read(join(HERE, `${harness}-${arm}.json`));
      const prompt = instructions.base + '\n' + instructions[arm] + '\n' + payload;
      if (sha256(Buffer.from(prompt, 'utf8')) !== receipt.prompt_sha256) throw new Error('Prompt/response mismatch');
      const row = {};
      for (const k of ['status', 'model', 'elapsed_seconds']) row[k] = receipt[k];
      if (row.status === 'answered') {
        const selected = receipt.selections;
        const names = Object.keys(selected);
        if (names.length !== Object.keys(gold).length || names.some((k) => !Object.hasOwn(gold, k))) throw new Error('Incomplete answer');
        for (const [id, ids] of Object.entries(selected)) {
          if (ids.length !== new Set(ids).size || !subset(new Set(ids), new Set(offered[id]))) throw new Error('Invalid selected method');
        }
        Object.assign(row, evaluate(selected, gold));
      }
      rows[arm] = row;
    }
    let comparison = null;
    if (Object.values(rows).every((r) => r.status === 'answered')) {
      const first = rows.neutral.pass_by_case;
      const second = rows.action_check.pass_by_case;
      const keys = Object.keys(gold);
      comparison = { wins: keys.filter((k) => second[k] && !first[k]).length,
        losses: keys.filter((k) => first[k] && !second[k]).length,
        ties: keys.filter((k) => first[k] === second[k]).length };
    }
    report.families[harness] = { ...rows, action_check_vs_neutral: comparison };
  }
  const data = dumps(report, { indent: 2 }) + '\n';
  if (out) writeFileSync(out, data);
  else process.stdout.write(data);
  return 0;
}

try {
  process.exitCode = main();
} catch (error) {
  console.error(error?.message ?? error);
  process.exitCode = 1;
}
