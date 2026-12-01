#!/usr/bin/env node
// Addendum D runner: arms C2 (Instinct on the post-#88 main binary) and D (C plus the lesson index).
// Same tasks.json, key.json, prompt suffix, flags, sandboxes, receipts and shuffle as run.mjs; the only
// differences are the arms and one binary per arm. Node standard library only.
//
//   node bench/proof/run-d.mjs --instinct-main=/path/main/instinct --instinct-index=/path/branch/instinct
//
// Refuses to run unless every file in FROZEN.sha256 and FROZEN-D.sha256 still has its recorded sha256.
// Receipts go to bench/proof/receipts-d/<arm>/<task>-r<rep>/.
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import crypto from 'node:crypto';
import { spawn, execFileSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';

const HERE = path.dirname(fileURLToPath(import.meta.url));
const REPO = path.resolve(HERE, '../..');

const opt = {};
for (const a of process.argv.slice(2)) {
  const m = /^--([^=]+)(?:=(.*))?$/.exec(a);
  if (m) opt[m[1]] = m[2] === undefined ? true : m[2];
}
const ARMS = String(opt.arms || 'C2,D').split(',');
const REPS = Number(opt.reps || 3);
const PARALLEL = Number(opt.parallel || 6);
const RUN_TIMEOUT_MS = Number(opt['run-timeout-s'] || 180) * 1000;
const MAX_WALL_MS = Number(opt['max-wall-min'] || 120) * 60 * 1000;
const MAX_ATTEMPTS = 3; // infrastructure errors only (no result event); timeouts are never retried
const SANDBOXES = String(opt.sandboxes || '/tmp/claude-1000/q4-runs/sbx-d');
const OUT = path.resolve(String(opt.out || path.join(HERE, 'receipts-d')));
const SMOKE = !!opt.smoke;
const SHUFFLE_SEED = 20261201;
const BIN_PATH = {
  C2: path.resolve(String(opt['instinct-main'] || '')),
  D: path.resolve(String(opt['instinct-index'] || '')),
};

const sha256 = (buf) => crypto.createHash('sha256').update(buf).digest('hex');
const die = (m) => { console.error('run-d.mjs: ' + m); process.exit(2); };

function verifyFrozen(name) {
  const f = path.join(HERE, name);
  if (!fs.existsSync(f)) die(name + ' is missing; the pre-registration has not been recorded');
  const bad = [];
  for (const line of fs.readFileSync(f, 'utf8').split('\n').filter(Boolean)) {
    const m = /^([0-9a-f]{64})\s+(.+)$/.exec(line);
    if (!m) die('bad line in ' + name + ': ' + line);
    const p = path.resolve(HERE, m[2]);
    const got = fs.existsSync(p) ? sha256(fs.readFileSync(p)) : 'MISSING';
    if (got !== m[1]) bad.push(`${m[2]}: frozen ${m[1]} now ${got}`);
  }
  if (bad.length) die('frozen files changed, refusing to run:\n  ' + bad.join('\n  '));
}

const tasksDoc = JSON.parse(fs.readFileSync(path.join(HERE, 'tasks.json'), 'utf8'));
const lessons = fs.readFileSync(path.join(HERE, '../flat-file/lessons.tsv'), 'utf8').trim().split('\n').map((l) => {
  const [key, title, when, found, how, evidence, reconsider] = l.split('|');
  return { key, title, when, found, how, evidence, reconsider };
});

function mulberry32(a) {
  return () => { a |= 0; a = (a + 0x6D2B79F5) | 0; let t = Math.imul(a ^ (a >>> 15), 1 | a); t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t; return ((t ^ (t >>> 14)) >>> 0) / 4294967296; };
}

for (const arm of ARMS) {
  if (!BIN_PATH[arm]) die('unknown arm ' + arm);
  if (!fs.existsSync(BIN_PATH[arm])) die(`binary for arm ${arm} not found; pass --instinct-main and --instinct-index`);
}
const claudeVersion = execFileSync('claude', ['--version'], { encoding: 'utf8' }).trim();
const gitSha = execFileSync('git', ['-C', REPO, 'rev-parse', 'HEAD'], { encoding: 'utf8' }).trim();
const BINFO = Object.fromEntries(ARMS.map((arm) => [arm, {
  path: BIN_PATH[arm], sha256: sha256(fs.readFileSync(BIN_PATH[arm])),
  version: execFileSync(BIN_PATH[arm], ['--version'], { encoding: 'utf8' }).trim(),
}]));
const cargoVersion = /^version\s*=\s*"([^"]+)"/m.exec(fs.readFileSync(path.join(REPO, 'Cargo.toml'), 'utf8'))?.[1];
for (const arm of ARMS) if (!BINFO[arm].version.includes(String(cargoVersion))) die(`arm ${arm} binary is "${BINFO[arm].version}", expected ${cargoVersion}`);

if (!SMOKE) { verifyFrozen('FROZEN.sha256'); verifyFrozen('FROZEN-D.sha256'); }
if (!SANDBOXES.startsWith('/tmp/claude-1000/q4-runs')) die('sandboxes must live under /tmp/claude-1000/q4-runs');
fs.mkdirSync(SANDBOXES, { recursive: true });

const CFG = path.join(SANDBOXES, 'cfg');
fs.mkdirSync(CFG, { recursive: true });
const allowC = ['mcp__instinct__instinct_recall', 'mcp__instinct__instinct_list', 'Bash(instinct recall:*)', 'Bash(instinct list:*)'];
fs.writeFileSync(path.join(CFG, 'settings-C2.json'), JSON.stringify({ permissions: { allow: allowC } }) + '\n');
fs.writeFileSync(path.join(CFG, 'settings-D.json'), JSON.stringify({ permissions: { allow: [...allowC, 'Bash(instinct show:*)'] } }) + '\n');
fs.writeFileSync(path.join(CFG, 'mcp-C.json'), '{"mcpServers":{"instinct":{"command":"instinct","args":["mcp"]}}}\n');
for (const arm of ARMS) {
  const d = path.join(SANDBOXES, 'bin-' + arm);
  fs.mkdirSync(d, { recursive: true });
  fs.rmSync(path.join(d, 'instinct'), { force: true });
  fs.symlinkSync(BIN_PATH[arm], path.join(d, 'instinct'));
}

function setupSandbox(arm, dir) {
  fs.rmSync(dir, { recursive: true, force: true });
  fs.mkdirSync(dir, { recursive: true });
  const env = { ...process.env, XDG_DATA_HOME: path.join(dir, '.xdg') };
  delete env.INSTINCT_INDEX;
  env.PATH = path.join(SANDBOXES, 'bin-' + arm) + path.delimiter + process.env.PATH;
  if (arm === 'D') env.INSTINCT_INDEX = '1';
  const args = ['-p', '--model', 'haiku', '--setting-sources', 'project', '--output-format', 'stream-json', '--verbose',
    '--include-hook-events', '--no-session-persistence', '--strict-mcp-config'];
  // Bank the 80 lessons without INSTINCT_INDEX so the setup never touches the sessions ledger. A bank
  // that fails with an intermittent write error is rebuilt (fresh folder) up to 3 times, as the run-1 crashes showed.
  for (let attempt = 1; ; attempt++) {
    try {
      const benv = { ...env }; delete benv.INSTINCT_INDEX;
      for (const l of lessons) {
        const a = ['bank', `--title=${l.title}`, `--when=${l.when}`, `--found=${l.found}`, `--how=${l.how}`, `--evidence=${l.evidence}`];
        if (l.reconsider) a.push(`--reconsider=${l.reconsider}`);
        execFileSync(BIN_PATH[arm], a, { env: benv, stdio: ['ignore', 'pipe', 'pipe'] });
      }
      break;
    } catch (e) {
      if (attempt >= 3) throw e;
      fs.rmSync(path.join(dir, '.xdg'), { recursive: true, force: true });
    }
  }
  args.push('--settings', path.join(CFG, `settings-${arm}.json`), '--mcp-config', path.join(CFG, 'mcp-C.json'),
    '--plugin-dir', REPO, '--plugin-dir', path.join(REPO, 'plugins/instinct-autorecall'));
  return { env, args };
}

function parseStream(text) {
  const events = [];
  for (const l of text.split('\n')) { if (!l.trim()) continue; try { events.push(JSON.parse(l)); } catch { /* partial line */ } }
  const result = events.filter((e) => e.type === 'result').pop();
  const init = events.find((e) => e.type === 'system' && e.subtype === 'init');
  const tools = [];
  for (const e of events) if (e.type === 'assistant') for (const c of (e.message?.content || [])) if (c.type === 'tool_use') tools.push(c.name);
  const hooks = events.filter((e) => e.type === 'system' && /hook/.test(e.subtype || '')).length;
  return { result, init, tools, hooks, events: events.length };
}

function runClaude(arm, prompt, dir, timeoutMs) {
  return new Promise((resolve) => {
    let setup;
    try { setup = setupSandbox(arm, dir); } catch (e) { resolve({ code: null, signal: null, timedOut: false, out: '', err: 'sandbox setup failed: ' + e.message, wall_ms: 0 }); return; }
    const { env, args } = setup;
    const t0 = Date.now();
    const child = spawn('claude', args, { cwd: dir, env, stdio: ['pipe', 'pipe', 'pipe'], detached: true });
    let out = ''; let err = ''; let timedOut = false;
    child.stdout.on('data', (d) => { out += d; });
    child.stderr.on('data', (d) => { err += d; });
    const timer = setTimeout(() => { timedOut = true; try { process.kill(-child.pid, 'SIGKILL'); } catch { /* gone */ } }, timeoutMs);
    child.on('close', (code, signal) => { clearTimeout(timer); resolve({ code, signal, timedOut, out, err, wall_ms: Date.now() - t0 }); });
    child.stdin.on('error', () => {});
    child.stdin.end(prompt);
  });
}

async function runJob(job) {
  const dir = path.join(SANDBOXES, `${job.arm}-${job.id}-r${job.rep}`);
  const rdir = path.join(SMOKE ? path.join(SANDBOXES, 'smoke-out') : OUT, job.arm, `${job.id}-r${job.rep}`);
  if (!SMOKE && fs.existsSync(path.join(rdir, 'meta.json'))) return { skipped: true };
  fs.mkdirSync(rdir, { recursive: true });
  const prompt = job.text + '\n\n' + tasksDoc.suffix + '\n';
  let attempt = 0; let r; let p;
  for (;;) {
    attempt++;
    r = await runClaude(job.arm, prompt, dir, RUN_TIMEOUT_MS);
    p = parseStream(r.out);
    if (r.timedOut || p.result || attempt >= MAX_ATTEMPTS) break;
    fs.writeFileSync(path.join(rdir, `stream.failed${attempt}.jsonl`), r.out);
    fs.writeFileSync(path.join(rdir, `stderr.failed${attempt}.txt`), r.err);
  }
  fs.writeFileSync(path.join(rdir, 'stream.jsonl'), r.out);
  fs.writeFileSync(path.join(rdir, 'stderr.txt'), r.err);
  const res = p.result;
  const answer = res && typeof res.result === 'string' ? res.result : '';
  fs.writeFileSync(path.join(rdir, 'answer.txt'), answer);
  const u = res?.usage || {};
  const meta = {
    arm: job.arm, task: job.id, kind: job.kind, rep: job.rep, attempts: attempt,
    status: r.timedOut ? 'timeout' : (res && !res.is_error ? 'ok' : 'error'),
    exit_code: r.code, signal: r.signal, wall_ms: r.wall_ms,
    usage: {
      input_tokens: u.input_tokens ?? null, cache_creation_input_tokens: u.cache_creation_input_tokens ?? null,
      cache_read_input_tokens: u.cache_read_input_tokens ?? null, output_tokens: u.output_tokens ?? null,
    },
    cost_usd: res?.total_cost_usd ?? null, num_turns: res?.num_turns ?? null, session_id: res?.session_id ?? null,
    model: p.init?.model ?? null, models_used: res?.modelUsage ? Object.keys(res.modelUsage) : [],
    tools_used: p.tools, hook_events: p.hooks, stream_events: p.events, answer_chars: answer.length,
    instinct_sha256: BINFO[job.arm].sha256, instinct_version: BINFO[job.arm].version, git_sha: gitSha, claude_version: claudeVersion,
    prompt, started_at: new Date(Date.now() - r.wall_ms).toISOString(),
  };
  fs.writeFileSync(path.join(rdir, 'meta.json'), JSON.stringify(meta, null, 1) + '\n');
  fs.rmSync(dir, { recursive: true, force: true });
  return meta;
}

async function main() {
  const jobs = [];
  if (SMOKE) {
    for (const arm of ARMS) jobs.push({ arm, id: 'SMOKE', kind: 'smoke', rep: 1, text: 'My shipped binary differs between two builds of the same commit. What is the first thing you do?' });
  } else {
    for (const t of tasksDoc.tasks) for (const arm of ARMS) for (let rep = 1; rep <= REPS; rep++) jobs.push({ arm, id: t.id, kind: t.kind, rep, text: t.text });
    const rnd = mulberry32(SHUFFLE_SEED);
    for (let i = jobs.length - 1; i > 0; i--) { const j = Math.floor(rnd() * (i + 1)); [jobs[i], jobs[j]] = [jobs[j], jobs[i]]; }
  }
  const out = SMOKE ? path.join(SANDBOXES, 'smoke-out') : OUT;
  if (SMOKE) fs.rmSync(out, { recursive: true, force: true });
  fs.mkdirSync(out, { recursive: true });
  const envDoc = {
    started_at: new Date().toISOString(), smoke: SMOKE, arms: ARMS, reps: REPS, parallel: PARALLEL,
    run_timeout_s: RUN_TIMEOUT_MS / 1000, max_wall_min: MAX_WALL_MS / 60000, claude_version: claudeVersion,
    node_version: process.version, os: `${os.type()} ${os.release()}`, git_sha: gitSha, binaries: BINFO, shuffle_seed: SHUFFLE_SEED,
    frozen_d_file_hash: SMOKE ? null : sha256(fs.readFileSync(path.join(HERE, 'FROZEN-D.sha256'))), jobs_total: jobs.length,
  };
  const t0 = Date.now();
  let next = 0; let done = 0; let skipped = 0; let stopped = false;
  const counts = { ok: 0, timeout: 0, error: 0 };
  async function worker() {
    while (next < jobs.length) {
      if (Date.now() - t0 > MAX_WALL_MS) { stopped = true; return; }
      const job = jobs[next++];
      const m = await runJob(job);
      done++;
      if (m.skipped) { skipped++; continue; }
      counts[m.status]++;
      console.log(`[${done}/${jobs.length}] ${job.arm} ${job.id} r${job.rep} ${m.status} ${Math.round(m.wall_ms / 1000)}s`);
    }
  }
  await Promise.all(Array.from({ length: PARALLEL }, worker));
  const summary = { ...envDoc, finished_at: new Date().toISOString(), wall_s: Math.round((Date.now() - t0) / 1000), completed: done, skipped_existing: skipped, not_started: jobs.length - next, stopped_by_wall_limit: stopped, counts };
  fs.writeFileSync(path.join(out, SMOKE ? 'summary.json' : `run-summary-${Date.now()}.json`), JSON.stringify(summary, null, 1) + '\n');
  console.log(JSON.stringify(summary));
}
main();
