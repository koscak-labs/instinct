#!/usr/bin/env node
// Proof benchmark runner. Node standard library only. Shells out to `claude` and `instinct`.
//
//   node bench/proof/run.mjs --instinct=/path/to/instinct [--reps=3] [--parallel=6] [--arms=A,B,C]
//
// Refuses to run unless every file listed in FROZEN.sha256 still has its recorded sha256.
// `--smoke` skips that check and runs one fixed non-benchmark prompt per arm to test the wiring;
// smoke output goes to the sandbox folder, never to receipts/.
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
const ARMS = String(opt.arms || 'A,B,C').split(',');
const REPS = Number(opt.reps || 3);
const PARALLEL = Number(opt.parallel || 6);
const RUN_TIMEOUT_MS = Number(opt['run-timeout-s'] || 180) * 1000;
const MAX_WALL_MS = Number(opt['max-wall-min'] || 120) * 60 * 1000;
const MAX_ATTEMPTS = 3; // infrastructure errors only (no result event); timeouts are never retried
const SANDBOXES = String(opt.sandboxes || '/tmp/claude-1000/q4-runs/sbx');
const OUT = path.resolve(String(opt.out || path.join(HERE, 'receipts')));
const SMOKE = !!opt.smoke;
const INSTINCT = path.resolve(String(opt.instinct || path.join(os.homedir(), '.cache/q4-target/release/instinct')));
const SHUFFLE_SEED = 20261201;

const sha256 = (buf) => crypto.createHash('sha256').update(buf).digest('hex');
const die = (m) => { console.error('run.mjs: ' + m); process.exit(2); };

// ---- frozen-hash gate ----
function verifyFrozen() {
  const f = path.join(HERE, 'FROZEN.sha256');
  if (!fs.existsSync(f)) die('FROZEN.sha256 is missing; the pre-registration has not been recorded');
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

// ---- inputs ----
const tasksDoc = JSON.parse(fs.readFileSync(path.join(HERE, 'tasks.json'), 'utf8'));
const lessonsPath = path.join(HERE, '../flat-file/lessons.tsv');
const flatPath = path.join(HERE, '../flat-file/flat-memory.md');
const lessons = fs.readFileSync(lessonsPath, 'utf8').trim().split('\n').map((l) => {
  const [key, title, when, found, how, evidence, reconsider] = l.split('|');
  return { key, title, when, found, how, evidence, reconsider };
});

function mulberry32(a) {
  return () => { a |= 0; a = (a + 0x6D2B79F5) | 0; let t = Math.imul(a ^ (a >>> 15), 1 | a); t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t; return ((t ^ (t >>> 14)) >>> 0) / 4294967296; };
}

if (!fs.existsSync(INSTINCT)) die('instinct binary not found: ' + INSTINCT);
const claudeVersion = execFileSync('claude', ['--version'], { encoding: 'utf8' }).trim();
const instinctSha = sha256(fs.readFileSync(INSTINCT));
const gitSha = execFileSync('git', ['-C', REPO, 'rev-parse', 'HEAD'], { encoding: 'utf8' }).trim();
const instinctVersion = execFileSync(INSTINCT, ['--version'], { encoding: 'utf8' }).trim();

const cargoVersion = /^version\s*=\s*"([^"]+)"/m.exec(fs.readFileSync(path.join(REPO, 'Cargo.toml'), 'utf8'))?.[1];
if (!instinctVersion.includes(String(cargoVersion))) die(`instinct binary is "${instinctVersion}" but this checkout is ${cargoVersion}; build it with cargo build --release --locked`);
if (!SMOKE) verifyFrozen();
if (!SANDBOXES.startsWith('/tmp/claude-1000/q4-runs')) die('sandboxes must live under /tmp/claude-1000/q4-runs');
fs.mkdirSync(SANDBOXES, { recursive: true });

// shared tiny config files
const BIN = path.join(SANDBOXES, 'bin');
fs.mkdirSync(BIN, { recursive: true });
fs.rmSync(path.join(BIN, 'instinct'), { force: true });
fs.symlinkSync(INSTINCT, path.join(BIN, 'instinct'));
const CFG = path.join(SANDBOXES, 'cfg');
fs.mkdirSync(CFG, { recursive: true });
fs.writeFileSync(path.join(CFG, 'settings-AB.json'), '{}\n');
fs.writeFileSync(path.join(CFG, 'settings-C.json'), JSON.stringify({ permissions: { allow: ['mcp__instinct__instinct_recall', 'mcp__instinct__instinct_list', 'Bash(instinct recall:*)', 'Bash(instinct list:*)'] } }) + '\n');
fs.writeFileSync(path.join(CFG, 'mcp-none.json'), '{"mcpServers":{}}\n');
fs.writeFileSync(path.join(CFG, 'mcp-C.json'), '{"mcpServers":{"instinct":{"command":"instinct","args":["mcp"]}}}\n');

function setupSandbox(arm, dir) {
  fs.rmSync(dir, { recursive: true, force: true });
  fs.mkdirSync(dir, { recursive: true });
  const env = { ...process.env, XDG_DATA_HOME: path.join(dir, '.xdg') };
  // `--setting-sources ""` (the original plan) does not load CLAUDE.md in Claude Code 2.1.334, so arm B
  // would have had no memory. `project` loads the sandbox's CLAUDE.md and no user settings; all arms use it.
  const args = ['-p', '--model', 'haiku', '--setting-sources', 'project', '--output-format', 'stream-json', '--verbose',
    '--include-hook-events', '--no-session-persistence', '--strict-mcp-config'];
  if (arm === 'A') {
    args.push('--settings', path.join(CFG, 'settings-AB.json'), '--mcp-config', path.join(CFG, 'mcp-none.json'));
  } else if (arm === 'B') {
    fs.copyFileSync(flatPath, path.join(dir, 'CLAUDE.md'));
    args.push('--settings', path.join(CFG, 'settings-AB.json'), '--mcp-config', path.join(CFG, 'mcp-none.json'));
  } else if (arm === 'C') {
    env.PATH = BIN + path.delimiter + process.env.PATH;
    for (const l of lessons) {
      const a = ['bank', `--title=${l.title}`, `--when=${l.when}`, `--found=${l.found}`, `--how=${l.how}`, `--evidence=${l.evidence}`];
      if (l.reconsider) a.push(`--reconsider=${l.reconsider}`);
      execFileSync(INSTINCT, a, { env, stdio: ['ignore', 'pipe', 'pipe'] });
    }
    args.push('--settings', path.join(CFG, 'settings-C.json'), '--mcp-config', path.join(CFG, 'mcp-C.json'),
      '--plugin-dir', REPO, '--plugin-dir', path.join(REPO, 'plugins/instinct-autorecall'));
  } else die('unknown arm ' + arm);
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
    const { env, args } = setupSandbox(arm, dir);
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
    instinct_sha256: instinctSha, instinct_version: instinctVersion, git_sha: gitSha, claude_version: claudeVersion,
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
    node_version: process.version, os: `${os.type()} ${os.release()}`, git_sha: gitSha, instinct_path: INSTINCT,
    instinct_sha256: instinctSha, instinct_version: instinctVersion, shuffle_seed: SHUFFLE_SEED,
    frozen_sha256_file_hash: SMOKE ? null : sha256(fs.readFileSync(path.join(HERE, 'FROZEN.sha256'))), jobs_total: jobs.length,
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
