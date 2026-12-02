// Generates docs/assets/readme/scan.svg from docs/assets/readme/scan-demo.txt (the real `instinct scan` output
// recorded by tools/make-scan-demo.sh). Pure SVG + CSS keyframes, no script, no external references.
// Deterministic: same input, same file.   Run:  node docs/assets/readme/make-scan-demo-svg.mjs
import { readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const LIME = "#beff3f", INK = "#070907", WHITE = "#fafbf5";
const MONO = `'JetBrains Mono','SF Mono',ui-monospace,Menlo,Consolas,'DejaVu Sans Mono',monospace`;

const FS = 13, CW = FS * 0.6, LH = 18.5, MAXCOLS = 108;
const PAD = 30, BAR = 44, W = Math.ceil(PAD * 2 + MAXCOLS * CW);
const LOOP = 28;           // seconds per loop
const TYPE = 0.07;         // seconds per typed character
const OUT = 0.8;           // the whole panel fades out this long before the loop restarts

const raw = readFileSync(join(here, "scan-demo.txt"), "utf8").replace(/\n+$/, "").split("\n");
const clip = (s) => (s.length > MAXCOLS ? s.slice(0, MAXCOLS - 1) + "…" : s);
const esc = (s) => s.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;");

// Split the recording into: command 1, its output sections, command 2, its output.
const isCmd = (l) => l.startsWith("$ ");
const cmdAt = raw.map((l, i) => (isCmd(l) ? i : -1)).filter((i) => i >= 0);
if (cmdAt.length !== 2) throw new Error("expected exactly two commands in scan-demo.txt");
const [c1, c2] = cmdAt;
const out1 = raw.slice(c1 + 1, c2).filter((l, i, a) => !(i === a.length - 1 && l === ""));
const out2 = raw.slice(c2 + 1);

// Output 1 into sections: header (2 lines + blank), then each "N. " block, then the footer.
const sections = [];
let cur = [];
for (const l of out1) {
  if (/^\d\. /.test(l) || /^Scanned in /.test(l)) { if (cur.length) sections.push(cur); cur = []; }
  cur.push(l);
}
if (cur.length) sections.push(cur);

// Lay everything out as rows. Each row belongs to one reveal group.
const rows = [];   // { text, kind, group }
const groups = []; // { at, until? }  seconds
let y = 0;
const addGroup = (at) => (groups.push({ at }), groups.length - 1);
const push = (text, kind, g) => rows.push({ text: clip(text), kind, g, y: y++ });

let t = 0.7;
const g0 = addGroup(t);                         // first command line (typed)
push(c1 === undefined ? "" : raw[c1], "cmd", g0);
const cmd1 = { row: rows.length - 1, start: t, n: raw[c1].length };
t += cmd1.n * TYPE + 0.6;
for (const sec of sections) {
  const g = addGroup(t);
  for (const l of sec) push(l, /^\d\. /.test(l) ? "head" : /^(instinct scan:|Read )/.test(l) ? "lead" : "plain", g);
  t += 1.5 + sec.length * 0.12;
}
t += 0.4;
const gC2 = addGroup(t);
push("", "plain", gC2);                           // spacer row keeps the real blank line
const cmd2 = { row: rows.length, start: t, n: raw[c2].length };
push(raw[c2], "cmd", gC2);
const cmd2Start = t;
t += cmd2.n * TYPE + 0.6;
const gShare = addGroup(t);
for (const l of out2) push(l, "share", gShare);
t += 3.2;
const SHOW_UNTIL = LOOP - OUT - 1.2;
if (t > SHOW_UNTIL) throw new Error(`timeline ${t.toFixed(1)}s does not fit in ${LOOP}s loop`);
cmd1.end = cmd2Start;                            // the first cursor leaves when the second command starts

const H = Math.ceil(BAR + 10 + rows.length * LH + PAD);
const pct = (s) => +((s / LOOP) * 100).toFixed(3);
const f = (n) => +n.toFixed(2);

// ---- CSS
const kf = [];
const fadeOut = LOOP - OUT;
function visKeyframes(name, at, until = fadeOut) {
  kf.push(`@keyframes ${name}{0%,${pct(at)}%{opacity:0}${pct(at + 0.25)}%,${pct(until)}%{opacity:1}${pct(until + 0.3)}%,100%{opacity:0}}`);
}
groups.forEach((g, i) => visKeyframes(`g${i}`, g.at));
visKeyframes("cur1", cmd1.start - 0.05, cmd1.end);
visKeyframes("cur2", cmd2.start - 0.05);
function typeKeyframes(name, at, n) {
  const dist = f(n * CW);
  kf.push(`@keyframes ${name}{0%,${pct(at)}%{transform:translateX(0)}${pct(at)}%{animation-timing-function:steps(${n},end)}${pct(at + n * TYPE)}%,100%{transform:translateX(${dist}px)}}`);
}
typeKeyframes("type1", cmd1.start, cmd1.n);
typeKeyframes("type2", cmd2.start, cmd2.n);

let css = `
text{font-family:${MONO};font-size:${FS}px;white-space:pre;fill:${WHITE}}
.dim{fill:${WHITE};fill-opacity:.62}
.lead{fill:${WHITE}}
.head{fill:${LIME};font-weight:700}
.cmd{fill:${WHITE}}
.pr{fill:${LIME}}
.share{fill:${LIME}}
.cover{fill:${INK}}
.cur{fill:${LIME}}
.title{fill:${WHITE};fill-opacity:.5;font-size:12px}
.g{opacity:0;animation-duration:${LOOP}s;animation-iteration-count:infinite;animation-timing-function:linear}
.tp{animation-duration:${LOOP}s;animation-iteration-count:infinite;animation-timing-function:linear}
.blink{animation:blink 1.06s steps(1,end) infinite}
@keyframes blink{0%,55%{opacity:1}56%,100%{opacity:.0}}
${groups.map((_, i) => `.g${i}{animation-name:g${i}}`).join("")}
.cur1{animation-name:cur1}.cur2{animation-name:cur2}
.mv1{animation-name:type1}.mv2{animation-name:type2}
${kf.join("\n")}
@media (prefers-reduced-motion:reduce){
  .g,.tp,.blink{animation:none!important}
  .g{opacity:1}
  .cover,.cur1,.cur2,.mv1,.mv2{display:none}
}`;

// ---- body
const X = PAD;
const base = (r) => BAR + 10 + r.y * LH + LH * 0.75;
function textFor(r) {
  const len = r.text.length;
  const attrs = len > 1 ? ` textLength="${f(len * CW)}" lengthAdjust="spacing"` : "";
  let cls, inner;
  if (r.kind === "cmd") {
    cls = "cmd";
    inner = `<tspan class="pr">$</tspan>${esc(r.text.slice(1))}`;
  } else if (r.kind === "plain") {
    cls = /^\s*(\d[\d,]*\s{2}|\d+\/)/.test(r.text) ? "" : "dim";
    cls = r.text.startsWith("      ") || /^\s{6}\d/.test(r.text) ? "" : cls;
    inner = esc(r.text);
    // examples (indented 10) read in white, titles dim-white, counts lime
    const m = r.text.match(/^(\s{6})(\d+)(\s{2})(.*)$/);
    if (m) inner = `${esc(m[1])}<tspan class="head">${m[2]}</tspan>${esc(m[3] + m[4])}`;
    else if (/^\s{10}\S/.test(r.text)) { cls = "dim"; inner = esc(r.text); }
    else if (/^Scanned in/.test(r.text)) cls = "dim";
    else cls = cls || "lead";
  } else if (r.kind === "head") cls = "head", inner = esc(r.text);
  else if (r.kind === "lead") cls = "lead", inner = esc(r.text);
  else cls = "share", inner = esc(r.text);
  return `<text class="${cls}" x="${X}" y="${f(base(r))}" xml:space="preserve"${attrs}>${inner}</text>`;
}

let body = "";
groups.forEach((g, gi) => {
  const rs = rows.filter((r) => r.g === gi);
  body += `<g class="g g${gi}">${rs.map(textFor).join("")}`;
  if (gi === 0) body += cover(cmd1, "mv1");
  if (gi === gC2) body += cover(cmd2, "mv2");
  body += `</g>`;
});
function cover(c, mv) {
  const r = rows[c.row];
  const yTop = BAR + 10 + r.y * LH;
  const x0 = X + 2 * CW;                         // the "$ " prompt stays; the typed part is covered
  const cx = X + 2 * CW;
  void x0;
  return `<rect class="cover tp ${mv}" x="${f(cx)}" y="${f(yTop)}" width="${f((c.n + 2) * CW)}" height="${LH}"/>`;
}
const curs = (c, mv, cls) => {
  const r = rows[c.row];
  const yTop = BAR + 10 + r.y * LH;
  return `<g class="g ${cls}"><g class="blink"><rect class="cur tp ${mv}" x="${f(X + 2 * CW)}" y="${f(yTop + 2)}" width="${f(CW)}" height="${f(LH - 4)}"/></g></g>`;
};

const svg = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${W} ${H}" width="${W}" height="${H}" role="img" aria-label="Animated terminal: instinct scan reports risky shell commands, corrections and memory-file cost from a synthetic home folder, then prints a shareable summary line.">
<title>instinct scan on a synthetic home folder</title>
<style>${css}</style>
<rect width="${W}" height="${H}" rx="16" fill="${INK}"/>
<rect x=".5" y=".5" width="${W - 1}" height="${H - 1}" rx="15.5" fill="none" stroke="${LIME}" stroke-opacity=".28"/>
<circle cx="26" cy="22" r="5" fill="${LIME}" fill-opacity=".9"/><circle cx="46" cy="22" r="5" fill="${WHITE}" fill-opacity=".25"/><circle cx="66" cy="22" r="5" fill="${WHITE}" fill-opacity=".25"/>
<text class="title" x="${W / 2 - 150}" y="26" xml:space="preserve">instinct scan · real output, synthetic home folder</text>
<path d="M0 ${BAR}H${W}" stroke="${WHITE}" stroke-opacity=".08"/>
${body}
${curs(cmd1, "mv1", "cur1")}${curs(cmd2, "mv2", "cur2")}
</svg>
`;
writeFileSync(join(here, "scan.svg"), svg);
console.log(`scan.svg ${svg.length} bytes, ${rows.length} rows, ${W}x${H}, loop ${LOOP}s`);
