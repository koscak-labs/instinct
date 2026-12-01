// Loader for instinct_playground.wasm. Raw exports, no glue generator.
// The engine holds the bank in memory; localStorage keeps a log of operations that is replayed on load.

import { MAX_CHARS, analyze, gradeFor, gradeLink, parseGrade, resultCard, scaleList } from "./grade.js";

const KEY = "instinct-playground-v1";

const SEED = [
  { title: "Retry storms", when: "a client retries failed requests and the server gets slower during an outage",
    found: "Add exponential backoff with jitter, and cap the retries.",
    how: "Compared request rate before and during the outage.",
    evidence: "Traffic tripled while the service was failing." },
  { title: "Locking migrations", when: "a database migration locks a large table while the app is serving traffic",
    found: "Add the column as nullable, backfill in small batches, then add the constraint.",
    how: "Read the lock wait times during a staging run.",
    evidence: "A single ALTER blocked writes for 40 seconds on 20 million rows." },
  { title: "Order-dependent tests", when: "a test passes alone but fails in the full suite",
    found: "Look for shared state first: globals, files, database rows left by an earlier test.",
    how: "Ran the suite with a fixed random order and bisected.",
    evidence: "One test wrote a config file that another test read." },
  { title: "Naive timestamps", when: "dates shift by one day when a timestamp is stored without a timezone",
    found: "Store UTC with an explicit offset and convert only at the edge.",
    how: "Replayed the bad rows in two timezones.",
    evidence: "Rows from a server in Berlin read one day early in New York." },
  { title: "Stale cache", when: "a cache keeps returning old data after the record was updated",
    found: "Find the write path that skips invalidation before changing any expiry time.",
    how: "Traced every code path that writes the record.",
    evidence: "A bulk import updated rows and never cleared the cache." },
  { title: "Leaked keys", when: "an API key shows up in a commit or a log line",
    found: "Rotate the key first. Cleaning the history comes second.",
    how: "Searched the repo history and the log archive for the key prefix.",
    evidence: "The key was still valid 11 days after the commit." },
];

const $ = (id) => document.getElementById(id);
const enc = new TextEncoder();
const dec = new TextDecoder();
let x;

function call(req) {
  const bytes = enc.encode(JSON.stringify(req));
  const p = x.alloc(bytes.length);
  new Uint8Array(x.memory.buffer, p, bytes.length).set(bytes);
  const n = x.call(p, bytes.length);
  x.release(p, bytes.length);
  const reply = JSON.parse(dec.decode(new Uint8Array(x.memory.buffer, x.out_ptr(), n)));
  if (reply.error) throw new Error(reply.error);
  return reply.ok;
}

const readLog = () => { try { return JSON.parse(localStorage.getItem(KEY)) || []; } catch { return []; } };
const writeLog = (log) => { try { localStorage.setItem(KEY, JSON.stringify(log)); } catch { /* private mode */ } };
let log = [];

function tick() { call({ op: "clock", now: Math.floor(Date.now() / 1000) }); }

function boot() {
  call({ op: "reset" });
  tick();
  for (const s of SEED) call({ op: "bank", ...s });
  for (const e of log) { try { call(e); } catch { /* skip a stale entry */ } }
}

function el(tag, attrs = {}, ...kids) {
  const n = document.createElement(tag);
  for (const [k, v] of Object.entries(attrs)) {
    if (k === "class") n.className = v; else if (k === "text") n.textContent = v; else n.setAttribute(k, v);
  }
  for (const k of kids) n.append(k);
  return n;
}

// Sharing. A link carries one lesson as base64url JSON in the hash. It is untrusted input:
// sizes are capped, fields are checked, and everything is written with textContent.
const CAPS = { title: 120, when: 300, found: 600, how: 600, evidence: 600, reconsider: 600 };
const REQUIRED = ["title", "when", "found", "how", "evidence"];
const MAX_HASH = 6000;

function b64urlEncode(text) {
  let bin = "";
  for (const b of enc.encode(text)) bin += String.fromCharCode(b);
  return btoa(bin).replaceAll("+", "-").replaceAll("/", "_").replace(/=+$/, "");
}

function b64urlDecode(str) {
  if (!/^[A-Za-z0-9_-]*$/.test(str)) throw new Error("not base64url");
  const pad = "=".repeat((4 - (str.length % 4)) % 4);
  const bin = atob(str.replaceAll("-", "+").replaceAll("_", "/") + pad);
  return dec.decode(Uint8Array.from(bin, (c) => c.charCodeAt(0)));
}

function shareLink(d) {
  const lesson = {};
  for (const k of Object.keys(CAPS)) lesson[k] = d[k] || "";
  return location.origin + location.pathname + location.search + "#lesson=" + b64urlEncode(JSON.stringify(lesson));
}

// Returns a clean lesson object, or null when the hash holds no valid shared lesson.
function parseShared(hash) {
  const m = /^#lesson=(.+)$/.exec(hash);
  if (!m || m[1].length > MAX_HASH) return null;
  try {
    const raw = JSON.parse(b64urlDecode(m[1]));
    if (!raw || typeof raw !== "object" || Array.isArray(raw)) return null;
    const out = {};
    for (const [k, cap] of Object.entries(CAPS)) {
      const v = raw[k] === undefined ? "" : raw[k];
      if (typeof v !== "string" || v.length > cap) return null;
      out[k] = v.trim();
    }
    return REQUIRED.every((k) => out[k]) ? out : null;
  } catch {
    return null;
  }
}

// Single-quote a value for a POSIX shell: close the quote, add an escaped quote, reopen.
const shq = (v) => "'" + v.replaceAll("'", "'\\''") + "'";

function bankCommand(d) {
  const keys = ["title", "when", "found", "how", "evidence", ...(d.reconsider ? ["reconsider"] : [])];
  return ["instinct bank", ...keys.map((k) => "--" + k + " " + shq(d[k]))].join(" ");
}

async function copyText(text) {
  try {
    await navigator.clipboard.writeText(text);
    return true;
  } catch {
    const t = el("textarea", { "aria-hidden": "true" });
    t.value = text;
    document.body.append(t);
    t.select();
    let ok = false;
    try { ok = document.execCommand("copy"); } catch { /* blocked */ }
    t.remove();
    return ok;
  }
}

const pct = (s) => Math.round(s * 100) + "%";
const stat = (d) => `${d.hits} hit${d.hits === 1 ? "" : "s"} · ${d.misses} miss${d.misses === 1 ? "" : "es"} · strength ${pct(d.strength)}`;

function record(id, kind) {
  tick();
  const d = call({ op: kind, id });
  log.push({ op: kind, id });
  writeLog(log);
  renderBank();
  return d;
}

function lessonCard(d) {
  const meter = el("span", { class: "meter", text: stat(d) });
  const card = el("div", { class: "lesson" },
    el("h3", { text: d.title }),
    el("dl", {},
      el("dt", { text: "When" }), el("dd", { text: d.when }),
      el("dt", { text: "Try first" }), el("dd", { text: d.found }),
      el("dt", { text: "How found" }), el("dd", { text: d.how }),
      el("dt", { text: "Evidence" }), el("dd", { text: d.evidence }),
      ...(d.reconsider ? [el("dt", { text: "Change course" }), el("dd", { text: d.reconsider })] : [])));
  const hit = el("button", { class: "small", type: "button", text: "It helped (hit)" });
  const miss = el("button", { class: "small ghost", type: "button", text: "It did not (miss)" });
  const act = el("div", { class: "actions" }, hit, miss, meter);
  const share = el("button", { class: "small ghost", type: "button", text: "Share this lesson" });
  const cmd = el("button", { class: "small ghost", type: "button", text: "Copy as command" });
  const extra = el("div", { class: "actions" }, share, cmd);
  const shown = el("div", { "aria-live": "polite" });
  const show = (label, text, hint) => {
    shown.replaceChildren(el("p", { class: "hint", text: label }), el("pre", { class: "copied", text }));
    if (hint) shown.append(hint);
  };
  share.onclick = async () => {
    const link = shareLink(d);
    show((await copyText(link)) ? "Link copied. Anyone who opens it gets this lesson." : "Copy this link:", link);
  };
  cmd.onclick = async () => {
    const text = bankCommand(d);
    const hint = el("p", { class: "hint" }, "Needs the instinct CLI. ", el("a", { href: "https://github.com/koscak-labs/instinct#install", text: "Install it" }), ".");
    show((await copyText(text)) ? "Command copied." : "Copy this command:", text, hint);
  };
  const apply = (kind) => () => {
    const u = record(d.id, kind);
    meter.textContent = stat(u);
    if (u.quiet) {
      act.replaceChildren(el("span", { class: "meter", text: `${stat(u)}. This lesson is now quiet. Recall again to see it step aside.` }));
    }
  };
  hit.onclick = apply("hit");
  miss.onclick = apply("miss");
  card.append(act, extra, shown);
  return card;
}

function renderBank(highlightId) {
  const ul = $("bank");
  ul.replaceChildren();
  for (const d of call({ op: "list" })) {
    const t = el("div", { class: "t", text: d.title });
    if (d.quiet) t.append(el("span", { class: "tag q", text: "quiet" }));
    ul.append(el("li", { class: (d.quiet ? "quiet " : "") + (d.id === highlightId ? "shared" : "") },
      el("div", {}, t, el("div", { class: "w", text: d.when })),
      el("div", { class: "stat", text: stat(d) })));
  }
}

function showMsg(text, err) {
  const m = $("msg");
  m.textContent = text;
  m.className = err ? "err" : "";
}

$("recall-form").addEventListener("submit", (e) => {
  e.preventDefault();
  tick();
  const out = $("result");
  const hits = call({ op: "recall", q: $("q").value, k: 1 });
  out.replaceChildren(hits.length
    ? lessonCard(hits[0])
    : el("div", { class: "lesson none" }, el("strong", { text: "No lesson applies." }),
        el("div", { class: "note", text: "Nothing in the bank matches this situation, or the match went quiet. Start from the current evidence." })));
});

$("bank-form").addEventListener("submit", (e) => {
  e.preventDefault();
  tick();
  const lesson = {
    op: "bank", title: $("b-title").value, when: $("b-when").value, found: $("b-found").value,
    how: $("b-how").value, evidence: $("b-evidence").value, reconsider: $("b-reconsider").value,
  };
  try {
    const r = call(lesson);
    if (r.new) { log.push(lesson); writeLog(log); }
    showMsg(r.new ? `Banked ${r.id}. Describe its situation above to recall it.` : `Already banked as ${r.id}.`, false);
    e.target.reset();
    renderBank();
  } catch (err) {
    showMsg(err.message, true);
  }
});

$("reset").addEventListener("click", () => {
  log = [];
  writeLog(log);
  boot();
  renderBank();
  $("result").replaceChildren();
  showMsg("Reset. The six sample lessons are back.", false);
});

function loadShared() {
  const note = $("shared");
  let id;
  if (location.hash.startsWith("#lesson=")) {
    const lesson = parseShared(location.hash);
    if (lesson) {
      tick();
      const r = call({ op: "bank", ...lesson });
      id = r.id;
      if (r.new) { log.push({ op: "bank", ...lesson }); writeLog(log); }
      note.textContent = "Shared lesson. Recall it below.";
      note.hidden = false;
      $("q").value = lesson.when;
    } else {
      note.textContent = "That shared link could not be read, so nothing was added.";
      note.hidden = false;
    }
    history.replaceState(null, "", location.pathname + location.search);
  }
  renderBank(id);
}

// ---- Grade your memory file

const SAMPLE = `# Project rules

## Workflow
- Use pnpm, not npm or yarn.
- Run the tests before you commit.
- Keep pull requests under 400 lines.
- Write commit messages in the imperative mood.

## Code style
- Prefer small pure functions over classes.
- Never swallow an error silently. Log it or return it.
- Use named exports. Avoid default exports.

## Databases
- Add a column as nullable first, backfill in batches, then add the constraint.
- Never run a migration that locks a large table during working hours.

## Security
- Never put an API key in a commit, a log line or a test fixture.
- Escape user input before it reaches a template.
`;

let engine = null; // the compiled module, once it has loaded

function renderGrade(r) {
  const out = $("g-out");
  const share = el("button", { class: "ghost small", type: "button", text: "Share my grade" });
  const shown = el("div", { "aria-live": "polite" });
  share.onclick = async () => {
    const link = gradeLink(r);
    shown.replaceChildren(
      el("p", { class: "hint", text: (await copyText(link)) ? "Link copied. It holds only these numbers, never your file." : "Copy this link. It holds only these numbers, never your file." }),
      el("pre", { class: "copied", text: link }));
  };
  out.replaceChildren(
    resultCard(r),
    scaleList(),
    el("p", { class: "gnote", text: "The scale is ours. It rates how many tokens the file adds to every prompt, at about 4 bytes per token and $3 per million input tokens. Prices vary and caching lowers them." }),
    el("p", { class: "gnote", text: `Instinct was asked about ${r.lookups} of your rules in their own words, then ${r.unrelated} unrelated questions. Top 1, like the prompt hook. Bytes are the full lesson an agent receives, as "instinct recall" prints it.` }),
    el("div", { class: "actions" }, share),
    shown,
    el("div", { class: "gimport" },
      el("h3", {}, "Bring it into Instinct", el("span", { class: "soon", text: "Coming in the next release" })),
      el("p", { class: "hint", text: "One command will turn each rule into a lesson in your own bank." }),
      el("pre", { text: "instinct import CLAUDE.md --apply" })));
}

$("grade-form").addEventListener("submit", async (e) => {
  e.preventDefault();
  const text = $("g-text").value;
  const msg = $("g-msg");
  msg.textContent = "";
  if (!text.trim()) { msg.textContent = "Paste a file first."; return; }
  if (text.length > MAX_CHARS) { msg.textContent = "Files over 200,000 characters are not graded here."; return; }
  if (!engine) { msg.textContent = "The engine is still loading. Try again in a moment."; return; }
  try {
    const r = await analyze(engine, text);
    if (!r.rules) {
      $("g-out").replaceChildren();
      msg.textContent = "No rules found. Rules are bullet points or plain sentences. Headings alone do not count.";
      return;
    }
    renderGrade(r);
  } catch (err) {
    msg.textContent = "Could not grade that file: " + err.message;
  }
});

$("g-sample").addEventListener("click", () => { $("g-text").value = SAMPLE; $("g-msg").textContent = "Sample loaded. Press Grade it."; });

// An opened grade link draws from its numbers alone and needs no engine.
function loadSharedGrade() {
  if (!location.hash.startsWith("#grade=")) return;
  const r = parseGrade(location.hash);
  $("g-shared").replaceChildren(r
    ? el("div", {}, resultCard(r, { shared: true }), scaleList(), el("p", { class: "gnote", text: "These are numbers someone chose to share. Their file was never sent. Grade yours below." }))
    : el("p", { class: "shared-note", text: "That grade link could not be read." }));
  $("grade").scrollIntoView();
}
loadSharedGrade();

try {
  const mod = await WebAssembly.compileStreaming(fetch("./instinct_playground.wasm"));
  engine = mod;
  const { instance } = { instance: await WebAssembly.instantiate(mod, {}) };
  x = instance.exports;
  log = readLog();
  boot();
  loadShared();
} catch (err) {
  $("bank").replaceChildren(el("li", { text: "The engine did not load: " + err.message }));
}
