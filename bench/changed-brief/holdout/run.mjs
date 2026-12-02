// Compare two Instinct CLI binaries against a frozen, synthetic changed-brief holdout.
// Node 22, standard library only. Port of the former Python script with the same arguments, stdout and exit codes.
import { createHash } from 'node:crypto';
import { spawnSync } from 'node:child_process';
import { mkdtempSync, readFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { dumps, splitlines, strip, words } from '../../lib/pyjson.mjs';

const HERE = dirname(fileURLToPath(import.meta.url));
const sha256 = (data) => createHash('sha256').update(data).digest('hex');
const sameList = (a, b) => a.length === b.length && a.every((v, i) => v === b[i]);
const symmetric = (a, b) => new Set([...a].filter((x) => !b.has(x)).concat([...b].filter((x) => !a.has(x))));

function evaluate(executable, domains) {
  const report = [];
  const env = Object.fromEntries(Object.entries(process.env).filter(([k]) => !k.startsWith('INSTINCT_')));
  for (const domain of domains) {
    const tmp = mkdtempSync(join(tmpdir(), 'instinct-holdout-'));
    try {
      const store = join(tmp, 'bank.hxdb');
      const settings = { ...env, INSTINCT_PROJECT: 'holdout', INSTINCT_STORE: store };
      const run = (...args) => {
        const r = spawnSync(executable, args, { env: settings, cwd: tmp, encoding: 'utf8', timeout: 30000, maxBuffer: 1 << 28, stdio: ['ignore', 'pipe', 'inherit'] });
        if (r.error) throw r.error;
        if (r.status) throw new Error(`Command '${[executable, ...args].join(' ')}' returned non-zero exit status ${r.status}.`);
        return r.stdout;
      };
      for (const record of Object.values(domain.methods)) {
        const args = ['bank'];
        for (const [field, value] of Object.entries(record)) args.push(`--${field}=${value}`);
        run(...args);
      }
      const before = readFileSync(store);
      const byTitle = new Map(splitlines(run('export')).map((l) => JSON.parse(l)).map((x) => [x.title, x.id]));
      const aliases = new Map(Object.entries(domain.methods).map(([alias, r]) => [byTitle.get(r.title), alias]));
      for (const c of domain.cases) {
        const output = JSON.parse(run('decide', '--q', c.query));
        const actual = output.experiences.map((r) => aliases.get(r.id)).sort();
        const expected = [...c.expect].sort();
        report.push({ id: c.id, type: c.type, expected, returned: actual, pass: sameList(actual, expected) });
      }
      if (!readFileSync(store).equals(before)) throw new Error(`read-only decision mutated ${domain.domain} bank`);
    } finally {
      rmSync(tmp, { recursive: true, force: true });
    }
  }
  const groups = {};
  for (const kind of new Set(report.map((r) => r.type))) {
    const rows = report.filter((r) => r.type === kind);
    groups[kind] = { passed: rows.filter((r) => r.pass).length, total: rows.length };
  }
  const version = spawnSync(executable, ['--version'], { env, encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] });
  if (version.error || version.status) throw new Error('--version failed');
  return { version: strip(version.stdout), binary_sha256: sha256(readFileSync(executable)),
    passed: report.filter((r) => r.pass).length, total: report.length, groups, rows: report };
}

// Report each newly missed or newly suggested lesson, even on a formerly failing case.
function regressions(receipt, candidate) {
  if (receipt.fixture_sha256 !== candidate.fixture_sha256) throw new Error('reference receipt uses a different fixture');
  const old = new Map(receipt.candidate.rows.map((row) => [row.id, row]));
  const rows = candidate.candidate.rows;
  if (old.size !== rows.length || rows.some((row) => !old.has(row.id))) throw new Error('reference and current case IDs differ');
  const worse = [];
  for (const row of rows) {
    const prior = old.get(row.id);
    if (!sameList(prior.expected, row.expected)) throw new Error(`expected lesson set changed for ${row.id}`);
    const expected = new Set(row.expected);
    const previous = symmetric(expected, new Set(prior.returned));
    const now = symmetric(expected, new Set(row.returned));
    const newErrors = [...now].filter((x) => !previous.has(x)).sort();
    if (newErrors.length) worse.push(`${row.id}: new errors for ${newErrors.join(', ')}`);
  }
  return worse;
}

function main() {
  const argv = process.argv.slice(2);
  let candidate = null, base = null, fixture = join(HERE, 'cases.json'), requireAll = false, preserve = null;
  const need = (i, name) => { if (i + 1 >= argv.length) { console.error(`run.mjs: error: argument ${name}: expected one argument`); process.exit(2); } return argv[i + 1]; };
  for (let i = 0; i < argv.length; i++) {
    const a = argv[i];
    if (a === '--base') base = need(i++, a);
    else if (a === '--fixture') fixture = need(i++, a);
    else if (a === '--preserve') preserve = need(i++, a);
    else if (a === '--require-all') requireAll = true;
    else if (a.startsWith('--base=')) base = a.slice(7);
    else if (a.startsWith('--fixture=')) fixture = a.slice(10);
    else if (a.startsWith('--preserve=')) preserve = a.slice(11);
    else if (a === '-h' || a === '--help') {
      console.log('usage: run.mjs [-h] [--base BASE] [--fixture FIXTURE] [--require-all] [--preserve PRESERVE] candidate\n\nCompare two Instinct CLI binaries against a frozen, synthetic changed-brief holdout.\n\npositional arguments:\n  candidate\n\noptions:\n  -h, --help           show this help message and exit\n  --base BASE\n  --fixture FIXTURE    case file with adjacent SHA256SUMS (default: first holdout)\n  --require-all        exit 1 for any remaining candidate miss\n  --preserve PRESERVE  fail on any newly wrong lesson compared with this receipt');
      return 0;
    } else if (candidate === null && !a.startsWith('-')) candidate = a;
    else { console.error('usage: run.mjs [-h] [--base BASE] [--fixture FIXTURE] [--require-all] [--preserve PRESERVE] candidate'); return 2; }
  }
  if (candidate === null) { console.error('usage: run.mjs [-h] [--base BASE] [--fixture FIXTURE] [--require-all] [--preserve PRESERVE] candidate'); return 2; }
  const payload = readFileSync(fixture);
  const digest = sha256(payload);
  if (digest !== words(readFileSync(join(dirname(resolve(fixture)), 'SHA256SUMS'), 'utf8'))[0]) throw new Error('frozen fixture digest mismatch');
  const domains = JSON.parse(payload.toString('utf8')).domains;
  const result = { fixture_sha256: digest };
  if (base) result.base = evaluate(resolve(base), domains);
  result.candidate = evaluate(resolve(candidate), domains);
  console.log(dumps(result, { indent: 2 }));
  if (preserve) {
    const worse = regressions(JSON.parse(readFileSync(preserve, 'utf8')), result);
    if (worse.length) {
      console.error(worse.join('\n'));
      return 1;
    }
  }
  return requireAll && result.candidate.passed < result.candidate.total ? 1 : 0;
}

try {
  process.exitCode = main();
} catch (error) {
  console.error(error?.message ?? error);
  process.exitCode = 1;
}
