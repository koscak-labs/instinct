// "Grade your memory file". Everything runs in this tab. The pasted text is untrusted:
// it is only read as data and every string that reaches the page goes through textContent.
// The engine is a fresh wasm instance per run, so grading never touches the playground bank.

const enc = new TextEncoder();
const dec = new TextDecoder();

export const MAX_CHARS = 200000;
const MAX_RULES = 300;
const MAX_LOOKUPS = 40;
const RECALL_K = 1; // top 1, like the prompt hook
const BYTES_PER_TOKEN = 4;
const PRICE_PER_MTOK = 3; // dollars per million input tokens, stated on the page

export const UNRELATED = [
  "Write a toast for my sister's birthday.",
  "What is the capital of Australia?",
  "Suggest a pasta recipe for four people.",
  "How tall is Mount Everest?",
  "Translate good morning into Spanish.",
];

// Grade by tokens added to every prompt. Upper bounds, inclusive.
export const SCALE = [
  ["A", 400],
  ["B", 1000],
  ["C", 2500],
  ["D", 5000],
];
export const gradeFor = (tokens) => (SCALE.find(([, max]) => tokens <= max) || ["F"])[0];

export const tokensFor = (bytes) => Math.ceil(bytes / BYTES_PER_TOKEN);
export const costPer100 = (tokens) => (tokens * 100 * PRICE_PER_MTOK) / 1e6;
export const money = (d) => (d > 0 && d < 0.01 ? "under $0.01" : "$" + d.toFixed(2));

// ---- reading the file

// Returns { rules: [{heading, text}], sections }.
export function parseMemory(text) {
  const rules = [];
  let heading = "";
  let sections = 0;
  let fence = false;
  for (const raw of text.split(/\r?\n/)) {
    const line = raw.trim();
    if (/^(```|~~~)/.test(line)) { fence = !fence; continue; }
    if (fence || !line || line.startsWith("<!--") || /^[|>]/.test(line) || /^(-{3,}|\*{3,}|={3,})$/.test(line)) continue;
    const h = /^#{1,6}\s+(.*)$/.exec(line);
    if (h) { heading = h[1].replace(/[#*_`]/g, "").trim(); sections++; continue; }
    const bullet = /^(?:[-*+]|\d+[.)])\s+(.*)$/.exec(line);
    const body = (bullet ? bullet[1] : line).replace(/[*_`]/g, "").trim();
    // Plain lines count as rules only when they read like a sentence.
    if (bullet ? body.length >= 3 : body.split(/\s+/).length >= 5) rules.push({ heading, text: body });
  }
  return { rules, sections };
}

// ---- running the engine

function makeCall(instance) {
  const x = instance.exports;
  return (req) => {
    const bytes = enc.encode(JSON.stringify(req));
    const p = x.alloc(bytes.length);
    new Uint8Array(x.memory.buffer, p, bytes.length).set(bytes);
    const n = x.call(p, bytes.length);
    x.release(p, bytes.length);
    const reply = JSON.parse(dec.decode(new Uint8Array(x.memory.buffer, x.out_ptr(), n)));
    if (reply.error) throw new Error(reply.error);
    return reply.ok;
  };
}

const clip = (s, n) => (s.length > n ? s.slice(0, n) : s);

export async function analyze(module, text) {
  const bytes = enc.encode(text).length;
  const { rules, sections } = parseMemory(text);
  const base = { bytes, tokens: tokensFor(bytes), rules: rules.length, sections };
  if (!rules.length) return { ...base, lookups: 0, found: 0, meanBytes: 0, unrelatedNone: 0, unrelated: UNRELATED.length };

  const call = makeCall(await WebAssembly.instantiate(module, {}));
  call({ op: "clock", now: Math.floor(Date.now() / 1000) });
  const used = rules.slice(0, MAX_RULES);
  for (const r of used) {
    call({
      op: "bank",
      title: clip(r.text, 80),
      when: (r.heading ? r.heading + " " : "") + r.text,
      found: r.text,
      how: "Imported from the visitor's memory file.",
      evidence: "Written in the memory file.",
    });
  }

  // Own-word lookups: an even sample of the rules, each asked in its own words.
  const step = Math.max(1, Math.floor(used.length / MAX_LOOKUPS));
  const sample = used.filter((_, i) => i % step === 0).slice(0, MAX_LOOKUPS);
  const size = (hits) => hits.reduce((n, d) => n + d.rendered, 0); // the full lesson an agent receives
  let found = 0;
  let total = 0;
  for (const r of sample) {
    const hits = call({ op: "recall", q: clip(r.text.split(/\s+/).slice(0, 16).join(" "), 300), k: RECALL_K });
    total += size(hits);
    if (hits.some((d) => d.found === r.text)) found++;
  }
  let unrelatedNone = 0;
  for (const q of UNRELATED) {
    const hits = call({ op: "recall", q, k: RECALL_K });
    total += size(hits);
    if (!hits.length) unrelatedNone++;
  }
  const lookups = sample.length;
  return {
    ...base, lookups, found, unrelatedNone, unrelated: UNRELATED.length,
    meanBytes: Math.round(total / (lookups + UNRELATED.length)),
  };
}

// ---- sharing: numbers only, never the text

function b64urlEncode(text) {
  let bin = "";
  for (const b of enc.encode(text)) bin += String.fromCharCode(b);
  return btoa(bin).replaceAll("+", "-").replaceAll("/", "_").replace(/=+$/, "");
}

function b64urlDecode(str) {
  if (!/^[A-Za-z0-9_-]*$/.test(str)) throw new Error("not base64url");
  const bin = atob(str.replaceAll("-", "+").replaceAll("_", "/") + "=".repeat((4 - (str.length % 4)) % 4));
  return dec.decode(Uint8Array.from(bin, (c) => c.charCodeAt(0)));
}

const FIELDS = { bytes: "b", rules: "r", sections: "s", lookups: "q", found: "f", meanBytes: "m", unrelatedNone: "u", unrelated: "n" };

export function gradeLink(r) {
  const o = { v: 1 };
  for (const [k, short] of Object.entries(FIELDS)) o[short] = r[k];
  return location.origin + location.pathname + location.search + "#grade=" + b64urlEncode(JSON.stringify(o));
}

// A result object from a hash, or null. Every value must be a whole number in range.
export function parseGrade(hash) {
  const m = /^#grade=([A-Za-z0-9_-]{1,400})$/.exec(hash);
  if (!m) return null;
  try {
    const o = JSON.parse(b64urlDecode(m[1]));
    if (!o || typeof o !== "object" || o.v !== 1) return null;
    const r = {};
    for (const [k, short] of Object.entries(FIELDS)) {
      const n = o[short];
      if (!Number.isInteger(n) || n < 0 || n > 2e9) return null;
      r[k] = n;
    }
    if (r.found > r.lookups || r.unrelatedNone > r.unrelated || r.unrelated > 50 || r.lookups > 1000) return null;
    r.tokens = tokensFor(r.bytes);
    return r;
  } catch {
    return null;
  }
}

// ---- drawing

function el(tag, attrs = {}, ...kids) {
  const n = document.createElement(tag);
  for (const [k, v] of Object.entries(attrs)) {
    if (k === "class") n.className = v; else if (k === "text") n.textContent = v; else n.setAttribute(k, v);
  }
  for (const k of kids) n.append(k);
  return n;
}

const num = (n) => n.toLocaleString("en-US");
const row = (label, value) => [el("dt", { text: label }), el("dd", { text: value })];

// A clean result card from numbers alone. Used for fresh results and for opened links.
export function resultCard(r, { shared = false } = {}) {
  const grade = gradeFor(r.tokens);
  const meanTokens = tokensFor(r.meanBytes);
  const rows = [
    ...row("File size", `${num(r.bytes)} bytes`),
    ...row("Added to every prompt", `about ${num(r.tokens)} tokens`),
    ...row("Rules and sections", `${num(r.rules)} rules in ${num(r.sections)} sections`),
    ...row("Cost per 100 prompts", money(costPer100(r.tokens))),
  ];
  const withInstinct = r.rules
    ? [
        ...row("Instinct adds, per question", `about ${num(r.meanBytes)} bytes (${num(meanTokens)} tokens)`),
        ...row("Cost per 100 prompts with Instinct", money(costPer100(meanTokens))),
        ...row("Found by their own words", `${num(r.found)} of ${num(r.lookups)} rules asked`),
        ...row("Unrelated questions that got nothing", `${r.unrelatedNone} of ${r.unrelated}`),
      ]
    : [];
  return el("div", { class: "gcard", role: "group", "aria-label": "Memory file grade" },
    el("div", { class: "gletter", "aria-label": "Grade " + grade, text: grade }),
    el("div", { class: "gbody" },
      el("p", { class: "gtitle", text: shared ? "Shared grade" : "Your grade" }),
      el("h3", { text: `Adds about ${num(r.tokens)} tokens to every prompt.` }),
      el("dl", { class: "gstats" }, ...rows),
      ...(withInstinct.length ? [el("p", { class: "gsub", text: "With Instinct, which recalls only what fits" }), el("dl", { class: "gstats" }, ...withInstinct)] : []),
    ));
}

export function scaleList() {
  const ul = el("ul", { class: "gscale" });
  let prev = 0;
  for (const [g, max] of SCALE) {
    ul.append(el("li", {}, el("strong", { text: g }), ` ${num(prev)} to ${num(max)} tokens`));
    prev = max + 1;
  }
  ul.append(el("li", {}, el("strong", { text: "F" }), ` over ${num(SCALE[SCALE.length - 1][1])} tokens`));
  return ul;
}
