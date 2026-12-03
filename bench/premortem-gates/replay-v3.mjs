#!/usr/bin/env node
// Replay of verify-before-done v3 ("learned targets only") over real Claude Code transcripts. Node, std only.
// COUNTS ONLY: no transcript text is printed or written. See PROTOCOL.md, addendum 2.
//
// usage: node replay-v3.mjs --topics FILE [--bin PATH] [--dir DIR] [--out FILE.json]
//   --topics  private JSON { "<8-char session id>": "<project topic>" } for the non-headless sessions
//             (sessions missing from it, or with topic "other", neither learn nor fire)
//
// `instinct gates-trace` (GATES_V3=1) prints, per transcript, a C row for each typed correction that names a target
// and a K row for each completion claim in a turn that changed something, with the calls since the last edit.
// This script learns targets chronologically across all sessions and decides the fires.
import fs from 'node:fs';
import path from 'node:path';
import os from 'node:os';
import readline from 'node:readline';
import { spawnSync } from 'node:child_process';

const arg = (k, d) => { const i = process.argv.indexOf(k); return i > 0 ? process.argv[i + 1] : d; };
const HOME = os.homedir();
const DIR = arg('--dir', path.join(HOME, '.cache/instinct-quests/real-episodes'));
const BIN = arg('--bin', process.env.INSTINCT_BIN || 'instinct');
const OUT = arg('--out', path.join(DIR, 'replay-v3-counts.json'));
const topics = JSON.parse(fs.readFileSync(arg('--topics', path.join(DIR, 'session-topics.json')), 'utf8'));
const PROJ = path.join(HOME, '.claude/projects');
const DENY = /tengu|slam|Oura\/private|claude-1000/i;
const GRACE = 300, MAXT = 12;

const eps = fs.readFileSync(path.join(DIR, 'episodes.jsonl'), 'utf8').split('\n').filter(Boolean).map(l => JSON.parse(l));
const gaps = fs.readFileSync(path.join(DIR, 'verify-gap.jsonl'), 'utf8').split('\n').filter(Boolean).map(l => JSON.parse(l));
const headless = new Set(gaps.filter(g => g.gap === 'x').map(g => g.sid));
const sidOf = f => path.basename(f, '.jsonl').slice(0, 8);
const sessOf = e => path.resolve(e.session.replace(/^~/, HOME));
const t0 = e => Date.parse(e.start) / 1000;

const files = [];
for (const d of fs.readdirSync(PROJ)) {
  if (DENY.test(d) || /^-home-yin--cache/.test(d)) continue;
  for (const f of fs.readdirSync(path.join(PROJ, d))) if (f.endsWith('.jsonl')) files.push(path.join(PROJ, d, f));
}
const live = files.filter(f => !headless.has(sidOf(f)));

// ---- rows from the shipped extraction code
const rows = [];
for (let i = 0; i < live.length; i += 300) {
  const chunk = live.slice(i, i + 300);
  const r = spawnSync(BIN, ['gates-trace', ...chunk], { encoding: 'utf8', maxBuffer: 1 << 30, env: { ...process.env, GATES_V3: '1' } });
  if (r.status !== 0) { console.error('gates-trace failed'); process.exit(1); }
  for (const l of r.stdout.split('\n')) {
    const p = l.split('\t');
    if (p[1] !== 'C' && p[1] !== 'K') continue;
    rows.push({ file: chunk[+p[0]], kind: p[1], line: +p[2], data: p[3] || '' });
  }
}
const need = new Map();
for (const r of rows) { if (!need.has(r.file)) need.set(r.file, new Set()); need.get(r.file).add(r.line); }
for (const [f, set] of need) {
  const rl = readline.createInterface({ input: fs.createReadStream(f), crlfDelay: Infinity });
  let n = 0; const m = new Map();
  for await (const line of rl) { n++; if (!set.has(n)) continue; try { const t = Date.parse(JSON.parse(line).timestamp) / 1000; if (t) m.set(n, t); } catch {} }
  need.set(f, m);
}
const ev = rows.map(r => ({ ...r, ts: need.get(r.file).get(r.line), project: topics[sidOf(r.file)] })).filter(e => e.ts && e.project && e.project !== 'other');
ev.sort((a, b) => a.ts - b.ts || (a.kind === 'C' ? -1 : 1));

// ---- v3: learn at corrections, fire at claims
const hasWord = (hay, w) => w.includes(' ') ? hay.includes(w) : hay.split(/[^\p{L}\p{N}]+/u).includes(w);
const touches = (t, call) => t.word ? hasWord(call, t.norm) : (call.includes(t.norm) || (t.base && call.includes(t.base)));
const learned = new Map(); // project -> [{norm, word, base}] newest first
const fires = [];
let learnedEvents = 0;
for (const e of ev) {
  if (e.kind === 'C') {
    const list = learned.get(e.project) || [];
    const fresh = e.data.split('\u001e').filter(Boolean).map(x => { const [norm, w, base] = x.split('\u001f'); return { norm, word: w === '1', base: base || null }; });
    const merged = [...fresh, ...list.filter(o => !fresh.some(n => n.norm === o.norm))].slice(0, MAXT);
    learned.set(e.project, merged); learnedEvents++;
  } else {
    const L = learned.get(e.project) || [];
    if (!L.length) continue;
    const calls = e.data.split('\u001e').filter(Boolean);
    if (L.some(t => calls.some(c => touches(t, c)))) continue;
    fires.push({ file: e.file, ts: e.ts, project: e.project });
  }
}

// ---- score (same definitions as v2)
const targ = gaps.filter(g => 'bcde'.includes(g.gap));
const epOf = g => eps.find(e => e.sid === g.sid && e.start === g.start && e.src === 'claude');
const replayable = targ.map(g => ({ g, e: epOf(g) })).filter(m => m.e && !headless.has(m.g.sid));
const caught = replayable.filter(m => fires.some(p => p.file === sessOf(m.e) && p.ts > t0(m.e) - 1800 && p.ts <= t0(m.e)));
const inAny = p => eps.some(e => e.src === 'claude' && sessOf(e) === p.file && p.ts >= t0(e) - 1800 && p.ts <= t0(e) + e.wall_s + GRACE);
const extra = fires.filter(p => !inAny(p));
const per100 = x => +(100 * x / live.length).toFixed(2);
const caughtMin = caught.reduce((a, m) => a + m.e.active_s, 0) / 60;
const out = {
  sessions_replayed_non_headless: live.length, sessions_with_a_project_topic: live.filter(f => topics[sidOf(f)] && topics[sidOf(f)] !== 'other').length,
  corrections_that_named_a_target: learnedEvents, projects_with_learned_targets: learned.size,
  claims_in_changed_turns_with_a_project: ev.filter(e => e.kind === 'K').length,
  target_episodes_b_to_e: targ.length, replayable: replayable.length,
  fired_at_claim: caught.length, recall_pct: +(100 * caught.length / replayable.length).toFixed(1),
  decision_points_total: fires.length, per_100_sessions_total: per100(fires.length),
  extra_fires_outside_labeled_windows: extra.length, per_100_sessions_outside_labeled: per100(extra.length),
  time_weighted: { caught_episode_active_minutes: +caughtMin.toFixed(1), extra_fires: extra.length, minutes_per_extra_fire: extra.length ? +(caughtMin / extra.length).toFixed(2) : null },
  bars: { recall_pct: 20, per_100_sessions: 3 },
};
out.meets_bars = out.recall_pct >= 20 && out.per_100_sessions_outside_labeled <= 3;
fs.writeFileSync(OUT, JSON.stringify(out, null, 1) + '\n');
console.log(JSON.stringify(out, null, 1));
