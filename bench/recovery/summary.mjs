#!/usr/bin/env node
// Summarise results/runs.jsonl. Node standard library only.
//   node bench/recovery/summary.mjs [results-dir]   (writes SUMMARY.md there and prints it)
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const HERE = path.dirname(fileURLToPath(import.meta.url));
const dir = path.resolve(process.argv[2] || path.join(HERE, 'results'));
const runs = fs.readFileSync(path.join(dir, 'runs.jsonl'), 'utf8').split('\n').filter(Boolean).map((l) => JSON.parse(l));

// ---- exact (Clopper-Pearson) binomial interval, by bisection on the binomial CDF ----
function logChoose(n, k) { let s = 0; for (let i = 1; i <= k; i++) s += Math.log((n - k + i) / i); return s; }
function cdf(k, n, p) { // P(X <= k)
  if (p <= 0) return 1; if (p >= 1) return k >= n ? 1 : 0;
  let s = 0; for (let i = 0; i <= k; i++) s += Math.exp(logChoose(n, i) + i * Math.log(p) + (n - i) * Math.log(1 - p));
  return Math.min(1, s);
}
function bisect(f, lo = 0, hi = 1) { for (let i = 0; i < 80; i++) { const m = (lo + hi) / 2; if (f(m)) hi = m; else lo = m; } return (lo + hi) / 2; }
export function exactCI(k, n, alpha = 0.05) {
  if (n === 0) return [NaN, NaN];
  const lo = k === 0 ? 0 : bisect((p) => 1 - cdf(k - 1, n, p) >= alpha / 2); // smallest p with P(X>=k) >= a/2
  const hi = k === n ? 1 : bisect((p) => cdf(k, n, p) <= alpha / 2);         // p where P(X<=k) falls to a/2
  return [lo, hi];
}
const pct = (x) => (Number.isNaN(x) ? 'n/a' : (100 * x).toFixed(0) + '%');
const frac = (k, n) => { const [a, b] = exactCI(k, n); return `${k}/${n} = ${n ? pct(k / n) : 'n/a'} [${pct(a)}, ${pct(b)}]`; };
const mean = (xs) => (xs.length ? xs.reduce((a, b) => a + b, 0) / xs.length : NaN);
const tot = (t) => (t ? (t.input ?? 0) + (t.output ?? 0) + (t.cache_creation ?? 0) + (t.cache_read ?? 0) : null);
const fresh = (t) => (t ? (t.input ?? 0) + (t.output ?? 0) + (t.cache_creation ?? 0) : null); // excludes cache reads
const f0 = (x) => (Number.isNaN(x) ? 'n/a' : Math.round(x).toLocaleString('en-US'));

const arms = [...new Set(runs.map((r) => r.arm))].sort();
const ok = runs.filter((r) => r.outcome !== 'turn1_error');
const lines = [];
lines.push(`# Recovery benchmark summary`, '', `${runs.length} runs (${runs.length - ok.length} infrastructure errors on turn 1, excluded). Intervals are exact binomial 95%.`, '');

const t1fail = ok.filter((r) => !r.turn1_pass);
lines.push('## Baseline turn-1 failure (all arms pooled; turn 1 is identical across arms)', '', frac(t1fail.length, ok.length), '');
const pooled = ok.length ? t1fail.length / ok.length : 0;
lines.push(pooled < 0.30 ? '**Under 30%: per PROTOCOL.md the result is INCONCLUSIVE regardless of the table below.**' : 'At or above 30%: the primary comparison is interpretable.', '');

lines.push('## Primary: turn-2 success among runs where turn 1 failed', '', '| arm | turn-1 failed | recovered (turn 2 pass) | rate [95% CI] | diff vs A (points) |', '|---|---|---|---|---|');
const rate = {};
for (const a of arms) {
  const f = ok.filter((r) => r.arm === a && !r.turn1_pass);
  const k = f.filter((r) => r.turn2_pass).length;
  rate[a] = f.length ? k / f.length : NaN;
  const d = a === 'A' || Number.isNaN(rate.A) || Number.isNaN(rate[a]) ? '' : ((100 * (rate[a] - rate.A)).toFixed(0));
  lines.push(`| ${a} | ${f.length} | ${k} | ${frac(k, f.length)} | ${d} |`);
}
lines.push('', '## Secondary: tokens and wall time (runs that reached turn 2)', '', '| arm | n | turn-2 fresh tokens (in+out+cache-write) | turn-2 all tokens (incl. cache read) | turn-2 wall s | turn-2 tool calls | read before first edit |', '|---|---|---|---|---|---|---|');
for (const a of arms) {
  const t2 = ok.filter((r) => r.arm === a && r.turn2);
  const rb = t2.filter((r) => r.turn2_read_before_first_edit !== null && r.turn2_read_before_first_edit !== undefined);
  lines.push(`| ${a} | ${t2.length} | ${f0(mean(t2.map((r) => fresh(r.turn2.tokens))))} | ${f0(mean(t2.map((r) => tot(r.turn2.tokens))))} | ${f0(mean(t2.map((r) => r.turn2.wall_ms / 1000)))} | ${mean(t2.map((r) => r.turn2.tool_calls)).toFixed(1)} | ${frac(rb.filter((r) => r.turn2_read_before_first_edit).length, rb.length)} |`);
}
lines.push('', '## Per-run cost and time (means)', '', '| arm | turn-1 wall s | turn-2 wall s | cost USD / run (both turns) |', '|---|---|---|---|');
for (const a of arms) {
  const r = ok.filter((x) => x.arm === a);
  const cost = r.map((x) => (x.turn1.cost_usd ?? 0) + (x.turn2?.cost_usd ?? 0));
  lines.push(`| ${a} | ${f0(mean(r.map((x) => x.turn1.wall_ms / 1000)))} | ${f0(mean(r.filter((x) => x.turn2).map((x) => x.turn2.wall_ms / 1000)))} | ${mean(cost).toFixed(3)} |`);
}
const bad = ok.filter((r) => r.turn2 && r.hook_fired_turn2_only === false);
lines.push('', '## Integrity', '', `solved_first: ${ok.filter((r) => r.outcome === 'solved_first').length}; turn-2 errors/timeouts: ${ok.filter((r) => r.outcome === 'turn2_error').length}; runs where the hook did not fire exactly as designed: ${bad.length}`, '');
const out = lines.join('\n');
fs.writeFileSync(path.join(dir, 'SUMMARY.md'), out);
console.log(out);
