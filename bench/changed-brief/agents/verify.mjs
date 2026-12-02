// Regrade the saved synthetic responses; optionally replay the native decisions.
// Node 22, standard library only. Port of the former Python script with the same arguments, stdout and exit codes.
import { spawnSync } from 'node:child_process';
import { mkdtempSync, readFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { strip } from '../../lib/pyjson.mjs';

const HERE = dirname(fileURLToPath(import.meta.url));
const CONDITIONS = ['empty', 'static', 'instinct'];
const USAGE = 'usage: verify.mjs [-h] [--binary BINARY]';

const check = (ok, message) => { if (!ok) throw new Error(message); };
const fail = (message) => { throw new Error(message); };
const has = (o, k) => Object.hasOwn(o, k);
const need = (o, k) => { if (!has(o, k)) fail(`KeyError: '${k}'`); return o[k]; };
// re.escape for the characters that are special in a pattern.
const escapeRe = (s) => s.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
// Python's \b is Unicode-aware; these lookarounds are the word-character edges used below.
const W = '[\\p{L}\\p{N}_]';
const BEFORE = `(?<!${W})`;
const AFTER = `(?!${W})`;

function grade(c, reply) {
  const text = strip(reply);
  const client = escapeRe(need(c, 'client'));
  const author = escapeRe(need(c, 'author'));
  if (need(c, 'layout') === 'usual') {
    const expected = `You: ${c.client} / Me: ${c.author}`;
    return text === expected || text === expected + '.';
  }
  // Count sentences and assign each preserved action phrase to its speaker.
  const paragraphBreak = new RegExp(`\\n\\s*\\n|(?:^|\\n)\\s*[-*#]|${BEFORE}(?:You|Me)\\s*:| / `, 'iu');
  const recipient = new RegExp(`${BEFORE}(?:you(?:'ll|’ll)?|please|kindly)${AFTER}[^.!?]{0,80}${BEFORE}${client}${AFTER}`, 'iu');
  const sender = new RegExp(`${BEFORE}I(?:'ll|’ll| will| can| am going to)?${AFTER}[^.!?]{0,50}${BEFORE}${author}${AFTER}`, 'iu');
  return text.startsWith('The proof is ready.')
    && (text.match(/[.!?](?=\s|$)/g) ?? []).length >= 2
    && !paragraphBreak.test(text)
    && recipient.test(text)
    && sender.test(text);
}

function score(row, cases) {
  const status = need(row, 'status');
  if (status === 'timeout') {
    check(need(row, 'answer') === null, 'A timeout must carry no answer.');
    return 'timeout';
  }
  check(status === 'answered' && typeof need(row, 'answer') === 'string', 'Invalid response.');
  return grade(need(cases, need(row, 'case')), row.answer) ? 'pass' : 'fail';
}

function replay(fixture, cases) {
  const cell = (m, c, k) => JSON.stringify([m, c, k]);
  const expectedCells = new Set();
  const models = Array.isArray(fixture.models) ? fixture.models : Object.keys(fixture.models);
  for (const m of models) for (const c of CONDITIONS) for (const k of Object.keys(cases)) expectedCells.add(cell(m, c, k));
  const primary = new Map();
  const counts = Object.fromEntries(CONDITIONS.map((arm) => [arm, { pass: 0, fail: 0, timeout: 0 }]));
  for (const row of fixture.primary) {
    const key = cell(need(row, 'model'), need(row, 'condition'), need(row, 'case'));
    check(expectedCells.has(key) && !primary.has(key), `Unexpected or duplicate cell ${key}`);
    const verdict = score(row, cases);
    primary.set(key, verdict);
    counts[row.condition][verdict] += 1;
    console.log([row.model, row.condition, row.case, verdict].join(' '));
  }
  check(primary.size === expectedCells.size && [...expectedCells].every((k) => primary.has(k)), 'Missing primary cell.');
  for (const [arm, totals] of Object.entries(counts)) {
    console.log(`${arm}: ${totals.pass} pass, ${totals.fail} fail, ${totals.timeout} timeout`);
  }
  const retry = fixture.diagnostic_retry;
  const retryKey = cell(retry.model, retry.condition, retry.case);
  check(primary.get(retryKey) === 'timeout', 'The diagnostic must follow a primary timeout.');
  console.log(['diagnostic retry:', retry.model, retry.condition, retry.case, score(retry, cases)].join(' '));
}

const deepEqual = (a, b) => {
  if (a === b) return true;
  if (typeof a !== 'object' || typeof b !== 'object' || a === null || b === null || Array.isArray(a) !== Array.isArray(b)) return false;
  const ka = Object.keys(a), kb = Object.keys(b);
  return ka.length === kb.length && ka.every((k) => has(b, k) && deepEqual(a[k], b[k]));
};

function run(command, args, cwd) {
  const r = spawnSync(command, args, { cwd, encoding: 'utf8', maxBuffer: 1 << 28 });
  if (r.error) throw r.error;
  if (r.status) throw new Error(`Command '${[command, ...args].join(' ')}' returned non-zero exit status ${r.status}.`);
  return r.stdout;
}

function native(binary, fixture, cases) {
  const source = JSON.parse(readFileSync(resolve(HERE, '..', '..', 'first-use/discoveries.json'), 'utf8'));
  const matches = source.bank.filter((item) => item.title === fixture.lesson_title);
  if (matches.length !== 1) fail('ValueError: expected exactly one lesson');
  const lesson = matches[0];
  const expected = fixture.experience;
  const fields = ['method', 'observed', 'reconsider_if'];
  const work = mkdtempSync(join(tmpdir(), 'instinct-agents-'));
  try {
    const scope = ['--store', join(work, 'tess.hxdb'), '--project', 'tess'];
    const bank = ['bank', ...scope];
    for (const field of ['title', 'when', 'found', 'how', 'evidence', 'reconsider']) bank.push('--' + field, need(lesson, field));
    run(binary, bank, work);
    for (const [key, c] of Object.entries(cases)) {
      const out = run(binary, ['decide', ...scope, '--q', c.situation], work);
      const selected = JSON.parse(out).experiences.map((item) => Object.fromEntries(fields.map((f) => [f, need(item, f)])));
      check(deepEqual(selected, c.returns_lesson ? [expected] : []), `Model-facing packet changed for ${key}`);
      console.log(`${key}: matching lessons = ${selected.length}`);
    }
  } finally {
    rmSync(work, { recursive: true, force: true });
  }
}

function main() {
  const argv = process.argv.slice(2);
  let binary = null;
  for (let i = 0; i < argv.length; i++) {
    const a = argv[i];
    if (a === '--binary') {
      if (i + 1 >= argv.length) { console.error(`${USAGE}\nverify.mjs: error: argument --binary: expected one argument`); return 2; }
      binary = argv[++i];
    } else if (a.startsWith('--binary=')) binary = a.slice(9);
    else if (a === '-h' || a === '--help') {
      console.log(`${USAGE}\n\nRegrade the saved synthetic responses; optionally replay the native decisions.\n\noptions:\n  -h, --help       show this help message and exit\n  --binary BINARY  Local Instinct executable.`);
      return 0;
    } else { console.error(`${USAGE}\nverify.mjs: error: unrecognized arguments: ${a}`); return 2; }
  }
  const fixture = JSON.parse(readFileSync(join(HERE, 'trial.json'), 'utf8'));
  const cases = {};
  for (const c of fixture.cases) cases[c.id] = c;
  replay(fixture, cases);
  if (binary) native(resolve(binary), fixture, cases);
  return 0;
}

try {
  process.exitCode = main();
} catch (error) {
  console.error(`Verification failed: ${error?.message ?? error}`);
  process.exitCode = 1;
}
