// Score explicit changes of brief against a CLI's demo and native decision output.
// Node 22, standard library only. Port of the former Python script with the same arguments, stdout and exit codes.
import { createHash } from 'node:crypto';
import { spawnSync } from 'node:child_process';
import { accessSync, constants, mkdtempSync, readFileSync, realpathSync, rmSync, statSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { delimiter, dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { dumps, splitlines, strip } from '../lib/pyjson.mjs';

const HERE = dirname(fileURLToPath(import.meta.url));
const FIXTURE = join(HERE, 'fixtures.json');
const DISCOVERIES = resolve(HERE, '..', 'first-use/discoveries.json');

const pyStr = (s) => {
  const q = s.includes("'") && !s.includes('"') ? '"' : "'";
  let out = '';
  for (const ch of s) {
    if (ch === '\\') out += '\\\\';
    else if (ch === q) out += '\\' + q;
    else if (ch === '\n') out += '\\n';
    else if (ch === '\r') out += '\\r';
    else if (ch === '\t') out += '\\t';
    else if (ch.codePointAt(0) < 0x20 || ch.codePointAt(0) === 0x7f) out += '\\x' + ch.codePointAt(0).toString(16).padStart(2, '0');
    else out += ch;
  }
  return q + out + q;
};
const pyList = (list) => '[' + list.map(pyStr).join(', ') + ']';
const pyBool = (b) => (b === undefined ? 'None' : b ? 'True' : 'False');

const digest = (data) => createHash('sha256').update(data).digest('hex');

function binaryPath(value) {
  const executable = (p) => { try { accessSync(p, constants.X_OK); return statSync(p).isFile(); } catch { return false; } };
  let found = null;
  if (value.includes('/')) {
    if (executable(value)) found = value;
  } else {
    for (const dir of (process.env.PATH ?? '').split(delimiter)) {
      const candidate = join(dir || '.', value);
      if (executable(candidate)) { found = candidate; break; }
    }
  }
  if (found === null) throw new Error(`Cannot find executable '${value}'`);
  return realpathSync(found);
}

function lessons(fixture) {
  const firstUse = JSON.parse(readFileSync(DISCOVERIES, 'utf8')).bank;
  const result = new Map();
  for (const [key, spec] of Object.entries(fixture.lessons)) {
    let record;
    if (Object.hasOwn(spec, 'from_first_use')) {
      const matches = firstUse.filter((r) => r.title === spec.from_first_use);
      if (matches.length !== 1) throw new Error('ValueError: expected exactly one first-use lesson');
      record = matches[0];
    } else {
      record = spec;
    }
    result.set(key, record);
  }
  return result;
}

function evaluate(executable) {
  const fixture = JSON.parse(readFileSync(FIXTURE, 'utf8'));
  const records = lessons(fixture);
  const tmp = mkdtempSync(join(tmpdir(), 'instinct-changed-brief-'));
  try {
    const store = join(tmp, 'bank.hxdb');
    const env = Object.fromEntries(Object.entries(process.env).filter(([k]) => !k.startsWith('INSTINCT_')));
    env.INSTINCT_STORE = store;
    env.INSTINCT_PROJECT = 'changed-brief';
    const run = (...args) => {
      const r = spawnSync(executable, args, { env, cwd: tmp, encoding: 'utf8', timeout: 30000, maxBuffer: 1 << 28 });
      if (r.error) throw r.error;
      if (r.status) throw new Error(`${args[0]} returned ${r.status}: ${strip(r.stderr)}`);
      return r.stdout;
    };
    for (const record of records.values()) {
      const args = ['bank'];
      for (const [k, v] of Object.entries(record)) args.push(`--${k}`, v);
      run(...args);
    }
    const byTitle = new Map(splitlines(run('export')).map((l) => JSON.parse(l)).map((r) => [r.title, r.id]));
    const aliases = new Map([...records].map(([alias, r]) => [byTitle.get(r.title), alias]));
    // Seed nonzero feedback so an accidental reset would also fail the byte check.
    const example = byTitle.get(records.get('invoice-totals').title);
    run('hit', example, '--outcome-id', 'checked-order-A');
    run('miss', example, '--outcome-id', 'mismatched-order-B');
    const before = readFileSync(store);
    const journalBefore = run('export');
    const demoAlias = fixture.demo_lesson;
    const marker = records.get(demoAlias).how;
    const scores = [];
    for (const c of fixture.cases) {
      const response = JSON.parse(run('decide', '--q', c.q));
      const found = response.experiences.map((row) => aliases.get(row.id)).sort();
      const expected = [...c.expected].sort();
      const row = { id: c.id, expected, found, decide_pass: JSON.stringify(found) === JSON.stringify(expected) };
      if (c.check_demo) {
        const text = run('demo', c.q);
        const advice = splitlines(text).map(strip).filter((s) => s.startsWith('Try first: ')).map((s) => s.slice('Try first: '.length));
        if (!advice.length && !text.includes('No applicable experience.')) throw new Error(`Unrecognized demo output for ${c.id}`);
        row.demo_recommended_tess = advice.includes(marker);
        row.demo_pass = expected.includes(demoAlias) === row.demo_recommended_tess;
      }
      scores.push(row);
    }
    const unchanged = before.equals(readFileSync(store)) && journalBefore === run('export');
    const passed = scores.filter((row) => row.decide_pass && (row.demo_pass ?? true)).length;
    return { version: strip(run('--version')), binary_sha256: digest(readFileSync(executable)),
      native_and_journal_unchanged: unchanged, passed, total: scores.length, cases: scores };
  } finally {
    rmSync(tmp, { recursive: true, force: true });
  }
}

class UsageError extends Error {}
// argparse reports a type error from an argument as a usage error with exit status 2.
const tryPath = (value) => {
  try { return binaryPath(value); } catch (error) { throw new UsageError(`verify.mjs: error: argument: ${error.message}`); }
};

function main() {
  const argv = process.argv.slice(2);
  let binary = null, baseline = null, json = false;
  for (let i = 0; i < argv.length; i++) {
    const a = argv[i];
    if (a === '--baseline') {
      if (i + 1 >= argv.length) { console.error('verify.mjs: error: argument --baseline: expected one argument'); return 2; }
      baseline = tryPath(argv[++i]);
    } else if (a.startsWith('--baseline=')) baseline = tryPath(a.slice(11));
    else if (a === '--json') json = true;
    else if (a === '-h' || a === '--help') {
      console.log('usage: verify.mjs [-h] [--baseline BASELINE] [--json] binary\n\nScore explicit changes of brief against a CLI\'s demo and native decision output.\n\npositional arguments:\n  binary\n\noptions:\n  -h, --help           show this help message and exit\n  --baseline BASELINE  score the same fixtures through an older CLI\n  --json               emit the machine-readable receipt');
      return 0;
    } else if (binary === null && !a.startsWith('-')) binary = tryPath(a);
    else { console.error('usage: verify.mjs [-h] [--baseline BASELINE] [--json] binary'); return 2; }
  }
  if (binary === null) { console.error('usage: verify.mjs [-h] [--baseline BASELINE] [--json] binary'); return 2; }
  const result = { fixtures_sha256: digest(readFileSync(FIXTURE)), published_discoveries_sha256: digest(readFileSync(DISCOVERIES)) };
  if (baseline) result.baseline = evaluate(baseline);
  result.candidate = evaluate(binary);
  if (json) {
    console.log(dumps(result, { indent: 2 }));
  } else {
    for (const label of ['baseline', 'candidate']) {
      if (label in result) {
        const report = result[label];
        console.log(`${label}: ${report.passed}/${report.total} cases; bank unchanged: ${pyBool(report.native_and_journal_unchanged)}`);
        for (const row of report.cases) {
          if (!(row.decide_pass && (row.demo_pass ?? true))) {
            console.log(`  ${row.id}: expected ${pyList(row.expected)}, found ${pyList(row.found)}, demo_pass=${pyBool(row.demo_pass)}`);
          }
        }
      }
    }
  }
  const c = result.candidate;
  return c.passed === c.total && c.native_and_journal_unchanged ? 0 : 1;
}

try {
  process.exitCode = main();
} catch (error) {
  console.error(error?.message ?? error);
  process.exitCode = error instanceof UsageError ? 2 : 1;
}
