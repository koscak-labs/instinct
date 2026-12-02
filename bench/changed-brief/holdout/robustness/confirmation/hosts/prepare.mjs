// Generate one blinded batch from the published cases and native decisions.
// Node 22, standard library only. Port of the former Python script with the same arguments, outputs and exit codes.
// The shuffle order comes from a Python-compatible Mersenne Twister so the files match byte for byte.
import { createHash } from 'node:crypto';
import { spawnSync } from 'node:child_process';
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { PyRandom, dumps, splitlines, words } from '../../../../../lib/pyjson.mjs';

const HERE = dirname(fileURLToPath(import.meta.url));
const SEED = 992047;
const sha256 = (data) => createHash('sha256').update(data).digest('hex');
const USAGE = 'usage: prepare.mjs [-h] [--out OUT] fixture binary';

function main() {
  const argv = process.argv.slice(2);
  const positional = [];
  let out = HERE;
  for (let i = 0; i < argv.length; i++) {
    const a = argv[i];
    if (a === '--out') {
      if (i + 1 >= argv.length) { console.error(`${USAGE}\nprepare.mjs: error: argument --out: expected one argument`); return 2; }
      out = argv[++i];
    } else if (a.startsWith('--out=')) out = a.slice(6);
    else if (a === '-h' || a === '--help') {
      console.log(`${USAGE}\n\nGenerate one blinded batch from the published cases and native decisions.\n\npositional arguments:\n  fixture\n  binary\n\noptions:\n  -h, --help  show this help message and exit\n  --out OUT`);
      return 0;
    } else if (!a.startsWith('-') || a === '-') positional.push(a);
    else { console.error(`${USAGE}\nprepare.mjs: error: unrecognized arguments: ${a}`); return 2; }
  }
  if (positional.length !== 2) { console.error(`${USAGE}\nprepare.mjs: error: the following arguments are required: fixture, binary`); return 2; }
  const [fixture, binaryArg] = positional;
  mkdirSync(out, { recursive: true });
  const binary = resolve(binaryArg);
  const data = readFileSync(fixture);
  const rng = new PyRandom(SEED);
  const used = new Set();
  const opaque = (prefix) => {
    for (;;) {
      const token = prefix + rng.getrandbits(24).toString(16).padStart(6, '0');
      if (!used.has(token)) { used.add(token); return token; }
    }
  };
  const batch = [];
  const key = {};
  for (const domain of JSON.parse(data.toString('utf8')).domains) {
    const work = mkdtempSync(join(tmpdir(), 'instinct-prepare-'));
    try {
      const env = Object.fromEntries(Object.entries(process.env).filter(([k]) => !k.startsWith('INSTINCT_')));
      env.INSTINCT_PROJECT = 'holdout';
      env.INSTINCT_STORE = join(work, 'bank.hxdb');
      const native = (...fields) => {
        const r = spawnSync(binary, fields, { cwd: work, env, encoding: 'utf8', timeout: 15000, maxBuffer: 1 << 28, stdio: ['ignore', 'pipe', 'inherit'] });
        if (r.error) throw r.error;
        if (r.status) throw new Error(`Command '${[binary, ...fields].join(' ')}' returned non-zero exit status ${r.status}.`);
        return r.stdout;
      };
      const nativeIds = new Map();
      for (const [name, record] of Object.entries(domain.methods)) {
        const saved = native('bank', ...Object.entries(record).map(([k, v]) => '--' + k + '=' + v));
        nativeIds.set(words(saved)[1], name);
      }
      for (const c of domain.cases) {
        const caseToken = opaque('Q');
        const methodTokens = {};
        for (const name of Object.keys(domain.methods)) methodTokens[name] = opaque('M');
        const proposed = JSON.parse(native('decide', '--q', c.query)).experiences;
        const options = proposed.map((r) => ({ id: methodTokens[nativeIds.get(r.id)], when: r.when, method: r.method }));
        rng.shuffle(options);
        batch.push({ id: caseToken, request: c.query, proposed: options });
        key[caseToken] = { case: c.id, methods: methodTokens };
      }
    } finally {
      rmSync(work, { recursive: true, force: true });
    }
  }
  rng.shuffle(batch);
  const save = (name, value) => writeFileSync(join(out, name), dumps(value, { ensureAscii: false, indent: 2 }) + '\n');
  save('batch.json', batch);
  save('decoder.json', key);
  save('source.json', { fixture_sha256: sha256(data), binary_sha256: sha256(readFileSync(binary)), seed: SEED, cases: batch.length });
  return 0;
}

try {
  process.exitCode = main();
} catch (error) {
  console.error(error?.message ?? error);
  process.exitCode = 1;
}
