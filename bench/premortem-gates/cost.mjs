#!/usr/bin/env node
// Per-call wall time of the gate hooks, on synthetic payloads only. Node, std only.
// usage: node cost.mjs [--bin PATH] [--n 200]
// Every number is the added work of one hook process (start to exit), reported as min / median / p95 in ms.

import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { spawnSync } from 'node:child_process';

const arg = (k, d) => { const i = process.argv.indexOf(k); return i > 0 ? process.argv[i + 1] : d; };
const BIN = arg('--bin', process.env.INSTINCT_BIN || 'instinct');
const N = +arg('--n', 200);
const dir = fs.mkdtempSync(path.join(process.env.INSTINCT_COST_DIR || os.tmpdir(), 'gates-cost-'));
const store = path.join(dir, 'bank.hxdb');

// a ledger of 5,000 rows across 50 sessions, and a 1.5 MiB transcript tail with a correction near the end
const now = Math.floor(Date.now() / 1000);
let rows = '';
for (let i = 0; i < 5000; i++) rows += `${now - i}\ts${i % 50}\tX\t${(i * 2654435761 >>> 0).toString(16).padStart(16, '0')}:1\n`;
fs.writeFileSync(store + '.sessions', rows);
const tr = path.join(dir, 't.jsonl');
const L = o => JSON.stringify(o) + '\n';
let t = '';
for (let i = 0; t.length < 1.5 * 1048576; i++) {
  t += L({ type: 'assistant', message: { role: 'assistant', content: [{ type: 'tool_use', id: 'u' + i, name: 'Bash', input: { command: 'cargo test --lib ' + i } }] } });
  t += L({ type: 'user', message: { role: 'user', content: [{ type: 'tool_result', tool_use_id: 'u' + i, content: 'ok '.repeat(40), is_error: false }] } });
}
t += L({ type: 'user', message: { role: 'user', content: 'No, that is not what I asked, it still does not work' } });
t += L({ type: 'assistant', message: { role: 'assistant', content: [{ type: 'tool_use', id: 'e', name: 'Edit', input: { file_path: 'a.rs' } }] } });
fs.writeFileSync(tr, t);

// a second transcript for v2: a typed message naming a URL, 0.8 MiB of tool traffic, then an edit and the claim
const tr2 = path.join(dir, 't2.jsonl');
let t2 = L({ type: 'user', message: { role: 'user', content: 'the page is at https://app.example.com/home, make the button blue' } });
for (let i = 0; t2.length < 0.8 * 1048576; i++) {
  t2 += L({ type: 'assistant', message: { role: 'assistant', content: [{ type: 'tool_use', id: 'w' + i, name: 'Bash', input: { command: 'cargo test --lib ' + i } }] } });
  t2 += L({ type: 'user', message: { role: 'user', content: [{ type: 'tool_result', tool_use_id: 'w' + i, content: 'ok '.repeat(40), is_error: false }] } });
}
t2 += L({ type: 'assistant', message: { role: 'assistant', content: [{ type: 'tool_use', id: 'e2', name: 'Edit', input: { file_path: 'a.css' } }] } });
fs.writeFileSync(tr2, t2);
const stopV2 = JSON.stringify({ session_id: 's7', transcript_path: tr2, stop_hook_active: false, last_assistant_message: 'All done, it works now.' });
const stopV2NoClaim = JSON.stringify({ session_id: 's7', transcript_path: tr2, stop_hook_active: false, last_assistant_message: 'I changed the colour.' });
const fail = JSON.stringify({ session_id: 's7', tool_name: 'Bash', tool_input: { command: 'timeout 30 cargo build 2>&1 | tail -5' }, error: 'Exit code 1\nx' });
const pre = JSON.stringify({ session_id: 's7', tool_name: 'Bash', tool_input: { command: 'cargo build' } });
const stopDone = JSON.stringify({ session_id: 's7', transcript_path: tr, stop_hook_active: false, last_assistant_message: 'All done, it works now.' });
const stopNoClaim = JSON.stringify({ session_id: 's7', transcript_path: tr, stop_hook_active: false, last_assistant_message: 'I changed the parser.' });

function time(label, args, input, env) {
  const ms = [];
  for (let i = 0; i < N; i++) {
    const t0 = process.hrtime.bigint();
    spawnSync(BIN, args, { input, env: { ...process.env, INSTINCT_STORE: store, ...env }, stdio: ['pipe', 'ignore', 'ignore'] });
    ms.push(Number(process.hrtime.bigint() - t0) / 1e6);
  }
  ms.sort((a, b) => a - b);
  return { call: label, min_ms: +ms[0].toFixed(2), median_ms: +ms[N >> 1].toFixed(2), p95_ms: +ms[Math.floor(N * 0.95)].toFixed(2) };
}
const ON = { INSTINCT_RETRY: '1', INSTINCT_DONE_GATE: '1' };
// Each "on" row is paired with the "off" row of the same command; the added cost is the difference.
const pairs = [
  ['track', ['track'], fail, { INSTINCT_RETRY: '1' }, 'record one failure'],
  ['guard', ['guard'], pre, { INSTINCT_RETRY: '1' }, 'check the ledger, no warning due'],
  ['stop, no claim', ['stop'], stopNoClaim, { INSTINCT_DONE_GATE: '1' }, 'message makes no claim'],
  ['stop, claim', ['stop'], stopDone, { INSTINCT_DONE_GATE: '1' }, 'claim, correction in the last 64 KiB'],
  ['stop v2, no claim', ['stop'], stopV2NoClaim, { INSTINCT_DONE_GATE: '2' }, 'message makes no claim'],
  ['stop v2, claim', ['stop'], stopV2, { INSTINCT_DONE_GATE: '2' }, 'claim, reads 1 MiB tail, target 0.8 MiB back'],
];
const rowsOut = [];
for (const [name, args, input, env, what] of pairs) {
  const off = time(name + ', gate off', args, input, {}), on = time(name + ', gate on: ' + what, args, input, env);
  on.added_min_ms = +(on.min_ms - off.min_ms).toFixed(2); on.added_median_ms = +(on.median_ms - off.median_ms).toFixed(2);
  rowsOut.push(off, on);
}
console.log(JSON.stringify({ n: N, ledger_rows: 5000, transcript_bytes: t.length, rows: rowsOut }, null, 1));
if (process.argv.includes('--keep')) console.error('kept', dir); else fs.rmSync(dir, { recursive: true, force: true });
