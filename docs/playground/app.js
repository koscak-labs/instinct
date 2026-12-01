// Loader for instinct_playground.wasm. Raw exports, no glue generator.
// The engine holds the bank in memory; localStorage keeps a log of operations that is replayed on load.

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
      el("dt", { text: "Evidence" }), el("dd", { text: d.evidence })));
  const hit = el("button", { class: "small", type: "button", text: "It helped (hit)" });
  const miss = el("button", { class: "small ghost", type: "button", text: "It did not (miss)" });
  const act = el("div", { class: "actions" }, hit, miss, meter);
  const apply = (kind) => () => {
    const u = record(d.id, kind);
    meter.textContent = stat(u);
    if (u.quiet) {
      act.replaceChildren(el("span", { class: "meter", text: `${stat(u)}. This lesson is now quiet. Recall again to see it step aside.` }));
    }
  };
  hit.onclick = apply("hit");
  miss.onclick = apply("miss");
  card.append(act);
  return card;
}

function renderBank() {
  const ul = $("bank");
  ul.replaceChildren();
  for (const d of call({ op: "list" })) {
    const t = el("div", { class: "t", text: d.title });
    if (d.quiet) t.append(el("span", { class: "tag q", text: "quiet" }));
    ul.append(el("li", { class: d.quiet ? "quiet" : "" },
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
    how: $("b-how").value, evidence: $("b-evidence").value,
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

try {
  const { instance } = await WebAssembly.instantiateStreaming(fetch("./instinct_playground.wasm"));
  x = instance.exports;
  log = readLog();
  boot();
  renderBank();
} catch (err) {
  $("bank").replaceChildren(el("li", { text: "The engine did not load: " + err.message }));
}
