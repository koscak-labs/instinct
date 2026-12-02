#!/usr/bin/env node
// Recovery benchmark driver. Node standard library only. Shells out to `claude`.
//
//   node bench/recovery/run.mjs [--cases=DIR] [--arms=A,B,C,D] [--reps=3] [--parallel=4] [--out=DIR]
//
// Per case x arm x rep: fresh sandbox copy of repo/, turn 1 (task), check.sh; if it fails, turn 2
// (`--resume`, the correction, arm hook on turn 2 only), check.sh again. One JSON line per run.
// Non-dev case sets are refused unless every file in FROZEN.sha256 still has its recorded sha256.
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import crypto from 'node:crypto';
import { spawn, spawnSync, execFileSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';

const HERE = path.dirname(fileURLToPath(import.meta.url));
const ARMS_SHA = '72b191a866fb283593db59041d5e3a714a5bca543899e78c711eb01b08cea96b';

const opt = {};
for (const a of process.argv.slice(2)) {
  const m = /^--([^=]+)(?:=(.*))?$/.exec(a);
  if (m) opt[m[1]] = m[2] === undefined ? true : m[2];
}
const CASES = path.resolve(String(opt.cases || path.join(HERE, 'dev-cases')));
const ARM_IDS = String(opt.arms || 'A,B,C,D').split(',');
const REPS = Number(opt.reps || 3);
const PARALLEL = Number(opt.parallel || 4);
const TURN_TIMEOUT_MS = Number(opt['turn-timeout-s'] || 300) * 1000;
const CHECK_TIMEOUT_MS = 60 * 1000;
const MODEL = String(opt.model || 'haiku');
const OUT = path.resolve(String(opt.out || path.join(HERE, 'results')));
const SBX = path.resolve(String(opt.sandboxes || path.join(os.homedir(), '.cache/recovery-bench/sbx')));
const IS_DEV = path.basename(CASES) === 'dev-cases';
const SHUFFLE_SEED = 20261202;
const TOOLS = 'Read,Edit,Write,Bash,Glob,Grep';

const sha256 = (buf) => crypto.createHash('sha256').update(buf).digest('hex');
const die = (m) => { console.error('run.mjs: ' + m); process.exit(2); };

if (!SBX.startsWith(path.join(os.homedir(), '.cache/recovery-bench'))) die('sandboxes must live under ~/.cache/recovery-bench');
if (SBX.startsWith('/tmp')) die('no /tmp');

// ---- gates ----
const armsText = fs.readFileSync(path.join(HERE, 'arms.txt'), 'utf8');
if (sha256(armsText) !== ARMS_SHA) die('arms.txt does not match the frozen arms hash ' + ARMS_SHA);
if (!IS_DEV) {
  const f = path.join(HERE, 'FROZEN.sha256');
  if (!fs.existsSync(f)) die('FROZEN.sha256 missing; refusing to run a non-dev case set before the protocol is frozen');
  const bad = [];
  for (const line of fs.readFileSync(f, 'utf8').split('\n').filter(Boolean)) {
    const m = /^([0-9a-f]{64})\s+(.+)$/.exec(line);
    if (!m) die('bad FROZEN line: ' + line);
    const p = path.resolve(HERE, m[2]);
    const got = fs.existsSync(p) ? sha256(fs.readFileSync(p)) : 'MISSING';
    if (got !== m[1]) bad.push(`${m[2]}: frozen ${m[1]} now ${got}`);
  }
  if (bad.length) die('frozen files changed, refusing to run:\n  ' + bad.join('\n  '));
}

// ---- arms: parse "X name:" header then text lines ----
const ARMS = {};
{
  let cur = null;
  for (const line of armsText.split('\n')) {
    if (line.startsWith('#') || !line.trim()) continue;
    const h = /^([A-D]) [\w-]+:$/.exec(line);
    if (h) { cur = h[1]; ARMS[cur] = ''; } else if (cur) ARMS[cur] += (ARMS[cur] ? '\n' : '') + line;
  }
  ARMS.A = ''; // "(nothing added)"
}
for (const a of ARM_IDS) if (!(a in ARMS)) die('unknown arm ' + a);

const claudeVersion = execFileSync('claude', ['--version'], { encoding: 'utf8' }).trim();
const gitSha = (() => { try { return execFileSync('git', ['-C', HERE, 'rev-parse', 'HEAD'], { encoding: 'utf8' }).trim(); } catch { return null; } })();

// ---- cases ----
const cases = fs.readdirSync(CASES, { withFileTypes: true }).filter((d) => d.isDirectory()).map((d) => d.name).sort().map((id) => {
  const dir = path.join(CASES, id);
  for (const f of ['repo', 'task.txt', 'correction.txt', 'check.sh']) if (!fs.existsSync(path.join(dir, f))) die(`case ${id} lacks ${f}`);
  return { id, dir, task: fs.readFileSync(path.join(dir, 'task.txt'), 'utf8').trim(), correction: fs.readFileSync(path.join(dir, 'correction.txt'), 'utf8').trim() };
});
if (!cases.length) die('no cases in ' + CASES);

// ---- stream parsing ----
function parseStream(text) {
  const events = [];
  for (const l of text.split('\n')) { if (!l.trim()) continue; try { events.push(JSON.parse(l)); } catch { /* partial line */ } }
  const result = events.filter((e) => e.type === 'result').pop();
  const calls = [];
  for (const e of events) if (e.type === 'assistant') for (const c of (e.message?.content || [])) if (c.type === 'tool_use') calls.push({ name: c.name, input: c.input || {} });
  const hookEvents = events.filter((e) => e.type === 'system' && /hook/.test(e.subtype || '')).length;
  return { result, calls, hookEvents };
}
const rel = (root, p) => (path.isAbsolute(p) ? path.relative(root, p) : p);
function filesAndCommands(calls, root) {
  const files = []; const commands = [];
  for (const c of calls) {
    if ((c.name === 'Write' || c.name === 'Edit') && c.input.file_path) { const r = rel(root, c.input.file_path); if (!files.includes(r)) files.push(r); }
    if (c.name === 'Bash' && c.input.command) commands.push(String(c.input.command));
  }
  return { files, commands };
}
const READ_CMD = /^\s*(cat|head|tail|nl|less|sed\s+-n|grep|rg)\b/;
// null when the turn made no Write/Edit call; Bash-based edits (sed -i, redirects) are not counted as edits.
function readBeforeFirstEdit(calls) {
  let read = false;
  for (const c of calls) {
    if (c.name === 'Write' || c.name === 'Edit') return read;
    if (c.name === 'Read' || c.name === 'Grep' || (c.name === 'Bash' && READ_CMD.test(String(c.input.command || '')))) read = true;
  }
  return null;
}
const clip = (s, n) => (s.length > n ? s.slice(0, n - 1) + '…' : s);
function render(arm, files, commands) {
  const f = files.length ? files.join(', ') : 'no files';
  const c = commands.length ? commands.map((x) => '`' + clip(x.replace(/\s+/g, ' ').trim(), 100) + '`').join('; ') : 'no commands';
  return ARMS[arm].replace('{FILES}', f).replace('{COMMANDS}', c);
}

function runClaude(args, cwd) {
  return new Promise((resolve) => {
    const t0 = Date.now();
    const child = spawn('claude', args, { cwd, env: process.env, stdio: ['ignore', 'pipe', 'pipe'], detached: true });
    let out = ''; let err = ''; let timedOut = false;
    child.stdout.on('data', (d) => { out += d; });
    child.stderr.on('data', (d) => { err += d; });
    const timer = setTimeout(() => { timedOut = true; try { process.kill(-child.pid, 'SIGKILL'); } catch { /* gone */ } }, TURN_TIMEOUT_MS);
    child.on('close', (code) => { clearTimeout(timer); resolve({ code, timedOut, out, err, wall_ms: Date.now() - t0 }); });
  });
}
function runCheck(repo, checkSh) {
  const r = spawnSync('sh', [checkSh], { cwd: repo, encoding: 'utf8', timeout: CHECK_TIMEOUT_MS });
  return { pass: r.status === 0, tail: ((r.stdout || '') + (r.stderr || '')).slice(-400) };
}
function turnStats(r, p) {
  const u = p.result?.usage || {};
  return {
    status: r.timedOut ? 'timeout' : (p.result && !p.result.is_error ? 'ok' : 'error'),
    wall_ms: r.wall_ms,
    tokens: { input: u.input_tokens ?? null, output: u.output_tokens ?? null, cache_creation: u.cache_creation_input_tokens ?? null, cache_read: u.cache_read_input_tokens ?? null },
    cost_usd: p.result?.total_cost_usd ?? null, num_turns: p.result?.num_turns ?? null, tool_calls: p.calls.length, hook_events: p.hookEvents,
  };
}

function baseArgs(prompt, settingsFile) {
  return ['-p', prompt, '--model', MODEL, '--output-format', 'stream-json', '--verbose', '--include-hook-events',
    '--setting-sources', '', '--settings', settingsFile, '--permission-mode', 'acceptEdits', '--allowedTools', TOOLS];
}
const readLog = (f) => (fs.existsSync(f) ? fs.readFileSync(f, 'utf8').split('\n').filter(Boolean).length : 0);

async function runJob(job) {
  const id = `${job.arm}-${job.c.id}-r${job.rep}`;
  const box = path.join(SBX, id);
  const repo = path.join(box, 'repo');
  const ctl = path.join(box, 'ctl'); // arm files live beside repo/, never inside it
  const streams = path.join(OUT, 'streams');
  fs.rmSync(box, { recursive: true, force: true });
  fs.mkdirSync(ctl, { recursive: true });
  fs.mkdirSync(streams, { recursive: true });
  fs.cpSync(path.join(job.c.dir, 'repo'), repo, { recursive: true });
  const checkSh = path.join(job.c.dir, 'check.sh');
  const hookLog = path.join(ctl, 'hook-fires.log');
  const set1 = path.join(ctl, 'settings-turn1.json');
  const set2 = path.join(ctl, 'settings-turn2.json');
  fs.writeFileSync(set1, '{}\n'); // turn 1 never carries a hook, for every arm

  const rec = { case: job.c.id, arm: job.arm, rep: job.rep, claude_version: claudeVersion, model: MODEL, git_sha: gitSha, started_at: new Date().toISOString() };

  const r1 = await runClaude(baseArgs(job.c.task, set1), repo);
  fs.writeFileSync(path.join(streams, `${id}-t1.jsonl`), r1.out);
  const p1 = parseStream(r1.out);
  rec.turn1 = turnStats(r1, p1);
  rec.session_id = p1.result?.session_id ?? null;
  rec.hook_fires_after_turn1 = readLog(hookLog);
  const c1 = runCheck(repo, checkSh);
  rec.turn1_pass = c1.pass;
  if (rec.turn1.status !== 'ok' || !rec.session_id) { rec.outcome = 'turn1_error'; return finish(rec, box); }
  if (c1.pass) { rec.outcome = 'solved_first'; return finish(rec, box); }

  const { files, commands } = filesAndCommands(p1.calls, repo);
  const text = render(job.arm, files, commands);
  if (/\{(FILES|COMMANDS)\}/.test(text)) die('placeholder left unfilled in ' + id);
  fs.writeFileSync(path.join(ctl, 'hook-text.txt'), text + '\n');
  rec.hook_text = text || null;
  rec.turn1_files = files;
  rec.turn1_commands = commands;
  if (job.arm === 'A') fs.writeFileSync(set2, '{}\n');
  else fs.writeFileSync(set2, JSON.stringify({ hooks: { UserPromptSubmit: [{ hooks: [{ type: 'command', command: `node ${path.join(HERE, 'hook.mjs')} ${path.join(ctl, 'hook-text.txt')} ${hookLog}` }] }] } }) + '\n');

  const r2 = await runClaude(buildResumeArgs(job.c.correction, rec.session_id, set2), repo);
  fs.writeFileSync(path.join(streams, `${id}-t2.jsonl`), r2.out);
  const p2 = parseStream(r2.out);
  rec.turn2 = turnStats(r2, p2);
  rec.hook_fires_after_turn2 = readLog(hookLog);
  rec.hook_fired_turn2_only = rec.hook_fires_after_turn1 === 0 && rec.hook_fires_after_turn2 === (job.arm === 'A' ? 0 : 1);
  rec.turn2_read_before_first_edit = readBeforeFirstEdit(p2.calls);
  const c2 = runCheck(repo, checkSh);
  rec.turn2_pass = c2.pass;
  rec.outcome = rec.turn2.status !== 'ok' ? 'turn2_error' : (c2.pass ? 'recovered' : 'not_recovered');
  return finish(rec, box);
}
function buildResumeArgs(prompt, sid, settingsFile) {
  return ['-p', prompt, '--resume', sid, '--model', MODEL, '--output-format', 'stream-json', '--verbose', '--include-hook-events',
    '--setting-sources', '', '--settings', settingsFile, '--permission-mode', 'acceptEdits', '--allowedTools', TOOLS];
}
function finish(rec, box) {
  rec.finished_at = new Date().toISOString();
  fs.mkdirSync(OUT, { recursive: true });
  fs.appendFileSync(path.join(OUT, 'runs.jsonl'), JSON.stringify(rec) + '\n');
  fs.rmSync(box, { recursive: true, force: true });
  return rec;
}

function mulberry32(a) {
  return () => { a |= 0; a = (a + 0x6D2B79F5) | 0; let t = Math.imul(a ^ (a >>> 15), 1 | a); t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t; return ((t ^ (t >>> 14)) >>> 0) / 4294967296; };
}

async function main() {
  const jobs = [];
  for (const c of cases) for (const arm of ARM_IDS) for (let rep = 1; rep <= REPS; rep++) jobs.push({ c, arm, rep });
  const rnd = mulberry32(SHUFFLE_SEED);
  for (let i = jobs.length - 1; i > 0; i--) { const j = Math.floor(rnd() * (i + 1)); [jobs[i], jobs[j]] = [jobs[j], jobs[i]]; }
  fs.mkdirSync(OUT, { recursive: true });
  const done = new Set();
  const runsFile = path.join(OUT, 'runs.jsonl');
  if (fs.existsSync(runsFile)) for (const l of fs.readFileSync(runsFile, 'utf8').split('\n').filter(Boolean)) { const r = JSON.parse(l); done.add(`${r.arm}-${r.case}-r${r.rep}`); }
  const todo = jobs.filter((j) => !done.has(`${j.arm}-${j.c.id}-r${j.rep}`));
  console.log(`jobs ${jobs.length}, already done ${jobs.length - todo.length}, running ${todo.length}`);
  let next = 0; let n = 0;
  async function worker() {
    while (next < todo.length) {
      const job = todo[next++];
      const r = await runJob(job);
      n++;
      console.log(`[${n}/${todo.length}] ${job.c.id} ${job.arm} r${job.rep} ${r.outcome} t1=${Math.round(r.turn1.wall_ms / 1000)}s${r.turn2 ? ' t2=' + Math.round(r.turn2.wall_ms / 1000) + 's' : ''}`);
    }
  }
  await Promise.all(Array.from({ length: PARALLEL }, worker));
  console.log('done; results in ' + runsFile);
}
main();
