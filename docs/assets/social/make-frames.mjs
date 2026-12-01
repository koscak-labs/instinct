// Captures the demo frames from the real playground with see-page.mjs.
// usage: node make-frames.mjs BASE_URL OUT_DIR   (BASE_URL serves docs/, e.g. http://localhost:8770)
import { execFileSync } from "node:child_process";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { mkdirSync } from "node:fs";

const [base, out] = process.argv.slice(2);
if (!base || !out) throw new Error("usage: node make-frames.mjs BASE_URL OUT_DIR");
const here = dirname(fileURLToPath(import.meta.url));
const seePage = join(process.env.HOME, ".claude/tools/see-page.mjs");
const file = join(here, "demo-claude.md");
mkdirSync(out, { recursive: true });

// A caption bar burned into the frame, in the page's own brand font.
const caption = (text) => `(function(t){
  var s = document.createElement('style');
  s.textContent = '@font-face{font-family:LabInter;src:url(/assets/family/fonts/inter-latin-wght-normal.woff2) format("woff2");font-weight:100 900}' +
    '#cap{position:fixed;left:0;right:0;bottom:0;height:112px;background:#090b08;border-top:3px solid #76b900;color:#fafbf5;font:700 34px/1.25 LabInter,Inter,Arial,sans-serif;display:flex;align-items:center;padding:0 48px;z-index:99}';
  document.head.append(s);
  var d = document.createElement('div'); d.id = 'cap'; d.textContent = t; document.body.append(d);
  return 'caption';
})(${JSON.stringify(text)})`;

const scrollTo = (sel, offset) => `(function(){ var r = document.querySelector(${JSON.stringify(sel)}).getBoundingClientRect(); window.scrollTo(0, r.top + window.scrollY - ${offset}); return 'scrolled'; })()`;

// Extra page tweaks per frame: show the pasted file from its top, or dim the file's own numbers.
const topOfFile = "(function(){ document.getElementById('g-text').scrollTop = 0; return 'top'; })()";
const dimFile = "(function(){ var c = document.querySelector('#g-out .gcard'); c.querySelector('h3').style.opacity = '.3'; c.querySelector('dl.gstats').style.opacity = '.3'; return 'dimmed'; })()";

const fill = ["--fill", "#g-text", "@file:" + file];
const grade = ["--click", "Grade it", "--wait", "1.5"];

const frames = [
  ["f1-empty", [], "#grade h2", 24, "Paste your CLAUDE.md, AGENTS.md or .cursorrules. It never leaves your browser."],
  ["f2-pasted", fill, "#grade h2", 24, "A 14 KB CLAUDE.md, pasted in.", topOfFile],
  ["f3-grade", [...fill, ...grade], "#g-out .gcard", 24, "Grade D. About 3,502 tokens added to every prompt."],
  ["f4-instinct", [...fill, ...grade], "#g-out .gcard", 24, "With Instinct: about 126 tokens a question. Only the lesson that fits.", dimFile],
];

for (const [name, steps, sel, offset, text, extra] of frames) {
  const args = [
    seePage, "--url", base + "/playground/", "--size", "1280x720",
    ...steps, "--wait", "0.4",
    ...(extra ? ["--eval", extra] : []),
    "--eval", scrollTo(sel, offset), "--eval", caption(text), "--wait", "0.4",
    "--shot", join(out, name + ".png"),
  ];
  const report = JSON.parse(execFileSync("node", args, { maxBuffer: 1 << 26 }).toString());
  if (report.console_errors.length || report.failed_requests.length) throw new Error(name + ": " + JSON.stringify([report.console_errors, report.failed_requests]));
  console.log("frame", name);
}

execFileSync("node", [seePage, "--url", base + "/assets/social/end-card.html", "--size", "1280x720", "--wait", "0.6", "--shot", join(out, "f5-end.png")]);
console.log("frame f5-end");
