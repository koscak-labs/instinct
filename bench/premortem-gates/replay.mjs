#!/usr/bin/env node
// Replay of the retry tripwire and the verify-before-done gate over real Claude Code transcripts.
// Node, std only. COUNTS ONLY: no transcript text is read into any output.
//
// usage: node replay.mjs [--bin PATH] [--dir DIR] [--out FILE.json]
//   --bin  instinct binary (default: $INSTINCT_BIN, else `instinct` on PATH)
//   --dir  private evidence dir holding episodes.jsonl (default ~/.cache/instinct-quests/real-episodes)
//   --out  also write the counts as JSON (default DIR/replay-counts.json; stays private)
//
// Decisions come from `instinct gates-trace`, which runs the shipped gate code (normalize, claims_done, DoneGate,
// corrections::correction) and prints transcript line numbers. This script maps lines to timestamps, matches them
// to the labeled episodes and counts. See PROTOCOL.md for the definitions and thresholds fixed before the first run.
import fs from 'node:fs';
import path from 'node:path';
import os from 'node:os';
import readline from 'node:readline';
import { spawnSync } from 'node:child_process';

const arg = (k, d) => { const i = process.argv.indexOf(k); return i > 0 ? process.argv[i + 1] : d; };
const HOME = os.homedir();
const DIR = arg('--dir', path.join(HOME, '.cache/instinct-quests/real-episodes'));
const BIN = arg('--bin', process.env.INSTINCT_BIN || 'instinct');
const SKIP = arg('--v2-skip', ''); // post-hoc analysis only: target kinds to ignore (word,version,path,url,ip)
const OUT = arg('--out', path.join(DIR, SKIP ? 'replay-counts-posthoc.json' : 'replay-counts.json'));
const PROJ = path.join(HOME, '.claude/projects');
const DENY = /tengu|slam|Oura\/private|claude-1000/i; // same exclusions as the labeler
const GRACE = 300, AWAY = 600;
const DONE_CLASSES = new Set(['claimed done, he tried it, it failed', 'still broken after a fix attempt']);

// ---- episodes (labels), Claude Code only
const eps = fs.readFileSync(path.join(DIR, 'episodes.jsonl'), 'utf8').split('\n').filter(Boolean).map(l => JSON.parse(l));
const keep = eps.filter(e => !(e.type === 'loop' && e.overlaps_streak));
const loops = keep.filter(e => e.type === 'loop');
const dones = keep.filter(e => e.type === 'streak' && DONE_CLASSES.has(e.mclass));
const claudeOnly = a => a.filter(e => e.src === 'claude');
const win = e => { const s = Date.parse(e.start) / 1000; return [s, s + e.wall_s + GRACE, s]; };

// ---- replayed sessions
const files = [];
for (const d of fs.readdirSync(PROJ)) {
  if (DENY.test(d) || /^-home-yin--cache/.test(d)) continue;
  for (const f of fs.readdirSync(path.join(PROJ, d))) if (f.endsWith('.jsonl')) files.push(path.join(PROJ, d, f));
}
const fileIdx = new Map(files.map((f, i) => [f, i]));
const sessOf = e => path.resolve(e.session.replace(/^~/, HOME));

// ---- decision points from the shipped code
const trace = [];
for (let i = 0; i < files.length; i += 400) {
  const chunk = files.slice(i, i + 400);
  const r = spawnSync(BIN, ['gates-trace', ...chunk], { encoding: 'utf8', maxBuffer: 1 << 28, env: { ...process.env, GATES_V2_SKIP: SKIP } });
  if (r.status !== 0) { console.error('gates-trace failed'); process.exit(1); }
  for (const l of r.stdout.split('\n').filter(Boolean)) {
    const [fi, kind, line, flag] = l.split('\t');
    trace.push({ file: files[i + +fi], kind, line: +line, timeout: flag === '1' });
  }
}
const wanted = new Map(); // file -> Set(lines)
for (const t of trace) { if (!wanted.has(t.file)) wanted.set(t.file, new Set()); wanted.get(t.file).add(t.line); }

// timestamps: decision lines, plus every event time of sessions that hold a loop (for active minutes)
const loopFiles = new Set(claudeOnly(loops).map(sessOf));
const lineTs = new Map(), allTs = new Map();
for (const f of new Set([...wanted.keys(), ...loopFiles])) {
  const need = wanted.get(f) || new Set(), keepAll = loopFiles.has(f);
  const rl = readline.createInterface({ input: fs.createReadStream(f), crlfDelay: Infinity });
  let n = 0; const ts = [], m = new Map();
  for await (const line of rl) {
    n++;
    if (!need.has(n) && !keepAll) continue;
    if (line.length < 20) continue;
    let o; try { o = JSON.parse(line); } catch { continue; }
    const t = Date.parse(o.timestamp || '') / 1000; if (!t) continue;
    if (need.has(n)) m.set(n, t);
    if (keepAll && !o.isSidechain) ts.push(t);
  }
  lineTs.set(f, m); if (keepAll) allTs.set(f, ts.sort((a, b) => a - b));
}
const active = (ts, a, b) => { let prev = null, s = 0; for (const t of ts) { if (t < a) continue; if (t > b) break; if (prev !== null && t - prev <= AWAY) s += t - prev; prev = t; } return s; };

// ---- score
const pts = kind => trace.filter(t => t.kind === kind).map(t => ({ ...t, ts: lineTs.get(t.file)?.get(t.line) })).filter(t => t.ts);
const R = pts('R'), D = pts('D'), P = pts('P');
const inWin = (p, e, lo = 0) => sessOf(e) === p.file && p.ts >= win(e)[0] - lo && p.ts <= win(e)[1];
function score(name, points, targets, allEpisodes) {
  const cl = claudeOnly(targets);
  const caught = cl.filter(e => points.some(p => inWin(p, e)));
  const atStart = cl.filter(e => points.some(p => sessOf(e) === p.file && p.ts <= win(e)[2]));
  const outsideTarget = points.filter(p => !cl.some(e => inWin(p, e)));
  const outsideAny = points.filter(p => !claudeOnly(allEpisodes).some(e => inWin(p, e)));
  const per100 = x => +(100 * x / files.length).toFixed(2);
  return {
    gate: name, episodes_total: targets.length, episodes_claude_replayable: cl.length,
    fired_in_episode: caught.length, recall_pct: cl.length ? +(100 * caught.length / cl.length).toFixed(1) : null,
    fired_at_or_before_start: atStart.length,
    decision_points_total: points.length, sessions_with_decision: new Set(points.map(p => p.file)).size,
    outside_target_windows: outsideTarget.length, per_100_sessions_outside_target: per100(outsideTarget.length),
    outside_any_window: outsideAny.length, per_100_sessions_outside_any: per100(outsideAny.length),
    _caught: caught,
  };
}
const retry = score('retry', R, loops, keep);
const retryPrefix = score('retry-prefix-POSTHOC', P, loops, keep);
const done = score('done', D, dones, keep);
// retry: loop minutes after the first warning point inside each loop
function minutesAfter(r, points) {
  let after = 0, afterTimeout = 0;
  for (const e of r._caught) {
    const f = sessOf(e), [, end] = win(e), ts = allTs.get(f) || [];
    const first = points.filter(p => inWin(p, e)).sort((x, y) => x.ts - y.ts)[0];
    const s = active(ts, first.ts, end - GRACE);
    after += s; if (first.timeout) afterTimeout += s;
  }
  r.loop_minutes_total_claude = +(claudeOnly(loops).reduce((x, e) => x + e.active_s, 0) / 60).toFixed(1);
  r.minutes_after_first_warning = +(after / 60).toFixed(1);
  r.minutes_after_warning_behind_timeout = +(afterTimeout / 60).toFixed(1);
  r.hours_after_first_warning = +(after / 3600).toFixed(2);
}
minutesAfter(retry, R); minutesAfter(retryPrefix, P);
delete retry._caught; delete retryPrefix._caught; delete done._caught;

// ---- verify-before-done v2 (PROTOCOL.md addendum): target episodes are the labeled gaps b to e
const V = pts('V');
const gapPath = path.join(DIR, 'verify-gap.jsonl');
let v2 = null;
if (fs.existsSync(gapPath)) {
  const gaps = fs.readFileSync(gapPath, 'utf8').split('\n').filter(Boolean).map(l => JSON.parse(l));
  const headlessSids = new Set(gaps.filter(g => g.gap === 'x').map(g => g.sid));
  const sidOfFile = f => path.basename(f, '.jsonl').slice(0, 8);
  const live = files.filter(f => !headlessSids.has(sidOfFile(f)));
  const epOf = g => eps.find(e => e.sid === g.sid && e.start === g.start && e.src === 'claude');
  const targ = gaps.filter(g => 'bcde'.includes(g.gap));
  const matched = targ.map(g => ({ g, e: epOf(g) }));
  const replayable = matched.filter(m => m.e && !headlessSids.has(m.g.sid));
  const t0 = e => Date.parse(e.start) / 1000;
  const Vlive = V.filter(p => !headlessSids.has(sidOfFile(p.file)));
  const atClaim = m => Vlive.some(p => p.file === sessOf(m.e) && p.ts > t0(m.e) - 1800 && p.ts <= t0(m.e));
  const toEnd = m => Vlive.some(p => p.file === sessOf(m.e) && p.ts > t0(m.e) - 1800 && p.ts <= t0(m.e) + m.e.wall_s + GRACE);
  const anyWin = p => eps.some(e => e.src === 'claude' && sessOf(e) === p.file && p.ts >= t0(e) - 1800 && p.ts <= t0(e) + e.wall_s + GRACE);
  const outside = Vlive.filter(p => !anyWin(p));
  const hit = replayable.filter(atClaim).length;
  v2 = {
    target_episodes_b_to_e: targ.length, not_in_claude_transcripts_or_headless: targ.length - replayable.length,
    replayable: replayable.length, fired_at_claim: hit, recall_pct: replayable.length ? +(100 * hit / replayable.length).toFixed(1) : null,
    fired_anywhere_in_episode_window: replayable.filter(toEnd).length,
    sessions_replayed_non_headless: live.length, headless_sessions_excluded: files.length - live.length,
    decision_points_total: Vlive.length, sessions_with_decision: new Set(Vlive.map(p => p.file)).size,
    per_100_sessions_total: +(100 * Vlive.length / live.length).toFixed(2),
    outside_any_labeled_window: outside.length, per_100_sessions_outside_labeled: +(100 * outside.length / live.length).toFixed(2),
    bars: { recall_pct: 30, per_100_sessions: 5 },
  };
  v2.meets_bars = v2.recall_pct >= 30 && v2.per_100_sessions_outside_labeled <= 5;
}

const T = { retry_recall: 50, retry_fp: 5, retry_hours: 1.0, done_recall: 15, done_fp: 5 };
const verdict = {
  retry: retry.recall_pct >= T.retry_recall && retry.per_100_sessions_outside_target <= T.retry_fp && retry.hours_after_first_warning >= T.retry_hours,
  done: done.recall_pct >= T.done_recall && done.per_100_sessions_outside_target <= T.done_fp,
};
const out = { sessions_replayed_claude: files.length, thresholds: T, retry, done, meets_preregistered_thresholds: verdict,
  verify_before_done_v2: v2, v2_skipped_kinds_POSTHOC: SKIP || null,
  post_hoc: { note: "NOT pre-registered, NOT shipped: same retry gate keyed on the first two words of the normalized command", retry_prefix: retryPrefix } };
fs.writeFileSync(OUT, JSON.stringify(out, null, 1) + '\n');
console.log(JSON.stringify(out, null, 1));
