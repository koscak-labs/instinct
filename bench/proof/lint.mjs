// Pre-registration lint (no model calls): each positive key must match its own lesson's HOW text,
// must not match the task text itself, and the task should not reuse the lesson's title or WHEN wording.
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
const here = path.dirname(fileURLToPath(import.meta.url));
const rd = (p) => fs.readFileSync(path.join(here, p), 'utf8');
const L = Object.fromEntries(rd('../flat-file/lessons.tsv').trim().split('\n').map((l) => {
  const [k, t, w, f, h, e, r] = l.split('|');
  return [k, { t, w, f, h, e, r }];
}));
const T = JSON.parse(rd('tasks.json'));
const K = JSON.parse(rd('key.json'));
const stop = new Set('the a an of to in on is are and or for with that this it as at by be from we our i my me do not no has have was were when after before than then into your its'.split(' '));
const words = (s) => new Set(s.toLowerCase().match(/[a-z]{4,}/g).filter((w) => !stop.has(w)));
let bad = 0;
for (const t of T.tasks) {
  if (t.kind === 'pos') {
    const k = K.pos[t.id];
    const l = L[t.lesson];
    const hit = k.accept.some((r) => new RegExp(r, 'i').test(l.h));
    const leak = k.accept.filter((r) => new RegExp(r, 'i').test(t.text));
    const tw = words(t.text);
    const shared = [...words(l.t + ' ' + l.w)].filter((w) => tw.has(w));
    console.log(t.id, t.lesson, 'howMatch', hit, 'leak', leak.length, 'sharedTitleWhenWords', shared.join(','));
    if (!hit || leak.length) bad++;
  } else {
    const k = K.neg[t.id];
    const leak = k.forbid.filter((r) => new RegExp(r, 'i').test(t.text));
    console.log(t.id, k.neighbor, 'leak', leak.length);
    if (leak.length) bad++;
  }
}
console.log(bad ? 'LINT FAIL ' + bad : 'LINT OK');
process.exit(bad ? 1 : 0);
