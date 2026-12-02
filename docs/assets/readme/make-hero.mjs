// Generates docs/assets/readme/hero.svg (animated, 1280x420) and docs/assets/social/instinct-card.svg (static, 1280x640).
// Pure SVG + CSS keyframes, no script, no external references (GitHub proxies README images and strips both).
// Deterministic: same seed, same file.   Run:  node docs/assets/readme/make-hero.mjs
import { writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const LIME = "#beff3f", INK = "#070907", WHITE = "#fafbf5";
const MONO = `'JetBrains Mono','SF Mono',ui-monospace,Menlo,Consolas,'DejaVu Sans Mono',monospace`;

let s = 20261202;
const rnd = () => ((s = (s * 1664525 + 1013904223) >>> 0) / 4294967296);
const f = (n) => +n.toFixed(1);

// "instinct" as monoline strokes, x-height 40 units, scaled at render time.
const GLYPHS = [
  { w: 0,  d: "M0 40V0" , dot: [0, -15] },
  { w: 36, d: "M0 40V0M0 14A18 14 0 0 1 36 14V40" },
  { w: 34, d: "M32 8C26-1 3-1 3 11C3 23 32 18 32 30C32 42 8 42 1 33" },
  { w: 22, d: "M10-9V31Q10 40 21 40M0 0H22" },
  { w: 0,  d: "M0 40V0", dot: [0, -15] },
  { w: 36, d: "M0 40V0M0 14A18 14 0 0 1 36 14V40" },
  { w: 34, d: "M33 9C27 0 2-2 2 20C2 42 27 40 33 31" },
  { w: 22, d: "M10-9V31Q10 40 21 40M0 0H22" },
];
function wordmark(x, baseY, k, gap = 30) {
  let cx = 0, out = "";
  for (const g of GLYPHS) {
    out += `<path d="${g.d}" transform="translate(${f(x + cx * k)} ${f(baseY - 40 * k)}) scale(${k})"/>`;
    if (g.dot) out += `<circle cx="${f(x + (cx + g.dot[0]) * k)}" cy="${f(baseY - 40 * k + g.dot[1] * k)}" r="${f(2.1 * k)}" fill="${WHITE}" stroke="none"/>`;
    cx += g.w + gap;
  }
  return out;
}

function build({ H, animated, id }) {
  const W = 1280, oy = (H - 420) / 2;
  const NX = 790, NY = 112 + oy;          // the node that ignites
  const PX = 902, PY = 262 + oy;          // end of the thread, where the lesson sits
  const wordX = 88, wordY = 236 + oy, k = 1.3;
  const keepOut = (x, y) =>
    (x > 70 && x < 640 && y > wordY - 90 && y < wordY + 26) ||           // wordmark
    (x > PX - 40 && x < 1200 && y > PY - 40 && y < PY + 60) ||           // label
    (Math.hypot(x - NX, y - NY) < 26);
  // three drifting layers of nodes
  const layers = [[], [], []];
  const nodes = [];
  let guard = 0;
  while (nodes.length < 78 && guard++ < 4000) {
    const x = 28 + rnd() * (W - 56), y = 28 + rnd() * (H - 56);
    if (keepOut(x, y)) continue;
    if (nodes.some((n) => Math.hypot(n.x - x, n.y - y) < 62)) continue;
    const L = nodes.length % 3;
    const n = { x, y, L, r: 1 + rnd() * 1.5 + L * 0.25, o: 0.2 + rnd() * 0.3 + L * 0.06 };
    nodes.push(n); layers[L].push(n);
  }
  // still cluster around the ignition node
  const still = [];
  for (const [dx, dy] of [[-96, 22], [-44, -52], [66, -44], [92, 38], [-18, 74], [24, 120]]) {
    still.push({ x: NX + dx, y: NY + dy, r: 1.6, o: 0.42 });
  }
  const stillEdges = still.map((n) => [{ x: NX, y: NY }, n]);
  stillEdges.push([still[0], still[1]], [still[2], still[3]], [still[3], still[5]]);

  let svg = "";
  const edgeKey = new Set();
  let flickerN = 0;
  const flickerAt = [0.5, 3.1, 5.6, 7.4, 9.9, 11.2, 4.2, 8.6, 1.9];
  function edgesFor(list, allowFlicker) {
    let out = "";
    for (const a of list) {
      const near = list.filter((b) => b !== a)
        .map((b) => [b, Math.hypot(a.x - b.x, a.y - b.y)]).filter(([, d]) => d < 175)
        .sort((p, q) => p[1] - q[1]).slice(0, 2);
      for (const [b] of near) {
        const key = [list.indexOf(a), list.indexOf(b)].sort().join("-");
        if (edgeKey.has(key + list.length)) continue; edgeKey.add(key + list.length);
        const fl = allowFlicker && flickerN < flickerAt.length && rnd() < 0.2;
        const cls = fl ? ` class="fl" style="animation-delay:-${flickerAt[flickerN++]}s"` : "";
        out += `<line x1="${f(a.x)}" y1="${f(a.y)}" x2="${f(b.x)}" y2="${f(b.y)}"${cls}/>`;
      }
    }
    return out;
  }
  const dots = (list) => list.map((n) => `<circle cx="${f(n.x)}" cy="${f(n.y)}" r="${f(n.r)}" opacity="${n.o.toFixed(2)}"/>`).join("");

  const fieldLayer = (list, cls) => `<g class="${cls}"><g class="edge">${edgesFor(list, true)}</g><g class="node">${dots(list)}</g></g>`;
  const stillGroup = `<g class="edge">${stillEdges.map(([a, b]) => `<line x1="${f(a.x)}" y1="${f(a.y)}" x2="${f(b.x)}" y2="${f(b.y)}"/>`).join("")}</g><g class="node">${dots(still)}</g>`;

  const thread = `M${NX} ${NY}C${NX + 4} ${NY + 120} ${PX - 70} ${PY} ${PX} ${PY}`;
  const css = `
  .edge line{stroke:${WHITE};stroke-width:.8;opacity:.1}
  .node circle{fill:${WHITE}}
  .fl{opacity:.1}
  .word{fill:none;stroke:${WHITE};stroke-width:3.9;stroke-linecap:round;stroke-linejoin:round}
  .thread{fill:none;stroke:${LIME};stroke-width:1.6;stroke-linecap:round}
  .lime{fill:${LIME}}
  .lab{font:500 21px/1 ${MONO};fill:${WHITE};letter-spacing:.01em;opacity:.92}
  .trip,.halo{opacity:0}
  ${animated ? `
  @media (prefers-reduced-motion:no-preference){
    .l1{animation:d1 12s ease-in-out infinite}
    .l2{animation:d2 12s ease-in-out infinite}
    .l3{animation:d3 12s ease-in-out infinite}
    .fl{animation:fl 12s ease-in-out infinite}
    .trip{animation:trip 12s linear infinite}
    .halo{animation:halo 12s ease-out infinite;transform-box:fill-box;transform-origin:center}
    .core,.glow{animation:ign 12s ease-in-out infinite}
    .thread{stroke-dasharray:1;stroke-dashoffset:1;animation:draw 12s ease-in-out infinite}
    .end{animation:end 12s ease-in-out infinite;transform-box:fill-box;transform-origin:center}
    .lab{animation:lab 12s ease-out infinite}
    .still{animation:stl 12s ease-in-out infinite}
  }
  @keyframes d1{0%,100%{transform:translate(0,0)}50%{transform:translate(9px,-6px)}}
  @keyframes d2{0%,100%{transform:translate(0,0)}50%{transform:translate(-12px,7px)}}
  @keyframes d3{0%,100%{transform:translate(0,0)}50%{transform:translate(6px,9px)}}
  @keyframes fl{0%,100%{opacity:.08}4%{opacity:.55}8%{opacity:.14}11%{opacity:.4}15%{opacity:.08}}
  @keyframes trip{0%,13%{opacity:0;stroke-dashoffset:1}14%{opacity:.9;stroke-dashoffset:1}19%{opacity:.9;stroke-dashoffset:0}24%,100%{opacity:0;stroke-dashoffset:0}}
  @keyframes ign{0%,23%{opacity:0}27%,80%{opacity:1}92%,100%{opacity:0}}
  @keyframes halo{0%,23%{opacity:0;transform:scale(.3)}25%{opacity:.7}38%,100%{opacity:0;transform:scale(4.2)}}
  @keyframes draw{0%,27%{stroke-dashoffset:1;opacity:1}43%,80%{stroke-dashoffset:0;opacity:1}92%,100%{stroke-dashoffset:0;opacity:0}}
  @keyframes end{0%,42%{opacity:0;transform:scale(.2)}46%,80%{opacity:1;transform:scale(1)}92%,100%{opacity:0;transform:scale(1)}}
  @keyframes lab{0%,45%{opacity:0;transform:translateX(-8px)}55%,80%{opacity:.92;transform:translateX(0)}92%,100%{opacity:0;transform:translateX(0)}}
  @keyframes stl{0%,100%{opacity:1}50%{opacity:.82}}
  ` : ""}`;

  return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${W} ${H}" width="${W}" height="${H}" role="img" aria-labelledby="${id}-t ${id}-d">
<title id="${id}-t">instinct. One lesson that fits, or nothing.</title>
<desc id="${id}-d">A dark field of faint, slowly drifting nodes. One node ignites lime and a single thread runs from it to a line of text: one lesson that fits, or nothing.</desc>
<defs>
<style>${css}</style>
<filter id="${id}-b" x="-300%" y="-300%" width="700%" height="700%"><feGaussianBlur stdDeviation="9"/></filter>
<clipPath id="${id}-c"><rect width="${W}" height="${H}" rx="${animated ? 22 : 0}"/></clipPath>
</defs>
<g clip-path="url(#${id}-c)">
<rect width="${W}" height="${H}" fill="${INK}"/>
${animated ? `<rect x=".5" y=".5" width="${W - 1}" height="${H - 1}" rx="22" fill="none" stroke="#1b2219"/>` : ""}
${fieldLayer(layers[0], "l1")}${fieldLayer(layers[1], "l2")}${fieldLayer(layers[2], "l3")}
<g class="still">${stillGroup}</g>
<g class="word">${wordmark(wordX, wordY, k)}</g>
<path class="trip" d="M${wordX} ${f(H - 60)}H${W - wordX}" pathLength="1" stroke="${LIME}" stroke-width="1.2" fill="none" stroke-dasharray="1" stroke-dashoffset="1"/>
<circle class="halo" cx="${NX}" cy="${NY}" r="14" fill="none" stroke="${LIME}" stroke-width="1"/>
<g class="glow"><circle class="lime" cx="${NX}" cy="${NY}" r="11" opacity=".5" filter="url(#${id}-b)"/></g>
<path class="thread" d="${thread}" pathLength="1"/>
<circle class="core lime" cx="${NX}" cy="${NY}" r="4.6"/>
<g class="end"><circle cx="${PX}" cy="${PY}" r="9" fill="none" stroke="${LIME}" stroke-width="1" opacity=".55"/><circle class="lime" cx="${PX}" cy="${PY}" r="3"/></g>
<text class="lab" x="${PX + 24}" y="${PY - 2}">one lesson that fits,</text>
<text class="lab" x="${PX + 24}" y="${PY + 26}">or nothing.</text>
</g>
</svg>
`;
}

writeFileSync(join(here, "hero.svg"), build({ H: 420, animated: true, id: "h" }));
writeFileSync(join(here, "../social/instinct-card.svg"), build({ H: 640, animated: false, id: "c" }));
console.log("wrote hero.svg and ../social/instinct-card.svg");
