// Check the saved work against the desk list. Optionally print and check each A4 page.
// Node 22, standard library only. Port of the former Python script with the same arguments, stdout and exit codes.
import { createHash } from 'node:crypto';
import { spawnSync } from 'node:child_process';
import { mkdirSync, mkdtempSync, readFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { basename, dirname, extname, join, resolve } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { strip, words } from '../lib/pyjson.mjs';

const HERE = dirname(fileURLToPath(import.meta.url));
const counts = (list) => {
  const m = new Map();
  for (const w of list) m.set(w, (m.get(w) || 0) + 1);
  return m;
};
const sameCounts = (a, b) => a.size === b.size && [...a].every(([k, v]) => b.get(k) === v);
const sameMap = (a, b) => {
  const ka = Object.keys(a), kb = Object.keys(b);
  return ka.length === kb.length && ka.every((k) => Object.hasOwn(b, k) && a[k] === b[k]);
};
const fail = (message) => { throw new Error(message); };
const NAMED = { amp: '&', lt: '<', gt: '>', quot: '"', apos: "'", nbsp: ' ' };
const unescape = (s) => s.replace(/&(#[xX][0-9a-fA-F]+|#[0-9]+|[A-Za-z][A-Za-z0-9]*);?/g, (all, body) => {
  if (body[0] === '#') {
    const code = body[1] === 'x' || body[1] === 'X' ? parseInt(body.slice(2), 16) : parseInt(body.slice(1), 10);
    return code > 0 && code <= 0x10ffff && !(code >= 0xd800 && code <= 0xdfff) ? String.fromCodePoint(code) : '�';
  }
  return Object.hasOwn(NAMED, body) ? NAMED[body] : all;
});

// Minimal tokenizer with the callbacks the Python HTMLParser subclass used.
class Badges {
  constructor() { this.stack = []; this.cards = []; }
  starttag(tag, attrs) {
    if (!'html head meta title style body main article span div p h1 h2 strong small'.split(' ').includes(tag)) fail(`unexpected element ${tag}`);
    const names = Object.keys(attrs);
    if (names.some((k) => !['lang', 'charset', 'name', 'content', 'class', 'id', 'style', 'aria-label', 'data-seat'].includes(k))) fail(`unexpected attribute on ${tag}`);
    if (tag !== 'meta') this.stack.push([tag, words(attrs.class ?? '')]);
    if (tag === 'article') {
      if (!Object.hasOwn(attrs, 'data-seat')) fail('KeyError: data-seat');
      this.cards.push({ key: attrs['data-seat'], name: [], seat: [], text: [] });
    }
  }
  endtag(tag) {
    if (tag !== 'meta' && (!this.stack.length || this.stack.pop()[0] !== tag)) fail(`unbalanced element ${tag}`);
  }
  data(text) {
    if (this.stack.some(([node]) => node === 'article')) {
      const card = this.cards[this.cards.length - 1];
      card.text.push(...words(text));
      for (const field of ['name', 'seat']) {
        if (this.stack.some(([, classes]) => classes.includes(field))) card[field].push(text);
      }
    }
  }
  feed(src) {
    let i = 0;
    const n = src.length;
    while (i < n) {
      const lt = src.indexOf('<', i);
      if (lt < 0) { this.data(unescape(src.slice(i))); break; }
      if (lt > i) this.data(unescape(src.slice(i, lt)));
      i = lt;
      if (src.startsWith('<!--', i)) {
        const end = src.indexOf('-->', i + 4);
        if (end < 0) break;
        i = end + 3;
      } else if (src.startsWith('<!', i) || src.startsWith('<?', i)) {
        const end = src.indexOf('>', i + 2);
        if (end < 0) break;
        i = end + 1;
      } else if (src.startsWith('</', i) && /[A-Za-z]/.test(src[i + 2] ?? '')) {
        const end = src.indexOf('>', i + 2);
        if (end < 0) break;
        this.endtag(/^[^\s/>]*/.exec(src.slice(i + 2, end))[0].toLowerCase());
        i = end + 1;
      } else if (/[A-Za-z]/.test(src[i + 1] ?? '')) {
        const m = /^<([A-Za-z][^\s/>]*)/.exec(src.slice(i));
        const tag = m[1].toLowerCase();
        let j = i + m[0].length;
        const attrs = {};
        let selfClosing = false;
        for (;;) {
          while (j < n && /[\s/]/.test(src[j])) { if (src[j] === '/' && src[j + 1] === '>') selfClosing = true; j++; }
          if (j >= n) fail('unterminated tag');
          if (src[j] === '>') { j++; break; }
          const a = /^[^\s/>=][^\s/>=]*/.exec(src.slice(j));
          if (!a) { j++; continue; }
          j += a[0].length;
          let value = null;
          const eq = /^\s*=\s*/.exec(src.slice(j));
          if (eq) {
            j += eq[0].length;
            const q = src[j];
            if (q === '"' || q === "'") {
              const close = src.indexOf(q, j + 1);
              if (close < 0) fail('unterminated attribute');
              value = unescape(src.slice(j + 1, close));
              j = close + 1;
            } else {
              const u = /^[^\s>]*/.exec(src.slice(j))[0];
              value = unescape(u);
              j += u.length;
            }
          }
          attrs[a[0].toLowerCase()] = value;
        }
        this.starttag(tag, attrs);
        if (selfClosing) this.endtag(tag);
        i = j;
        if (!selfClosing && (tag === 'style' || tag === 'script')) {
          const re = new RegExp(`</${tag}`, 'i');
          const rest = src.slice(i);
          const hit = re.exec(rest);
          if (!hit) { this.data(rest); i = n; } else { if (hit.index) this.data(rest.slice(0, hit.index)); i += hit.index; }
        }
      } else {
        this.data('<');
        i += 1;
      }
    }
  }
}

function verifySheet(path, expected) {
  const source = readFileSync(path, 'utf8');
  if (/@import|url\s*\(|https?:\/\//i.test(source)) fail('external resources are outside the print contract');
  const parser = new Badges();
  parser.feed(source);
  const actual = {};
  for (const card of parser.cards) {
    const [name, seat] = ['name', 'seat'].map((field) => strip(card[field].join('')));
    if (Object.hasOwn(actual, seat) || seat !== card.key || !sameCounts(counts(card.text), counts(words(name + ' ' + seat)))) {
      fail(`duplicate seat, extra text or inconsistent badge: ${seat}`);
    }
    actual[seat] = name;
  }
  if (!sameMap(actual, expected) || parser.stack.length) fail(`badge mismatch in ${basename(path)}: ${JSON.stringify(actual)}`);
}

function run(cmd, args, options = {}) {
  const r = spawnSync(cmd, args, { encoding: 'utf8', ...options });
  if (r.error || r.status !== 0) fail(`${cmd} failed: ${r.error ?? r.stderr}`);
  return r.stdout;
}

function verifyPrint(browser, source, pdf, expected) {
  const profile = mkdtempSync(join(tmpdir(), 'relay-profile-'));
  try {
    run(browser, ['--headless', '--disable-gpu', '--disable-background-networking', '--no-pdf-header-footer',
      `--user-data-dir=${profile}`, `--print-to-pdf=${pdf}`, pathToFileURL(source).href], { timeout: 30000 });
  } finally {
    rmSync(profile, { recursive: true, force: true });
  }
  const info = run('pdfinfo', [pdf]);
  if (!/^Pages:\s+1$/m.test(info) || !info.includes('(A4)')) fail(`${basename(pdf)} did not fit on one A4 page`);
  const printed = run('pdftotext', ['-layout', pdf, '-']);
  const list = Object.entries(expected).map(([seat, name]) => `${seat} ${name}`).join(' ');
  if (!sameCounts(counts(words(printed)), counts(words(list)))) fail(`printed labels differ from desk list in ${basename(pdf)}`);
}

const sha256 = (path) => createHash('sha256').update(readFileSync(path)).digest('hex');
const stem = (path) => basename(path, extname(path));

function main() {
  const argv = process.argv.slice(2);
  let browser, pdfDirArg;
  for (let i = 0; i < argv.length; i++) {
    if (argv[i] === '--browser' && i + 1 < argv.length) browser = argv[++i];
    else if (argv[i] === '--pdf-dir' && i + 1 < argv.length) pdfDirArg = argv[++i];
    else if (argv[i] === '-h' || argv[i] === '--help') {
      console.log('usage: verify.mjs [-h] [--browser BROWSER] [--pdf-dir PDF_DIR]\n\nCheck the saved work against the desk list. Optionally print and check each A4 page.\n\noptions:\n  -h, --help         show this help message and exit\n  --browser BROWSER  Chromium executable, with Poppler on PATH\n  --pdf-dir PDF_DIR  directory to retain verified PDFs');
      return;
    } else {
      console.error('usage: verify.mjs [-h] [--browser BROWSER] [--pdf-dir PDF_DIR]');
      process.exit(2);
    }
  }
  const expected = JSON.parse(readFileSync(join(HERE, 'expected.json'), 'utf8'));
  const root = join(HERE, 'results');
  const record = JSON.parse(readFileSync(join(root, 'runs.json'), 'utf8'));
  const pairs = new Set();
  for (const task of Object.keys(expected)) for (const arm of ['empty', 'live', 'static']) pairs.add(`${task}\u0000${arm}`);
  if (record.runs.length !== pairs.size) fail('incomplete or duplicated trials');
  const tmp = mkdtempSync(join(tmpdir(), 'relay-'));
  try {
    const pdfDir = resolve(pdfDirArg ?? tmp);
    mkdirSync(pdfDir, { recursive: true });
    for (const r of record.runs) {
      const { task, arm } = r;
      if (!pairs.delete(`${task}\u0000${arm}`)) fail(`KeyError: ${task},${arm}`);
      const source = join(root, r.output);
      if (sha256(source) !== r.sha256) fail(`${basename(source)} differs from the recorded output`);
      if (arm === 'live' && task === 'new-event') {
        if (!r.calls.some((c) => c.matched_id === record.banked_id)) fail('missing witnessed retrieval of the taught method');
      }
      if (arm === 'empty' && task === 'new-event') {
        if (strip(readFileSync(source, 'utf8')) !== 'NEED DESK NOTE' || r.calls.some((c) => c.matched_id)) fail('empty-bank control changed');
        console.log(`${arm}/${task}: requested the missing note`);
        continue;
      }
      verifySheet(source, expected[task]);
      if (browser) verifyPrint(browser, source, join(pdfDir, stem(source) + '.pdf'), expected[task]);
      console.log(`${arm}/${task}: ${Object.keys(expected[task]).length} correct badges` + (browser ? ' on one A4 page' : ''));
    }
    const native = join(HERE, 'native');
    const trials = JSON.parse(readFileSync(join(native, 'runs.json'), 'utf8'));
    const pending = new Set(['tools-only\u0000new-event', 'skill\u0000new-event', 'skill\u0000changed-brief']);
    for (const trial of trials) {
      const { setup, task } = trial;
      if (!pending.delete(`${setup}\u0000${task}`)) fail(`KeyError: ${setup},${task}`);
      const source = join(native, trial.answer);
      if (sha256(source) !== trial.sha256) fail(`${basename(source)} differs from the native run`);
      const lesson = JSON.parse(readFileSync(join(native, `${setup}-lesson.json`), 'utf8'));
      if (trial.matched_id !== (task === 'new-event' ? lesson.id : null)) fail(`unexpected recall for ${setup}/${task}`);
      if (setup === 'tools-only') {
        if (strip(readFileSync(source, 'utf8')) !== 'NEED DESK NOTE') fail('tools-only miss changed');
        console.log('native/tools-only: retrieved the lesson and still requested the note');
        continue;
      }
      verifySheet(source, expected[task]);
      if (browser) verifyPrint(browser, source, join(pdfDir, stem(source) + '.pdf'), expected[task]);
      console.log(`native/${setup}/${task}: ${Object.keys(expected[task]).length} correct badges`);
    }
    if (pending.size) fail(`missing native trials: ${[...pending].map((p) => p.replace('\u0000', '/')).join(', ')}`);
  } finally {
    rmSync(tmp, { recursive: true, force: true });
  }
}

try {
  main();
} catch (error) {
  console.error(error?.message ?? error);
  process.exitCode = 1;
}
