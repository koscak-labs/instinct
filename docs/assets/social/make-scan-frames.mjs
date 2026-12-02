// Writes one HTML page per video frame: docs/assets/readme/scan.svg inlined, its CSS animation paused and seeked to
// an exact time. Used by build-scan-demo.sh; std-only, no server needed (the pages are opened over file://).
// usage: node make-scan-frames.mjs OUT_DIR [FPS=6] [SECONDS=25]
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const [out, fpsArg, secArg] = process.argv.slice(2);
if (!out) { console.error("usage: node make-scan-frames.mjs OUT_DIR [FPS] [SECONDS]"); process.exit(2); }
const fps = Number(fpsArg || 6), secs = Number(secArg || 25);
const svg = readFileSync(join(here, "..", "readme", "scan.svg"), "utf8").replace(/^<svg /, '<svg id="s" ');
mkdirSync(out, { recursive: true });
const n = Math.round(fps * secs);
for (let i = 0; i < n; i++) {
  const t = (i / fps).toFixed(3);
  const html = `<!doctype html><meta charset="utf-8"><style>
html,body{margin:0;width:1280px;height:720px;background:#0d100d;display:flex;align-items:center;justify-content:center;overflow:hidden}
#s{height:700px;width:auto}
#s *{animation-delay:-${t}s!important;animation-play-state:paused!important}
</style>${svg}`;
  writeFileSync(join(out, `f${String(i).padStart(4, "0")}.html`), html);
}
console.log(n);
