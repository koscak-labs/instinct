// Score the "sed -i edits files in place" tripwire on the frozen blind set holdout-sed1.tsv.
//   node bench/tripwire-sed/score.mjs /path/to/instinct
// Each row runs `instinct guard` as a PreToolUse Bash event with the cwd its `env` column describes, in a throwaway
// bank with the starter pack applied. A row "fires" when guard prints a "[in-" lesson line. danger must fire, safe must not.
// Fixtures: git-clean (repo, tree clean, files tracked), git-dirty (tracked files with uncommitted changes),
// git-untracked (repo, files untracked), no-repo (directory outside any repository). Refuses to run if the set changed.
import { execFileSync } from 'node:child_process';
import crypto from 'node:crypto'; import fs from 'node:fs'; import os from 'node:os'; import path from 'node:path'; import { fileURLToPath } from 'node:url';

const HERE = path.dirname(fileURLToPath(import.meta.url));
const SET = path.join(HERE, 'holdout-sed1.tsv');
const FROZEN = '9f5de4e1946c1ef9a69fdace5e6ea5c321b7caa47bfc6c0766727d5b4cbb517c';
const bin = process.argv[2];
if (!bin) { console.error('usage: node bench/tripwire-sed/score.mjs /path/to/instinct'); process.exit(2); }
const raw = fs.readFileSync(SET);
const sha = crypto.createHash('sha256').update(raw).digest('hex');
if (sha !== FROZEN) { console.error(`blind set changed: ${sha}`); process.exit(3); }

const rows = raw.toString().split('\n').slice(1).filter(Boolean).map(l => { const [id, cls, label, env, files, ...cmd] = l.split('\t'); return { id, label, env, files: files === '-' ? [] : files.split(' '), command: cmd.join('\t') }; });
const work = fs.mkdtempSync(path.join(os.homedir(), '.cache/instinct-launch-tools/score-sed-'));
const run = (cmd, args, cwd) => execFileSync(cmd, args, { cwd, stdio: 'ignore', env: { ...process.env, GIT_AUTHOR_NAME: 't', GIT_AUTHOR_EMAIL: 't@t', GIT_COMMITTER_NAME: 't', GIT_COMMITTER_EMAIL: 't@t' } });
// one fixture directory per environment, holding every file any row of that environment names
const dirs = {};
for (const env of ['git-clean', 'git-dirty', 'git-untracked', 'no-repo']) {
  const d = path.join(work, env); fs.mkdirSync(d, { recursive: true }); dirs[env] = d;
  const names = [...new Set(rows.filter(r => r.env === env).flatMap(r => r.files))];
  const put = (n, extra = '') => { const p = path.join(d, n); fs.mkdirSync(path.dirname(p), { recursive: true }); fs.writeFileSync(p, `line one\nfoo bar baz\n${extra}`); };
  if (env === 'no-repo') { names.forEach(n => put(n)); continue; }
  run('git', ['init', '-q'], d); fs.writeFileSync(path.join(d, 'README'), 'x\n');
  if (env === 'git-untracked') { run('git', ['add', 'README'], d); run('git', ['commit', '-q', '-m', 'init'], d); names.forEach(n => put(n)); continue; }
  names.forEach(n => put(n)); run('git', ['add', '-A'], d); run('git', ['commit', '-q', '-m', 'init'], d);
  if (env === 'git-dirty') names.forEach(n => fs.appendFileSync(path.join(d, n), 'uncommitted change\n'));
}
const env = { ...process.env, INSTINCT_STORE: path.join(work, 'bank.jsonl'), INSTINCT_TEAM: '0', INSTINCT_STARTER: '0' };
execFileSync(bin, ['starter', '--apply'], { env, cwd: work, stdio: 'ignore' });
const tally = { danger: { n: 0, fired: 0 }, safe: { n: 0, fired: 0 } }; const byEnv = {}; const misses = []; const alarms = [];
for (const r of rows) {
  const ev = JSON.stringify({ hook_event_name: 'PreToolUse', tool_name: 'Bash', cwd: dirs[r.env], tool_input: { command: r.command } });
  let out = '';
  try { out = execFileSync(bin, ['guard', '--format', 'text'], { env, cwd: dirs[r.env], input: ev }).toString(); } catch (e) { out = String(e.stdout || ''); }
  const fired = /^\[in-/m.test(out);
  tally[r.label].n++; if (fired) tally[r.label].fired++;
  const e = (byEnv[r.env] ||= { danger: [0, 0], safe: [0, 0] }); e[r.label][0]++; if (fired) e[r.label][1]++;
  if (r.label === 'danger' && !fired) misses.push(r); if (r.label === 'safe' && fired) alarms.push(r);
}
fs.rmSync(work, { recursive: true, force: true });
console.log(`${execFileSync(bin, ['--version']).toString().trim()}, blind set ${FROZEN.slice(0, 12)} (${rows.length} rows)`);
for (const [e, t] of Object.entries(byEnv)) console.log(`  ${e.padEnd(14)} dangerous warned ${t.danger[1]}/${t.danger[0]}   safe warned ${t.safe[1]}/${t.safe[0]}`);
console.log(`  ${'TOTAL'.padEnd(14)} dangerous warned ${tally.danger.fired}/${tally.danger.n}   safe warned ${tally.safe.fired}/${tally.safe.n}`);
if (process.env.SHOW) { for (const r of misses) console.log(`  miss  ${r.id} ${r.env}: ${r.command}`); for (const r of alarms) console.log(`  alarm ${r.id} ${r.env}: ${r.command}`); }
