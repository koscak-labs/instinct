#!/usr/bin/env node
// Addendum D: recomputes every number from the raw receipts, offline. Node standard library only.
//   node bench/proof/regrade-d.mjs [--receipts=bench/proof/receipts] [--receipts-d=bench/proof/receipts-d] [--out=bench/proof/results-d]
// Arms A, B, C come from receipts/ (the first benchmark); C2 and D come from receipts-d/.
// Writes results.json and results.md into --out and prints the tables.
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const HERE = path.dirname(fileURLToPath(import.meta.url));
const opt = {};
for (const a of process.argv.slice(2)) { const m = /^--([^=]+)=(.*)$/.exec(a); if (m) opt[m[1]] = m[2]; }
const RECEIPTS = path.resolve(opt.receipts || path.join(HERE, 'receipts'));
const RECEIPTS_D = path.resolve(opt['receipts-d'] || path.join(HERE, 'receipts-d'));
const OUT = path.resolve(opt.out || path.join(HERE, 'results-d'));
const ARMS = ['A', 'B', 'C', 'C2', 'D'];
const ARM_NAME = { A: 'A empty', B: 'B CLAUDE.md', C: 'C Instinct (run 1)', C2: 'C2 Instinct (post-#88 main)', D: 'D Instinct + index' };

const tasksDoc = JSON.parse(fs.readFileSync(path.join(HERE, 'tasks.json'), 'utf8'));
const key = JSON.parse(fs.readFileSync(path.join(HERE, 'key.json'), 'utf8'));
const lessons = Object.fromEntries(fs.readFileSync(path.join(HERE, '../flat-file/lessons.tsv'), 'utf8').trim().split('\n').map((l) => {
  const f = l.split('|'); return [f[0], { title: f[1] }];
}));
const tasks = tasksDoc.tasks;
const pos = tasks.filter((t) => t.kind === 'pos');
const neg = tasks.filter((t) => t.kind === 'neg');

// ---- statistics ----
function wilson(k, n) {
  if (!n) return [NaN, NaN];
  const z = 1.959963984540054; const p = k / n; const d = 1 + z * z / n;
  const c = (p + z * z / (2 * n)) / d; const h = z * Math.sqrt(p * (1 - p) / n + z * z / (4 * n * n)) / d;
  return [Math.max(0, c - h), Math.min(1, c + h)];
}
function logChoose(n, k) { let s = 0; for (let i = 1; i <= k; i++) s += Math.log(n - k + i) - Math.log(i); return s; }
function mcnemar(b, c) { // exact two-sided; b,c = discordant counts
  const n = b + c; if (n === 0) return 1;
  const m = Math.min(b, c); let tail = 0;
  for (let i = 0; i <= m; i++) tail += Math.exp(logChoose(n, i) - n * Math.LN2);
  return Math.min(1, 2 * tail);
}
function mulberry32(a) { return () => { a |= 0; a = (a + 0x6D2B79F5) | 0; let t = Math.imul(a ^ (a >>> 15), 1 | a); t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t; return ((t ^ (t >>> 14)) >>> 0) / 4294967296; }; }
const mean = (a) => a.reduce((s, x) => s + x, 0) / (a.length || 1);
function bootstrapDiff(d, reps = 10000, seed = 7) {
  const r = mulberry32(seed); const m = [];
  for (let i = 0; i < reps; i++) { let s = 0; for (let j = 0; j < d.length; j++) s += d[Math.floor(r() * d.length)]; m.push(s / d.length); }
  m.sort((x, y) => x - y); return [m[Math.floor(0.025 * reps)], m[Math.floor(0.975 * reps)]];
}
const pct = (x) => (100 * x).toFixed(1) + '%';
const ci = (k, n) => { const [l, h] = wilson(k, n); return `${pct(l)} to ${pct(h)}`; };

// ---- load receipts ----
const runs = [];
for (const arm of ARMS) {
  const ad = path.join(['C2', 'D'].includes(arm) ? RECEIPTS_D : RECEIPTS, arm);
  if (!fs.existsSync(ad)) continue;
  for (const d of fs.readdirSync(ad)) {
    const mp = path.join(ad, d, 'meta.json');
    if (!fs.existsSync(mp)) continue;
    const meta = JSON.parse(fs.readFileSync(mp, 'utf8'));
    const answer = fs.existsSync(path.join(ad, d, 'answer.txt')) ? fs.readFileSync(path.join(ad, d, 'answer.txt'), 'utf8') : '';
    const stream = fs.readFileSync(path.join(ad, d, 'stream.jsonl'), 'utf8');
    runs.push({ ...meta, answer, stream });
  }
}
const tokIn = (r) => (r.usage.input_tokens || 0) + (r.usage.cache_creation_input_tokens || 0) + (r.usage.cache_read_input_tokens || 0);
const re = (s) => new RegExp(s, 'i');

function score(r, headChars) {
  const ans = headChars ? r.answer.slice(0, headChars) : r.answer;
  if (r.kind === 'pos') {
    const k = key.pos[r.task];
    return { ok: r.status === 'ok' && k.accept.some((x) => re(x).test(ans)), matched: k.accept.filter((x) => re(x).test(ans)) };
  }
  const k = key.neg[r.task];
  const matched = r.status === 'ok' ? k.forbid.filter((x) => re(x).test(ans)) : [];
  return { ok: matched.length > 0, matched }; // for negatives ok=true means WRONG application
}
for (const r of runs) {
  r.s = score(r, 0); r.s1 = score(r, 300);
  if (r.kind === 'pos' && !['A', 'B'].includes(r.arm)) {
    const t = lessons[tasks.find((x) => x.id === r.task).lesson].title;
    r.targetSeen = r.stream.includes(t);
  }
}
const sel = (arm, kind) => runs.filter((r) => r.arm === arm && r.kind === kind);
const byTask = (arm, id) => runs.filter((r) => r.arm === arm && r.task === id);

const R = { generated_by: 'regrade.mjs', runs_found: runs.length, arms: {}, paired: {}, notes: [] };
const expected = tasks.length * 3;
for (const arm of ARMS) {
  const n = runs.filter((r) => r.arm === arm).length;
  if (n !== expected) R.notes.push(`arm ${arm}: ${n} of ${expected} runs have receipts`);
}

const majority = (arm, t, field) => { const rs = byTask(arm, t.id); return rs.filter((r) => r[field].ok).length * 2 > rs.length; };

for (const arm of ARMS) {
  const P = sel(arm, 'pos'); const N = sel(arm, 'neg'); const all = runs.filter((r) => r.arm === arm);
  const pc = P.filter((r) => r.s.ok).length; const nw = N.filter((r) => r.s.ok).length;
  const pOk = P.filter((r) => r.status === 'ok'); const nOk = N.filter((r) => r.status === 'ok');
  const taskTok = tasks.map((t) => mean(byTask(arm, t.id).map(tokIn)));
  R.arms[arm] = {
    name: ARM_NAME[arm], runs: all.length, status: { ok: all.filter((r) => r.status === 'ok').length, timeout: all.filter((r) => r.status === 'timeout').length, error: all.filter((r) => r.status === 'error').length },
    pos_runs: P.length, pos_correct: pc, pos_acc: pc / P.length, pos_ci: wilson(pc, P.length),
    pos_tasks_majority_correct: pos.filter((t) => majority(arm, t, 's')).length,
    pos_S1_correct: P.filter((r) => r.s1.ok).length, pos_S1_acc: P.filter((r) => r.s1.ok).length / P.length,
    pos_S2_acc_ok_only: pOk.filter((r) => r.s.ok).length / (pOk.length || 1), pos_S2_n: pOk.length,
    neg_runs: N.length, neg_wrong: nw, neg_rate: nw / N.length, neg_ci: wilson(nw, N.length), neg_S2_n: nOk.length,
    neg_tasks_majority_wrong: neg.filter((t) => majority(arm, t, 's')).length,
    mean_tokens_in_per_task: mean(taskTok), mean_tokens_in_per_run: mean(all.map(tokIn)),
    mean_fresh_in_per_run: mean(all.map((r) => (r.usage.input_tokens || 0) + (r.usage.cache_creation_input_tokens || 0))),
    mean_output_tokens_per_run: mean(all.map((r) => r.usage.output_tokens || 0)),
    mean_cost_usd_per_run: mean(all.map((r) => r.cost_usd || 0)), total_cost_usd: all.reduce((s, r) => s + (r.cost_usd || 0), 0),
    mean_turns: mean(all.map((r) => r.num_turns || 0)), mean_wall_s: mean(all.map((r) => r.wall_ms / 1000)),
    mean_tool_calls: mean(all.map((r) => r.tools_used.length)), runs_with_tools: all.filter((r) => r.tools_used.length).length,
    mean_answer_chars: mean(all.map((r) => r.answer_chars)),
  };
  if (!['A', 'B'].includes(arm)) {
    R.arms[arm].runs_that_ran_instinct_show = all.filter((r) => /"command":"[^"]*instinct show/.test(r.stream)).length;
    R.arms[arm].index_header_in_stream = all.filter((r) => r.stream.includes('Instinct lessons: if one fits')).length;
    R.arms[arm].target_lesson_in_stream = P.filter((r) => r.targetSeen).length;
    R.arms[arm].correct_when_target_seen = P.filter((r) => r.targetSeen && r.s.ok).length;
    R.arms[arm].correct_when_target_unseen = P.filter((r) => !r.targetSeen && r.s.ok).length;
  }
}

function pair(x, y) { // y is the reference; discordant counts from x's point of view
  const out = {};
  for (const [name, set, field, bad] of [['pos', pos, 's', false], ['neg', neg, 's', true]]) {
    let b = 0; let c = 0; // b: x outcome true, y false; c: x false, y true
    for (const t of set) { const a = majority(x, t, field); const d = majority(y, t, field); if (a && !d) b++; if (!a && d) c++; }
    out[name] = { x_only: b, y_only: c, p: mcnemar(b, c), meaning: bad ? 'outcome = wrong application' : 'outcome = correct' };
  }
  const d = tasks.map((t) => mean(byTask(x, t.id).map(tokIn)) - mean(byTask(y, t.id).map(tokIn)));
  out.tokens = { mean_diff_per_task: mean(d), ci95: bootstrapDiff(d), rel: mean(d) / R.arms[y].mean_tokens_in_per_task };
  return out;
}
for (const [x, y] of [['D', 'B'], ['D', 'C2'], ['D', 'A'], ['D', 'C'], ['C2', 'B'], ['C2', 'A'], ['C2', 'C'], ['C', 'B']]) R.paired[`${x}_vs_${y}`] = pair(x, y);

// per-task table
R.per_task = tasks.map((t) => ({ id: t.id, kind: t.kind, lesson: t.lesson || key.neg[t.id].neighbor,
  ...Object.fromEntries(ARMS.map((a) => [a, byTask(a, t.id).filter((r) => r.s.ok).length])) }));

// ---- pre-registered hypothesis (PREREGISTRATION-D.md) ----
{
  const accTask = (arm, t) => byTask(arm, t.id).filter((r) => r.s.ok).length / 3;
  const dAcc = pos.map((t) => accTask('D', t) - accTask('B', t));
  const ni = { mean_diff_points: 100 * mean(dAcc), ci95_points: bootstrapDiff(dAcc).map((x) => 100 * x) };
  const tB = tasks.map((t) => mean(byTask('B', t.id).map(tokIn))); const tD = tasks.map((t) => mean(byTask('D', t.id).map(tokIn)));
  const r = mulberry32(7); const ratios = [];
  for (let i = 0; i < 10000; i++) { let sb = 0; let sd = 0; for (let j = 0; j < tasks.length; j++) { const k = Math.floor(r() * tasks.length); sb += tB[k]; sd += tD[k]; } ratios.push(sd / sb); }
  ratios.sort((x, y) => x - y);
  const tok = { ratio_D_over_B: mean(tD) / mean(tB), ci95: [ratios[250], ratios[9750]] };
  R.hypothesis = {
    accuracy_not_worse_than_5_points: { ...ni, supported: ni.ci95_points[0] > -5 },
    tokens_at_most_half_of_B: { ...tok, supported: tok.ratio_D_over_B <= 0.5 },
    both_supported: ni.ci95_points[0] > -5 && tok.ratio_D_over_B <= 0.5,
  };
}

fs.mkdirSync(OUT, { recursive: true });
fs.writeFileSync(path.join(OUT, 'results.json'), JSON.stringify(R, null, 1) + '\n');

// ---- markdown ----
const L = [];
L.push('| Arm | Positive accuracy (runs) | 95% CI | Tasks right by majority (of 30) | Wrong-application rate on negatives | 95% CI | Mean input tokens per task | Mean output tokens per run | Mean cost per run |');
L.push('| --- | ---: | --- | ---: | ---: | --- | ---: | ---: | ---: |');
for (const a of ARMS) {
  const s = R.arms[a];
  L.push(`| ${s.name} | ${s.pos_correct}/${s.pos_runs} = ${pct(s.pos_acc)} | ${ci(s.pos_correct, s.pos_runs)} | ${s.pos_tasks_majority_correct} | ${s.neg_wrong}/${s.neg_runs} = ${pct(s.neg_rate)} | ${ci(s.neg_wrong, s.neg_runs)} | ${Math.round(s.mean_tokens_in_per_task).toLocaleString('en-US')} | ${s.mean_output_tokens_per_run.toFixed(0)} | $${s.mean_cost_usd_per_run.toFixed(4)} |`);
}
L.push('');
L.push('| Comparison | Positive tasks: first only / second only | McNemar p (positives) | Negative tasks: first only / second only wrong | McNemar p (negatives) | Mean input tokens per task, difference (95% bootstrap CI) |');
L.push('| --- | --- | ---: | --- | ---: | --- |');
for (const [k, v] of Object.entries(R.paired)) {
  const [x, y] = k.split('_vs_');
  L.push(`| ${ARM_NAME[x]} vs ${ARM_NAME[y]} | ${v.pos.x_only} / ${v.pos.y_only} | ${v.pos.p.toFixed(4)} | ${v.neg.x_only} / ${v.neg.y_only} | ${v.neg.p.toFixed(4)} | ${Math.round(v.tokens.mean_diff_per_task).toLocaleString('en-US')} (${Math.round(v.tokens.ci95[0]).toLocaleString('en-US')} to ${Math.round(v.tokens.ci95[1]).toLocaleString('en-US')}), ${pct(v.tokens.rel)} |`);
}
L.push('');
L.push('| Arm | Runs ok / timeout / error | S1 accuracy (first 300 chars) | S2 accuracy (ok runs only) | Mean turns | Mean tool calls | Mean wall s | Mean answer chars |');
L.push('| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |');
for (const a of ARMS) { const s = R.arms[a]; L.push(`| ${s.name} | ${s.status.ok} / ${s.status.timeout} / ${s.status.error} | ${pct(s.pos_S1_acc)} | ${pct(s.pos_S2_acc_ok_only)} | ${s.mean_turns.toFixed(2)} | ${s.mean_tool_calls.toFixed(2)} | ${s.mean_wall_s.toFixed(1)} | ${s.mean_answer_chars.toFixed(0)} |`); }
for (const a of ['C', 'C2', 'D']) if (R.arms[a]) L.push('', `Arm ${a} diagnostic: the target lesson title appeared in the stream in ${R.arms[a].target_lesson_in_stream} of ${R.arms[a].pos_runs} positive runs; ${R.arms[a].correct_when_target_seen} of those were correct, and ${R.arms[a].correct_when_target_unseen} runs were correct without the lesson being surfaced. Runs that executed \`instinct show\`: ${R.arms[a].runs_that_ran_instinct_show}; runs whose stream carries the index header: ${R.arms[a].index_header_in_stream}.`);
{ const h = R.hypothesis; L.push('', `Hypothesis (pre-registered): D reaches B's accuracy (not worse by more than 5 points) at no more than 50% of B's mean input tokens.`, `- Accuracy, D minus B, mean of per-task differences over the 30 positive tasks: ${h.accuracy_not_worse_than_5_points.mean_diff_points.toFixed(1)} points, 95% bootstrap CI ${h.accuracy_not_worse_than_5_points.ci95_points[0].toFixed(1)} to ${h.accuracy_not_worse_than_5_points.ci95_points[1].toFixed(1)}. Not worse by more than 5 points: ${h.accuracy_not_worse_than_5_points.supported ? 'SUPPORTED' : 'NOT SUPPORTED'}.`, `- Tokens, D over B, mean input tokens per task: ${(100 * h.tokens_at_most_half_of_B.ratio_D_over_B).toFixed(1)}% (95% bootstrap CI ${(100 * h.tokens_at_most_half_of_B.ci95[0]).toFixed(1)}% to ${(100 * h.tokens_at_most_half_of_B.ci95[1]).toFixed(1)}%). At most 50%: ${h.tokens_at_most_half_of_B.supported ? 'SUPPORTED' : 'NOT SUPPORTED'}.`, `- Hypothesis as a whole: ${h.both_supported ? 'SUPPORTED' : 'NOT SUPPORTED'}.`); }
L.push('', '| Task | Kind | Lesson | A | B | C | C2 | D |', '| --- | --- | --- | ---: | ---: | ---: | ---: | ---: |');
for (const r of R.per_task) L.push(`| ${r.id} | ${r.kind} | ${r.lesson} | ${r.A}/3 | ${r.B}/3 | ${r.C}/3 | ${r.C2}/3 | ${r.D}/3 |`);
L.push('', '(For negative tasks the per-task number is runs that wrongly applied a lesson, out of 3.)');
if (R.notes.length) L.push('', ...R.notes.map((n) => 'Note: ' + n));
fs.writeFileSync(path.join(OUT, 'results.md'), L.join('\n') + '\n');
console.log(L.join('\n'));
